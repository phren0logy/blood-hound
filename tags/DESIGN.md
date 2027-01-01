# Hound tags design and implementation handoff

## Handoff · 2026-12-28

The in-memory catalogue and offline Circulation prototype are complete.
Run `blood run cli.main` and enter `demo` for the first scenario below
or `exchange` for a two-device round trip. Both use isolated fixtures.
`history` shows operations from the open catalogue. Default sessions are
ephemeral. Use [local storage](docs/cli.md#reopen-a-local-catalogue) to reopen one.

- [Catalogue](tags/catalogue.blood) owns identities, aliases, assignments
  and path matching. [CLI](tags/main.blood) owns previews, confirmation,
  cancellation and standard I/O. Handles are local to one catalogue.
- [Exchange](tags/exchange.blood) uses Circulation at `969b4e2` for
  explicitly selected batches and deterministic replay. Live transport remains open.
- [Verification](CLAIMS.md) covers eight finite models, seeded VM
  runs and process recovery. The longer random run sampled 512 histories.
  Blood Oath 0.7.5 proved the revision equality rule on Blood 0.0.27
  and nothing wider. Blood also warns about loop vectorization in Clang 23.1.5.
  Use Clang 23.1.8 or newer when available.

**Scoped search uses local ranking.** Run `kitchen` to
exercise all four steps through the [lexical call](tags/ranker.blood).
Scoped requests and responses use the ranking package’s passage and hit types directly.
Hound checks the reason, IDs, ordering and scope before showing evidence.

The [opt-in reranking trial](tags/rerank.blood) borrows supplied token
rows aligned with an authorized request. Only lexical candidates reach
the local reranker. It owns scoring and ordering. Hound keeps the returned
order fixed for both pages and checks the generation, grant, catalogue
revision and sources again before disclosure. Signed hits stay separate
from positive lexical counts. A production embedding provider and a
relevance policy remain open. The fixture exercises interoperability.

**Editors can use the [v1 process interface](docs/editor-api.md).** The CLI
and editor share catalogue registration and membership changes. The editor
uses stable IDs and a closed metadata response so it never parses display
lines or receives local bindings. No store format change was needed.
Both routes resolve a tag once and pass its slot to the same membership edit.
Marrow owns the two-process integration test. Its first CLI trial against
`f70b198` recovered both lost replies after one local save.

**Current checkpoints.** The [Weftbook reader](#disposable-weftbook-reader)
passed simulated file checks. Coordinate a disposable editor trial before
using Obsidian. [Local ranking](#user-requested-local-ranking) is opt-in
and accepts UTF-8 with the separately pinned model worker. The [reviewed pair](CLAIMS.md#reviewed-pair-on-8370a24-plus-this-change)
passed a recovered-file check with independent local permission.

**One picker, three screens.** [One package](picker/state.blood) owns what the
picker does: the query, selection, search methods, grants, layouts and colors.
It draws nothing. The [window](desktop/view.blood), [terminal](console/view.blood)
and [phone](mobile/view.blood) packages turn their own input into its actions
and draw its state. A rule such as "a suggestion never attaches" therefore
exists once. Each screen decides only what its input can report: preedit and
focus in a window, bracketed paste and held keys in a terminal, touches and
committed lines on a phone. The three do not share a view because cells, points
and touch targets have little in common.

Relay, Sonar and Press are presentation only. A layout change has no path to
the query, the selection, a running search or the catalogue, and a key keeps
its meaning in each. The tag links are the one addition. A wide window shows
them in every layout and a terminal only in Sonar. They follow tags already in
the catalogue and never open a note.

The window follows the design approved for Marrow: the same frame, type sizes
and spacing, with every shade mixed from the theme's four colors. It shows
only controls and facts Hound has. A click acts when the button is released
and returns the keyboard to the search field. Any key in between suspends the
selection, because lost text could name a different tag. Layout choices are device settings in one small
file beside the catalogue, merged under a lock, so two windows cannot undo each
other. They are never part of the catalogue, its history or its replication.
A phone host keeps them itself.

**Desktop handoff.** The [picker](desktop/main.blood) opens a read-only
[browse session](tags/browse.blood) with a directory alone. Tag browsing
needs no grants. An optional explicit list of local file handles and relative
Markdown paths lasts for one window. The CLI and desktop share grant checks,
scope selection, local ranking and page validation. Each owns its display.
Submission, model completion and preview recheck the selected sources. Losing focus
clears displayed results. A changed catalogue
closes every note and refuses the current request. The next one uses the new
tags. Only reopening the window opens notes again.

In attachment mode the same picker takes one local draft
ID. It filters a sorted snapshot without file I/O while typing and submits
the selected ID once through the shared editor transaction. This keeps
native UI dependencies out of the CLI executable. See [desktop checks](CLAIMS.md#desktop-and-retrieval-evidence)
and the [editor agreement](docs/editor-api.md#picker-interaction). Marrow
launches this same chooser after saving. Its launch key cannot establish
keyboard delivery in a new window. Ctrl+K opens the field locally so a
lost first key leaves the chooser inactive. Ctrl+K mounts the field and
commits its focus before routing the next event in the same poll. A failed
focus check cancels attachment. On window or query field focus loss the
chooser suspends the query and clears selection and navigation history. Reuse Ctrl+K to resume
and select again. Valid text alone cannot reveal dropped input. This
rule leaves read-only browsing active. Only Ctrl+Enter (Command+Return on
macOS) applies the canonical tag selected when the key arrives. Queued
navigation and confirmation can precede the next paint.
Plain Enter can never commit a tag. This separates
the writing gesture from ordinary Return without a modal. Edits preserve the highlighted
identity within one focused session when possible and always require a fresh selection. The chooser
observes preedit before routing events to Blood UI so the field retains
native text handling while attachment stays disabled during composition.
Refresh shortcuts when composition ends, before routing queued keys.
Outside composition the picker handles plain and repeated Up and Down before
the single-line editor can consume them as caret movement. Use Command
on macOS for the shortcuts shown here with Ctrl.
Read-only search keeps revocation available during composition. Revalidate
an open excerpt on window polls against the complete source and catalogue.
The [Wayland keyboard loss report](docs/wayland-keyboard-loss.md) describes
the limits of relying on focus events.
The [desktop installations](docs/picker.md) are for testing only. Keep general
release on hold pending a Blood UI fix and retests of both removal orders.
A [one-line host change](docs/wayland-keyboard-loss.md#checked-fix) passed a synthetic check.
The earlier [Strix retry failure](CLAIMS.md#strix-retry-failure-on-90baa57--likely-explained)
is likely explained by a dropped first letter, fixed in 9701c9f.

**Review follow-up.** The CLI uses distinct unrestricted and tagged scopes.
Both cancellation words discard pending work. A failed search invalidates
old previews. A changed note loses its grant and invalidates pending results.
Uncertain collection identity revokes all access. Default rows omit bindings
and bound passage text to 160 UTF-8 bytes. New tags require explicit creation.
The API resolves exact canonical names and aliases independently of usage.
Marrow reported its 3ea2a9c caller passed against ca7463d for unassigned tags,
idle access and switching drafts before reconciliation.

The desktop picker separates prefix suggestions from exact lookup.
Opening a tag from the list, a suggestion or a link sets a removable
filter. The single field then edits words. Tags receives the canonical
name and words separately and applies the scope before ranking. Removing
the filter keeps the words, retires the page and waits for submission.
Back restores the previous scope, words and row when still available.
The [headless window checks](desktop/preview_tests.blood) cover keyboard
and pointer input. Terminal and phone keep inline queries.

The shared picker groups word matches by catalogue item in first-hit
order. Each passage keeps its rank within the group and its original
preview number. Tag-only rows follow the passages. Direct Tags results
and semantic searches keep their rank order.

When a source check fails, the picker drops the results and open preview.
For a selected passage it remembers the words, exact scope, append-only
catalogue handle and relative path with byte range. Back and an explicit
retry use the same [selection check](picker/state.blood) against fresh
results. Only the same occurrence can be selected again. A missing passage
leaves alternatives unselected, even another passage or a tag-only row
for that item. Reading requires a separate action and a fresh access check.
A catalogue change revokes all note grants for the session.

Use safe local disambiguators and never
ingest titles automatically. Keep labels out of the API and replay. Recheck
source access before display and preview, outside the typing path. In
read-only browse mode, submitting a valid tag-only `#prefix` without an exact
name, alias or whole-segment parent scope lists unique canonical tag
suggestions from matching name or alias beginnings, rechecks the catalogue
before opening a chosen tag and never broadens `#prefix words`, carry or model
requests. A selected desktop filter offers word search only.

The attachment picker formats names and aliases only when drawing them.
[One formatter](picker/names.blood) escapes terminal hazards, non-ASCII
whitespace, selected invisible characters and literal backslashes. It keeps
joiners between non-ASCII neighbors other than joiners so joined emoji and
script forms remain readable. Prefix matching uses original text and
attachment uses the selected catalogue ID.

Hound and Marrow treat U+034F, U+115F–1160, U+2060–206F, U+FFA0
and U+1D173–1D17A as hidden. They flag U+17B4–17B5, U+180B–180F,
U+FE00–FE0F and U+E0100–E01EF only at the start or after an ASCII
letter. This preserves keycaps and script variants. Non-ASCII joiner
pairs, variants, equivalent spellings and similar glyphs can still look
alike. Escaping tag characters also breaks the appearance of subdivision
flag emoji. Short ID suffixes can repeat across replicas.

## Tag identity review

[Tag transitions](tags/tags.blood) apply to both local commands and
Circulation replay. Rename promotes a spelling while retaining the old one.
Merge moves every source ID and alias directly onto the survivor and
deduplicates memberships. Only internal slot numbers change. No subtree
rewrite is implicit. The current store and operation document are
`fibril-2` and `fibril.catalogue.v2`. Recreate disposable fixtures.

Replay first collects the available tag definitions. It then processes
changes in tick and writer order. A missing endpoint defers a merge until
rebuild. After the first effective merge of a source, competing merges and
renames through that retired ID cannot retitle or absorb its survivor.
Assignments and removals still resolve through retired IDs. Each successful
merge removes one live slot, so cycles terminate. Opposing merges retain
the first survivor. This is a deterministic policy for trusted experiments,
not a user review of conflicting edits.

## Store design review

The CLI reloads an atomic snapshot for reads. Writers acquire the exclusive
lock, reload, check the frozen revision and publish before releasing it.
Idle input, source reads and normal output do not hold the writer lock.
The catalogue owns transitions. [Storage](tags/store.blood) writes one
image containing Circulation's snapshot and the ordered list of object IDs
and local bindings. Replay reconstructs assignments and tag identities.
Persisting arrival order separately preserves local numbers even when
remote prerequisites arrived late. The log count supplies the revision.
The interactive CLI and editor API share the store. Search has no serialization path.

The first-party `bsqlite` API supports prepared queries and transactions.
The current single-writer CLI reads the whole log and replaces one value.
Use Blood's private-mode atomic file with stable flushes for this workload.
Revisit database indexing if measurements justify partial reads. A format
change replaces the disposable fixture. No legacy reader or migration.

The digest detects accidental changes. It cannot establish authenticity.
Malformed images and oversized files fail closed. Any write error ends
the session. A failed directory flush can follow a successful rename.
Reopen before retrying. This format assumes one trusted private directory
and cooperating writers. External rollback or a copied writer can reuse IDs.

## Predecessor review

Heddly is the direct predecessor. At revision
[cf0a182](https://github.com/phren0logy/heddly/tree/cf0a18234c72e40829770033c46b265235dfc3d3),
its [product](https://github.com/phren0logy/heddly/blob/cf0a182/docs/product.md),
[process API](https://github.com/phren0logy/heddly/blob/cf0a182/docs/app-integration.md)
and [guarded edit test](https://github.com/phren0logy/heddly/blob/cf0a182/tests/api.rs)
establish a useful rule. A failed suggestion cannot repeat a save, retarget
an edit or silently accept a stale name. Dashtext is the host integration.
Its [actions](https://github.com/phren0logy/heddly/tree/cf0a182/integrations/dashtext)
pass a saved UUID, and the [metadata reader and tests](https://github.com/phren0logy/heddly/blob/cf0a182/src/dashtext.rs)
preserve the editor's identity and native tags. Keep that separation.
Hound now returns current handles and kinds on a filtered ranking fault
or stale catalogue. Confirmation still checks the frozen catalogue revision.

Keep the distinction between stable identity and derived names in
[Heddly's catalogue](https://github.com/phren0logy/heddly/blob/cf0a182/src/store/catalogue.rs).
Its [replication tests](https://github.com/phren0logy/heddly/blob/cf0a182/src/store/replication.rs)
cover offline additions and competing merges. Hound uses direct redirects
and replaces [full-history device sync](https://github.com/phren0logy/heddly/blob/cf0a182/docs/sync.md)
with a reviewed operation list and an owned Circulation batch frozen together.
Blood lets the ranker operate on values without filesystem capabilities and
lets the finite models exercise replay and the permission checks directly.
Circulation stores the history. Ranking scores permitted passages.

## Product goal

Hound is a local, keyboard-first successor to [Heddly](https://github.com/phren0logy/heddly).
It answers two questions in one picker. **Tagged** shows relationships the user
chose. **Passages** shows evidence from material the user allowed Hound to
read. Losing the entire search index must leave every chosen relationship intact.

## A session worth building

A user tags a contractor's PDF, a supplier URL and a saved draft with
`home/kitchen`. They also select a collection of Markdown notes for local
search. An untagged note says “The contractor pays to move the sink.”

1. Find `home` offline. Show all three references, including the unavailable
   PDF. Exclude objects tagged only with `homework`. Leave the URL unopened.
2. Search for “move the sink” without a tag filter. Show the note, section,
   excerpt and match reason. The PDF contributes no text.
3. Apply `home/kitchen`. Keep the three references and show zero passages.
   Assign that tag to the note and repeat. Show one note with both reasons.
4. Start another search and revoke collection access before it finishes.
   Discard the late result and invalidate open previews. All four references
   remain searchable by tag.

Use invented data. Run the same scenario first with a scripted response and
later with Avidity's lexical ranker. Only the second run demonstrates retrieval.

## Ownership and permissions

| Owner | Responsibilities |
| --- | --- |
| Hound | Catalogue, commands, device-local bindings and grants, source selection, evidence checks, picker and preview |
| Ranking | In-process Blood library that ranks the supplied passages. All derived state is disposable. |
| Editors, browsers and file system | Content, native tags, saves, approval, opening targets and recovery |
| Weftbook | Documented Markdown conventions for provenance, lifecycle and return context. Ordinary Markdown remains usable in Obsidian. |
| Circulation | Append-only log, ordering and selected batch delivery. Hound defines catalogue semantics and selects operations. |

Saving a reference, reading content, disclosing an excerpt and replicating
metadata each require a separate decision. A saved draft ID conveys no database
access. A URL never triggers a background fetch. Keep local roots, bindings,
grants, excerpts and derived indexes off the replication path.

The editor saves first and passes a stable reference. A failed tagging request
can retry against that reference without repeating the save. A missing target
stays in the catalogue until explicitly removed. Native tags remain independent.

## Catalogue rules

- Give each object an opaque ID. Resolve external keys by kind, owning namespace,
  account where applicable and stable owner key. Keep a file's current path in
  a local binding. A title, matching bytes or a reused path alone cannot prove
  identity. Hold ambiguous moves and recycled keys for review.
- Give each tag a stable ID, canonical name and aliases. Store assignments as
  unique object/tag pairs. Repeated assignment is harmless. Removing one pair
  leaves other assignments intact.
- Start with case-sensitive names and nonempty slash-separated segments.
  Reject empty queries. Resolve aliases to IDs and match canonical paths at
  whole-segment boundaries. Return each object once in stable ID order.
- Rename preserves the ID and old spelling. Reject ambiguous name collisions.
  Merge redirects the retired ID to the survivor, unions assignments and
  resolves late assignments through the redirect. Preserve child paths.
  Neither operation implicitly rewrites a subtree.
- Freeze the selected target and expected catalogue revision when editing.
  Validate the whole change before applying it. A stale revision requires
  refresh and confirmation. Cancellation and rejected edits change nothing.
  Start with one catalogue-wide revision and measure unnecessary retries.

## Circulation prototype

Each new catalogue samples a 64-bit writer ID from the OS. Uniqueness
assumes distinct writers. Reopen the original file on the same device. Each edit
gets a Hound ID composed of writer and post-edit revision. Object and tag
IDs use the operation that introduced them. CLI numbers remain local handles.
Search sorts by the stable object ID, shorter ones first. Separate creations on different
devices with distinct writers stay distinct even when the local keys match.
Two writable restores of one file can give different drafts the same ID
and identical wire metadata. Delivery treats that as a retry. The private
keys cannot disambiguate it. Use a fresh writer and selected delivery for
a new peer. A restart of the original store retains its writer.

Use a dedicated single-document replica. Select exact operation IDs against
the complete ordered log, including received entries. Missing or duplicate
selections fail. Selection never implicitly includes prerequisites. A create
carries just the ID and reference kind. Creating a tag writes two entries together: one
introduces its name, and the next assigns it to the item. The first can then travel
without saying what was tagged. Later changes use IDs, with new spellings carried by alias operations.
Tag names and relationship metadata can be sensitive. Review them before
any disclosure. Bindings, accounts and owner keys stay local.

After interrupted publication, reopen the latest receiver image before
retrying the frozen batch. Reusing the original candidate can erase edits
made after the interruption. The [two-peer model](tags/peer_recovery_tests.blood)
checks this rule using the existing selection, delivery and storage functions.
It introduces no transport or second recovery format.

On receipt, apply to a copy and rebuild from the union ordered by Circulation
tick then writer. Each new entry advances the revision once. A retry leaves
previews valid. A collision or invalid payload rejects the batch. Relationships
with missing prerequisites remain dormant until those entries arrive.
The last ordered assignment or removal wins per pair. Equal canonical names
share membership and retain all originating IDs. Canonical names take priority
over aliases. The first ordered alias wins a competing spelling. These rules
are experimental and assume trusted, well-behaved peers.

## Ranking interface

The two packages share these v1 value semantics.

| Direction | Values |
| --- | --- |
| Hound to Ranking | Query text, positive result limit and a list of unique request-local passage IDs with text |
| Ranking to Hound | Ordered hits with passage ID, score and match reason, or an explicit failure |
| Retained by Hound | Request generation, grant and catalogue revisions, object mapping, source locators, provenance and lifecycle |

Hound determines eligible objects **before ranking**, intersects them with
the tag filter and supplies only eligible passages. An empty scope returns
zero hits. The ranker needs no filesystem, network or application capabilities.
It cannot create an assignment. Start with lexical matches. Use descending
score and ascending passage ID for ties within one request. Scores have no
meaning across requests.

Hound binds each response to its originating request. Ignore cancelled or
superseded responses. Reject malformed batches including unknown IDs, repeated
IDs or excess hits. Recheck current access, membership, source revision and
location before display and again before preview. Drop stale evidence and
offer refresh. Distinguish an unavailable ranker from a successful empty
result. Keep Tagged functional in either case.

### Shared acceptance examples

Use these literal values independently in both repositories. Keep the expected
outcomes hand-written. No shared build or model downloads are required.

| Case | Input | Expected observation |
| --- | --- | --- |
| Lexical | Query `sink`, limit 2, `p1` = `sink`, `p2` = `tile` | Only `p1`, with a lexical reason |
| Tie | Query `sink`, limit 1, `p3` and `p1` both contain only `sink`, supplied in that order | Only `p1` |
| Filter | Only `p2` belongs to the requested tag | Hound supplies only `p2`. Ranking returns no hits for `sink`. |
| Invalid response | Script returns `p1` for the filtered request | Hound displays no passage and reports an invalid response |
| Revocation | Delay the lexical response until access is withdrawn | No excerpt appears, even if a later request reuses `p1` |

Hound's test double records inputs and returns canned hits or failures.
Ranking splits lexical terms and owns ranking tests and retrieval quality.
The normal workflow exercises both the real library and the fault injection
tests. The [optional local worker](#user-requested-local-ranking) owns model
tokenization and encoding.

## Source and handoff rules

The current [reader](tags/markdown.blood) accepts explicitly allowed
relative `.md` files up to 1 MiB under one absolute collection root. It
rejects dot segments, hidden and Private subtrees, symlinks and known
multiple hard links. It checks parent directories, the opened descriptor
and the original bytes on refresh. Parent checks are path-based. Do not
use directories subject to hostile concurrent replacements. The root and
grant generation identify the session-local collection.

Each paragraph under an ATX heading is a passage. Blank lines and headings
end paragraphs. Keep the exact UTF-8 range across wrapped lines, including
CRLF, so a line break cannot strip a preceding negation from the preview.
Flatten wraps for the one-line worker protocol and CLI result summaries.
See the [reader subset](#disposable-weftbook-reader) for metadata rules. A changed
source requires a new grant. The CLI displays excerpts locally. In the
read-only desktop picker, [online and combined
search](#online-and-combined-search) can send the query and granted
passages to the configured service on explicit request.

Begin with one explicitly selected Markdown collection. Exclude private
subtrees and refuse links escaping the selected root. Retain collection ID,
relative path, SHA-256 of the original bytes and a precise byte range for each
passage. Include the heading for display. Duplicate headings must still lead
to the correct passage.

Ordinary unmarked notes can supply current evidence. This conveys no human
approval. Keep proposals marked `status: draft`, missing markers in
`Proposals/`, malformed metadata and conflict copies in **Review**. Separate
superseded material from current decisions. Preserve contradictory evidence
with attribution.

**Gather** [previews selected references](lab/README.md#preview-a-handoff)
locally. The caller supplies the task, constraints, gaps, intended return
destination and citations. The reader checks each citation and supplies
its heading path. A final check of the catalogue and granted notes guards
the whole preview. It contains no passage bodies. Sharing excerpts would
require separate disclosure permission. The user
controls copying and delivery. Recheck returned work against current sources
before accepting it in the owning editor. Revocation cannot recall a copy
already shared.

## Implementation order

1. **In-memory catalogue (implemented).** Step 1 runs with no external
   state. Preserve the four reference kinds, duplicate handling, aliases,
   account isolation, slash boundaries, stale edit rejection and cancellation.
2. **Scoped search (implemented).** Keep the joint acceptance cases in
   the normal workflow when changing ranking.
3. **Persistence and app integration.** Local snapshot storage, restart,
   exclusive ownership, rename, merge and the editor API are implemented.
   Use [Heddly's process API](https://github.com/phren0logy/heddly/blob/cf0a18234c72e40829770033c46b265235dfc3d3/docs/app-integration.md)
   as a behavioral reference. Advertise only supported capabilities. Keep
   paths, URLs and snippets out of reference-only replies.
4. **Picker.** Reuse the command layer in a keyboard-accessible Linux UI.
   The Marrow save and tag round trip covers changed selections, repeated
   input and cancellation. Exercise unavailable windows and record platform gaps.
5. **Optional live replication.** Extend the offline tests to cover post-merge
   assignments, restart and recovery. Review conflict handling and implement
   disclosure controls before enabling live exchange.

Keep `tags` isolated from live libraries, global shortcuts and existing
Heddly stores. Start fresh after model changes. Any rollout or existing-data
transition requires a separate decision.

## Verification

See the [claims ledger](CLAIMS.md) for the tested bounds and gaps, and
the [workflow commands](README.md#verification) for reproduction.

Use Blood for implementation, dependencies, fixtures, tests and automation.
Start new projects with `blood new`. Read the local Blood skill before coding
and follow the [compiler rules](AGENTS.md#implementation) for new releases.

Write named regressions with independent expected results. Use Blood
`verify` on small operation sequences to check assignment uniqueness and
unchanged state after rejected edits. Use Blood Oath for supported contracts
with a compatible compiler, replay proofs and check negative examples. Use
Blood's seeded tests for longer random histories. Reduce failures to
named tests with a fixed history.

Run from the repository root before handing off work. Set
[`PATH`](README.md#verification) first if your default Blood is another version.

```sh
blood check
blood test
blood run tags_workflow.main -- verify
```

## Retry after a lost delivery reply

Recheck that the approval is current and still names both endpoints.
Reconstruct the complete reviewed selection from sender history in review
order. Reject changed or missing operations. A receiver can roll back after
reporting what it has, so filtering against that report can omit an operation.
Full selected replay relies on duplicate handling and avoids asking for
private peer history. This remains a test-only experiment.

## Passage expansion

The CLI and command picker share one expansion path. Recheck the previous
prefix and the unseen next hit before displaying new rows. Reuse the
preview locations and scores plus one lookahead hit, without a second
retained result list. Grouping by object leaves rank-based preview numbers
stable. The separate desktop tag chooser has no passage pagination.

### Received Inbox fixture

The [workflow drill](workflow/received.blood) consumes the exact invented
Marrow delivery after Circulation review. Only the test explicitly stages
a local Markdown copy and grants access. The catalogue never imports draft
text, tag policy or permissions from the received envelope.

### Optional retrieval boundary

The [CPU trial](lab/README.md) reuses the joint Avidity fixture in a
disposable process. The existing lexical-first trial and this explicitly
scoped trial share result validation and disclosure checks. Only the latter
can include a zero-overlap passage, by prior choice of an authorized pool.
Neither changes the ordinary lexical picker or its dependencies.

## Disposable Weftbook reader

One reader supplies CLI and desktop previews. Select individual files under
one root. A link never opens a file. Resolve simple relative Markdown paths
and sibling wikilinks only against current grants in the query scope. Show
the literal target and an exact heading byte offset, or ask for review on
missing or duplicate headings. Count empty headings too. Inspect at most
eight links per passage. A new search or a changed source retires previews.

Keep every file in a Proposals directory pending. Ordinary notes may omit
status. Stable, current and approved are searchable without an approval badge.
A plain `type: proposal` stays in Review even outside `Proposals/`. Deprecated
and superseded notes remain outside current evidence.
Accept at most 64 unique flat properties with simple ASCII keys and plain
values beginning with an ASCII letter or digit. Preserve original bytes.
Nested, repeated or unsupported metadata stays pending. An attempted grant
whose spelling collides under ASCII case folding clears the collection for
review. No enumeration, general YAML parser or vault-wide title guessing.

Keep a note in Review if blank lines precede an opening `---`, or if a
trimmed line begins with three backticks or tildes. The reader cannot tell
example headings in fenced code from link targets. Reserve the literal
preview labels `· Link ` (including the following space), `· Duplicate heading`
and `· More links unchecked` in note text and relative paths. Keep matches
in Review before extracting any passages. This limited rule covers exact
labels only. It does not establish authenticity of arbitrary rendered text.

### Word search over tagged notes

The [word-only caller](lab/README.md#search-a-tag-and-read-a-passage)
selects the complete tagged scope and calls retrieval directly. Keep
the catalogue handle with each location when selecting a granted note.
This lets the synchronous search cite every match without scanning the
grant list and note again for each paragraph. Check the request and
whole sources before releasing either matches or budget omissions.
Only model jobs need to fit the worker message.

### User-requested local ranking

Keep model assets and dependencies in a separately locked worker. The
read-only desktop picker owns one child for one explicit Ctrl+Enter, with
only `HOME` and `BLOOD_THREADS=4` in the environment and no note text in
arguments. The picker sets the task budget for its child. Both libraries
continue to use the caller's scheduler. A trusted local
executable is required. This is process separation without a sandbox.
Choose a bounded complete tagged pool because lexical pruning loses
zero-overlap candidates. Send query, passage handles and text only. Reject
partial, unordered, duplicate, foreign or nonfinite replies. Distinguish
changed sources, unsupported requests, supersession and invalid replies
at the browser boundary. Only the picker owns child errors and the
180-second deadline. Poll with a 1 ms wait to drain both pipes. The
trusted worker must bound its diagnostics because the process layer
buffers them before validation. Refresh grants
and catalogue before display and again before preview. Exit the child scope
on cancellation so even a busy encoder is killed and reaped. No background
index, persistent vectors, automatic retries or combined score.

The default worker is a Rust program on ONNX Runtime, approved by the user as
a stopgap. No Blood library could run this model as a replacement. It is faster
because it loads a 572 MB 8-bit copy instead of reading, hashing and converting
2.4 GB for each search. That made a resident model process unnecessary, so one
child per search remains and Escape, revocation and stale checks are unchanged.
It repeats Avidity's MaxSim and ID order in a few lines because Rust cannot
call them. The Blood worker stays only as the reference for those rules and
scores. When a Blood library is fast enough, delete the Rust worker.

### Online and combined search

The user asked for word, local, online and combined search as choices. The
online worker is a separate program in this workspace. It reads the same
request as the local worker and returns the same lines, so one path in the
picker prepares, cancels and checks both. Only the online worker can use the
network. The picker and catalogue packages cannot.

[One rule](tags/online.blood) reads the host from the address. The picker
shows its result and the worker refuses anything it rejects. There is no
default service. Local is the starting method when both are set up.

The worker knows four request formats, not vendors. Rerank services return
scores. Embedding services return vectors, which the local signed
comparison orders after scaling to length one. Add a format only when a
service cannot use one of these. Vectors are not stored, so there is no index
to revoke or rebuild.

A combined search runs local first and rechecks sources and grants before
the online step. Both replies rank every passage, so [the combined order](tags/semantic.blood)
adds the two places, then uses passage ID for ties. Equal scores share a place.
Move this rule to ranking if a second
caller needs it. No stored scores, automatic fallback to online or retry.

### Per-file revocation

Receiving two selected notes confers no authority over either. The CLI can
now drop one grant by the displayed object handle without reopening or
rereading other files. Invalidate every pending ranking and preview because
even the row numbers can change. Preserve other grants, catalogue membership
and the selected directory. Bare `revoke` still clears the whole collection.
The reviewed pair replaces the single-envelope input in the transfer drill.

Normalize for embedding only inside the worker. Both roles use one model
instance and one space. Hound passes UTF-8 through unchanged and keeps
the source ranges tied to the original bytes. The Blood worker uses local
ranking and embeddings. Leave cancellation at the process
boundary. The picker can stop the entire request including model loading
and encoding. A second cancellation mechanism inside rerank would cover
only the final scoring step.
