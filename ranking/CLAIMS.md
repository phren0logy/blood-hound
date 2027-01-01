# Hound ranking evidence

Earlier results below use the published name Avidity. Historical commands,
blob IDs and replay tokens refer to the revisions where they were recorded.
For the current package and workflow see the [local instructions](README.md#quick-start).

## Blood 0.0.29 · observed

On Linux at `fcda72a` with the upgraded pin and lock, Blood 0.0.29
(`60aab0c7`) passed 87 tests in the [workflow](workflow/main.blood) and
43 in its isolated replay. All seven festival reports matched. The
Oath evidence below remains specific to the earlier compiler.

## Skipped passages within a search cutoff · observed

On Blood 0.0.29 (`60aab0c7`), the [Context examples](context/lib_tests.blood)
passed on native and VM with [selector](context/lib.blood) blob `c475fdbf`
and test blob `953ebff7`. At `f33c3ffd`, both “gate hours” cutoffs returned
only `b` and a true flag after withdrawal of `x`. With the same nine bytes,
the selector now also reports `["a"]` for three hits and `["a", "c"]` for
four. Repeating `a` leaves the result unchanged. Keeping only the first
skipped ID made the four-hit assertion fail on both engines.

The café example covers a full fit, a later exact fit, no fit, withdrawal
of all hits and rejection of empty or duplicate allowed IDs. These cases
assume the caller supplies current permissions and unique occurrence IDs.
They establish no coverage beyond the supplied hits. The caller still
owns source mapping and access and revision checks before reopening.
These are runtime observations. Oath 0.7.4 embeds Blood 0.0.26 and cannot
certify this build.

## Compiler selection during replay · observed

With host default 0.0.28 (`de7e0ab5`) and workspace 0.0.27 (`b574eb11`),
two failures were possible at `f7df218`. Under `blood run`, the inherited
launcher marker made the child ignore the workspace pin and reject the
lock. A standalone build passed all seven report comparisons even though
the temporary package silently used 0.0.28.

The [workflow](workflow/main.blood) now lets each child resolve its own
working directory. It selects the workspace release in the disposable
package and compares the two `blood --version --json` outputs before
testing that package. Both launch methods ran 56 workspace and 43 replay
tests on 0.0.27 and reproduced all seven reports in an export excluding
the sealed repair fixture. Omitting the temporary pin in a disposable
copy made verification exit 1 after the workspace tests and before the
replay tests. The host default and both project pins stayed unchanged.

## Tied sources after cancellation · observed

A disposable Blood 0.0.27 MemFs test used
[Fibril 9361523](https://github.com/phren0logy/blood-fibril/tree/9361523c1918691787e7e13082f8578b55659aa2)
with Avidity `92f407c`. Two tagged notes had the same heading and text
but different line endings. Selecting the second tied row opened
`b.md [5..16)`. The worker request excluded a third, untagged copy.

A late completion from a cancelled request left the next request running.
After a tag change, the picker refused the stale selection. Reopening
only `b.md` put it first with the same byte range. A late completion left
its preview intact. Revocation then cleared the preview, blocked readback
and left the file unchanged. The test injected completions into the picker
and did not exercise live process termination or the desktop.

## Tied excerpts after model refusal · observed

On Blood 0.0.27, two disposable native tests used
[Fibril c086200](https://github.com/phren0logy/blood-fibril/tree/c086200bba12e08baaed42004534ec45a243ed5f)
and its Avidity 92f407c pin. Nine paragraphs in one tagged note each
matched `sink` once. Paragraph six contained `sink 6`, CRLF, 72 copies of
`x`, an `e` with U+0301 and ` tail`. The picker replaced CRLF with a space
for display. Its 80-byte cut fell between the letter and accent, so the
row ended with the last `x` and an ellipsis.

The headless desktop showed rows six and seven on opposite sides of the
page boundary. The eight-passage model limit refused the request before
launch. Pressing Enter restored all nine rows in the same order, with
the same scores and ranges. Opening row six before and after retry gave
the original CRLF passage at `a.md [55..143)`. Revocation cleared the
preview and blocked readback. The file stayed unchanged.

Separately, the CLI showed one of two tied passages and announced the
tie. With `sink `, 151 through 155 copies of `x`, CRLF and the same
accented ending, the 160-byte summary kept the accent and letter together
or omitted both. `more` revealed the second passage and `show 1` retained
the first source until revocation. No model or live desktop was used.

## Distinct passages with identical embeddings · observed

The [native interop regression](lab/interop/joint/axes_tests.blood)
constructs separate unit matrices for `p10` and `p2`. Both cover the
two query axes and score 2. Passage `a` covers only the first and scores
1. Across all six input orders and limits 1–3, the result was the
requested prefix of `p10, p2, a`. Removing `p10` before each retry gave
the corresponding prefix of `p2, a`. Equal vectors never merged the IDs.

Blood 0.0.27 `b574eb11` passed all 36 calls with the locked Avidity
92f407c and Affinity eb68aed and again with 4aa2473 and 8d5f394 in a
disposable workspace. The imported library sources were identical, so
the pins stayed unchanged. A control expecting the removed winner
compiled and failed on `p2` versus `p10`. The rows are synthetic.
The caller supplies the reduced set. No model or access policy is tested.

## Blood 0.0.27 behavior review

**Observed across projects.** The [lab regression](lab/interop/joint/freeze_tests.blood)
uses Avidity 92f407c and [Affinity eb68aed](https://github.com/phren0logy/blood-affinity/blob/eb68aedd0719deb66dc5a587aebcfaad64fbb4cc/affinity/nfc_tests.blood).
Unicode 18 composes Dives Akuru U+11935 U+11930 into U+11938. The
tokenizer's Unicode 9 tables leave the pair alone. Word search compares
the supplied spellings. With two tied synthetic scores, each query kept
only its own spelling in the lexical candidate set. Changing either
source text or query to the other spelling invalidated the saved order.

In a disposable [Fibril b0711d1 picker](https://github.com/phren0logy/blood-fibril/tree/b0711d18028ffcc47743c676d14ef62c27dd2502)
with Avidity 48a96e4, the prepared request contained the exact query and
two tagged passages in order. A third open file identical to the first
but without the tag stayed out. An incomplete reply left no readable
passage. Explicit word search restored the same file and bytes as before
the failure, `a.md [7..15)` for the pair after a heading and CRLF or
`b.md [0..4)` for the single scalar. Revocation cleared each preview
and blocked direct readback. Neither source changed. This tested the
reply handler with invented data and no model.

**Bounded conformance proved.** Starting at ed5ba9e, Blood 0.0.27
`b574eb11` supplies the [scanner model](ranking/scanner_tests.blood)
with the Unicode 18 decomposition of é. The test checks the two scalars
against U+0065 and U+0301 independently. The scanner must preserve each
nonseparator after case folding, advance on UTF-8 boundaries and count
each distinct word once. The former nine-symbol alphabet plus those two
components covers 16,105 strings of length zero through four. One VM
run exceeded its step budget. Partitioning by the first scalar kept all
inputs. Native and VM exhausted 7,321 and 8,785 states respectively for
the two partitions, sharing only the empty root, with 7,320 and 8,784
edges. Treating the acute accent as a separator in a disposable copy
violated the invariant on the first edge. This does not prove general
Unicode conformance.

**Observed.** On [Fibril b0711d1](https://github.com/phren0logy/blood-fibril/tree/b0711d18028ffcc47743c676d14ef62c27dd2502)
with its Avidity 48a96e4 pin, a native picker test opened three invented
notes. After `# 猫` and CRLF, `cafe` followed by U+0301 occupied bytes
`[7..13)`. That exact passage tied with the same spelling followed by
` blue` at `[0..11)`. The composed spelling did not match. Revocation
cleared the preview, Enter found no passage and direct readback failed.
Reopening just the composed note returned `[0..5)` for `café`.
These ranges belong to the caller. Avidity never maps folded offsets
back onto source bytes.

**Observed.** [MaxSim](ranking/maxsim.blood) compares validated finite
scores using descending `f64.cmp`. Equal scores use the original ID
bytes. [Native controls](ranking/maxsim_tests.blood) check signed zero,
negative scores, a gap smaller than F32 precision, rejection of NaN
and both infinities beyond the cutoff, and recovery on valid input.

The [release notes](https://github.com/anomalyco/blood/releases/tag/v0.0.27)
and migration sheet also cover paths outside these workspaces. The
workflow uses process byte streams, not terminal key events. Neither
workspace ships a network or MCP endpoint, database, YAML reader,
telemetry exporter, Wasm host or hot-reload plugin. Affinity 26dbdc8
uses regex categories for letters, marks and numbers, with no script
property, and retains its own Unicode 9 normalization. The scanner
explores a finite graph. It consumes no trial witness or campaign seed.
The separate generated lexical test passed with VM seed 27.

## Blood 0.0.27 · observed

On Linux, Blood 0.0.27 `b574eb11` verified Avidity 48a96e4 with the
release's `verify` package. The workflow passed 53 library and workflow
tests and 43 disposable replay tests. Seven festival reports matched.
The [optional lab at ed5ba9e](https://github.com/phren0logy/blood-avidity/blob/ed5ba9ecb451884c6d83c95e996ac903512fa999/lab/interop/joint/package.blood) paired that revision
with Affinity 26dbdc8 and Blood's regex revision 635fdfc. All 28 tests
passed and the executable built. Clang 23.1.5 warned about loop
vectorization at higher optimization levels. This checks integration
only. No inference or sealed grading was run.

Initial checkpoint d8de9ee over `562e875a15eba959f5fae6f300272cd4c16263fa`, Blood
0.0.26 (#9278c48e, store #33f2e756). Run [the pinned verification workflow](README.md#verification).
Observed 18 uncached tests passed, check passed and zero lint findings.

## Lexical retrieval · observed

Given identical authorized text, query, unique opaque IDs and positive limit,
ordering should depend only on distinct matching terms and bytewise ID.
The [lexical tests](ranking/lexical_tests.blood) check all six orders of
three passages at limits 1–3 against literal answers. Other examples exercise
invalid requests, a maximum u64 limit, filtered and reused IDs, UTF-8 and
tag-like IDs. The [ranker](ranking/lib.blood) has no service requirements
and the package declares no capabilities. Eligibility, stale replies and
revocation require caller tests. These examples provide no general proof,
retrieval-quality estimate or latency bound.

The disposable lexical handoff passed 11 tests. Its SHA256SUMS digest was
`e1ee691327269e4767996998765d0b389388b53521049d4eb8a3a9836ebf8035`.
The library and manifest remain identical. A subsequent test checks tag-like
IDs and prefixes. The disposable run used no published dependency.

### Repeating a search after an edit · observed

The [runnable example](README.md#try-lexical-search) uses Avidity 6b4ae57.
Removing `bike` restores both tied rows in ID order. A separate native
Blood 0.0.26 MemFs check used Fibril 6cc2cc4 with Avidity 54189915 and
the same three passages separated by blank lines in one tagged note.
Changing `#home bike keys` to `#home keys` cleared the bike preview at
[25..52). Two requests for the same words, separated by an edit, used
different serials. Injecting an older response with the bike note first
left the newer job pending. After explicit word search the same stale
response left the tie intact. Enter opened the house note at [0..23)
and the source bytes were unchanged.

Removing the serial comparison in a disposable copy of
[complete_model](https://github.com/phren0logy/blood-fibril/blob/6cc2cc44ab9b1ba12fa2e77a88b118f9fa0f1da8/picker/worker.blood#L92-L98)
failed the pending-job assertion. This checks one sequence of picker
actions with simulated completions. It does not test worker timing.

### A tag file and two tied excerpts · observed

**Current format.** With Blood 0.0.27 and Avidity 48a96e4, a disposable
native checkout of [Fibril eb8a709](https://github.com/phren0logy/blood-fibril/tree/eb8a709bd5b925ece48fe2a77e10a2b10957963e)
ran the picker and library without the unrelated Coag campaign.
The [file test](https://github.com/phren0logy/blood-fibril/blob/eb8a709bd5b925ece48fe2a77e10a2b10957963e/fibril/share_tests.blood)
checked that the sender's item IDs stayed out of the file and refused
an older file naming an item. The tour check created a fresh file.
Review left the catalogue unchanged. With two notes open, both
`#cycle keys` and `#bike keys` returned zero passages on import, the bike
passage after one local assignment, then house before bike after both
assignments. Each match scored one. An unopened third note stayed out.
Revoking access left no preview or passage. The tag file did not change.

**Earlier format.** The following observations predate that change.

Importing a name or alias should neither assign a note nor grant access.
A disposable native Blood 0.0.26 check used the
[Fibril d06b58d picker](https://github.com/phren0logy/blood-fibril/blob/d06b58d4366ccef481a6857e33f03062fdd824ec/picker/carry_tests.blood)
with Avidity 54189915 and two MemFs catalogues. The receiver's `#home keys`
search tied the house and bike notes from the tour, one passage per file.
The sender carried `bike` with alias `cycle`. Review left the receiver's
catalogue unchanged. Acceptance closed its notes. A second browser rejected
a simulated reply to the earlier search with `Changed` and no preview.

After reopening both files, the home tie remained and neither imported
name found a passage. Assigning `cycle` to the bike note locally let
`#bike keys` and `#cycle keys` open only `b.md [0..27)`. With only the
house note open, both searches showed the tagged item's metadata but
no passage or preview. The next local item was still number 2. Both notes
and the tag file stayed byte-identical. This exercised picker actions and
[reply validation](https://github.com/phren0logy/blood-fibril/blob/d06b58d4366ccef481a6857e33f03062fdd824ec/fibril/semantic.blood#L39-L45)
on invented data without a model or network transfer.

The [20-second tour](README.md) uses two open notes. A disposable native
Blood 0.0.26 check against [Fibril 7499e3d](https://github.com/phren0logy/blood-fibril/tree/7499e3de3a4814d60209ec2919c5ef2e658fa290)
and its Avidity 54189915 pin confirmed the house note followed by the bike
note for `keys`, each with one match. Submitting `#cycle keys` returned zero
passages after import and one after local assignment. The bike passage
still scored one. The ordinary `keys` tie survived the assignment.

### Word search after a failed worker · observed

The same failure and retry sequences below passed again with the new
file format on Fibril eb8a709, Avidity 48a96e4 and Blood 0.0.27.

A retry must respect the current selection even when the worker wrote
plausible scores before failing. On the same revisions, a second disposable
picker test opened two files headed “Repair” and assigned the imported
alias `fix` to just one. The [probe](https://github.com/phren0logy/blood-fibril/blob/7499e3de3a4814d60209ec2919c5ef2e658fa290/lab/probe/main.blood)
received only “move sink” and “blue door” for `#fix sink`. It wrote scores
99 and 98 and exited with status 4. The picker cleared the preview and
showed no rows. With access unchanged, Enter found “move sink” again.
Submitting `#fix door sink blue` placed “blue door” first.

In separate runs, revoking access or removing the assignment before Enter
left no passage or preview, even on a second Enter. Neither file changed.
These checks used the real picker and a synthetic child process. They
cover these action sequences only and say nothing about model quality.

## Signed scoring · observed

Assume the producer identifies the encoder pair truthfully. For compatible
finite unit rows, each query row contributes its best signed document dot.
[Independent tests](ranking/maxsim_tests.blood) cover the [shared values](DESIGN.md#signed-maxsim-v1),
asymmetric revisions, truncation, invalid inputs and exact widened products.
The f32 encodings of 0.6 and 0.8 give squared norm
(10066330² + 13421773²) / 2⁴⁸. Rounding the products to f32 loses that result.

## Original disposable interoperability · observed

The original joint tests at d8de9ee passed in a disposable Blood 0.0.26
workspace with copies of affinity, avidity and the Avidity workflow plus a
joint library with both libraries as workspace test dependencies. Copy the
test into that library and run the same workflow. Check passed, all 32 tests
ran uncached and lint returned zero findings. This lab is outside the normal
workspace. No production dependency or lock was added.

The adapter constructs Affinity Matrix and Embedding values, translates role
variants, copies borrowed components, positions and strings into Avidity
Tokens and preserves truncation. It exercises the real scorer and validation
on both sides. The axes scores were 2, 1 and −1. A second width-four fixture
gave maxima 0.5, 0.5 and −0.5, summing to 0.5. The last query row alone
scored −0.5. Changing the space failed even with equal revisions.

| Source | Git blob |
| --- | --- |
| affinity/lib.blood | 6c7d4487ce913b994bb8d6133f0b13bb61577408 |
| affinity/embedding.blood | cec888eb53f478b220bb9bcd8cc1a0fb7ce530e7 |
| avidity/lib.blood | fa72351155a2158da0fc1dc94a72039edc029cce |
| avidity/maxsim.blood | 2db772587cb5ab12d9dc75569e7326416ebe5dd3 |
| avidity/lexical_tests.blood | 1ee60abf30daf69abc56153613a3d7bea38775a3 |
| avidity/maxsim_tests.blood | 83918e6b7a3eca9bcd46427e0a027939298a0e6f |
| lab/axes_tests.blood | b3192eb8513fa7de3c0b3a1cc2ea8c5938e58f46 |

Open gaps include model parity, real workload costs,
arbitrary-input proofs and longer generated campaigns.
No state machine is introduced. See the [Blood Oath check](#blood-oath).

### Blood Oath

**Observed at Avidity `fb223fe` on beefmarchy.** Oath 0.7.5 embeds Blood
0.0.27 (revision `635fdfc3`, image `9c5f3ea9`). It matched that workspace
release, BIR 33 and store vintage `b6a0044a`. Oath 0.7.4 used BIR 32.
Compiler identities still differ (embedded `0e231bc4`, installed `b574eb11`).
These checks cannot certify the installed compiler's output.

Use the 0.7.5 executable for every command below, including matrix replay.
On beefmarchy the default `blood-oath` still selected 0.7.4, so the checks
used the separate 0.7.5 installation by absolute path.
From the repository root, run each check separately. The verification
copy omitted `avidity/repair_reserve_tests.blood` and kept the library
sources byte-identical.

```sh
blood --version --json
blood-oath --version --json
blood-oath prove avidity unicode_separator --safety
blood-oath prove avidity next_word --safety
blood-oath prove avidity fold_terms --safety
blood-oath prove avidity index_query --safety
blood-oath prove avidity accept_id --safety
blood-oath prove avidity lexical --safety
blood-oath prove avidity validate --safety
blood-oath prove avidity validate_document --safety
blood-oath prove avidity maxsim --safety
blood-oath prove avidity score_rows --safety
blood-oath prove avidity rerank --safety
```

**Proved for local safety only.** Two checks of `unicode_separator`
returned identical `PROVED` reports (87 nodes, no axioms). This guard-free
predicate has no unchecked operations. Its separator choices still need
behavioral tests. Oath 0.7.5 rejects `--out` with read-only `--safety`,
so repeating this check does not constitute certificate replay.

**Inconclusive.** All ten other functions reported `UNKNOWN` (exit 2).
The [scanner](ranking/lib.blood) leaves four checks open, including
the byte read, decoded-length addition and both UTF-8 slices.
`fold_terms` leaves the byte read and decoded-length addition open.
The [scorer](ranking/maxsim.blood) needs the validated matrix dimensions
to justify both indexed reads. Container operations and calls remain
open in the public entry points. Local safety checks alone cannot
establish distinct-term counts, floating-point accuracy or tie order.

There is no complete source-level certificate for these functions.
The [matrix proof](#matrix-index-arithmetic) covers their index arithmetic
under explicit assumptions. Keep validation and executable regressions in place.

### Independent arithmetic and copy bound

The remote fixture designer reported a Python cross-check. It is excluded
from the evidence and dependencies. We re-derived the oracle by hand and
ran both suites uncached with `blood test --engine native` (18 and 32 passes).
For the first query row, half the document coordinate sums yields
(0, 0.5, 0.5). The second selects the first coordinate (0.5, −0.5, 0).
The third negates the last coordinate (−0.5, −0.5, −1). Taking column
maxima instead would give 1.5. For the precision case, let N = 2²⁴.
The integer numerators are (3N + 2)/5 and (4N + 1)/5. Squaring and
adding gives N² + (4N + 1)/5, hence exactly 1 + 13421773 / 2⁴⁸.

For r rows of width w the adapter materializes 4rw bytes of f32 values and
8r bytes of u64 positions per input, plus logical string lengths for revision
and space. At width two this is 45 logical bytes for the axes query and
45 or 29 for a document, giving 90 or 74 per pair if adapted once each.
This counts payload, excluding headers, allocator capacity and any sharing
of string storage. It is neither measured peak memory nor a timing result.
The original fixture copied borrowed slices into owned Tokens and repeats validation.
That version borrowed Tokens, so callers could reuse the adapted query within one
request. Borrowing slices directly could avoid the vector copies but would
require a coordinated interface decision. The next checkpoint implemented it.

### Fibril consumer handoff · reported observation

Fibril verified the lexical-v1 snapshot hashes and reported 51/51 uncached
joint tests, eight VM seeds, lint and build passing. The real ranker passed
the kitchen session, shared literal cases, replay, stale hit rejection and
duplicate headings. These are consumer-reported results for the disposable
snapshot. See the published handoff below.

## Published handoff and borrowed scoring · observed

Fibril reports that revision `4fc8a51648eb1f6abf6790ac18f4b40ad64505b2`
pins Avidity `d8de9ee6c07ebec362987d040ebb74fe31b2ff50`. A clean clone
passed frozen fetch, 40 uncached tests, eight VM seeds, lint, build and
the kitchen session with replay. Scripted responses remain test-only.

For already constructed embeddings, adapting two inputs and scoring should
require no new heap storage or buffer copies. The [borrowed adapter](lab/interop/joint/axes.blood)
uses a private zero-budget wrapper around both operations. With Blood 0.0.26,
20 uncached tests passed including both joint tests, also under explicit
native execution. In a disposable negative control, materializing the query
values with to_vec inside the wrapper triggered heap_budget_exceeded in
std.slice.to_vec. Restoring borrowed inputs restored the passing run.
This removes the original adapter payload copies. It excludes embedding
construction and measures neither time nor peak memory.

The original disposable run pinned Affinity at
`434e31ab02ee18b30a3c4ee562daa97b124803f1`. See the
[current lab](docs/experiments.md#optional-affinity-integration) for reproduction.
At 3c39df1 the tested Git blobs are `99dd7bda3e94f307ff371e42f7215427dd3970c8`
for the scorer and `f3de3c4ec2bf628da359c4a393ca02020019b911` for the lab.

## Pre-release review and lexical pilot · observed

Blood 0.0.26, lexical implementation unchanged from d8de9ee. The independent
author supplied invented questions and labels by hand before scoring.
[Judgments](ranking/garden_tests.blood) were frozen as Git blob
`7ae21a48b0b1df8dd475d9ffd770e9e8445d7e50`. With one passage per source
and one relevant source per question, recall at k is the fraction of questions
whose labeled source appeared within k. [The ten observed ranks](ranking/recall_tests.blood)
at limit five were miss, miss, 2, miss, 4, 1, 1, miss, miss, 1.
Recall at one was 3/10 and recall at five was 5/10. The ranks are regression
observations, independent of the relevance labels. Ties and common words
matter on this tiny collection. No model comparison or generalization claim.

After removing the owned API, 19 workspace tests and 21 joint tests passed
uncached. The borrowed lab still enforces both zero budgets against the
same pinned Affinity producer. Only tests and the lab called the removed
interfaces. The standalone workflow remains independent of the joint run.

## Authorized frequency comparison · observed

The [independent ferry set](ranking/ferry_tests.blood), Git blob
`9f6577f2cebf090c7b19365aa16ee718284134ec`, has twelve answerable
questions and four unanswered controls. A separate author supplied the data
by hand without seeing the method. The [comparison tests](lab/policies/comparison_tests.blood)
exercise both methods on the same authorized passages. Blood 0.0.26 passed
23 uncached tests, 23 explicit native tests and the two ferry-named VM tests.
Both the lexical implementation and original garden judgments are unchanged.

| Dataset | v1 top five | Filter top five | v1 hits with topic overlap | Filter hits with topic overlap |
| --- | ---: | ---: | ---: | ---: |
| Garden | 5/10 | 4/10 | 1/10 | 1/10 |
| Ferry | 11/12 | 9/12 | 3/12 | 3/12 |

Topic overlap is a retrospective manual audit of exact terms on the labeled
source. The garden water question and ferry questions 1, 4 and 8 shared
subject words. The remaining successful matches shared only function words.
This is a diagnostic, not a relevance rule. For example, ferry Q02 lost
its sole overlap “a”, and Q10 lost “a” and “on”. The filter recovered no
misses and rejected none of the four unanswered questions. It returned
3, 5, 2 and 4 hits respectively versus 5, 5, 2 and 5 for v1. The scope
test repeats 3 → 2 → 1 → 3 passages with F03 present and separately tries
two passages without F03. See the [decision](DESIGN.md#frequency-filter-review).

## Garden cost · provisional observations

The [pilot](lab/pilot.blood) measures a batch of ten v1 queries at limit
five over the same ten sources, counting five correct source hits. To rerun,
use a disposable Blood 0.0.26 package named avidity with entry avidity.main,
[lib.blood](ranking/lib.blood), the [garden fixture](ranking/garden_tests.blood)
copied as garden.blood and the pilot as main.blood. No production binary
or new dependency is involved.

On beefmarchy (intel-f6m183), `blood bench -k garden --samples 9` reported
44.9 µs median and 75.389 µs p95 per warm batch, peak RSS 2.2 MiB.
`blood profile avidity.main --release --alloc --runs 6 --warmup 0` reported
0.53 ms median process wall time including startup and fixtures, 200.1 KiB
cumulative allocation and about 1,300 allocations. A separate matched
`--heap-live` run reported 4.3 KiB peak live heap and zero live bytes at exit.
Process startup does not measure cold filesystem caches. Blood warned of a
known Clang 23.1.5 loop-vectorization issue at optimized levels. These are
local observations pending a repeat with an unaffected compiler. No speedup
or deployment budget follows from them.

## Soft weighting and abstention · observed

Blood 0.0.26 over f021d02. The [independent museum judgments](ranking/museum_tests.blood)
were fixed as blob `88008f7960ecd8758fcd3ea48d92ab28204ce89e` before
scoring. The earlier garden and ferry sets are development data. Each
answerable question has one labeled source. The [regression](lab/policies/weight_tests.blood)
compares first-hit relevance and the two-match gate separately for each
method. A false offer means presenting a source on an unanswered control.
The library itself generates no answers.

| Answerable set | v1 correct first | Weighted correct first | Correct suppressed by gate, each method | Wrong suppressed by gate, each method |
| --- | ---: | ---: | ---: | ---: |
| Garden | 3/10 | 3/10 | 0 | 4 |
| Ferry | 4/12 | 4/12 | 0 | 0 |
| Museum | 9/10 | 9/10 | 0 | 0 |

Each method returned 16 correct and 16 wrong first hits before gating.
After gating each retained 16 correct and 12 wrong, with four abstentions.
The observed correctness patterns agree. This does not imply identical
rankings. Neither method prevented any false offers on the nine unanswered
controls (four ferry and five museum), even after gating.

Separately, at each scope size 10, 2 and 1, both rankers selected M01 for
“helmet”, “HELMET helmet!” and “brass helmet”. The gate dropped both
one-distinct-term probes and retained the two-term probe at every size.
Excluding M01 correctly yielded no candidates on all three. These probes
are repeated diagnostics, excluded from the 32-question denominator.

A different independent author supplied the [encoder reserve](ranking/reserve_tests.blood)
as invented Blood fixtures. Blob `ef63fd5a9cfa6d7e28d13b7fc58bbb28e06a41c4`
contains 25 distinct source IDs and 50 distinct questions, two per source.
Only structure was checked. No ranking method saw these inputs in this
evaluation. Keep them out of tuning and review label validity before the
first frozen encoder comparison. This public reserve is not confidential.

## Locked optional lab · observed

At f2e3418 the lab pinned Avidity 71e9a10, Affinity
9e4fc3c and transitive regex 5e39bf1 as test-only dependencies. On Blood
0.0.26 the [three tests](lab/interop/joint/axes_tests.blood) passed with a
frozen fetch in a clean clone. The root workflow passed 27 uncached tests
without changing its manifest. Both checks returned zero lint findings.

For the invented document x!y, the tokenizer retains positions 0, 1 and 3.
Identity projection normalizes those synthetic rows to negative x. The two
query axes therefore score −1 + 0. Explicitly restoring the omitted positive
x row changes the score to 1 + 0. The scoring budget excludes tokenization,
matrix construction and projection. No model weights or inference were used.

## Lexical scaling · observed

For unique eligible IDs, each distinct query term contributes at most one
point per passage. Reordering or filtering must leave no previous matches
in the next call. The [scale fixture](lab/scaling.blood) uses eight repeating
maintenance topics with numbered routes. Every eighth passage matches all
query terms. For each row below it checks the first five IDs and exact scores,
drops 17 passages to change every winner, checks a nonmatching scope and
restores the original request. Both implementations passed normal and
release fixture tests. The updated root passed 29 tests uncached, on VM
and native, with zero lint findings. No encoder reserve scoring was run.

Baseline f2e3418 and [updated scorer](ranking/lib.blood) blob
`0a3f36befc1ca691a21c6f4a944611fbba5a4a84` used the same Blood 0.0.26
and Clang 23.1.5 on beefmarchy. For each revision create a disposable
`blood new` binary named avidity, copy its library lib.blood and use the
scale fixture as main.blood. Run `blood check`, `blood test`, `blood lint`
and `blood run avidity.main`. The last prints passages, expected score,
allocation count and cumulative allocated bytes around each call. Inputs
are built beforehand. Alternate baseline and updated runs twice using
`blood bench --samples 7 --min-ms 25 --warmup-ms 30`. Times below are
the range of the two warm medians per request in microseconds, rounded
to tenths. Allocation columns are bytes per request.

| Passages | Terms | Baseline µs | Updated µs | Baseline bytes | Updated bytes |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 64 | 1 | 60.7–61.5 | 19.1–19.1 | 411040 | 32304 |
| 64 | 4 | 63.5–64.0 | 20.7–21.0 | 413360 | 34648 |
| 64 | 12 | 64.2–64.3 | 22.7–22.7 | 416440 | 37792 |
| 512 | 1 | 482.5–482.8 | 153.4–154.6 | 3311420 | 280524 |
| 512 | 4 | 498.1–506.4 | 163.3–166.5 | 3326796 | 295924 |
| 512 | 12 | 517.9–520.3 | 179.3–180.1 | 3349852 | 319044 |
| 4096 | 1 | 3852.6–3876.7 | 1205.7–1218.1 | 26182552 | 1934376 |
| 4096 | 4 | 4012.2–4018.0 | 1322.6–1326.8 | 26317744 | 2069592 |
| 4096 | 12 | 4174.8–4192.5 | 1442.8–1443.6 | 26489784 | 2241696 |

`blood profile avidity.main --release --alloc --runs 6` covers setup and
all nine cases. Of 88.4 MiB cumulative allocation, three table growth sites
accounted for 70.1 MiB. The revised run allocated 9.3 MiB in total, including
5.2 MiB for ASCII case folding. At 4096 passages and four terms, allocation
count fell from 65582 to 4143. Maximum benchmark RSS was 4.2 MiB for both.
Matched `--heap-live` runs reported 2.0 versus 1.9 MiB peak live heap
and zero tracked bytes at exit for both. The repeated topics, fixed lengths
and match density limit generalization. Blood warned about Clang 23.1.5
optimized loop vectorization. Treat timings as provisional pending reruns
with an unaffected compiler. These measurements exclude Fibril and I/O.

## Position ownership and pin refresh · observed

The [lab](lab/interop/joint/axes_tests.blood) consumes each tokenizer position
vector after checking it. No second owner needs those buffers. The updated
historical lab lock pairs Avidity a85528d with Affinity 9e4fc3c.
The clean clone passed frozen fetch and all three joint tests under both
native and VM execution, including the −1 masked and +1 unmasked scores.
The scorer still validates public TokenView inputs because they can be
constructed independently of Affinity. The budget starts after projection.

## Optimized lexical handoff · consumer-reported

[Fibril's caller](https://github.com/phren0logy/blood-fibril/blob/aaa679b326a85f62a33eed0f611b3b5d80d9bd3a/fibril/ranker.blood)
passes the scoped passages directly and moves the resulting hits. Its
[lock](https://github.com/phren0logy/blood-fibril/blob/aaa679b326a85f62a33eed0f611b3b5d80d9bd3a/package.lock)
pins a85528dc6e678cfe4cb8fa8415ec89e31e698b8f. Fibril reported 56 passing
tests, VM seeds, CLI drills and a successful clean-clone frozen fetch.
Coverage included the p2-only scope, scripted invalid responses, stale hits
and lexical cases. The scaling numbers above exclude this caller.

## Kitchen retrieval and holdout · observed

At 03a4536, Blood 0.0.26 passed 33 tests on Linux in the uncached workflow,
native and VM. Independent Apple M2 Max validation on macOS 27.4 with Blood
0.0.26 (#26b18274) reported 33 workflow passes, zero lint findings, and
the three new kitchen tests plus supplied-status case passing on native
and VM. The [independent labels](ranking/kitchen_tests.blood) put the
relevant source first for two of three answerable questions and second
for the accepted quote. The unanswered paint question still returns a
source. Removing K1 promotes K2. Unicode cases check ASCII-only folding,
distinct combining marks and preservation of non-ASCII punctuation.

For the [synthetic quote comparison](ranking/maxsim_tests.blood) the
cancelled quote scores 1 and the accepted one 2. Omitting its status row
reduces the latter to 1. These are arithmetic controls only. A subsequent
cutoff test distinguishes the tied and singleton scopes at limit two.
The [additional repair reserve](lab/repair_reserve_tests.blood) has
12 sources, 12 independently labeled questions and six unanswered controls,
blob `9511a7a996a9bba9efd16a212852a86a167be49b`. Only structural checks ran
at that checkpoint. See the [separate trial](#first-model-trial).
Keep this stratum separate from the original 50-question encoder reserve.

## Cold package bootstrap and supplied layer rows · observed

A clean Git clone can reuse package receipts. With an empty BLOOD_PKG_CACHE
and distinct new BLOOD_DB paths for each workspace, root verification
succeeded without fetching dependencies. The lab's initial frozen fetch
failed on the missing Affinity receipt. [Ordinary fetch](docs/experiments.md#optional-affinity-integration)
verified three dependencies without changing the tracked lock. Frozen fetch
then succeeded. The earlier clean-clone runs did not establish cold bootstrap.

The [joint lab](lab/interop/joint/axes_tests.blood) uses fixed document
components from [Affinity's miniature oracle](https://github.com/phren0logy/blood-affinity/blob/1149f7cd327e1f3fab6863ebf506e6d832d8f1ba/affinity/layer_tests.blood).
For positive axes the best x and y sum to 1.4396305057040799. Opposite axes
select the negated minima and sum to −0.5730921140074873. The 1.2e−7
absolute tolerance covers rounding each unit component to f32. The lab
consumes supplied numbers through the pinned embedding API. It does not run
the private layer or establish model quality.

## Festival baseline · observed

The original [50 judgments](ranking/reserve_tests.blood) were fixed at
71e9a10 (blob ef63fd5a9cfa6d7e28d13b7fc58bbb28e06a41c4). Each query searched
all 25 sources, one passage per source. We used the question text alone
for ranking, captured [all ordered IDs and scores](lab/festival.txt) before
reviewing the labels, then graded. The file's Git blob is
`b2692d3963ca409cad949bf656015b21e67bd9e2` for both 71e9a10 and 318088a.
The public fixture was accessible during ranking. This was procedural
blinding, with no claim of independent human adjudication.

| Outcome out of 50 | [Frozen v1](lab/festival.csv) | [English filter](lab/festival-filter.csv) |
| --- | ---: | ---: |
| Labeled first | 12 | 10 |
| Labeled in first five | 23 | 22 |
| Shared first place | 27 | 19 |
| Correct first via ID tie-break | 3 | 4 |
| Labeled tied for first but ordered later | 7 | 9 |
| Tie spanning fifth and sixth | 43 | 2 |
| Labeled tied across cutoff and included | 4 | 2 |
| Labeled tied across cutoff and excluded | 15 | 0 |
| Labeled below fifth with positive score | 21 | 0 |
| Labeled absent | 6 | 28 |
| No hits at all | 0 | 4 |

Baseline recall was 24% at one and 46% at five. The 27 top-five misses
include 15 cutoff ties, six lower-scoring hits and six with no overlap
(Q8, Q11, Q13, Q14, Q35 and Q43). The filter was fixed after inspecting
the baseline. Its four empty outputs were Q8, Q13, Q15 and Q46. Fewer
ties did not improve recall. Keep this experiment test-only.

**Unanswered controls.** All 50 festival questions have labels. On the
separate previously seen [ferry](ranking/ferry_tests.blood) and
[museum](ranking/museum_tests.blood) controls, v1 returned hits on 4/4
and 5/5. The filter returned hits on 2/4 and 4/5. These count false offers,
not generated answers. The 12 repair questions and six repair controls
were excluded from this experiment. No encoder participated.

**Reproduction.** The [policy replay](docs/experiments.md#replay-the-lexical-experiments)
uses one copy of the library and fixtures. Both 318088a and 71e9a10
reproduced the baseline and filter files byte for byte. The ordinary
workflow checks frozen top-five ranks and unanswered offer counts.

## Positive frequency weighting · observed

With the same 25 sources and 50 questions, we tested one change to lexical
v1. Each distinct matching term contributes N − df + 1 where N counts
authorized passages and df counts authorized passages containing that term.
Every matching term contributes at least one. [Tests](lab/policies/weight_tests.blood)
check the entire candidate ID set on each question and the labeled ranks.
The [weighted CSV](lab/festival-weight.csv) comes from the same reproduction
procedure with `-- weight`. Both 71e9a10 and 318088a reproduced the baseline,
filter and weighted results byte for byte with Blood 0.0.26.

| Measure out of 50 | Frozen v1 | Weighted |
| --- | ---: | ---: |
| Correct first | 12 | 11 |
| Correct in top five | 23 | 29 |
| Shared lead | 27 | 5 |
| Wrong sole leader | 14 | 34 |
| Tie across ranks five and six | 43 | 27 |
| Labeled source excluded on cutoff tie | 15 | 3 |
| Labeled source absent | 6 | 6 |
| Empty result | 0 | 0 |

Q20, Q21, Q32, Q33, Q34, Q39 and Q49 entered the top five. Q1 fell to
sixth. Top-five recall increased from 46% to 58% while first-hit accuracy
fell from 24% to 22%. Of the 23 sole leaders at baseline, nine were correct.
Of the 45 weighted sole leaders, eleven were correct. Both methods offered
hits for all four ferry and all five museum unanswered controls.

**Scope assumption and check.** Only supplied passages count. Two eligible
passages containing one distinct query term each tie at two points apiece.
Adding two blue passages raises brass to four. Changing those passages to
brass reverses the full-scope scores. With both excluded, the exact two
scores and order remain unchanged before and after each broad call. A
singleton scores one and empty scope returns no hits. This tests supplied
values only. Authorization remains with Fibril. The separate repair holdout
was not ranked. No production scoring, dependency or interface changed.

## Pinned first hit and reordered alternatives · observed

Using Blood 0.0.26 and the same festival data, both 71e9a10 and 318088a
scorers reproduced the [alternative ranks](lab/festival-alternatives.csv)
byte for byte. Use the same replay with
`blood run avidity.main -- alternatives`. The [test suite](lab/policies/alternatives_tests.blood)
checks each original score and candidate, including 50 answerable questions
and all nine previously seen unanswered controls.

| Measure | v1 | Tied alternatives |
| --- | ---: | ---: |
| Correct first | 12/50 | 12/50 |
| Correct within five | 23/50 | 28/50 |
| Shared lead | 27/50 | 27/50 |
| Tie spanning ranks five and six | 43/50 | 43/50 |
| Labeled source included on cutoff tie | 4/50 | 9/50 |
| Labeled source excluded on cutoff tie | 15/50 | 10/50 |
| Unanswered questions with an offer | 9/9 | 9/9 |

Q20 (8→4), Q21 (6→4), Q33 (14→4), Q34 (7→5), Q39 (21→5) and Q49 (7→4)
entered the top five. Q1 (5→6) dropped out. Q46 moved from sixth to seventh,
still tied for first. All six absent sources stayed absent. This ten-point
gain is on development data and does not establish generalization. No
repair holdout scoring or production change occurred.

In the scope test, adding a fifth passage makes brass rarer than red. The
leading red hit stays pinned and two brass hits overtake a red alternative.
Excluding the fifth passage restores ID order, even after its text changes.
Singleton, two-passage and empty cases also retain the v1 result.

## Expansion cost and ID sensitivity · observed

Blood 0.0.26 over 7d6e829. The [per-question replay](lab/expansion.csv)
uses actual lexical requests with one hidden lookahead. In CLI mode the
[caller](https://github.com/phren0logy/blood-fibril/blob/c571cf33e897e97628d0ea217efdc7a70a2f0666/fibril/picker.blood)
uses p1..p25 and starts at ten. With fixed authorized inputs, 37/50 labeled
sources appeared immediately, 43 by twenty and 44 after exhaustion. The
following counts include all candidates newly shown through the first page
containing the label. Earlier rows rendered again are counted separately.

| Question | Rank | More calls | New rows | Repeated rows | Same score as rank 10 |
| --- | ---: | ---: | ---: | ---: | --- |
| Q5 | 23 | 2 | 13 | 30 | No |
| Q12 | 17 | 1 | 7 | 10 | Yes |
| Q15 | 16 | 1 | 7 | 10 | Yes |
| Q22 | 16 | 1 | 10 | 10 | No |
| Q25 | 15 | 1 | 10 | 10 | No |
| Q39 | 15 | 1 | 10 | 10 | Yes |
| Q44 | 13 | 1 | 9 | 10 | Yes |

The seven recoveries cost 66 additional candidates plus 90 repeated rows.
Every expansion in this replay followed a tie notice. Three recovered
sources scored below the initial cutoff despite that notice. Q8 wristband
identification, Q11 electrical hookup, Q13 water refill, Q14 desalination,
Q35 accessible transport and Q43 pet rules had zero overlap with their
relevant sources. Exhausting those six cost another 18 new and 50 repeated
rows. Including unsuccessful searches, each recovery averaged 12 new
candidates and 20 repeated rows. Fibril independently reported the Q5 CLI
sequence of 10, 20 and 23 visible rows. These costs describe that revision.

With the original R01..R25 IDs and a five-result start, 23 were visible
immediately. Fifteen same-score and six lower-score recoveries cost 234 new
and 180 repeated rows. With local IDs and the same five-result start,
32 were visible immediately. The [25 cyclic shifts](lab/rotations.csv)
assign p((index + shift) mod 25 + 1) at fixed zero-based index.

| Cutoff | Strict correct count across shifts | Including every tied candidate |
| --- | ---: | ---: |
| 1 | 9–16 | 19 |
| 5 | 22–32 | 38 |
| 10 | 31–38 | 41 |

All counts are out of 50. These are 25 rotations, not all permutations.
The [tests](ranking/expansion_tests.blood) split shifts into five groups
after a single VM test exceeded its step budget. The same replay uses
`-- expand` and `-- rotate` for the two CSVs.

## Supported reranking · observed

The [public reranker](ranking/maxsim.blood) validates one borrowed query and
all supplied candidates. It shares the pair scorer's private signed kernel.
Assuming IDs identify the caller's current authorized documents, results
contain only pool members. The [tests](ranking/maxsim_tests.blood) cover
a third-to-first promotion at limit one, exclusion and restoration, empty
scope, zero limit, invalid tail entries, all-negative ties, zero scores
and owned results after a dynamic pool goes out of scope. Scores are
synthetic. Avidity cannot recover documents omitted from the caller's pool.

## Reranking integration and cost · observed

Public revision bd86cf8 passed 53 uncached tests and zero lint findings.
A separate scratch clone on macOS 27.4 arm64, Blood 0.0.26 (#26b18274),
passed three rerank cases and the dynamic pool case on both VM and native.
The [joint lab](lab/interop/joint/axes.blood) pins that consumer and
Affinity e7e4291. In rerank-toy-v1, ASCII tokenization and projection of
invented hidden rows yield signed scores −1, 1 and 2 for x!y, x and xy.
The last document wins at limit one. A fourth v2 document rejects the
entire request even at that limit. This demonstrates the interface only.

**Candidate recall.** For the 50 development questions with local p1..p25
IDs, the [measured lexical pools](lab/expansion.csv) contain the labeled
source for 32, 37, 43 and 44 questions at sizes 5, 10, 20 and 25 respectively.
These are upper bounds on what reranking those pools can recover. No real
encoder outputs were available for the corpus. There is no measured semantic
quality gain. No blind repair question was scored.

**Cost.** In a disposable Blood 0.0.26 binary named avidity, use the
[benchmark](lab/rerank.blood) as main.blood with lib.blood and maxsim.blood
from bd86cf8. Each synthetic query has eight rows. Each document has 64
rows, width 128. The final document alone points along the query direction
and must score eight at limit one. Construction is outside the timed loop.
Run `blood run avidity.main` for per-call cumulative allocation bytes, then
`blood bench --samples 9 --min-ms 25 --warmup-ms 30`.

| Candidates | Median | p95 | Allocated bytes | Benchmark peak RSS |
| ---: | ---: | ---: | ---: | ---: |
| 5 | 192 µs | 289 µs | 960 | 2.4 MiB |
| 20 | 765 µs | 808 µs | 3608 | 2.8 MiB |
| 50 | 1904 µs | 2050 µs | 9928 | 3.8 MiB |

On beefmarchy, matched `blood profile avidity.main --release --runs 6`
runs with `--alloc` and `--heap-live` cover all three sizes including
construction. Cumulative allocation was 2.5 MiB, peak tracked live heap
1.6 MiB and tracked bytes at exit zero. Clang 23.1.5 raised the known
loop-vectorization warning, so timings remain provisional.

Fibril reports that revision 48442b7 now displays Q5 as 10 + 10 + 3
without redisplaying previous rows. The repeated-row counts in the earlier
expansion study apply to c571cf3 only.

## Policy separation · observed

With Blood 0.0.26 and the unchanged scorer from ba62e8d, the
[workspace regressions](ranking/recall_tests.blood) preserve baseline
ranks for 72 questions and offer counts for nine unanswered controls.
The [disposable replay](docs/experiments.md#replay-the-lexical-experiments) checks
four rejected policies and historical pagination using the same scorer.
All seven reports matched byte for byte. The 40 workspace and 38 replay
tests overlap. The replay excludes model dependencies and the repair reserve.

On 586bde2 the disposable package failed to compile because two lab sorts
still called the removed private helper `precedes`. With the local
[weighting fix](lab/policies/weight_tests.blood) on Blood 0.0.26, 39 replay
tests passed and all seven reports matched the recorded bytes. Production
ranking is unchanged.

The [verification workflow](workflow/main.blood) now runs the replay on
every `verify`. In a disposable workspace based on 8ab147e with Blood
0.0.26 (#9278c48e), adding a line to the last expected report produced
exit 1 and named `lab/rotations.csv`. An unknown argument returned 2.
Restoring the report allowed all seven comparisons to pass. This checks
the recorded examples only. The replay never loads the repair fixture.

## First model trial

The [protocol](DESIGN.md#first-independently-judged-model-trial) fixes
12 invented notes, 12 answerable questions and six unanswered controls at
318088a. A separate delegate from the same model family wrote the judgments
without scoring. The ranking thread received and applied the labeled source
then. The labels were public, and a later link check read and discarded the
fixture bytes. We know of no previous scoring or tuning on these labels.
Ranking and grading ran separately. Historical exposure rules out a claim
of blind evaluation.

**Frozen configuration.** The private ranking entry point used the pool
and archive code at 8c9b3d5 with the historical locked dependencies,
Avidity 425325b and Affinity 7dcfbbc. The 0.6B encoder ran on a Linux CPU
with Blood 0.0.26
(`9278c48e`), `--dev`, `BLOOD_THREADS=4`, PoolTasks. The independent custodian
checked the assets and rebuilt a byte-identical binary. The user authorized
one local run. The custodian froze the key before supplying label-free input
and its digest. The public CLI has no evaluation mode.

**Input checks.** The [joint tests](lab/interop/joint/freeze_tests.blood)
check role prefixes, punctuation positions and limits of 1,024 query and
4,096 document tokens including the prefix. A clipped query fails even
when lexical search misses. Both native and VM passed 27 tests with the
frozen lock. A separate native rehearsal used the real tokenizer with
synthetic vectors. Reversing the questions preserved each ranking block.
The runner rejected a wrong digest, wrong count, duplicate ID, special
token and clipped input in either role. The [upstream comparison](#independent-final-row-scoring--observed)
covers one input pair only.

**Observed results.** The custodian verified the digest and replayed all
18 rankings against the supplied inputs. Each full order contained all 12
documents with finite scores and correct tie ordering. The custodian froze
the orders before grading once. No inputs were dropped or retried.
Verification covered the archive and ordering. It did not recompute the
encoder outputs independently.

| Order on 12 answerable questions | Target present | Displayed first | Unique first | Shared lead | Displayed top five |
| --- | ---: | ---: | ---: | ---: | ---: |
| Lexical, up to five positive hits | 10 | 7 | 7 | 1 | 10 |
| MaxSim, identical candidates | 10 | 10 | 10 | 0 | 10 |
| MaxSim, all 12 notes | 12 | 12 | 12 | 0 | 12 |

On identical candidates, three targets moved up, seven stayed put and
none moved down. Both orders missed the same two targets. Among included
targets, displayed first rose from 7/10 to 10/10. All pools had at least
two candidates. Lexical ties crossed fifth place on eight answerable
questions. ID order excluded one target at that boundary and admitted
none that way. No MaxSim tie crossed fifth place.

**Unanswered controls.** All six returned results in every condition.
The lexical and reranked pools each offered 30 rows in total, and the
full pool offered 72. Five controls had lexical ties across fifth place.
No leading score was negative. These scores give no evidence that the
system can abstain when an answer is missing.

**Decision.** Keep lexical search as the default. Reranking changed
three first places on a small invented set. Searching all notes reached
the ceiling but also changed candidate coverage. Neither observation meets
the [adoption criterion](DESIGN.md#next-measurements) of a ten percentage
point recall gain on at least 50 held-out paraphrases with no additional
disclosure or lifecycle errors. This set is spent. Do not repeat the trial
or tune on these results. Only aggregate observations are published.

## Paired top five and source freeze · observed

On changes over d98a2f3 with Blood 0.0.26 (#9278c48e), the
[grader](lab/interop/joint/freeze.blood) checks the expected source header
separately from the archive and key digests. Before this change a revised
note and a complete regenerated archive with a new order digest passed
together. The [regression](lab/interop/joint/freeze_tests.blood) now
requires refusal, also rejects a missing note and a changed answer/control
split, and verifies an unchanged retry. This assumes a trusted source pin
fixed before scoring. It cannot establish authorization or model provenance.

The [paired count](lab/interop/joint/trial.blood) catches a gain and loss
that cancel in a five-question example. A second arithmetic check repeats
invented prompts over eight notes for 50 answerable rows and two controls.
Of 50 targets, 20 appeared in both top-five lists. Moving from lexical
to full MaxSim, 10 entered, five left and 15 missed both lists. Within the lexical pool
25 ranks were unchanged and 25 targets were absent. The apparent ten-point
gain comes from synthetic scores tied across fifth place for all 50 targets.
Lexical ties spanned that boundary for 35 targets. Repetition and ID order
make this unsuitable as evidence of relevance or adoption.

The [Fibril caller](https://github.com/phren0logy/blood-fibril/blob/ad04e857322621ade1461cb8ee7dce70b4cf89a6/fibril/semantic.blood)
limits a model request to one through eight granted passages and 4,096
framed UTF-8 bytes. Fibril reports six rows per page. The 12-note repair
scope exceeds that passage limit. The lab measures ranking positions only.
It did not run the picker, count actual refusals or establish delivered
recall. The [adoption criterion](DESIGN.md#next-measurements) remains open.

Frozen offline fetch preserved the lock. Native and VM each passed 28 lab
tests. The [native process drill](lab/grade_tests.blood) checked both new
summary lines after eight refusals. No model or repair data was used.

## Refused and accepted requests · observed

On changes over 8623957 with Blood 0.0.26 (#9278c48e), I ran Fibril's
[full pipe byte budget test](https://github.com/phren0logy/blood-fibril/blob/ebbde5c7c5ef4d9a8dff181ca6dbdb1821ff7692/fibril/browse_tests.blood#L132)
from a frozen offline export. With one passage, a 4,096-byte request passed.
Fibril accepted a supplied one-row reply and read back the original body.
One extra byte caused refusal before ranking. A separate word lookup still
found a passage. That lookup earns no credit for the refused model request.

The [lab report](lab/avidity_delivery_tests.blood) takes a trusted list of
answerable request IDs and one caller observation per ID. Assuming the
delivered row is a top-five hit for this arithmetic example, the result is
`delivered_five all=1/2 accepted=1/1 refused=1`. An accepted miss stays in
both denominators. All refusals give zero hits and undefined accepted recall.
Controls stay outside this list. Missing, duplicate and unexpected IDs fail
the whole report. A disposable mutation crediting refusals failed the exact
report assertion. Both native and VM passed all 30 joint tests.

The example uses no new relevance judgments or inference. The ranking
archive cannot reveal requests that never reached the ranker. The lab
does not collect live delivery events, verify caller classifications or
establish product recall. The completed repair trial remains closed.

## Picker delivery · observed

On changes over 36d4885 with Blood 0.0.26 (#9278c48e), the
[native drill](docs/experiments.md#check-picker-delivery) exercised
[Fibril 79ececa](https://github.com/phren0logy/blood-fibril/blob/79ececa115f8541aa242e6c4590ced30f4761279/fibril/semantic.blood)
with MemFs and supplied local replies. The same report now runs beside
the picker so its tests can check actual preview contents. The ranking
library and worker protocol did not change.

Of six invented requests, the 4,096-byte case returned the expected body.
The 4,097-byte case refused before dispatch. An unknown reply ID, a newer
lookup, revocation and a source edit each prevented delivery after
acceptance. These four failures remain in both denominators. The newer
lookup retained its own preview without giving the stale job credit.
The report counted 1/6 overall and 1/5 accepted. A separate eight-passage
case returned both tied fifth and sixth previews but counted one top-five
hit in two attempts. These are fault scenarios, not measured failure rates.

All four native picker tests passed. The VM refused the host-dependent
picker test. The separate joint lab passed 28 tests on each engine and
the compiled grader drill passed. No live worker, desktop rendering,
private study material or inference was involved. The
[fresh comparison](DESIGN.md#fresh-eight-note-comparison-protocol)
requires separate authorization.

## Identical preview text · observed

On changes over 23f6c62 with Blood 0.0.26 and Fibril 79ececa, the
[picker drill](lab/avidity_delivery_tests.blood) failed its uniqueness
assertion when the fifth and sixth passages both ended in `café`.
The drill now compares the full returned preview against independent
expectations for path, heading, UTF-8 byte range and body. It requires
`[12..17]` at rank five and `[19..24]` at rank six. Only the former
counts toward top-five delivery. This checks a fixed invented source
revision and the caller's preview format. It does not establish identity
across edits or changes to grants.

## Invented trial evaluator · observed

Blood 0.0.26, Avidity bd86cf8 and Affinity e7e4291. The
[lab tests](lab/interop/joint/trial_tests.blood) exercise the proposed
metrics on five invented questions with one target each and two controls.
The small pool included 3/5 targets. Both orders had 2/5 unique firsts,
including one singleton win. One target rose, one fell, one stayed and
two were absent. The full pool had two unique firsts and one shared lead.
The two controls yielded one nonempty pool with two rows in total versus
two nonempty pools with 24 rows in total. A negative leading score counted.

Additional tests cover undefined denominators, a tied target displayed
first and both sides of a cutoff tie. With synthetic unit rows, restricting
the 12-document order reproduced all five direct rerank positions, including
negative scores. This is a sampled check of the evaluator and scorer.
The evaluator assumes complete valid scorer outputs. Asset checks, trial
execution and abort handling remain outside it. No repair data was scored.

## Standalone lexical caller · observed

With Blood 0.0.26 (#9278c48e), the [README example](README.md#try-lexical-search)
installed the published package at ca2da3d into a new project with an
empty package cache. Frozen fetch verified one dependency. The limit-one
test passed on native and VM. Both `blood run` and the built executable
printed exactly the two documented rows. Clang 23.1.5 emitted its known
optimization warning. This small example checks packaging and observable
output only.

A separate clean clone of ca2da3d passed the 40 workspace tests. With a
fresh package cache, the optional lab fetched its three dependencies,
kept the lock unchanged and passed all nine tests on native and VM.

## Paraphrase development set · observed before CPU scoring

The [invented notes and prompts](lab/interop/joint/paraphrase.blood)
are independent of the repair fixture. Each query has one intended
target among 12 notes. On Blood 0.0.26 with Avidity bd86cf8 and Affinity
e7e4291, the lexical pool of up to five has the following contents.

| Query | Target | Ordered lexical IDs | Target rank |
| --- | --- | --- | --- |
| Bike maintenance price? | B | A, B | 2 |
| Where can I leave bags? | C | none | absent |
| Cafe closing time? | E | E, F | 1 |

Both nonempty pools tie at one lexical point. Only two targets can move
within these pools. A result for C in the full ranking cannot count as a
promotion. A synthetic axis test checks this distinction. The caller
reranks the actual small pool and checks every ID and signed score against
the corresponding subsequence of the full result. This invariant assumes
the same query and unchanged, untruncated document embeddings in both calls.

## Real CPU paraphrase exercise · observed

The [original native test](https://github.com/phren0logy/blood-avidity/blob/ba49a0683927d5c9e6aa9f878628477019a38299/lab/interop/cpu_tests.blood) used the examples
frozen at 4b6d589, Avidity bd86cf8, Affinity 1678ff1 and the pinned
`pplx-embed-v2-late-0.6b` assets at 7bba8e7. One Linux x86-64 development
run on beefmarchy used Blood 0.0.26 (#9278c48e). Each input used its own
role. All 12 document embeddings had width 128. No input was truncated.
The query and document rows stayed in memory. The caller checked exact
agreement of scores and ID order between the directly reranked lexical
pool and the same candidates in the full result.

| Target | Lexical rank | Reranked in same pool | Separate 12-note rank | Query encoding | Comparison |
| --- | ---: | ---: | ---: | ---: | ---: |
| B · bike repairs | 2 | 1 | 1 | 7.939 s | 0.408 ms |
| C · luggage storage | absent | absent | 1 | 10.528 s | 0.440 ms |
| E · cafe closing | 1 | 1 | 1 | 5.707 s | 0.238 ms |

Lexical inclusion was 2/3. Among included targets, displayed first rose
from 1/2 to 2/2. One moved up and one stayed first. The empty pool stayed
empty. A separate search of all 12 explicitly supplied notes found C first
for “Where can I leave bags?”. This was a change in candidate coverage.
There was no automatic expansion or change in authorization.

Loading local assets including verification took 3.291 s. Encoding the
12 notes once took 67.479 s. Comparison includes lexical retrieval, both
MaxSim calls, checking agreement and tallying. The model was already loaded
and document rows were reused for each query. These single observations
on a shared machine do not establish steady-state latency or model quality.

The model rejected a special token and non-ASCII input before processing
the valid examples. In disposable empty and invalid caches, the opt-in test
failed with IoError and AssetError respectively before reporting any ranks.
The separate lexical check passed with invalid assets. A fresh clone with
the candidate lock and empty package cache verified the three dependencies
and passed 11 regular lab tests on native and VM. External runtime parity
and the separate repair evaluation were open at this checkpoint.

## Optimized CPU replay · observed

The [optional executable](lab/interop/joint/main.blood) replaces the
copy-in test so the compiler optimization level is explicit. Blood
0.0.26 (#9278c48e) supports `--opt 1` on builds. The test command offers
development or release, and Clang 23.1.5 warns about higher optimization
levels. The root library still has no dependencies or host capabilities.

On Linux x86-64, a fresh checkout with the updated lock and an empty
package cache verified Avidity bd86cf8 and Affinity c40f436. The regular
lab passed all 11 tests on native and VM. With an empty home directory
the executable failed with IoError before printing ranks. With the
authorized local files, loading took 2.418 s and encoding 12 notes took
4.826 s. The [frozen examples](lab/interop/joint/paraphrase.blood) were
unchanged from 4b6d589.

| Target | Lexical | Same pool | Full set | Query encoding | Comparison |
| --- | ---: | ---: | ---: | ---: | ---: |
| B | 2 | 1 | 1 | 418 ms | 54 µs |
| C | absent | absent | 1 | 492 ms | 51 µs |
| E | 1 | 1 | 1 | 481 ms | 53 µs |

The displayed ranks agree with the earlier development run. Both the
compiler settings and encoder changed. For a controlled comparison see
[Affinity's matched profiling](https://github.com/phren0logy/blood-affinity/blob/c40f43623eb8076db9d64ec2e3baad842ae20454/CLAIMS.md#observed--four-row-cpu-projection).
These observations do not establish a speedup for the application.

## Scoped consumer exercise · consumer-reported

[Fibril 47d9b8e](https://github.com/phren0logy/blood-fibril/blob/47d9b8e5a133a218fe8956d598550e2e05db7439/lab/README.md)
reported that its optional worker received only the two authorized travel
notes out of 12 and ranked C first for the luggage query. Lexical search
remained available. Fibril discarded delayed results after revocation and
supersession. This used Avidity ba49a06 and Affinity 1678ff1. The caller
owns authorization and display checks.

## Batch separation · observed on synthetic inputs

The [development key regression](lab/interop/joint/freeze_tests.blood)
checks the three invented questions in rotated order against the frozen
passages. Swapping the valid targets B and C in a disposable copy still
passed compilation but failed the luggage assertion on Blood 0.0.26.
The ranking function receives question text and vectors without the
target. This check covers the development fixture only.

Blood 0.0.26 with Avidity bd86cf8 and Affinity c40f436. The
[paraphrase regressions](lab/interop/joint/freeze_tests.blood) hold the
orders fixed and change a target and a control. The first change reverses
a promotion and the second removes a question from the answerable count.
The raw ID, score and tie output remains byte-identical. Tests cover a
zero-hit lexical query, an undefined conditional rate, missing labels,
an unknown final target, a missing embedding and a clipped document
outside the lexical pool. The [grader](lab/interop/joint/trial.blood)
returns no partial grades on invalid input.

The lab passed 12 native and VM tests, and its executable built at
`--opt 1`. Replacing the entry in a disposable checkout with Fibril
fdfa5f3's [worker](https://github.com/phren0logy/blood-fibril/blob/fdfa5f39b4088d470b0b596fc2eb0f23d7a2a467/lab/cpu.blood)
also built and returned the original luggage query and 12 notes in fixture
mode. No new model inference or repair grading was performed. The remaining
gates are [independent runtime parity and a joint freeze](DESIGN.md#evaluation-milestones-and-decision-criteria).

## Candidate ID allocation · observed

Fibril's [worker](https://github.com/phren0logy/blood-fibril/blob/fdfa5f39b4088d470b0b596fc2eb0f23d7a2a467/lab/cpu.blood)
requests every authorized result. Both rankers must detect duplicate IDs
by content across the whole request. Returned IDs must outlive the input
buffers. [Separate long ID buffers](ranking/maxsim_tests.blood) exercise
equal content, distinct suffixes and late duplicates beyond limit one.

On Linux x86-64 with Blood 0.0.26 (#9278c48e), run the
[allocation check](lab/rerank.blood) as described under
[reranking cost](#reranking-integration-and-cost--observed), swapping only
the two library files between b44c462 and this revision. The columns in
the program output are pool size, limit and cumulative allocated bytes
per call. Limits one and pool size gave identical byte counts in each
build. The workload uses short IDs and synthetic vectors.

| Candidates | b44c462 bytes | Borrowed ID set and reserved capacity, bytes |
| ---: | ---: | ---: |
| 5 | 960 | 440 |
| 20 | 3608 | 1456 |
| 50 | 9928 | 4016 |

The uniqueness set borrows validated ID storage during the call. Reranking
reserves one hit slot per actual candidate and sorts the owned hits in
place. A separate borrowed sort buffer required a second output vector
and more allocation for the worker's full-pool request. No change to
worker validation, cancellation or ordering. These counters do not measure
peak memory, retained bytes, latency or a lexical performance gain.

The optional lab now pins Avidity 425325b with Affinity c40f436.
A clean checkout with an empty package cache reproduced the lock and
passed all 12 tests on native and VM. Both the lab and the Fibril
fixture worker (source blob 327ca0ecbd4e5faf96bd590a5c31cdf1f9314a41)
built with `--opt 1`. Fixture mode emitted the luggage query and all
12 notes without loading a model. Root verification and a separate VM
run each passed 41 tests. No live acceptance trial was repeated.

## Unicode 9 caller · observed

A fresh checkout with Avidity 425325b and Affinity f964c39 fetched three
dependencies into an empty cache, preserved the lock and passed frozen
fetch. Blood 0.0.26 (#9278c48e) passed all 13 regular lab checks on native
and VM with clean lint. The [byte-alphabet regression](lab/interop/joint/axes_tests.blood)
checks both roles. Composed and decomposed café produce the same IDs and
positions. U+11935 followed by U+11930 remains separate under Unicode 9,
yielding nine tokens including the role marker versus five for U+11938.
This distinguishes a composition introduced after the pinned version.

The [CPU program](lab/interop/joint/main.blood) rebuilt all vectors from
the authorized local files. For each role, both spellings produced equal
positions and equal matrix values without truncation. Both roles rejected
an embedded `[D]` marker and used `affinity-bidir-nfc9-v2` in the space ID.
The query and document scored together. Changing only the second candidate's
space tag to the former v1 identity rejected the entire pool at limit one.

One Linux x86-64 run at `--opt 1` with `BLOOD_THREADS=8` took 3.285 s to
read, verify and load the files and 1.165 s to encode the 12 notes after
the spelling checks. Query encoding took 54.3, 60.1 and 59.0 ms in prompt
order. Ranking and the paired check took 52, 50 and 55 µs, excluding grading.
B rose from second to first, C remained absent in the lexical pool and E
stayed first. The separate full search ranked each target first. This
single run establishes neither general relevance nor upstream tokenizer
or model parity. This run excluded the repair fixture.

## Development archive and replay · observed

Before this change at 830955f the lab assigned question numbers from
array positions. Reordering a saved batch could silently attach the wrong
answer to a valid ranking. The [replay tests](lab/interop/joint/freeze_tests.blood)
use three invented questions. A shuffled key leaves the grades identical.
Reversing whole question blocks reverses the reported rows and preserves
their targets. Missing, duplicate or unknown IDs, mismatched headings,
out-of-order ties and inconsistent restricted counts are rejected.

The [two-command exercise](docs/experiments.md#archive-and-grade-in-separate-runs)
on Blood 0.0.26 ran with an empty home directory. The synthetic query
points toward B and away from all other documents. B moves from second to
first, C stays outside the lexical pool with full rank three, and E stays
first in its pool with full rank five. This checks the join without model
inference. The grader reconstructs the restricted order and requires an
exact round trip of the three lines per question. It assumes the frozen
revision and original archive are intact. It cannot authenticate scores
or detect deliberate relabeling of entire blocks. No repair data was used.

An independent Mac review of 830955f proposed identical rankings for
a control and an answerable question, plus another question with the same
target. Swapping the first two judgments preserves every aggregate count.
The exact-row regression passed. A disposable mutation using the batch
index instead of the matched question index compiled and failed that
specific row assertion.

## Scoped Unicode worker replay · observed

Blood 0.0.26 #9278c48e, Fibril [947e240](https://github.com/phren0logy/blood-fibril/blob/947e2401ee9ce2e7af09009fcf5bdbeab031837d/fibril/semantic.blood),
Avidity 425325b and Affinity f964c39. The [workflow check](workflow/readback.blood)
replays the [captured worker output](lab/interop/nfc-readback.txt) for two
invented queries. Run the [root workflow](README.md#quick-start).
It assumes the captured run used the stated catalogue and assets.

Both files were granted. Only b.md carried the home tag. The untagged
a.md contained “café withheld” and consumed p1. Neither request nor
response contained p1. For both spellings of café, p2 and p3 tied at
2.136215285078994 and appeared in ascending ID order. The bicycle shed
passage p4 scored 1.794974440802931. The previews preserved the original
bytes at [8..13), [24..30) and [40..52), including the five-byte composed
and six-byte decomposed spellings. Substituting p1 for p2 or shortening
the second range fails the comparison. This checks the recorded scope,
ordering and readback. General authorization and model parity remain open.

A separate [tokenizer exercise](docs/experiments.md#replay-the-unicode-worker-check)
fits the 4096-byte pipe exactly. Each of two
paragraphs contains 455 copies of U+1D160. The query contains 111 copies
followed by U+0F81. The query takes 447 bytes, each body 1820 and framing
nine. The cached 7bba8e7 tokenizer retained 1005 query positions and 4096
per document including role prefixes. Adding a digit to one body triggers
document truncation. As an ASCII control 4090 sevens retain 4091 positions.
This example establishes reachability of two full windows. It gives no
global maximum or inference time. Fibril owns the 180-second deadline and
[lexical recovery checks](https://github.com/phren0logy/blood-fibril/blob/5c053419cd6e93a71fdad2cdf71d96d251e7d262/CLAIMS.md#held-arrows-and-optional-worker-on-67946b2-plus-this-change).

### A deciding word beyond the token limit · observed

An invented request fit in 1846 bytes and still lost its deciding word
during tokenization. For `#home move 1`, use one tagged note containing
`move`, a blank line, then `move ` followed by 455 copies of U+1D160 and
` 1`. Affinity checked the pinned 7bba8e7 tokenizer with and without that
suffix. Both second passages were truncated to identical IDs and retained
positions. Removing the suffix from the source changes the lexical winner
to p1 because both passages then match only `move`.

A disposable Blood 0.0.26 MemFs client exercised
[Fibril f020598](https://github.com/phren0logy/blood-fibril/blob/f0205984441f67f8c167346049e5271f877bd91a/fibril/semantic.blood)
with Avidity 54189915. For the full note, each of `p1 4\n`, `p2 5\n` and
the empty reply produced `InvalidReply` and left neither preview available.
Explicit word search recovered p2 at [6..1833) with two matches before p1
at [0..4) with one. The first preview included the final digit and the
note stayed byte-identical. This exercises incomplete replies at the
[caller boundary](https://github.com/phren0logy/blood-fibril/blob/f0205984441f67f8c167346049e5271f877bd91a/fibril/browse_tests.blood#L159).
It does not measure inference or process exit handling. The
[worker](https://github.com/phren0logy/blood-fibril/blob/f0205984441f67f8c167346049e5271f877bd91a/lab/worker/main.blood#L79-L88)
checks truncation before emitting scores. Avidity scores the supplied rows.

The [tokenizer-only replay](docs/experiments.md#replay-the-unicode-worker-check)
also moves the long text into the question. With 114 copies of U+1D160
between `move ` and ` 1`, the request for passages `move` and `move 1` takes
482 bytes. In both roles the shorter and longer inputs exceed the token
limit and retain identical IDs and positions. The [joint check](lab/interop/joint/unicode.blood)
observed a 1–1 tie won by p1 without the suffix and a 2–1 win for p2
with it on Blood 0.0.26, Avidity 425325b and Affinity 7dcfbbc.
[Fibril fe3362c](https://github.com/phren0logy/blood-fibril/blob/fe3362c51e1923b2cfe9f1c5dbe5c9b025319173/CLAIMS.md#over-long-text-stops-before-the-model-runs)
separately recorded exit 4 with no scores for the 1846-byte case after
adopting Affinity 6687516 to check all inputs before inference.

### Four-thread upgrade comparison · observed

The Fibril 2329cc9 caller trial used Affinity acf8e09 and Avidity 425325b
with four worker threads. Its complete log matched the a1f4c2b capture
byte for byte. The same replay accepted that log before and after replacing
the fixture's repetition loop with Blood 0.0.26 `std.text.repeat`. The
short queries provide no full-window latency bound.

The separate lexical comparator cleanup after a1f4c2b preserves descending
score and ascending ID. [Public search tests](ranking/lexical_tests.blood)
passed before and after for a higher score at limit one and the tied IDs
p1, p10 and p100. The worker used its existing library pin.

## Two full documents · sampled

The [window fixture](lab/interop/joint/window.blood) uses the dimensions of
the [4096-byte request](#scoped-unicode-worker-replay--observed). It checks
that both separate documents score exactly 1005 and p1 precedes p2.
Each row has 64 nonzero components of magnitude 1/8 in 128 lanes. The last
document row alone aligns with all 1005 query rows. The other 4095 point
in the opposite direction. A small regression checks scores +3 and −3
when one document lacks that final match.

[Run the timing case](docs/experiments.md#time-ranking-without-a-model) once per
process. Blood 0.0.26 #9278c48e, O1, shared i7-13700K on beefmarchy,
nice 19 and BLOOD_THREADS=4. Ranking is serial. The clock covers one
`avidity.rerank` with limit two, including input validation, 8,232,960
dot products, sorting and result construction. It excludes startup,
vector creation, inference and worker I/O.

| Affinity fixture dependency | Five fresh processes in ms, in order | Median |
| --- | --- | --- |
| f964c39 (committed lab) | 634.5, 638.0, 763.8, 666.1, 643.6 | 643.6 ms |
| acf8e09 (disposable lab) | 1042.3, 712.0, 638.1, 738.6, 675.5 | 712.0 ms |

Both use Avidity 425325b. For the second run, a disposable lab changed
only the Affinity revision to acf8e09115a63c06ceb0a82bb94204b5d7c42769
and regenerated and verified its lock to match the
[Fibril worker](https://github.com/phren0logy/blood-fibril/blob/b6873cf5b4dbdc74e0ab3828f0a7ed88f38e13da/lab/worker/main.blood).
The shared host was uncontrolled. These samples cannot attribute a
difference to either pin. Every measured ranking took less than 1% of
the 180-second deadline. Keep the existing scorer. Full request latency,
memory use and real-vector quality remain outside this exercise.

### Full worker timeout · reported observation

Fibril b6873cf reported one headless run of the same 4096-byte request on
beefmarchy with the real worker, Blood 0.0.26 O1, four threads and nice 19.
The [desktop caller](https://github.com/phren0logy/blood-fibril/blob/b6873cf5b4dbdc74e0ab3828f0a7ed88f38e13da/desktop/worker.blood)
ran without window polling. The request timed out after 180.071 seconds
including setup. The caller reaped the worker, exposed no rows or preview
and accepted an immediate lexical lookup, which returned no matches.
The run did not establish whether ranking started. Subtracting the separate
synthetic ranking time cannot establish inference time.

In a separate instrumented trial at the same pins, Fibril reported that
the query and first document finished, then the 180-second deadline
interrupted the second document encode. Ranking never started in that
trial. The worker emitted no rows. This observation applies only to the
instrumented run.

### Reusing a duplicate document · reported observation

The [Fibril 9440e29 worker](https://github.com/phren0logy/blood-fibril/blob/9440e296f057b5e9e7c292505e642627a5947d6c/lab/worker/main.blood)
encoded the two byte-identical bodies once within the request and retained
both IDs. A disposable Blood 0.0.26 check reconstructed the [lab input](lab/interop/joint/unicode.blood)
and matched the reported 4096-byte request SHA-256
`b2ca0fe63f44ce52a853253f03e4f7340fc3c6ed5dacb5c73e5673da4e7cefa4`.

Fibril reported one uninstrumented worker run on shared beefmarchy with
nice 19 and four threads, Affinity acf8e09 and Avidity 425325b.
The original O1 attribution in d3d43b1 was incorrect. Fibril used
`blood build worker.main` with default optimization. Fibril subsequently
matched that binary byte for byte to a disposable `--opt 3` build.
The O1 and O2 binaries differed. Clang 23.1.5 warned at O2 and O3.
This run has no matched timing baseline.

The default build finished in 105.441 seconds. Both IDs scored 964.161186786858, p1
before p2. Fibril checked the captured reply against the original ranges
[0..1820) and [1822..3642), revocation and unchanged source bytes.
Avidity independently ran the [synthetic worker tests](https://github.com/phren0logy/blood-fibril/blob/9440e296f057b5e9e7c292505e642627a5947d6c/lab/worker/fixture_tests.blood)
and the focused Unicode preview test. The earlier timeout used a different
measurement boundary. These runs establish neither a speedup nor a time
bound for two distinct documents or the complete picker.

### Two distinct worker inputs · single reported run

Fibril 9440e29 ran a disposable worker with Affinity 7acff29 and Avidity
425325b on shared beefmarchy, Blood 0.0.26 `--opt 1 --symbols`, four
threads and nice 19. Changing only the last scalar of p2 from U+1D160
to U+1D161 kept the wire at 4096 bytes. Avidity’s tokenizer-only check
found 1005 query positions and 4096 positions in each distinct document,
all untruncated. The standalone worker exited successfully in 141.690 s
under a 180 s deadline. It returned p1 at 964.161186786858 followed by
p2 at 964.0759290230809. Fibril reported exact previews at [0..1820)
and [1822..3642), refusal after revocation and rejection of a same-size edit.

Avidity independently checked the captured bytes, scores, empty stderr,
exit status and binary in disposable Blood checks without repeating inference.

| Artifact | SHA-256 |
| --- | --- |
| Worker | `52cd842a26737022382a79a33efbcad211aaea9fc228c3472da325fff95b18e1` |
| Request | `3d77a738ceaf119a817f480775638ad631669a62fb9ac895ee91269bcd296800` |
| Reply | `5b40aa40b428a7abbc90d7ffb6e9f09a8ac9d1cf11c8ee032e713d0d0d4fa840` |

Fibril reported two byte-identical frozen rebuilds at the original path,
including one with a separate compiler database. A different build path
appeared in DWARF debug information and the full digest changed. Fibril
compared copies after removing debug sections and the GNU build ID and
found the remaining bytes identical. Both builds refused malformed input,
missing HOME and absent assets with empty stdout.

The timing applies only to the binary above. It establishes no general
picker deadline guarantee. The earlier
duplicate run used different inputs, compiler settings and Affinity code.

## Weftbook scope and replay · observed

At c86af7b on Blood 0.0.26 a synthetic archive with Q1 and Q2 identifiers
exchanged throughout their blocks passed grading. Both blocks were
internally consistent, but the zero-hit question inherited two matches.
The [replay regression](lab/interop/joint/freeze_tests.blood) failed at the
expected refusal before the fix. Replay now recomputes the lexical order
from the supplied question ID and fixed twelve notes before checking the
entire archive. It rejects both the swap and an edited lexical score.
Reordering intact blocks still works. No archive format changed.

A disposable native Blood process check ran the O1 joint executable with
an empty environment. It captured `synthetic`, exchanged the two question
IDs in a temporary copy and ran `grade`. The grader reported a trial error,
produced empty stdout and left the bytes unchanged. The original then
graded successfully without modification. This supersedes the earlier
relabeling limitation only for detectable inconsistencies. Identical
lexical orders cannot authenticate a question, vector scores, source
revision or author. Keep the selected archive and source revision together.

The [lexical regression](ranking/lexical_tests.blood) confines an embedded
request to its text, expands the pool only on an explicit second call,
rejects a duplicate ID and rechecks the original and empty scopes.
[Rerank tests](ranking/maxsim_tests.blood) cover excluded candidates,
invalid rows past the limit and owned result IDs. The [local rules](docs/weftbook.md)
also cover interfaces outside this library. No collection editing, permission
enforcement, publication, MCP transport or remote delivery is established here.

### Archive impact review · observed

The archive grader first shipped in 8aea82d. Through c86af7b, a consistent
exchange of Q1 and Q2 identifiers could attach a valid order to the wrong
question. The [synthetic example](#development-archive-and-replay--observed)
used this path with the original labels. Its expected three rows still
match the corrected grader at e0211b9. Preserve the exact source revision
and verify any separately retained archives before relying on their grades.

No published evaluation was found to depend on a mislabeled archive.
The [CPU run at 9503b03](https://github.com/phren0logy/blood-avidity/blob/9503b033bee8bcba5453bbfba3ad034f15d3d3f3/lab/interop/joint/main.blood)
graded the fixed bike, luggage and cafe sequence in memory against B, C
and E before archive import existed. The festival reports used the
[separate policy program](lab/policies/report.blood). The Unicode worker
capture and ranking timers do not consume question archives. This review
covered tracked history and published claims, not private external copies.
No evaluation was withdrawn or repeated. The repair reserve stayed closed.

On Blood 0.0.26 the [pure checks](lab/interop/joint/freeze_tests.blood) reject
both swapped labels and a duplicate K replacing the final L in Q3 after
two valid blocks. The [compiled process check](lab/grade_tests.blood)
requires a nonzero normal exit, a trial diagnostic, zero stdout bytes and
unchanged input in both cases. A valid retry returns all three expected
rows. Run the [native drill](docs/experiments.md#check-grader-refusals) after building
the joint lab.

## Development source freeze · observed

At 992f0dd two disposable O1 builds accepted the same synthetic archive
after changing B from “ten dollars” to “six dollars”. The ID, byte length
and every lexical order survived. With the [required header](lab/interop/joint/archive.blood)
on Blood 0.0.26 the same edit changed only the first line of the generated
archive. The changed build rejected the original with a trial error and
zero stdout bytes. Its newly generated archive graded successfully.

The [regressions](lab/interop/joint/freeze_tests.blood) also cover a question
punctuation edit with unchanged lexical hits, shuffled question keys,
missing or invalid headers and a valid retry. The [label test](lab/interop/joint/freeze_tests.blood)
checks that changing judgments leaves the archive byte-identical.
The header identifies exact development inputs under the assumption of an
intact archive. It cannot authenticate scores or detect deliberate header
replacement. No sealed judgments, model outputs or grants enter this check.
An independently held evaluation still needs a trusted manifest, separate
judgments, frozen code and model revisions and verified model parity.

## Frozen grading inputs · observed locally

On the local changes over 3b7d3c0 with Blood 0.0.26 (#9278c48e), grading
requires independent digests of the complete orders and judgment key.
The [process drill](lab/grade_tests.blood) exercises eight refusals including
a consistent score swap, a relabeled control and a jointly omitted block and
key entry. Five malformed archives carry matching test digests to reach
the parser. The valid retry uses a copy of the tracked development key.
Each refusal requires empty stdout, a trial error and unchanged files.
The [cohort tests](lab/interop/joint/freeze_tests.blood) use invented
IDs T0 through T17. They require twelve answers and six controls, reject
balanced role swaps against the frozen key and check counts even when a
shortened batch has matching digests.

These checks assume trusted pins and do not establish custody, authorship
or model parity. No model runs are needed for these tests.

## Cutoff decisions in grade reports · observed locally

On 586bde2 with Blood 0.0.26 (#9278c48e) the report showed rank intervals
and ties but omitted an explicit ID decision. The [boundary test](lab/interop/joint/freeze_tests.blood)
failed at the missing admission field. With the local change, six invented
equal lexical hits put E fifth and F sixth. Only E enters the selected pool.
A target above a separate cutoff tie has no ID decision. The two restricted
controls offer two leaders at −1 and no rows respectively. Neither affects
answerable pool counts. The [process drill](lab/grade_tests.blood) checks
the compiled development report against the same frozen archive digest.
These observations cover report formatting and counting on synthetic data.
See the [separate final-row check](#independent-final-row-scoring--observed)
for the scope of the subsequent upstream comparison.

## Complete worker recording and scoped scores · observed locally

At 00c8679 on Blood 0.0.26 (#9278c48e), the previous comparison accepted
an extra line containing withheld p1 before the first request. The
[workflow regression](workflow/readback.blood) checks the entire saved
recording, rejecting added prefix or suffix text, changed IDs, a shorter
preview range and a failed run summary. This checks one historical fixture.
It cannot authenticate the run or establish the behavior of a live picker.

At f87ce4d the separate drill detected the added line, but the root
workflow still exited successfully with the altered recording. On Blood
0.0.26 (#9278c48e) the integrated check returned 1 for that same input,
named the fixture without printing the added text and stopped before the
festival replay. Restoring the original recording allowed the replay to run.
The comparison uses no model assets and does not contact the worker.

For the eight-passage case described by Fibril f01daf6, the
[joint test](lab/interop/joint/axes_tests.blood) uses Avidity 425325b and Affinity
f964c39. All eight invented passages miss lexical search. With supplied
vectors and two identical query rows, p10 and p2 tie at −1 in that order.
The other six tie at −2. The result contains each selected ID exactly once.
This tests ranking only. Fibril owns request limits, reply validation and
access checks. No inference or model quality measurement is involved.

## Ranking grid and generated selections · observed and sampled

With the scoring code at 8252dd0 and Blood 0.0.26 (#9278c48e), each
returned ID must belong to the selected pool and each limit must give
a prefix of descending scores with bytewise ID ties. Lexical results
must have positive overlap. Signed results may be negative.

The [signed grid](ranking/maxsim_tests.blood) enumerates the four signed
unit axes in two dimensions and every ordered pair of those axes, including
repetitions. This gives 20 queries and 20 documents. A query direction
contributes one if present, minus one if all document directions oppose it,
and zero otherwise. This rule uses no dot products. All 400 pair scores and
400 rankings (limits 1–20, reverse alphabetic input) agreed on native and VM.
In disposable copies, starting the maximum at zero failed the score check
(0 instead of −1). Reversing ID order failed the ID check (q instead of a).

The [lexical sample](ranking/lexical_tests.blood) draws subsets of eight
IDs, one of seven texts per selected ID and a shuffle. A fixed three-term
query has independently labeled scores from zero to three. All 4,096 VM
seeds 0–4095 passed at limits 1–9. Admitting zero scores failed seed 1
and the reduced witness below. The restored scorer passed both. See
[replay instructions](docs/experiments.md#check-scoring-and-selection-without-a-model).

```text
bt1_74_avidity.generated selections keep only positive hits in score and ID order_1_z4_1_z5
```

These runs do not prove correctness on arbitrary text, matrix dimensions
or input permutations.

## Synthetic final rows · observed

The [joint test](lab/interop/joint/axes_tests.blood) at Avidity 425325b and
Affinity f964c39 uses three 128-wide rows per side, each with a one in
column zero and zeros elsewhere. Query positions [0, 1, 2] and document
positions [0, 1, 3] score 3. Substituting [0, 1, 2] on the document still
scores 3. Avidity checks increasing positions but cannot know which tokens
the producer should have masked. Affinity must validate the exact positions
against the independently identified inputs before releasing final rows.

On Blood 0.0.26 native and VM, zeroing any one row on either side returned
`NonUnit`. A damaged second document also rejected the whole request at
limit one. The valid pair still scored 3 afterward. The test uses invented
rows only. The upstream comparison below uses separate evidence.

## Independent final-row scoring · observed

At Avidity 4f5a5bc with Blood 0.0.26 (#9278c48e, native, optimization
level 1), a disposable Blood caller checked one authorized upstream
capture. The caller used byte-identical copies of the [ranker](ranking/maxsim.blood)
and [library](ranking/lib.blood). It checked the manifest against a separately
supplied digest, then checked runtime and layout declarations, roles, token
IDs, attention masks, retained positions, dimensions and both final payload
digests. It decoded three rows of 128 little-endian F32 values per side.
Swapped payloads, a shortened input, a one-bit change and a manifest with
an edited retained position all failed their respective checks.

MaxSim and a one-candidate rerank returned **1.8445810323482053**. An
independent calculation visited columns in reverse order and obtained each
dot product from the difference of the squared norms of the sum and
difference vectors, divided by four. Summing the three row maxima gave
the same F64 value. The observed absolute difference was zero against a
threshold of 1e-12 for this calculation.

This checks scoring on one supplied pair. Avidity did not run an encoder
or inspect intermediate tensors. Affinity's layer and CPU comparison was
pending at this checkpoint. This result establishes neither full model
parity nor relevance. This check excluded the repair fixture.

**Subsequent CPU comparison.** [Affinity 7dcfbbc](https://github.com/phren0logy/blood-affinity/blob/7dcfbbc751bf34ee559113d6d2376a0fa2644225/CLAIMS.md#sampled--upstream-f32-replay)
reported two identical upstream captures and agreement on all ten tensors
for the same pair. The comparison covered each role after layers 1, 2, 6
and 12 and at the final output. The absolute tolerance per component was
`1e-5 + 1e-4 × abs(reference)`. The largest reported final-row error was
8.941e-8. This is a tensor comparison. The zero score difference above
compares two scoring methods on the same upstream rows. No score difference
between the two encoders was measured here. The result does not extend to
other inputs, backends or older development revisions.

## Two saved references and close scores · observed

On beefmarchy, Codex used Blood 0.0.26 (#9278c48e) and byte-identical
copies of Avidity 0328c13 [MaxSim](ranking/maxsim.blood) and
[ID validation](ranking/lib.blood) in a disposable Blood caller. The only
inputs were existing final rows for the invented query `a!` and document
`a!1` at model revision `7bba8e7`. The caller checked both manifest hashes
and all four payload hashes and lengths before decoding 3 × 128 F32 values
per matrix. Query positions were [0,1,2] and document positions [0,1,3].
The [Affinity comparison](https://github.com/phren0logy/blood-affinity/blob/7dcfbbc751bf34ee559113d6d2376a0fa2644225/CLAIMS.md)
explains the reference prose error. Its frozen code drops token ID 0
at position 2.

For each pair, `maxsim` and single-candidate `rerank` agreed exactly.
The upstream runtime scored **1.8445810323482053**. The independent Blood
reference (F64 arithmetic exported as F32) scored **1.84458111836627**.
The absolute gap was **8.601806467112283e-8**. Peak absolute coordinate
differences were below 6.706e-8 for the query and 8.941e-8 for the document.
The native Affinity CPU final rows were unavailable at this checkpoint.
The independent Blood reference is a separate implementation.

### Conditional error bound

Assume each corresponding coordinate differs by at most 9e-8, both sets
pass the unit check and row correspondence is fixed. In exact arithmetic
the change in a dot product is bounded by
`2 × sqrt(1.00001) × sqrt(128) × 9e-8`. Expand the difference as
`(q' − q) · d' + q · (d' − d)` and apply Cauchy–Schwarz. Taking a maximum
cannot increase the largest absolute change, even if the winning row
changes. Summing three maxima gives less than **6.2e-6**. This also bounds
the native comparison under those assumptions using Affinity's reported
peak. It is an analytical estimate, with no floating-point roundoff proof
or measured native score at that checkpoint. Two candidates each within that bound need a
gap greater than twice the bound to guarantee unchanged order from this
estimate alone. A single document cannot demonstrate ranking agreement.

### Exact ties and the cutoff

The [synthetic regression](ranking/maxsim_tests.blood) uses a query and
p2 of [1, 2⁻¹⁴] and p1 of [1, 0]. Both squared norms meet the validator's
tolerance. Scores 1 + 2⁻²⁸ and 1 round to the same F32. The F64 comparison
puts p2 first in either input order. Giving p1 the same vector as p2
makes p1 win at limit one. No epsilon or model-specific rule is involved.

The test passed on native and VM. In a disposable copy, rounding each
score to F32 before sorting failed the first ID assertion with p1 instead
of p2. Restoring the original scorer passed the uncached workflow with
the repair fixture excluded. The [Fibril consumer at 818c8a3](https://github.com/phren0logy/blood-fibril/blob/818c8a319058b0523e0f52a9538e168bf6b15a27/fibril/rerank.blood)
checks descending F64 scores and requires ascending IDs only for exact
ties. Its Avidity pin bd86cf8 has the same arithmetic and comparator.

Fibril ran the same witness on 818c8a3 plus a local regression with
`blood test fibril -k "agree in 32 bits"`. The first page showed p2
without an equality notice. The [worker reply reader](https://github.com/phren0logy/blood-fibril/blob/818c8a319058b0523e0f52a9538e168bf6b15a27/fibril/semantic.blood)
preserved both scores exactly, rejected reversed order and gave p2 and p1
hybrid rank positions 1 and 2 respectively. This exercised the consumer
with supplied scores. The ONNX worker did not run.

## Native CPU score comparison

**Observed on one invented pair.** Affinity ran the 0.6B CPU encoder once
at [7dcfbbc](https://github.com/phren0logy/blood-affinity/tree/7dcfbbc751bf34ee559113d6d2376a0fa2644225)
with a disposable export probe, four native development workers and
Blood 0.0.26 (#9278c48e) on beefmarchy. Avidity used the unchanged
[scorer](ranking/maxsim.blood) from 2cea89f. The two manifests agreed on
model revision, roles, token IDs, attention masks and retained positions
for the same query and document as the [upstream check](#independent-final-row-scoring--observed).
A local Blood caller verified the supplied hashes of both manifests and
four payloads and checked lengths before decoding 3 × 128 little-endian
F32 values per matrix. Each encoder's own query and document went together.

The absolute MaxSim difference was **8.320827760144311e-8**, below the
[conditional 6.2e-6 bound](#conditional-error-bound). Peak component errors
were below 6.706e-8 for the query and 8.941e-8 for the document. Within
each pair the one-candidate rerank score matched MaxSim exactly. Only
aggregate errors are reported. This comparison gives no evidence about
multi-document order, other inputs, GPU execution or relevance.

### Worker order on supplied vectors

**Observed.** [Fibril 7a8736c](https://github.com/phren0logy/blood-fibril/blob/7a8736c6993b7a58ac8ca4b09e8f85d0d24064a6/lab/onnx/src/tests.rs)
extended the [close-score case](#exact-ties-and-the-cutoff) through the
ONNX worker's actual MaxSim, sorting and text reply functions with zeros
padding the vectors to the worker width. Either input order produced p2
then p1 at a gap of 2⁻²⁸, and p1 then p2 for exact equality. Sorting as
F32 failed the control. The [Blood reader](https://github.com/phren0logy/blood-fibril/blob/7a8736c6993b7a58ac8ca4b09e8f85d0d24064a6/fibril/rerank_tests.blood)
kept both F64 scores, assigned a shared place only on equality and refused
both reversed replies. Fibril used Avidity bd86cf8. This bypassed process
startup, tokenization and ONNX inference.

## Matrix index arithmetic

**Proved under assumptions.** For each [matrix](ranking/maxsim.blood),
assume zero-based row and column indices strictly inside the dimensions
and a length equal to rows × width that fits u64. The
[Oath proof](lab/stride.proof) shows that the row base and flat index
fit u64 and that the index is strictly below the length. It also checks
the one-element counterexample to allowing column equal to width.
Applying this to the document requires matching query and document widths.

At Avidity `fb223fe` on beefmarchy, Blood Oath 0.7.5 certified and replayed 107
declarations including imports, 76 theorems and zero axioms. Copy the
release's `math` directory into an empty disposable directory, place
`lab/stride.proof` beside `product.proof` in that copy and run from the
disposable directory.

```sh
blood-oath proof certify math/stride.proof --out stride.ocp
blood-oath proof replay math/stride.proof stride.ocp
```

For the negative control copy the proof to `math/bad.proof` and change
each `within: Lt(column,width)` to `within: Le(column,width)`.
`blood-oath proof check math/bad.proof` rejected the weakened premise at
`row_index` with `E_GOAL_MISMATCH`. Replaying the original certificate
against that file rejected the changed statements. Both exited 1.

**Source link remains open.** This is a mathematical proof. Oath has
not established that the compiled loops and validation enforce its
premises. Both matrices still have open multiplication, addition and
index bounds checks in `score_rows`. See [source safety](#blood-oath).

**Tested separately.** Native and VM tests covered all 128 ASCII bytes
between multibyte words in [lexical search](ranking/lexical_tests.blood)
and 648 [one-hot matrix pairs](ranking/maxsim_tests.blood) with widths
1–8 and independent query and document lengths 1–9. Each extra trailing
component was refused. In disposable mutations, dropping carriage return
from the delimiter set failed the word assertion and reading only column
zero of each document row scored 2 instead of 1. These finite checks do
not exhaust strings or matrices.

## Larger synthetic workloads

**Observed, provisional.** On beefmarchy (intel-f6m183), Blood 0.0.26
#9278c48e used the unchanged 2cea89f library. Clang 23.1.5 warned of a
known loop-vectorization issue at high optimization. These measurements
describe this host and build. They do not establish a speedup.

| Workload | Median ms | p95 ms | Cumulative bytes per call | Peak process RSS |
| --- | ---: | ---: | ---: | ---: |
| 4,096 passages, 12 terms | 1.556 | 1.632 | 2,078,432 | 4.1 MiB |
| 32,768 passages, 1 term | 10.619 | 10.687 | 14,485,120 | 17.5 MiB |
| 32,768 passages, 4 terms | 11.379 | 11.552 | 15,566,512 | 17.5 MiB |
| 32,768 passages, 12 terms | 12.567 | 12.669 | 16,942,840 | 17.6 MiB |
| 50 MaxSim candidates | 1.836 | 1.875 | 4,016 | 3.8 MiB |
| 512 MaxSim candidates | 19.036 | 19.349 | 41,016 | 18.6 MiB |

In two separate disposable packages made with `blood new avidity`, copy
`avidity/lib.blood` into each. Use [scaling](lab/scaling.blood) as the
first main.blood and [rerank](lab/rerank.blood) as the second, adding
`avidity/maxsim.blood` to the second. Run `blood test` in the lexical package
to check scope shifts. In each package run the following commands.

```sh
blood run avidity.main
blood bench --samples 9 --min-ms 25 --warmup-ms 30
blood profile avidity.main --release --runs 3 --heap-live
```

The first command checks winners and measures per-call allocation.
Benchmarks exclude construction, return five lexical hits or one MaxSim
hit and keep the same 8 query rows, 64 document rows and width 128 for
both MaxSim sizes. Process RSS includes the fixture. Across all sizes,
including construction and full-pool checks, peak tracked live heap was
15.2 MiB for lexical and 16.4 MiB for MaxSim. Both profiles reported zero
tracked bytes at exit. No model or file loading was timed.

## Scanner cursor and UTF-8 boundaries

**Invariant and assumptions.** Both callers of
[`next_word`](ranking/lib.blood) start at zero on valid UTF-8 after ASCII
lowercasing. They pass back only the cursor from the same string. Each
returned word must be nonempty, match the next run of word characters
and advance past its first separator or to the byte length. Exhaustion
must leave the cursor at that length, including repeated calls.

Before the typographic change below, the loop crossed a character one byte at a time. Only
ASCII bytes could delimit words, so the byte before advancing past a
separator and the byte immediately after it are both boundary offsets.
A word begins at zero or after a separator. The other possible end is
the string length. This explains both slices for reachable cursors.
Arbitrary offsets inside a character are outside the caller contract.

**Bounded conformance proved.** On beefmarchy with Blood 0.0.26
(#9278c48e) and the unchanged scanner from 2f74eaf, the
[verification test](ranking/scanner_tests.blood) explored every string
of zero through four scalars from A, é, 猫, 🦆, comma and tab. This covers
all four UTF-8 widths, adjacent separators, repeated words and a final
word with no separator. Native and VM runs each exhausted 1,555 states
and 1,554 edges. The oracle builds words from Unicode scalars, checks
their boundary offsets and compares each real scanner result and cursor.
A missing query term forces the real passage scan to exhaustion.
Run `blood pkg fetch --frozen`, then `blood test avidity/scanner_tests.blood`
with and without `--engine vm`. The standalone lock marks verify as
test-only.

Two disposable mutations failed the scanner invariant. Leaving the
cursor on the delimiter while returning the right word failed after two
edges. Dropping the final word failed after one. The accompanying
[caller regression](ranking/scanner_tests.blood) follows
[Fibril 0ebae26](https://github.com/phren0logy/blood-fibril/blob/0ebae2639d4c5d18cc10f6b300bf3cd49f65e0ed/fibril/ranker.blood)
with CRLF paragraphs, nonconsecutive IDs, ASCII-only folding, an em dash,
decomposed text and a punctuation-only query.

**Open.** The alphabet and length are finite. Blood Oath 0.7.4 (BIR 32)
still reports `UNKNOWN` for both slices in that revision. It proved the byte read alone.
See the [current source checks](#blood-oath) for the revised scanner.

## Typographic word boundaries

**Observed change from f8fd0b1.** Fibril's CLI missed `saffron` in
`They called it “saffron” at once.` The same assertion failed through
the prior library. The new [scanner](ranking/lib.blood) (Git blob
`f2fb198716d9d61797ce625912fb487ff8757a2b`) uses the same
[separator set](DESIGN.md#word-boundaries) for query and passage.
Distinct matches, scores and order can change. IDs, source text,
ASCII folding and tie rules are unchanged. In particular `sink—tile`
can now match two words. See the [kitchen expectations](ranking/kitchen_tests.blood).

**Bounded conformance proved.** The cursor starts at zero. Each iteration
consumes one ASCII byte or a complete decoded scalar. A word ends at the
start of a separator or at the string length. Its next cursor is after
the entire separator or at the end. The [scalar oracle](ranking/scanner_tests.blood)
added « and — to the previous six symbols, so separators now occupy one,
two or three bytes. On beefmarchy, Blood 0.0.26 #9278c48e exhausted all
4,681 strings of length zero through four and 4,680 edges on native and VM.
Omitting « in a disposable copy failed the scanner invariant after one edge.
Separate examples cover adjacent and trailing separators, guillemets,
Unicode whitespace, punctuation-only queries and preserved direction controls.

**Open.** Blood Oath 0.7.4, BIR 32, returned `UNKNOWN` on this version.
Its safety report leaves four checks open, including the previously
proved byte read, decoded-length addition and both slices. It does not
model the decoder call. The bounded checks do not prove arbitrary input.

**ASCII timing inconclusive.** Using [scaling](lab/scaling.blood) as
above with 32,768 passages, we ran the new scanner, old, old, then new
on logical CPU 8 with `blood bench -k 32768 --samples 11 --min-ms 25 --warmup-ms 30`.
The two medians per build in milliseconds were as follows.

| Query terms | f8fd0b1 | New scanner |
| --- | --- | --- |
| 1 | 15.09, 15.69 | 15.90, 14.01 |
| 4 | 18.87, 20.65 | 16.85, 13.94 |
| 12 | 19.19, 19.86 | 19.18, 17.23 |

The host was busy and Clang 23.1.5 warned about loop vectorization.
Neither a speedup nor unchanged latency is established. Per-call
allocation counts and bytes matched at every size. Maximum benchmark
RSS was 17.6 MiB for each build. Both release profiles with three runs
and `--heap-live` peaked at 15.2 MiB tracked live heap and ended at zero.

## Unicode simple case folding

**Observed.** With Fibril a96da2f and Avidity 79a1f9e, the query
`café` missed “CAFÉ hours changed.” The [new assertion](ranking/scanner_tests.blood)
also failed on the old ranker. On beefmarchy with Blood 0.0.26 #9278c48e,
[the updated ranker](ranking/lib.blood) (blob
`81845e183b775c7de489e32dcd9827675c6d2a38`) matches both directions.
Both callers scan a folded copy. Even if the byte length changes, the
caller receives the original ID and never receives a folded byte offset.

The [tests](ranking/scanner_tests.blood) cover É, Ü, Cyrillic, all three
Greek sigma forms, shortening K to k and widening Ⱥ to ⱥ beside an em
dash. İ and ı stay distinct from i and each other. ẞ matches ß, which
does not match ss. Neither unaccented e nor e plus a combining acute
accent matches composed é. Equivalent query terms count once. The
[kitchen examples](ranking/kitchen_tests.blood) check the changed ties.
The [lab term counter](lab/policies/comparison_tests.blood) shares the
production fold. All seven festival reports remained byte-identical.

**Bounded conformance proved.** The [scanner model](ranking/scanner_tests.blood)
at that revision used K and K in place of A, with the other seven symbols unchanged.
A literal replacement oracle checks the folded string before comparing
words and offsets through exhaustion. Native and VM runs exhausted 7,381
states and 7,380 edges over strings up to four scalars. Bypassing non-ASCII
folding in a disposable copy violated the scanner invariant after one edge.
This does not cover all Unicode inputs. Blood Oath 0.7.4 (BIR 32)
reported `UNKNOWN` for `fold_terms --safety`, including the byte read and
decoder advance. The earlier scanner proof gaps remain open.

**Timing and memory observed.** Use the [scaling fixture](lab/scaling.blood)
for both revisions with the setup in [larger workloads](#larger-synthetic-workloads).
The accented variant replaces Route with CAFÉ in every passage, keeping
the four-term query and its five expected winners unchanged. This measures
scanning mixed text independently of extra matches. On logical CPU 8 we
ran old, new, new, old with
`blood bench -k 32768 --samples 15 --min-ms 35 --warmup-ms 50`.
Each entry gives two medians in milliseconds for 32,768 passages.

| Input | 79a1f9e | Simple folding |
| --- | ---: | ---: |
| ASCII, 1 term | 15.68, 21.14 | 18.86, 11.17 |
| ASCII, 4 terms | 17.61, 22.62 | 15.22, 19.92 |
| ASCII, 12 terms | 18.93, 22.19 | 17.32, 16.99 |
| Accented, 4 terms | 15.86, 21.15 | 24.70, 30.01 |

ASCII latency is inconclusive given host load and the Clang 23.1.5
warning. Mixed text cost more than before. In a separate nine-sample
comparison, processing ASCII bytes directly within mixed text took
26.42 and 30.37 ms versus 35.49 and 37.64 ms decoding every scalar.
The all-ASCII path still uses the standard lowercase routine.

Both builds allocated 15,566,512 cumulative bytes per four-term call
on either input. Maximum benchmark RSS was 17.6 MiB before and 17.7 MiB
after. Three-run release profiles with `--heap-live` each peaked at
15.2 MiB with zero tracked bytes at exit.

## Matched case-folding cost

**Observed on 5418991.** The earlier accented benchmark held the question
fixed. The new [paired benchmarks](lab/scaling.blood) require the label
itself to match. Each of 32,768 passages starts with either Route or CAFÉ.
The queries start with route or café followed by the same four terms.
Both labels occupy five bytes. The test checks equal input lengths, the
same five original IDs and scores of five, a shifted scope and a four-point
control where the label misses. The returned text stays with the caller.
[Fibril 7aed7c1](https://github.com/phren0logy/blood-fibril/blob/7aed7c1f333da18ac34fb037b8c96c76084b7ba9/fibril/search_tests.blood#L264-L282)
checks the original preview at bytes 12–36 after folds that grow or shrink
words and refuses the preview after a source edit.

Use the [scaling package setup](#larger-synthetic-workloads) with the
updated main.blood. On beefmarchy, Codex used Blood 0.0.26 #9278c48e
on logical CPU 8. Run each profile before comparing the timed loops.

```sh
blood test
blood run avidity.main -- ascii
blood run avidity.main -- mixed
blood profile avidity.main --release --runs 5 --heap-live -- ascii
blood profile avidity.main --release --runs 5 --heap-live -- mixed
blood bench -k pair_ --samples 11 --min-ms 25 --warmup-ms 30
```

The profiles include corpus construction and one search. They reported
436 million instructions for ASCII and 664 million for mixed text.
Median wall times were 31.71 and 35.00 ms. Both profiles peaked at
17.6 MiB process RSS and 15.3 MiB tracked live heap with zero tracked
bytes at exit. Search alone allocated 17,041,088 and 17,041,152 cumulative
bytes respectively. The extra work was visible in instruction counts
with little change in allocation.

**Optimization inconclusive.** In a disposable copy, splitting out ASCII
runs and lowercasing owned substrings raised mixed allocation to 42,731,392
bytes. A second version used `std.bytes.find_non_ascii` and appended
lowercase bytes directly. It matched the original allocation. We timed
the original, second version, second version and original, excluding corpus
construction. Original mixed medians were 27.02 and 23.30 ms versus
26.69 and 25.00 ms. ASCII medians were 19.64 and 16.46 ms versus 17.02
and 14.57 ms. Maximum benchmark RSS was 17.8 MiB for both. The second
version's mixed profile took 44.50 ms despite a lower instruction count
of 647 million. Host contention and the Clang 23.1.5 warning limit timing
confidence. We retained the simpler byte loop. These passages have one
accented letter each and do not represent dense multilingual text.

**Coverage limit.** The paired assertions passed natively at 64 and
32,768 passages. The VM exhausted its step budget at benchmark size.
The same checks passed on the VM at 64 passages with
`blood test --engine vm -k 'through scope changes'`. The large VM run
remains inconclusive.

## Multilingual lexical density · observed

The [five-passage test](ranking/lexical_tests.blood) checks the unchanged
ranker from `69b503d` against expectations derived independently with
Fibril. For `café οδος пруд 東京 café`, the repeated word counts once.
Scores are p1 4, p2 3, p3 2 and p4 2. The unaccented `cafe` and longer
word `東京駅` give p5 no match. With p1 excluded and two slots, p2 and
p3 win even in reverse input order. Restoring the full input restores the
original hits. Native and VM checks passed.

The [scaling lab](lab/scaling.blood) repeats those five endings over
32,768 passages. Each prefix has 36 words and 300 bytes. Only the prefix
changes, from ASCII to Greek, Cyrillic and Japanese. Both modes check the
same five winners at score four. A smaller test compares all hits and
passage lengths across modes.

On beefmarchy CPU 8 with Blood 0.0.26 `9278c48e`, run
`blood bench -k density_sparse --samples 11 --min-ms 25 --warmup-ms 30`
in the disposable scaling package, alternating suffixes in sparse, dense,
dense, sparse order. Search medians were 33.12, 84.24, 71.20 and 30.47 ms
respectively. Peak benchmark RSS was 17.7 MiB. The `sparse` and `dense`
main modes each counted 16,988,720 cumulative allocated bytes per search.

Five-run release profiles with `--heap-live` include construction and one
search. Sparse and dense used about 618 million and 1,487 million instructions
respectively. Both peaked at 15.2 MiB tracked live heap and 17.6 MiB RSS,
with zero tracked live bytes at exit. Host load varied and Blood warned
about Clang 23.1.5 loop vectorization at release optimization levels.
These samples justify investigating scan cost. They establish neither a
specific bottleneck nor a general multilingual slowdown.

### Where the extra instructions go · sampled

With the same inputs, host, CPU, compiler and warning as above, the
[stage probes](lab/scaling.blood) call the private helpers from
[the unchanged ranker](ranking/lib.blood) at `7d5896c`. Run
`blood profile avidity.main --release --runs 5 --heap-live -- dense fold`
with each density and stage below. Each row includes the preceding work.
The build probe consumes passage lengths, fold consumes folded lengths and
first bytes, and words also sums every token length. The only complete
matches end on the last word, so the scanner covers the same text.

| Cumulative stage | Sparse, million instructions | Dense, million instructions | Extra, millions |
| --- | ---: | ---: | ---: |
| build | 40.60 | 40.60 | 0 |
| fold | 292.41 | 849.06 | 556.65 |
| words | 553.57 | ~1,423 | ~869 |
| Full search from the previous profiles | 617.82 | ~1,487 | ~869 |

About 64% of the additional instructions appear in `fold_terms` and
36% in the second pass through `next_word`. The difference is already
visible before query lookup and sorting. In a disposable negative control
only, replacing `out.push_char(std.text.fold_char(decoded.c))` with
`out.push_char(decoded.c)` reduced the fold totals to 274.12 and 526.42
million. That change removed about 304 million of the extra instructions
and broke the expected hit count (10 instead of 20). The remaining
252 million in the fold gap include decoding and writing the scalars.

The probes measure whole processes with different observable outputs.
Subtraction estimates the cost of stages, including compiler effects.
Line sampling was unavailable because the host lacked perf. No production
code changed. Any future optimization must retain case folding, the scoped
tie order and the caller's original excerpt positions.

### Fibril scope change after the integer sort cleanup · observed

Blood 0.0.26 `9278c48e` ran the same disposable MemFs test against
[Fibril b785d98](https://github.com/phren0logy/blood-fibril/tree/b785d981c4c8328d83a486d8376655d16d6a34eb)
with Avidity `5418991` and `8b215b7`. Both frozen fetches verified 27
dependencies. The second export changed both Avidity references (fibril
and online) and only Avidity's lock entry.

Using Fibril's two-file `notes_catalogue()`, grant a.md and b.md in order.
Put `CAFÉ ΟΔΟΣ ПРУД 東京` and `K 東京 «CAFÉ» Ⱥ` in a.md separated by
two line feeds, and `ẞ ПРУД ΟΔΟΣ` in b.md. Only b.md has the home tag.
Both revisions gave the following results for `café οδος пруд 東京 café`.

- [Browser lookup](https://github.com/phren0logy/blood-fibril/blob/b785d981c4c8328d83a486d8376655d16d6a34eb/fibril/browse.blood#L59)
  opened a.md at [0..30] and [32..55], then b.md at [0..21].
- The [CLI page](https://github.com/phren0logy/blood-fibril/blob/b785d981c4c8328d83a486d8376655d16d6a34eb/fibril/picker.blood#L63)
  with two visible hits kept the second a.md excerpt, announced the tie
  and held p3 at score two for expansion. Row three could not be opened.
- In the same search state, lookup with `#home` followed by the query
  returned only file #1 at score two. Row one opened b.md at [0..21].
  Rows two and three were unavailable and the expansion was cleared.

The [library regression](ranking/lexical_tests.blood) covers the ordering
rule. This caller check exercised the browser and CLI page functions in
memory. Desktop lookup asks for all hits. No window rendering was tested.
