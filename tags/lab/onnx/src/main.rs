//! Local search worker on ONNX Runtime. It keeps the Blood worker's request,
//! reply and refusal rules. See ../README.md for the model files.
use ort::{session::Session, value::Tensor};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
    process::ExitCode,
    thread,
};
use tokenizers::Tokenizer;

const MODELS: &str = ".cache/blood-fibril/pplx-late-int8-3256b8e";
const GRAPH: &str = "e4ce146a8f5d9bad568e6875cbfecb022bd90d929f3a1aba3d54fa68e15b1bc0";
const WEIGHTS: &str = "bef11cac386563871190bc1d44e0a79a846846c08058d772aa228a8eed9e1c58";
const TOKENS: &str = "a171436d73b1d30b9ba99ff6b7f15efcf45cf428b6ff908842286a8057030b1c";
const INPUT: usize = 4096;
const PASSAGES: usize = 8;
const WIDTH: usize = 128;
const THREADS: usize = 4;

/// Exit codes 2, 3 and 4 match the Blood worker. Reasons never quote a note.
#[derive(Debug, PartialEq)]
enum Refused {
    Input,
    Home,
    TooLong,
    Failed(&'static str),
}
use Refused::*;

#[derive(Clone, Copy, PartialEq)]
enum Role {
    Query,
    Document,
}

struct Request<'a> {
    query: &'a str,
    passages: Vec<(&'a str, &'a str)>,
}

fn valid_id(id: &str) -> bool {
    id.strip_prefix('p').is_some_and(|n| (1..=20).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit()))
}

fn parse(raw: &[u8]) -> Result<Request<'_>, Refused> {
    let text = std::str::from_utf8(raw).map_err(|_| Input)?;
    let body = text.strip_suffix('\n').ok_or(Input)?;
    if raw.len() > INPUT || body.contains('\r') {
        return Err(Input);
    }
    let mut lines = body.split('\n');
    let query = lines.next().filter(|q| !q.trim().is_empty()).ok_or(Input)?;
    let mut passages: Vec<(&str, &str)> = vec![];
    for line in lines {
        let (id, note) = line.split_once(' ').ok_or(Input)?;
        if !valid_id(id) || note.is_empty() || passages.iter().any(|p| p.0 == id) {
            return Err(Input);
        }
        passages.push((id, note));
    }
    if passages.is_empty() || passages.len() > PASSAGES {
        return Err(Input);
    }
    Ok(Request { query, passages })
}

/// Read in blocks so a large file is checked without holding it in memory.
fn check(path: &Path, expected: &str) -> Result<(), Refused> {
    let missing = |_| Failed("model file missing or unreadable");
    let mut file = File::open(path).map_err(missing)?;
    let mut digest = Sha256::new();
    let mut block = vec![0; 1 << 20];
    loop {
        match file.read(&mut block).map_err(missing)? {
            0 => break,
            n => digest.update(&block[..n]),
        }
    }
    if format!("{:x}", digest.finalize()) != expected {
        return Err(Failed("model file does not match its pinned digest"));
    }
    Ok(())
}

fn load_tokens(root: &Path) -> Result<Tokenizer, Refused> {
    let path = root.join("tokenizer.json");
    check(&path, TOKENS)?;
    Tokenizer::from_file(path).map_err(|_| Failed("tokenizer did not load"))
}

fn load_model(root: &Path) -> Result<Session, Refused> {
    let path = root.join("model.onnx");
    check(&path, GRAPH)?;
    let start = || -> ort::Result<Session> {
        let env = ort::init().with_telemetry(false).build()?;
        Session::builder(&env)?.with_intra_threads(THREADS)?.commit_from_file(&path)
    };
    start().map_err(|_| Failed("model did not load"))
}

/// The three parts load side by side. None is used unless all pass.
fn load(root: &Path) -> Result<(Tokenizer, Session), Refused> {
    const STOPPED: Refused = Failed("model loading stopped");
    thread::scope(|s| {
        let tokens = s.spawn(|| load_tokens(root));
        let weights = s.spawn(|| check(&root.join("model.onnx.data"), WEIGHTS));
        let model = load_model(root);
        weights.join().unwrap_or(Err(STOPPED))?;
        Ok((tokens.join().unwrap_or(Err(STOPPED))?, model?))
    })
}

/// Documents drop single punctuation tokens from scoring, not from the model.
fn punctuation(id: u32) -> bool {
    matches!(id, 0..=14 | 25..=31 | 58..=63 | 90..=93)
}

