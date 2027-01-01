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
- The byte limit covers UTF-8 passage text only. Skipping a passage
  leaves room for later whole passages. Reserve space separately for
  citations, omission details and formatting.

## Which matches were left out?

`matches` contains whole passages. `omitted_for_budget` lists the other
ranked occurrences in the order considered. Each omission carries the
ID, both optional ranks, the passage length in `text_bytes` and the
`remaining_bytes` when it was skipped. It contains no passage text.
Use the same request-local source map and access checks for both lists.

To inspect one omission separately, use its checked citation with a
current source grant, as in [Hound’s open command](../tags/lab/README.md#search-a-tag-and-read-a-passage).
Keep the first results while reading that passage.

To fit every ranked occurrence in one retry, keep the inputs, permissions,
ranks and cutoff the same. Set `text_bytes` to the sum of whole UTF-8
passage lengths across both lists, counting each occurrence once. Use
original passage lengths or subtract the start from the end of each
checked byte range. JSON-encoded text and output formatting take separate
space. A larger budget can let an earlier passage take the space used by
a previously shown match. The shortfall shown for one omission measures
only the point where that passage was skipped and can be too small for
a retry. See the [three-passage example](../tags/lab/README.md#check-other-matches).

For example, a [ferry search](../tags/lab/worker/fixture_tests.blood)
with 12 bytes returns “Ferry runs.” A second notice needs 27 bytes and
only one remains. Open its source or rerun with 38 bytes to read the
cancellation before deciding to travel. Rank alone cannot tell you
whether the notices agree.

If only the omissions list has entries, matches were found but none
fit. Two empty lists mean no match in the supplied scope at the chosen
cutoff. An unavailable source or failed search leaves the question open.
Never infer or disclose which other sources might exist.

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
