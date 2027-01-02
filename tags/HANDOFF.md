# Working on tags

Use the [Hound workspace](../README.md#verify-one-component) for setup and checks.
The [component guide](README.md) describes the interface. The [earlier results](CLAIMS.md)
apply to the revisions and compiler versions named there.

For editor integrations, see the [typed and JSON interfaces](docs/editor-api.md).
The picker and JSON command share the same revision checks in `tags.perform`.

Use [`tags.with_words`](tags/answers.blood) for full tagged word search.
[`local-search words`](lab/README.md#search-a-tag-and-read-a-passage)
now searches past paragraph eight and the model’s byte limit. Keep
`tags.prepare` for bounded jobs, including `local-search answers`.
Both paths share selection, ranking, citation and final revision checks.
The text budget still excludes source details and omission lines.
For more alternatives by meaning, use `local-search answers --depth N`.
The worker passes the positive rank to retrieval with the complete
authorized pool. Retrieval still owns ties and the merge with word matches.
Omit the option for rank 1 or when switching to `words`.

The [answer callback](tags/answers.blood) keeps the source fields on each
row. Call `tags.citation(row)` or request `--citations` for a search to
[open one skipped paragraph](lab/README.md#search-a-tag-and-read-a-passage)
with a fresh grant. Default search output stays the same.
To fit all ranked occurrences in one retry, use the total described in
[Check other matches](lab/README.md#check-other-matches).
The reader shares the preview’s grant and revision checks. Keep the
original store and collection. The caller still decides which file to
allow and which citation to inspect. The picker score protocol is unchanged.

For repeated section titles, [open with headings](lab/README.md#which-section-does-the-paragraph-belong-to).
The reader keeps heading levels in memory and builds the path only on
request from the same checked note. The citation format stays the same.

Use `--all-citations` to select shown and omitted matches at the original
text budget. Both use `tags.citation(row)` in the checked callback.
`--citations` still emits JSON only for omissions.

[`local-search gather`](lab/README.md#preview-a-handoff) checks each
selected reference through the same reader. `tags.citation_headings`
keeps paragraph text out of the preview builder. The worker holds the
whole preview until it has checked the grants again. There is no excerpt
permission or delivery step. The owning editor still needs to recheck
returned work against current sources before accepting it.

In read-only browse mode, [`tags.lookup`](tags/browse.blood) offers sorted
canonical tag suggestions when an explicitly submitted `#prefix` matches no
exact tag name, alias or whole-segment parent scope. Each matching tag
appears once, showing its first sorted matching alias when the canonical
name does not start with the prefix. The shared [picker state](picker/state.blood)
rechecks the catalogue before opening a chosen suggestion, preserves the
selected canonical tag through `tags.lookup_tag` without reparsing spaces
into search words, keeps `OPEN` available on nonempty incoming tag-file
listings and returns to the suggestions on Back or Escape across the
desktop, terminal and phone views. `#prefix words`, carry and model
requests remain exact and never broaden across suggested tags.

When a reader follows a tag link, the [picker](picker/state.blood) remembers
the query and scope, plus the tag name or the item and its passage location.
Back looks up the words again with current grants. A missing passage leaves
the other rows visible with no selection. Keep Enter, Open and tag links
inactive until the reader chooses a row. The [link tests](picker/link_tests.blood)
use scored job replies to exercise both a missing passage and a surviving
passage whose rank and displayed title change.