fn tokenize(tokens: &Tokenizer, role: Role, text: &str) -> Result<(Vec<i64>, Vec<usize>), Refused> {
    // A note must not be able to spell a role marker or control token.
    let normal = tokens.encode(text, false).map_err(|_| Failed("text did not tokenize"))?;
    let added = tokens.get_added_tokens_decoder();
    if added.values().any(|t| text.contains(&t.content)) || normal.get_ids().iter().any(|id| added.contains_key(id)) {
        return Err(Failed("text contains a reserved model token"));
    }
    let (marker, limit) = if role == Role::Query { (248077, 1024) } else { (248078, 4096) };
    let ids: Vec<i64> = std::iter::once(marker).chain(normal.get_ids().iter().map(|&id| id as i64)).collect();
    if ids.len() > limit {
        return Err(TooLong);
    }
    let kept: Vec<usize> =
        (0..ids.len()).filter(|&i| i == 0 || role == Role::Query || !punctuation(ids[i] as u32)).collect();
    if kept.len() == 1 {
        return Err(Failed("text has nothing to score"));
    }
    Ok((ids, kept))
}

fn encode(model: &mut Session, tokens: &Tokenizer, role: Role, text: &str) -> Result<Vec<f32>, Refused> {
    let (ids, kept) = tokenize(tokens, role, text)?;
    let rows = ids.len();
    let run = || -> ort::Result<Option<Vec<f32>>> {
        let output = model.run(ort::inputs! {
            "input_ids" => Tensor::from_array(([1, rows], ids))?,
            "attention_mask" => Tensor::from_array(([1, rows], vec![1i64; rows]))?,
        })?;
        let (_, all) = output["token_embeddings"].try_extract_tensor::<f32>()?;
        if all.len() != rows * WIDTH || all.iter().any(|x| !x.is_finite()) {
            return Ok(None);
        }
        Ok(Some(kept.iter().flat_map(|&i| &all[i * WIDTH..(i + 1) * WIDTH]).copied().collect()))
    };
    run().ok().flatten().ok_or(Failed("model run failed"))
}

/// Sum, over query rows, of the best dot product with any document row.
fn max_sim(query: &[f32], document: &[f32]) -> f64 {
    let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| *x as f64 * *y as f64).sum::<f64>();
    let best = |q| document.chunks_exact(WIDTH).map(|d| dot(q, d)).fold(f64::NEG_INFINITY, f64::max);
    query.chunks_exact(WIDTH).map(best).sum()
}

/// Best first. Equal scores use text order of the IDs, as Avidity does.
fn order(hits: &mut [(&str, f64)]) {
    hits.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
}

/// One `ID SCORE` line per passage. A printed score reads back unchanged.
fn reply(mut hits: Vec<(&str, f64)>) -> String {
    order(&mut hits);
    hits.iter().map(|(id, score)| format!("{id} {score}\n")).collect()
}

fn search(raw: &[u8]) -> Result<String, Refused> {
    let request = parse(raw)?;
    let root = Path::new(&std::env::var_os("HOME").ok_or(Home)?).join(MODELS);
    let (tokens, mut model) = load(&root)?;
    let query = encode(&mut model, &tokens, Role::Query, request.query)?;
    let mut hits: Vec<(&str, f64)> = vec![];
    for (i, &(id, note)) in request.passages.iter().enumerate() {
        // Identical notes are encoded once within a request.
        let score = match request.passages[..i].iter().position(|p| p.1 == note) {
            Some(j) => hits[j].1,
            None => max_sim(&query, &encode(&mut model, &tokens, Role::Document, note)?),
        };
        hits.push((id, score));
    }
    Ok(reply(hits))
}

fn main() -> ExitCode {
    let mut raw = vec![];
    let read = std::io::stdin().take(INPUT as u64 + 1).read_to_end(&mut raw);
    let reply = read.map_err(|_| Input).and_then(|_| search(&raw));
    let failure = match reply {
        Ok(text) => match std::io::stdout().write_all(text.as_bytes()) {
            Ok(()) => return ExitCode::SUCCESS,
            Err(_) => Failed("reply not written"),
        },
        Err(e) => e,
    };
    let (code, reason) = match failure {
        Input => (2, "request refused"),
        Home => (3, "HOME is not set"),
        TooLong => (4, "text is too long for the model"),
        Failed(reason) => (1, reason),
    };
    eprintln!("{reason}");
    ExitCode::from(code)
}

#[cfg(test)]
mod tests;
