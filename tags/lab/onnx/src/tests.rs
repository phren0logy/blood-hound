use super::*;

fn refused(raw: &str) -> bool {
    parse(raw.as_bytes()).err() == Some(Input)
}

#[test]
fn requests_follow_the_shared_protocol() {
    let r = parse(b"a novel?\np2 The desk  lends.\np10 Shed\n").ok().unwrap();
    assert_eq!(r.query, "a novel?");
    assert_eq!(r.passages, [("p2", "The desk  lends."), ("p10", "Shed")]);
    for bad in [
        "",
        "q\n",
        "q\np1 a",
        " \np1 a\n",
        "q\r\np1 a\n",
        "q\np1 a\rb\n",
        "q\np1\n",
        "q\np1 \n",
        "q\n\n",
        "q\np1 a\np1 b\n",
    ] {
        assert!(refused(bad), "{bad:?}");
    }
    assert!(parse(b"q\np1 \xff\n").is_err());
}

#[test]
fn only_decimal_passage_ids_are_accepted() {
    assert!(valid_id("p12") && valid_id("p18446744073709551615"));
    for id in ["p", "2", "p1.md", "p-1", "p\u{0661}", "p000000000000000000000"] {
        assert!(!valid_id(id), "{id}");
    }
}

#[test]
fn passage_count_and_request_size_are_bounded() {
    let request = |n: usize| format!("q\n{}", (0..n).map(|i| format!("p{i} a\n")).collect::<String>());
    assert!(!refused(&request(8)) && refused(&request(9)));
    let sized = |n: usize| format!("q\np1 {}\n", "a".repeat(n - 6));
    assert!(!refused(&sized(INPUT)) && refused(&sized(INPUT + 1)));
}

#[test]
fn a_changed_or_missing_model_file_is_refused() {
    let path = std::env::temp_dir().join(format!("onnx-search-{}", std::process::id()));
    std::fs::write(&path, "abc").unwrap();
    let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    assert_eq!(check(&path, abc), Ok(()));
    std::fs::write(&path, "abd").unwrap();
    assert_eq!(check(&path, abc).unwrap_err(), Failed("model file does not match its pinned digest"));
    std::fs::remove_file(&path).unwrap();
    assert_eq!(check(&path, abc).unwrap_err(), Failed("model file missing or unreadable"));
}

#[test]
fn scores_add_the_best_match_for_each_query_row() {
    let row = |x: f32, y: f32| {
        let mut r = vec![0.0; WIDTH];
        (r[0], r[1]) = (x, y);
        r
    };
    let query = [row(1.0, 0.0), row(0.0, 1.0)].concat();
    let document = [row(0.5, -1.0), row(0.25, -0.5)].concat();
    assert_eq!(max_sim(&query, &document), 0.0); // 0.5 and -0.5
}

/// Fibril reads these exact lines in fibril/rerank_tests.blood.
#[test]
fn scores_equal_in_32_bits_keep_their_64_bit_order() {
    let row = |y: f32| {
        let mut r = vec![0.0; WIDTH];
        (r[0], r[1]) = (1.0, y);
        r
    };
    let small = 2f32.powi(-14);
    let score = |y| max_sim(&row(small), &row(y));
    let (low, high) = (score(0.0), score(small));
    assert!(high > low && high as f32 == low as f32);
    for hits in [vec![("p1", low), ("p2", high)], vec![("p2", high), ("p1", low)]] {
        assert_eq!(reply(hits), "p2 1.0000000037252903\np1 1\n");
    }
    for hits in [vec![("p1", high), ("p2", high)], vec![("p2", high), ("p1", high)]] {
        assert_eq!(reply(hits), "p1 1.0000000037252903\np2 1.0000000037252903\n");
    }
}

#[test]
fn equal_scores_keep_the_blood_worker_order() {
    let mut hits = [("p1", -1.0), ("p9", 1.0), ("p10", 1.0)];
    order(&mut hits);
    assert_eq!(hits.map(|h| h.0), ["p10", "p9", "p1"]);
}

/// Needs the pinned files: cargo test --release -- --ignored
#[test]
#[ignore]
fn pinned_tokenizer_keeps_markers_punctuation_and_normalization() {
    let tokens = load_tokens(&Path::new(&std::env::var_os("HOME").unwrap()).join(MODELS)).unwrap();
    let ids = |text| tokenize(&tokens, Role::Document, text).unwrap().0;
    // The published way to call the model spells the marker in the text.
    let direct = tokens.encode("[D] a!b", false).unwrap();
    assert_eq!(ids("a!b"), direct.get_ids().iter().map(|&i| i as i64).collect::<Vec<_>>());
    assert_eq!(ids("caf\u{e9}"), ids("cafe\u{301}"));
    let (all, kept) = tokenize(&tokens, Role::Document, "a!b").unwrap();
    assert_eq!((all.len(), kept), (4, vec![0, 1, 3]));
    assert_eq!(tokenize(&tokens, Role::Query, "a!b").unwrap().1.len(), 4);
    for text in ["x[D] y", "\u{e9}[Q] ", "a<|endoftext|>"] {
        assert_eq!(tokenize(&tokens, Role::Query, text).unwrap_err(), Failed("text contains a reserved model token"));
    }
    assert_eq!(tokenize(&tokens, Role::Document, "!").unwrap_err(), Failed("text has nothing to score"));
    let long = "1".repeat(1024);
    assert_eq!(tokenize(&tokens, Role::Query, &long).unwrap_err(), TooLong);
    assert_eq!(tokenize(&tokens, Role::Query, &long[1..]).unwrap().0.len(), 1024);
    // Affinity's case. A note one token over the limit is refused, not cut.
    let note = format!("move {}2222222 1", "\u{1D160}".repeat(454));
    assert_eq!(tokenize(&tokens, Role::Document, &note).unwrap_err(), TooLong);
    assert_eq!(tokenize(&tokens, Role::Document, &note[..note.len() - 1]).unwrap().0.len(), 4096);
}
