# Find passages by words and meaning

A search for “swim” finds “Swim meet” by word alone. It misses “The pool
opens at six.” The [example](lib_tests.blood) supplies invented vectors
that put two separate pool notices in first place by meaning. The combined
search keeps both notices and the word match. No model runs or downloads.

## Use the local package

Hound’s workspace already includes `retrieval` and
[`ranking`](../ranking/ranking/package.blood). The [package](package.blood)
depends only on `ranking` and requests no capabilities. From the repository root run

```sh
blood test retrieval/lib_tests.blood --engine native
```

Call [`retrieval.search(query, allowed, semantic, text_bytes)`](lib.blood).

- Supply only passages the recipient may see now. Give each occurrence
  a unique, nonempty ID. Keep a request-local map from ID to the source,
  revision and exact range. Recheck them and access before displaying
  results. Discard stale requests and never reassign an ID to new text.
- Pass `.None` for ordinary word search. For combined search, pass
  `.Some(retrieval.Semantic { query, documents, depth })` with a query
  vector matrix, document matrices keyed by occurrence ID, and a positive
  rank cutoff. Keep the backing storage alive. The caller must ensure
  vectors describe exactly the current text and query.
- The byte limit covers UTF-8 passage text only. A passage that does not
  fit sets `omitted_for_budget` and leaves room for later whole passages.
  Reserve space separately for citations and formatting.

## How to read results

Each match carries the original `passage` with its ID, plus `word_rank`
and `semantic_rank`. A missing rank means that list did not contribute.
Equal scores share a place, so two leaders rank 1, 1 and the next ranks 3.
Semantic ties at the cutoff stay together before budgeting. Even a weak
or negative score can place in a small pool. Rank alone cannot establish
relevance or resolve conflicting accounts.

Word search and semantic scoring both start from the full allowed set.
Document IDs outside it are ignored before scoring. Missing, repeated,
truncated or invalid vectors for allowed IDs fail the combined request.
The caller can explicitly start a separate word search after a failure.

Order uses the better rank first, then the other rank, then ascending ID.
A missing rank sorts last. For example, ranks 1 and 3 beat rank 1 alone.
Word counts and vector scores are never added. Each ID appears at most
once, even when it matches both ways. A limited result says nothing about
material outside the supplied scope.
