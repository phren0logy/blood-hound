# Hound tags verification ledger

## Typed and JSON editor requests

**Observed** with Blood 0.0.30 (`b47e811c`) and [editor](tags/editor.blood)
blob `0258c7f7`. The [editor tests](tags/editor_tests.blood) compare the saved
bytes after registration, creation and removal through both interfaces.
They check missing drafts and stale edits. Simulated disk interruptions
distinguish a failed write from a published edit that needs a fresh read.
These checks cover local catalogue operations only.

## Choosing a semantic rank for local answers

**Observed** on the change based on `8aa3838` with Blood 0.0.29
(`60aab0c7`). The [worker fixture](lab/worker/fixture_tests.blood) parses
the search arguments and supplies fixed vectors to checked delivery.
For `#garden watering`, scores 1, −1, −1 yield one passage by default.
With `--depth 2` and 64 bytes, all three appear with ranks 1, 2, 2 at
ranges [0, 9), [11, 22) and [24, 39). Keeping the old cutoff failed
the assertion for the second passage. With nine bytes, both alternatives
appear as omissions with citations. An ungranted tagged file stays out.
For `#garden hose`, the second passage remains a word match at depth 1.

All 18 native worker and [answer tests](tags/answers_tests.blood) passed.
Invalid depth arguments gave usage and empty stdout. Valid depth with
no cached model returned 3 and empty stdout. These checks use invented
notes and establish no model quality or speed result.

On the correction based on `1e52348` with the same compiler, a granted
file named `--depth=fern.md` exposed a parser regression. The word search
returned usage (2) before the correction. It now shows the matching
paragraph. With the same grant, `answers --depth 2` reaches the empty
model cache (3). The 18 native tests passed again.

## Returning from a tag link after a model search

**Observed** on the change based on `3463133` with Blood 0.0.29
(`60aab0c7`). The [picker tests](picker/link_tests.blood) grant a note
containing `swim`, a blank line and `pool`. For `#home swim`, a fixed
reply ranks `pool` first. After following `#urgent` and going back,
word search lists only `swim`. Before the fix, Enter opened `swim`
at byte range `[0, 4)` in place of `pool` at `[6, 10)`. Now the picker reports
the missing row and Enter opens nothing until the reader selects
`swim`. The request count stays at one.

With two notes sharing a heading, Back finds the original passage
even when its title, rank and position change. Requiring an unchanged
title made that check fail. Editing the note while away drops its grant.
The other note remains searchable. The [desktop](desktop/preview_tests.blood),
[terminal](console/console_tests.blood) and [touch](mobile/touch_tests.blood)
checks failed against the old views and passed with the selection
controls updated. The four test files passed 50 native tests.
These checks use invented data and simulated input. The phone test
supplies the return location directly. No physical device, model or
online service was used.

## Read-only tag prefix suggestions

**Observed** on the change based on `aead048` with Blood 0.0.29
(`60aab0c7`). In the [shared picker check](picker/link_tests.blood),
an invented catalogue holds `orchard/plum` (alias `violet`), `violin`
(alias `viola`) and `orchardist`, with no open notes. Typing `#vio`
leaves results empty until submitted. Submitting `#vio` offers
`#orchard/plum · alias violet` and `#violin` once each in canonical
order, with `suggestions` set, zero passages and carry disabled.
Explicitly opening `#orchard/plum` shows only its assigned reference,
and Escape returns to `#vio` at the chosen suggestion. `#orchard`
retains only `orchard/plum` without including `orchardist`. With file
grants open, `#violet lantern` returns one passage while `#vio lantern`
returns zero rows, zero passages and refuses `prepare`. Changing the
catalogue before opening a suggestion refuses stale results and leaves
`#vio` in the query field; searching again lists the updated suggestions.
The read-only steps leave `catalogue.fibril` byte-identical.

The [browse lookup check](tags/browse_tests.blood) also covers
unassigned exact names, aliases and whole-segment scopes (`#orchard`)
staying strict while `#vio` still discovers unassigned tags, and
`lookup_tag` keeping an imported `"sea pier"` tag separate from a
`"pier"` passage granted only under `"sea"`. In the [picker check](picker/link_tests.blood),
opening imported `"sea pier"` from `#se` suggestions (or following its
tag link, retrying Enter or requesting a model search) preserves exact
`"sea pier"` scope and never discloses `"sea"`'s `"pier"` passage, while
typing `#sea pier` directly still searches `"pier"` under `#sea` and
existing stores open unchanged. The [desktop](desktop/preview_tests.blood),
[carry](desktop/carry_tests.blood), [terminal](console/console_tests.blood)
and [phone touch](mobile/touch_tests.blood) checks cover distinct
suggestion headings and status lines, `OPEN`/`Open` availability on both
suggestions and nonempty tag-file listings across layouts, hidden-control
and terminal escape rendering in matched aliases, and return navigation.
Planting duplicate alias rows, reparsing `"#sea pier"` in `lookup_tag` or
model preparation, omitting `Open`/`OPEN` on suggestions or file listings,
or skipping the pre-open catalogue recheck each made the corresponding
native test fail by assertion.

Focused checks (81 native tests across `tags`, `picker`, `desktop`,
`console` and `mobile`), `blood check`, `blood lint` and clean-clone
gates passed on Blood 0.0.29 (`60aab0c7`) across all 276 `tags/` tests.
Prefix suggestions match case-sensitive beginnings on tag-only `#prefix`
submissions only; substring matching, `#prefix words` expansion and a
separate removable scope filter are not included. Phone checks use
synthetic touch events in memory and establish no physical device claim.

## Retry a search with omissions

**Observed** on the change based on `61b9e97` with Blood 0.0.29
(`60aab0c7`). The [three-passage worker test](lab/worker/fixture_tests.blood)
shows the 18-byte passage at a budget of 20. Retrying with 31 shows
only the 28-byte passage. At 58 bytes the 13-byte passage is still
omitted. All three fit at 59 with the same inputs, permissions, ranks
and cutoff. Passing one extra byte to word search made the new test fail.
The [open checks](lab/worker/open_tests.blood) still cover reading one
omission with a fresh grant and refusing a stale citation before output.
This fixture uses word search and evidence from the shared byte selection
rule. It covers the ranked occurrences within that search.

## Word matches beyond a model request

**Observed** on the change based on `7f5c150` with Blood 0.0.29
(`60aab0c7`). The original `local-search words` exited 5 for both
invented notes. With the same 13-byte question and a six-byte budget,
the new binary returned “Café.” from paragraph nine at `[52..58]` and
from paragraph two at `[4098..4104]` after 4,096 bytes of unrelated
text and a blank line. A granted file outside the tag also contained
the word and stayed out. At five bytes the ninth match kept its citation
and omitted the whole paragraph. A short example with a tie and one
omission matched the original output byte for byte in all three citation
modes. A 4,096-byte question passed and one more byte left stdout empty.

With an empty model cache, both oversized `answers` requests exited 5
with empty stdout. The short one reached model loading and exited 3.
The [worker test](lab/worker/fixture_tests.blood) caught allowing a ninth
passage into the model request. The [access test](tags/answers_tests.blood)
withheld results after a change to another paragraph and withheld an
omission after revocation. Skipping the final check failed that test.

A fresh clone passed 15 focused native tests and the tags workflow
with 267 tests, seeded VM checks, builds and process drills. No model
ran. These examples do not bound memory use for large result sets.
The text budget excludes citations and other source details.

## Selecting a shown match for Gather

**Observed** on the change based on `3422381` with Blood 0.0.29
(`60aab0c7`). At 22 bytes, the [pool search](lab/README.md#preview-a-handoff)
showed the hours and omitted the towel paragraph. Default and
`--citations` output each matched the earlier binary byte for byte.
`--all-citations` added the reference for the hours. Gather accepted that
reference alone and both references in reverse order. Changing only the
towel sentence made both previews exit 5 with empty stdout.

The [worker test](lab/worker/gather_tests.blood) failed when the shown
match lost its citation. A fresh clone passed 12 native worker tests and
the tags workflow with 265 tests. The process checks used `words` only.
`answers` shares the renderer. No model ran in the pool example.

## Previewing selected references

**Observed** on the change based on `dd91cfe` with Blood 0.0.29
(`60aab0c7`). The [worker check](lab/worker/gather_tests.blood) selects
two of three paragraphs in reverse order. Only their citations and
heading paths appear alongside the caller's plan. Eight selections and
65,536 input bytes passed together. Nine selections or one extra byte
failed. The checks caught skipping a refused reference and returning
an empty heading list after [revocation](tags/answers_tests.blood).

The [pool example](lab/README.md#preview-a-handoff) ran with the built
commands. The preview left the catalogue and notes byte-identical.
Withholding the selected file or changing a different paragraph gave
exit 5, identical diagnostics and zero bytes on stdout. The reader assumes
a trusted directory and the same local catalogue and collection. A
successful check cannot protect a saved preview against later changes.

In a fresh clone, 13 focused native tests and the tags workflow passed
with 265 tests, seeded VM checks, builds and process drills. The workflow
still reports advice about adjacent string parameters in `sent_file`.

## Reading the headings above a cited paragraph

**Observed** on the change based on `d769f60` with Blood 0.0.29
(`60aab0c7`). The [garden check](lab/worker/open_tests.blood) uses
identical text under two “Water” headings with CRLF line endings. At
zero text bytes, both citations remain available. The original and
updated commands produced byte-identical search and default open output
on this example. With `--headings`, the paths distinguish “East bed”
at `[39..48]` from “West bed” at `[75..84]`.

Changing just “West” to “Rear” gave status 5 and empty stdout. The
[reader checks](tags/markdown_tests.blood) cover unheaded text, skipped
levels and a new top-level heading. Keeping a closed branch, ignoring the
original digest or returning a result after [revocation](tags/answers_tests.blood)
failed the checks. Titles can repeat even along the entire path.

## Opening one cited omission

**Observed** on the change based on `b814ada` with Blood 0.0.29
(`60aab0c7`). The [worker check](lab/worker/open_tests.blood) opens only
the second of two paragraphs with the same heading, preserving UTF-8 and
CRLF. A different handle or filename fails even for identical bytes.
The [library check](tags/answers_tests.blood) opens a meaning-only
omission without losing the earlier preview. Revocation, an edit and tag
removal prevent disclosure. The checks failed when we skipped refresh,
ignored the end offset, accepted a newer digest or bypassed tag membership.

The tags workflow passed 259 tests in a clean copy. Both worker entry
points built. The worker test constructs a row using the original fields
and checks that `--citations` adds only the requested JSON line. It
caught a fabricated citation for a row without a tagged source.
In the [pool example](lab/README.md#search-a-tag-and-read-a-passage),
21 bytes left out a 22-byte paragraph. A fresh single-file grant returned
that paragraph. The catalogue and both notes stayed byte-identical.
An extra file argument and a later edit outside the range gave empty
stdout and statuses 2 and 5 respectively. The caller supplies the store,
collection and permission. This trial establishes no external authority
or authenticated search history.

## Citations for passages outside the text budget

**Observed** on the change based on `d2df76b` with Blood 0.0.29
(`60aab0c7`). The [ferry check](lab/worker/fixture_tests.blood) uses
two permitted notes. Budgets of 0, 12 and 38 bytes show zero, one and
two passage bodies while retaining both source links. An unmatched
query gives a separate result. The [callback check](tags/answers_tests.blood)
covers supplied vectors, two ranges under one heading and refusal after
an edit or revocation. Deliberately citing the first range for a skipped
passage or treating zero space as a miss failed the checks. These examples
do not measure search quality or detect contradictions.

## Blood 0.0.29 · observed

On Linux at `fcda72a` with the upgraded pin and lock, Blood 0.0.29
(`60aab0c7`) passed 254 tests in the [workflow](workflow/main.blood),
the VM catalogue histories (seeds 42–49) and the borrowed vector pool
check. Both terminal programs built and the recovery drills passed.
The separate revision proof remains open for this compiler.

## Word search without model files

**Observed** on the change based on `2e6bf1b`, Blood 0.0.27 `b574eb11`.
With an empty home directory, the [example](lab/README.md#search-a-tag-and-read-a-passage)
returned only the tagged pool passage at 22 bytes and withheld it at 21.
The catalogue and notes retained their digests. The [worker regression](lab/worker/fixture_tests.blood)
checks that a missing model gives status 3, an explicit suggestion and
empty stdout before the caller chooses `words`. With the cached model,
`answers` produced byte-identical output to the previous binary for this
one swim query. This comparison covers one example only.

## Tagged CPU answers

**Observed** on the change based on `ff7dff3`, Blood 0.0.27 `b574eb11`,
four threads and the cached model revision `7bba8e7cf2075dec747fa8557f41eb90e70361ed`.
In the [disposable example](lab/README.md#search-a-tag-and-read-a-passage),
word search for `swim` under `trip` found no passage. CPU search returned
the pool passage at `visit.md [8..30]` with a matching file digest.
A 21-byte budget withheld it. A separate run with a longer permitted note
and the tag removed during the search returned status 5 and zero stdout
bytes. The [native check](tags/answers_tests.blood) covers revocation
and whole-file edits without model files. These observations establish
neither general relevance nor numerical parity with another encoder.

## Package rename

The [compatibility test](tags/share_tests.blood) reads fixed bytes produced
by the CLI at `561c685`. It checks the review code, unchanged catalogue
before approval and byte-for-byte tag export after reopening. Changing
the journal identifier made the review fail. The evidence below predates
the rename and uses the original Fibril names.

## Standalone verification

Evidence recorded on the working tree based on `90baa57` with the accompanying
source and dependency lock. Re-run on the checked-out revision before relying
on these results.

Run `blood run workflow.main -- verify` from the workspace root with the pinned
Blood release. Versions named below are the ones each result ran on. The
workflow checks locked dependencies, runs uncached tests and lint,
builds the executable and exercises it across child processes. The models call
Fibril directly. All fixtures are invented. Review these claims whenever a
transition, assumption, toolchain or expected count changes.

## Proved within finite domains

Each model checks its invariant during exploration. The tests require a
`Proved` verdict, exhaustion and exact state and edge counts. States are
ordered histories, including the empty history. Counts measure histories,
even when different histories reach equivalent catalogues.

| Invariant and executable evidence | Domain and assumptions | States / edges |
| --- | --- | --- |
| [Two-peer publication](tags/peer_recovery_tests.blood) preserves both local edits and selected memberships without copying private bindings or tags. Duplicate delivery leaves the reopened catalogue unchanged. | Two distinct writers freeze one draft and one assignment each. Either receiver goes first. Each direction fails before rename or at directory flush in MemFs, then reopens, edits locally, retries and delivers a duplicate. Each direction runs at most once as a complete sequence. | 13 / 12 |
| [Merge orders](tags/tags_tests.blood) resolve all three IDs to the expected live names and survivors without duplicate membership, including after restart. | Three base tags, two objects, simultaneous A→B, B→C, C→A and one assignment through A. All ordered subsets compared with a hand-written outcome table. | 65 / 64 |
| [Store codec](tags/store_tests.blood) preserves membership, writer, object identity and revision. | One reference and tag, all sequences of up to four adds, removals and in-memory encode/decode restarts. No host I/O in this model. | 121 / 120 |
| [Catalogue edits](tags/catalogue_tests.blood) preserve unique membership. Only changed assignments advance the revision and log length. Repeated, stale and cancelled edits preserve state. | One created object, two tags, all sequences of zero through four actions. Actions are add or remove either tag, a stale assignment and a cancelled preview. Two independent flags and a counter specify expected results. | 1,555 / 1,554 |
| [Selected delivery](tags/exchange_tests.blood) exposes a match exactly when its create, tag and assignment have arrived without the removal. An alias also needs its declaration. Immediate retries preserve the whole catalogue. | One writer, one receiver, one create, tag, assignment, alias and removal. All ordered subsets, including 120 complete orders. Each selected entry travels alone and is immediately retried. | 326 / 325 |
| [Concurrent delivery](tags/exchange_tests.blood) produces the expected canonical and alias membership and revision for each delivered subset. | Two writers share a fixed create and assignment. Writer 10 adds an alias then removes. Writer 20 removes then reassigns. A third replica receives every ordered subset. The higher writer wins a tick tie. | 65 / 64 |
| [Delayed evidence](tags/scope_tests.blood) can display and preview only after a history consisting entirely of retries. Fresh scope requires both grant and membership. | One pending tagged request, a fixed peer removal and all histories of up to three retries, removals, revocations, cancellations or superseding searches. | 156 / 155 |
| [Tag edits cannot grant access](tags/scope_tests.blood). No text or location enters an unrestricted, canonical or alias request. | Two initial states (never granted and revoked), up to three assignments, removals or aliases on a fixed catalogue. | 80 / 78 |
| [Replaced draft](tags/replacement_tests.blood) becomes searchable only after a new grant. An unrelated approved note keeps its grant and is returned after at most one stale refusal. Catalogue and approved note stay unchanged. | One draft and one approved note, both granted, on a simulated filesystem. All sequences of up to four in-place edits, swaps, removals, hard links, unlinks, searches or grants, then two searches. | 4681 / 4680 |

These claims assume distinct, honest writers, valid immutable operations and
an in-memory catalogue or simulated filesystem. The publication negative
control writes the stale candidate and observes the missing local tag at
revision 5 instead of 6. These checks do not cover arbitrary schedules, malformed
peers, persistent recovery or liveness. The catalogue negative control
drops removals and requires a violation. A three-state cutoff must report
`Bounded` without exhaustion. The minimal lost-removal example is `aA`.

## Sampled evidence

The [seeded catalogue test](tags/catalogue_tests.blood) runs 12 commands per
history. The verification workflow explicitly runs VM seeds 42 through 49
in addition to the normal test suite. Reproduce a case with
`blood test -k "seeded catalogue histories" --engine vm --seed 42`.

The [longer histories](tags/histories_tests.blood) make 16 catalogue edits and 12 scope
events per case. The normal suite runs a few. `blood run workflow.main -- campaign` runs 512
from seed 42. All passed on Blood 0.0.27. This samples generated input and says nothing about
every longer history. With the lost-removal fault switched on, the test fails and prints a
token. The token repeats the failure, and passes once the fault is off. See
[how to use it](README.md#verification).

## Observed behavior

- [Scoped search](tags/search_tests.blood) checks a filtered-out ID,
  malformed batches, reused IDs in both arrival orders, stale edits, peer
  removal and safe fallback for a saved draft. The [Markdown tests](tags/markdown_tests.blood)
  cover SHA-256, UTF-8 offsets, changed files, lifecycle and static link
  exclusions. No claim covers hostile path races or general Markdown parsing.
- [Reviewed exports](tags/exchange_tests.blood) preserve the approved
  bytes across same-length log replacement and retries. Selecting a lone
  assignment never implicitly exports its prerequisite or a source binding.
- [Lexical ranking](tags/ranker.blood) uses published Avidity revision
  `92f407c6b0ffe63fc4671b3097654d5c1caf0dd5`. The normal workflow covers
  the kitchen trial, literal lexical fixtures and remote removal with the
  real API. Scripted replies exercise failures independently.

- [Named catalogue regressions](tags/catalogue_tests.blood) cover account
  isolation, path validation, aliases, unavailable targets and stale previews.
- [Exchange regressions](tags/exchange_tests.blood) cover selected metadata,
  absent bindings, collision rejection, canonical precedence and stale edits.
  Two copies of writer 7 collapse different drafts at `7:2` into a retry.
  Reopening a fresh writer after selected delivery preserves both `7:2`
  and `8:2`. Automatic fork detection and repair remain unsupported.
  Tag names can themselves disclose information. No live transport is enabled.
- [Picker regressions](tags/picker_tests.blood) exercise literal dash
  scope, empty states, both cancellation commands, malformed searches,
  UTF-8 excerpt bounds and isolated revocation with two approved notes.
  These tests exercise commands, not graphical focus or keyboard delivery.
- [Editor tests](tags/editor_tests.blood) check exact alias lookup after
  removing the last assignment, typo rejection, scoped draft identity,
  rejected input, retired tags and omission of local bindings after reopen.
  The [process drill](workflow/editor.blood) discards successful replies,
  retries registration and a committed edit, checks the stale response
  and reads back exact metadata. Recovery also checks a busy API call.
  This exercises Fibril independently of any editor's save implementation.
- [CLI process check](workflow/main.blood) confirms a final line without a
  newline is submitted at EOF and a second process starts empty. This checks
  ordinary exit in memory-only mode.
- [Recovery drill](workflow/recovery.blood) starts real processes in a
  temporary directory. It refuses reinitialization, allows API reads and
  registration alongside an idle picker, rejects a stale second writer
  and pending confirmation, checks busy under a real lock,
  kills a session after confirmed writes and a pending removal, reopens it,
  rejects a stale edit, reopens a renamed and merged tag through both
  previous names and checks that damaged data is left untouched.
  [Store tests](tags/store_tests.blood) inject pre-rename and post-rename
  faults, check local numbering with late prerequisites, and demonstrate
  that pending edits and granted passages are absent after restart.
  These checks do not prove power-loss safety, external rollback handling
  or recovery from corruption.

## Revision rule — proved by Blood Oath

On 2026-12-30 at 9361523, [the Oath workflow](workflow/oath.blood) proved
and replayed the [revision equality rule](tags/revision.blood) for every pair
of 32-bit revisions, with none excluded and no added axioms. It used Blood Oath
0.7.5 on Linux x86-64 (beefmarchy), with embedded Blood 0.0.27 at `635fdfc`,
the commit of the 0.0.27 release, BIR v33 and model `oath-bir-v4`. The first proof, on
71d2b10, used Oath 0.7.4 and Blood 0.0.26.
[Catalogue edits](tags/catalogue.blood) and the
[editor service](tags/editor.blood) both call this function.

Reproduce it with `blood run workflow.main -- oath`. The run fails unless Oath
embeds the version that `blood --version` reports. With the comparison inverted in
a temporary copy, Oath reports `REFUTED` with an ensures violation at (0, 0),
and refuses the original certificate for that copy.

**Limits.** This covers one comparison. It does not show that every edit makes
the check, that revisions advance correctly, or that saving, replication or
search are correct. The proof is about Blood's compiled intermediate code and
not the machine code Clang produces. Oath is experimental software and is
trusted here together with its embedded compiler.

Oath's embedded compiler (`#9c5f3ea9`) and the installed one (`#b574eb11`) are
different builds of the same release. The proof covers what Oath's copy
produced. Blood does not report its BIR version, so the workflow compares the
release version only.

## Desktop and retrieval evidence

The [private seat drill](workflow/seat.blood) exercised three cold picker
windows on Linux with Blood 0.0.26, headless Sway, pixman, Mesa lavapipe,
wgpu-native 29.0.1.1, Foot and a persistent wtype keyboard. See the
[commands](docs/picker.md#linux-process-checks). A missing swaybg
produced a wallpaper warning. No click was used. Ctrl+K, kitchen and Down twice
then Escape left revision 5 unchanged. One unrelated rename during a focus
switch caused one stale rejection in one attempt at revision 6. Foot
received input while away and after close. Enter on a fresh selection
attached kitchen/b at revision 7. This is observed behavior on one setup.
Seven more launches check no matches, repeated Enter on an exact alias
before selection and after editing a selection, choosing that alias over a
prefix, retaining a highlighted tag across edits and both page shortcuts.
Hiding and revealing the picker between café and /Δ selected café/Δ.
The trial checks the saved tag list and revision after every close.

On `8a5b169`, typing café/Δ and Return with the first virtual keyboard
connected after map attached afé/Δ in 2 of 10 fresh sessions. The new
`hotplug` drill checks two independent stores per pair. Without Ctrl+K,
café/Δ, Down, repeated Return and Escape must leave revision 5 unchanged.
With immediate Ctrl+K, café/Δ, Down, Return and Escape, only cancellation
at revision 5 or exactly café/Δ at revision 6 is acceptable. Ten pairs
passed. The final SDK build cancelled all ten without activation. With
activation it wrote the correct tag six times and cancelled four times.
This samples initial keyboard arrival. It cannot recover
lost text or establish behavior after disconnection mid-query, with physical
keyboards or other compositors.

**Enter during IME preedit.** On `b41b078`, Return attached cafe at
revision 5 while かな was still marked. The Wayland client trace confirmed
preedit and done before Return. Run `blood test -k 'IME preedit'` for
the chooser state regression. The separate process check used a disposable
adaptation of Marrow `a141f71` (`desktop/ime_tests.blood`) with its optional
text-input-v3 SDK mounted privately. The fixture stays in Marrow.

For each case, register a draft and seed cafe and cafe仮名 on a different
object. Bind the input method before opening the picker. Type Ctrl+K,
cafe, Down. Track input-method done events as the caret moves. Send かな
as preedit, then Return, Down and two Returns. Cancel with empty preedit
or commit 仮名, then press Return twice. Both readbacks in each case showed
an untagged draft at revision 4. Only a fresh Down and Return wrote a tag,
cafe after cancellation and cafe仮名 after commit at revision 5. This is
observed on private Sway with a protocol client, without a physical IME.

**Phase two desktop evidence.** Run `blood test -k desktop` and the desktop
workflow above. [Read-only lookup tests](tags/browse_tests.blood) check
denied access to drafts, three empty states, aliases, revocation, source
replacement, seven tied passages and a reviewed Circulation removal before
preview. Private Sway drove an empty search and a scoped preview, checked
the number of Escape presses to close, silent exit, byte-identical store
and return of keyboard input to Foot. Lexical ranking is synchronous on
submission. See [catalogue size timings](#catalogue-size-timings--observed).
See [long names](#long-names-in-the-picker--sampled-headless) for wrapped rows.

With this build, Marrow `73efb21` and its optional SDK,
`blood test -k 'picker composition disarms' --show-output` passed ten
cancellations and ten commits at serial 6 with unchanged revision 4 before
reselection. A deliberately stale serial failed the unchanged-state check
at revision 5 without any preedit in the picker trace. This explains a
possible fixture race. The original burst failure remains inconclusive.
Ten local hotplug pairs passed. The separate Strix retry failure at
revision 5 lacks a direct tag readback. It is now
[likely explained](#strix-retry-failure-on-90baa57--likely-explained) and fixed.

The earlier integrated trial ran in a disposable snapshot of Marrow's in-progress
desktop changes based on `7f715060c370f1ca61f649ca1f18ad4c0acfff5d`.
Use its updated Ctrl+K trial. With the two Fibril binaries
on absolute paths in `MARROW_FIBRIL` and `MARROW_PICKER`, run
`BLOOD_NO_VERDICT_CACHE=1 blood test -k 'private editor launches Fibril' --show-output`
there under the same renderer setup. Single and rapid repeated input
exercised local save, Escape, retry, external rename, stale selection,
retry and attachment. Both profiles ended with one unchanged Inbox draft
and catalogue revision 6. Foot received keyboard input after the editor closed.
After kitchen/a became revised, its alias still matched kitchen but sorted
after kitchen/b. Repeating the same row offset failed the saved-tag check.
Typing kitchen/b and selecting it with Down passed both runs. Ten integrated
keyboard replacement cases also checked cancellation or the intended tag,
retrying cancellations with a keyboard already present.

The [picker tests](tags/picker_tests.blood) use the pinned lexical library
with invented fixtures from Avidity. The cabinet example exposes a tie at
one. The seven tied Q46 rows in their original relative order recover the
lockers passage at six after expanding five. The museum price question
matches text that does not supply a price. None establishes semantic relevance.
The [editor regressions](tags/editor_tests.blood) check membership after
lost replies, undo, unrelated edits, rename and merge. [Storage tests](tags/store_tests.blood)
reopen an independently provisioned writer with reviewed metadata and no
private bindings. They assume distinct reserved writer IDs.

The [trusted approval experiment](tags/peer_recovery_tests.blood) persists
only endpoint writer IDs, ordered operation IDs and reviewed content digests
in MemFs. After a lost reply and intervening edits, both stores reopen.
Full approved replay adds zero operations to the up-to-date peer and both
operations to a simulated rollback. Rebuilding takes only the destination
identity. It rejects a changed sender, destination, order, substitution,
missing history or digest mismatch. This assumes a trusted current approval
and independently verified endpoint identity. It supplies neither live
transport nor an authorization or rollback detection service.

The [festival CLI drill](workflow/festival.blood) uses 25 invented documents
in R01 through R25 order and Q5 from Avidity 71e9a10. The baseline displayed
10, 20 and 23 passages. The current check requires every row in order, 10,
10 and 3 new passages, tied cutoffs twice, the winds passage at 23 and
exhaustion. This checks display behavior, not scoring cost or relevance.

The private seat drill also sends Enter before selecting, sends two rapid
Enter presses on the success path and checks the original draft through the
metadata API. It requires closed stdin, exact status replies, empty stderr,
one revision change on success and no extra input at the prior window.

The [reranking tests](tags/rerank_tests.blood) check promotion from
lexical rank three to one, four candidates shown in two pages, a narrower
pool, excluded material, ties, incompatible spaces, signed scores and
stale evidence. The three MemFs tests require native execution. The separate
borrowed-vector test runs on both native and VM. The executable drill checks
the first and last result and an unchanged empty session. The vectors are
invented. These observations give no estimate of retrieval quality.

### Local approval after receipt

On the tree based on `41ee2a4`, the [received snapshot drill](workflow/received.blood)
accepted only the single invented Inbox snapshot. At that revision run
`blood run workflow.main -- received ABSOLUTE_FIXTURE_PATH` after building
the CLI. The test stages the received body as a disposable Markdown copy,
alongside a withheld note with the same search term. The CLI reports zero
passages before approval, one after granting the copy and zero after
revocation. Preview is then unavailable. The routine verification workflow
also rejects a changed body. This tests local admission independently of
transport. It grants no source access to a draft reference.

### Optional CPU scope

Based on `26be6d7` with Blood 0.0.26, the [isolated trial](lab/README.md)
passed against the pinned Avidity and Affinity builds. Of 12 invented notes,
three had the travel tag. Two had local grants and reached the worker.
The worker refused any payload other than the expected pair and the fixed
luggage question. Its lexical result was empty. After the load signal a
separate lexical query found the luggage note while the child was still
running. The first child was aborted. The second ranked the luggage note
first. Revoked and superseded copies discarded the delayed response and the
newer lexical preview remained available. The default suite also rejects
an out-of-scope hit. This is one ASCII fixture, with no latency, quality,
general Unicode or external-runtime equivalence claim.

### Five-project pond acceptance

Blood 0.0.26 on beefmarchy, based on Fibril `47d9b8e` with the accompanying
[optional trial](lab/README.md#received-pond-acceptance). Circulation
`31f368d` reported delivery of Marrow `8bd5dc6`'s invented export from Strix
to beefmarchy over Tailscale in run `pond-dec28-31f`. Fibril read the
recovered hub stdout, verified the exact 145-byte envelope and matched
the sender's SHA-256
`20e8dd096a23207e431bdb9336ed7ddb22638def149c2f3e2750d38b8c13f3f4`.
The envelope carried destination, account, draft ID 1, revision 0 and
the flagged note with body `pond` and tag `lake`. No local grant travelled.

The local catalogue at revision 8 had four file references tagged
`places`. With no grants, zero passages were eligible. A denied approval
control stopped at the approval assertion before starting the worker.
On explicit approval Fibril sent only “Where do the ducks swim?” and
`p1 garage`, `p2 pond`, `p3 orchard`. The fourth file remained withheld.
The lexical call returned zero hits. The separately requested CPU run
used Avidity `ba49a06`'s fixture, Avidity library `bd86cf8` and Affinity
`1678ff1`. One inference batch produced the following order.

| ID | Signed MaxSim | Authorized display |
| --- | ---: | --- |
| p2 | 5.400322439639397 | pond |
| p1 | 5.283884054536444 | garage |
| p3 | 5.279992089243265 | orchard |

After the worker's load signal and before reading the reply, the parent
revoked a copy of the session. Its display returned `discarded` with the
cursor still at zero. The authorized session rechecked sources and showed
all three in the same order. The display here is the Blood result formatter.
This one ASCII question establishes neither general relevance nor desktop
readiness. The separate keyboard replacement hold remains in effect.

Avidity independently checked the recorded scores and zero lexical hits
with native and VM tests. Counting higher scores for each input reproduced
the same order without another inference run.

### Mac export with local retrieval on Strix

Circulation reported a separate Tailscale delivery, `pond-mac-strix-01`.
Mac peer 2 exported one selected invented Inbox draft using Marrow
`8bd5dc67c785d977f6e76b4b2b78b6290ea893fd`. Both hosts used Circulation
`31f368d5d0e17bca25e40cbcc6862422d9e38b2a`. Strix disconnected before
acknowledgement and reopened in a fresh worker. The Mac rejected the stale
reply and retained its private edit. Duplicate delivery left state unchanged.

The Strix worker confirmed hostname `strix` and ran exactly one native
[delivered pond test](lab/README.md#received-pond-acceptance) at Fibril
`3f06a614f6b90bf40fb6247ecd2d2d297a55fec3`, Blood 0.0.26 (`9278c48e`),
using the same model and library pins as the earlier trial. The original
recovered stdout matched the Mac export before and after the test at
145 bytes, SHA-256
`20e8dd096a23207e431bdb9336ed7ddb22638def149c2f3e2750d38b8c13f3f4`.
No earlier receipt was substituted. The worker reported the Clang 23.1.5
loop-vectorization warning.

At local revision 8 there were zero candidates before approval. Only the
three authorized passages entered inference. Lexical search had zero hits.
Raw order and authorized display were identical, p2 pond 5.400322439639397,
p1 garage 5.283884054536444, p3 orchard 5.279992089243265. The fourth
record stayed withheld. Revocation after load discarded the response at
cursor zero. The authorized cursor reached three. This is one additional
host observation on the same content, with no new relevance example.

### Picker diagnostics

A disposable build of `90baa57` on beefmarchy included the
[confirmation probe](lab/README.md#picker-confirmation-probe). The private
Sway desktop workflow checked unchanged replies and focus return. After
cancellation, one stale confirmation and one successful retry, the trace
matched exactly two rows. Both identified query kitchen and kitchen/b
by the same stable tag ID, with displayed revisions 5 and 6 respectively.
On 9675285 the stale row names kitchen/a instead, because losing focus now
clears the choice. The [saved check](lab/README.md#picker-confirmation-probe)
expects that. It passed in the full private desktop trial, and the same trial
failed with the old expected row. This verifies instrumentation only. It did not explain the earlier Strix
failure. See the [later reproduction](#strix-retry-failure-on-90baa57--likely-explained).

## Weftbook reader on fdfa5f3 plus this change

Blood 0.0.26, `blood test -k Weftbook`. Two simulated roots in MemFs
hold the same invented decision, source and pending proposal. The test
compares original bytes, checks an unfamiliar property, a scoped-out link,
two Quote headings (one empty), Price at byte 22, a paragraph replacement,
stale preview refusal and fresh lookup. Separate controls cover a missing
draft marker, approval inside Proposals, duplicate status, nested fields and
colliding granted paths. This checks recreated roots, not an editor move.
Real Obsidian settings, capture output and a folder move still need a
coordinated disposable trial. Live desktop tagging remains on hold.

## Explicit local ranking on c00435b plus this change

Blood 0.0.26. Run `blood test -k 'local model'` for tag isolation, malformed
replies, lexical supersession, revocation, stale sources and the nine-row
refusal. In lab run frozen fetch, offline check, test, lint and build
`worker.main` and `probe.main`. The worker with Affinity c40f436 and Avidity
bd86cf8 returned library desk (6.582943984394898) then bicycle shed
(6.4841632609230535) for “Where can I borrow a novel?” in one local CPU
smoke test. This says nothing about general quality.

Run `blood run workflow.main -- desktop-model ABSOLUTE_PICKER ABSOLUTE_PROBE`
with the private renderer. This separate Sway test checks exact pipe input,
cancellation before a delayed completion marker, lexical preview after
Escape, Ctrl+R during ranking, and preview navigation after a completed
reply. Ctrl+M failed to start the worker in the focused field. Ctrl+Enter
worked. No real model ran in the compositor. The ASCII pin remains until
both roles pass joint NFC and mixed-space checks. No live rollout.

## Reviewed pair on 8370a24 plus this change

With Blood 0.0.26 build `blood build cli.main -o build/fibril` and run
`blood run workflow.main -- received ABSOLUTE_FIXTURE_PATH`. Marrow f01d4bd
defines the 296-byte pair. The drill accepts those exact bytes, checks the
file again after use and rejects edits to either body or an extra newline.
It grants only a disposable copy of pond. Willow is delivered but unavailable.
A separate invented decoy matches both words and stays excluded. Revoking
pond retires its preview. The picker test with two simultaneous grants checks
that the remaining grant still works. These are local checks. Circulation
owns the network run. The earlier single-note CPU experiment stays frozen.

In run `selected-two-01`, Circulation 79f2896 reported recovering the
Strix to beefmarchy delivery after hub restart. On beefmarchy Fibril
35ed9d6 ran the receiver once on the recovered stdout. Before and after,
all 296 bytes matched Marrow f01d4bd and SHA-256
`8ce26c7cd58ac9f97cf0379c28cfdafa733860ccda8a30726c4a643e06f1277e`.
The CLI showed pond only after local approval, excluded willow and the
decoy, then rejected preview after revocation. No inference ran.

## Field journal reader on 8ded0d5 plus this change

Blood 0.0.26. Both `blood test -k 'wrapped negation' -k 'changed first source'`
cases failed at their assertions before the changes. The copper preview
now retains bytes 0 through 33 including the negation. Enter on a changed
first match shows a warning with no rows, even when the second file still
matches. A CRLF case checks original offsets and a single worker record
per paragraph.

The [Weftbook workflow](workflow/weftbook.blood) uses invented, byte-exact
inputs. The verify command exercises an equal-size substitution, a Friday
edit in an open CLI, interrupted publication, fresh reads after a directory
move and rejection of a modified JSON source. The two Evidence passages
start at 303 and 348 before the edit and 303 and 361 after it. Rationale
stays at 171. A disposable terminal trial also exercised the watch prompt.
This is simulated evidence. Record actual editor version, settings and
results separately following the [trial steps](docs/weftbook.md#disposable-weftbook-editor-trial).

## Attachment after focus loss on a516c59 plus this change

On the previous picker the new private Sway check failed because Return
submitted a pre-blur selection. Run `blood test desktop` and
`blood run workflow.main -- desktop ABSOLUTE_PICKER_PATH` after building
the CLI and picker with Blood 0.0.26. The focus test requires Return alone
to leave the chooser open. Fresh activation and selection still observe
the stale revision. Hiding and showing the picker with café entered must
ignore /A, Down and Return at revision 5, then resume with Ctrl+K and
accept /Δ, Down and Return at revision 6.

The native regression uses the actual UI text nodes and CLI catalogue.
It checks that changing café/Δ to afé/Δ disarms confirmation, displays
the suffix name and attaches that exact name only after new selection.
A valid suffix is indistinguishable from intentional input without another
signal. These checks cover reported blur and the declared UI, without
establishing physical display timing or explaining the earlier Strix loss.
Keep rollout on hold for the coordinated current-pair validation.

## Explicit application on b4739d1 plus this change

Marrow 9a18cb0 confirmed all five focus and activation cases on both
builds of b4739d1. Its separate control deliberately supplied a valid
shorter name after activation. Down and plain Return wrote that suffix.
The updated standalone Sway check failed against b4739d1 with
`plain Return applied the selected tag`.

With Blood 0.0.26 run `blood test desktop` to inspect the declared
Ctrl+Enter target for an alias and for café/Δ and afé/Δ. Run the desktop
and desktop-model commands with a private renderer. Plain Return twice
after navigation must leave the window open, then Escape must leave
revision 5 unchanged. Ctrl+Enter still requires selection, fresh focus
and the original revision. Repeated application adds only one assignment.
Read-only Enter and optional model search retain their own bindings.
The shortcut cannot detect an unintended but valid query confirmed with
Ctrl+Enter. The current pair requires coordinator review before rollout.

## First text in the activation poll on 6561ad9 plus this change

Marrow observed an intact input attempt attach afé/Δ at revision 5
instead of café/Δ on 6561ad9. Server timestamps alone cannot establish
the client poll boundaries. A separate deterministic native reproduction
used the old dispatch loop extracted into a batch function. Ctrl+K and c
in the first poll, then afé/Δ, Down and Ctrl+Enter after the next scene
step, produced query afé/Δ and failed the expected catalogue readback.

Run `blood test -k 'activation and first character'` with Blood 0.0.26.
The real headless UI routes nine events with a split at each of ten
boundaries on initial activation and again on resume. All 20 schedules
must retain café/Δ and attach just that name at revision 5. The picker
presents changes in field availability within the poll and checks focus
before accepting more attachment input. No input sleeps or replay.

One private desktop run stopped after the stale case without diagnostics.
The workflow now reports the exact reply, focus return or membership
mismatch. Two runs with diagnostics passed, as did desktop-model.
This remains sampled evidence. Require the unrestricted joint run and
coordinator review before any rollout.

## Optional worker pin check on 9701c9f plus this change

Blood 0.0.26. In lab, run frozen fetch, offline check, native and VM tests,
lint and `blood build worker.main`. The [worker fixture](lab/worker/fixture_tests.blood)
passes invented Affinity matrices through the same borrowed views used by
the worker. At Avidity 425325b, equal scores sort p10 before p9, both ahead
of p1 at −1. A duplicated ID below the cutoff must return DuplicateId even
when requesting one result. This makes no allocation or speed claim.

The [joint caller evidence](https://github.com/phren0logy/blood-avidity/blob/9503b03/CLAIMS.md)
covers Unicode 9 NFC in both roles, marker refusal and mixed-space refusal
for Affinity f964c39. Here `blood test -k 'local model'` checks original
UTF-8 query and document spellings through the 4096-byte boundary. At 4097
bytes the request is refused and lexical search remains usable. The worker
was built without running inference or repeating earlier acceptance data.
The root lexical dependency and frozen experimental pins are unchanged.

## Proposal directory scope on 6e7cf8a plus this change

With Blood 0.0.26, `blood test -k 'collection root cannot'` failed at the
Review assertion before the fix. The native MemFs test grants an approved
file at a Proposals root and below a mixed-case Proposals ancestor. Both
must return Review, zero passages and no preview. OldProposals remains
searchable. This checks lexical path components under the existing trusted
directory assumption. It cannot identify a copy moved outside Proposals.
Run `blood test -k 'quoted properties'` for unsupported list and quoted
values. Those notes stay in Review and have no sections.

## Ambiguous Markdown on 9df722f plus this change

Blood 0.0.26. Run `blood test -k 'blank lines before' -k 'fenced headings' -k 'literal link feedback'`.
All three native regressions returned Current instead of Review before
the change. Check leading whitespace with LF and CRLF, both fence markers,
a heading before the fence, and copied reader labels. Ordinary leading
blank lines preserve byte offsets and an ordinary wikilink stays eligible.
These are synthetic reader checks. No editor or live vault was used.

## Field focus, composition and arrows on 947e240 plus this change

Run `blood test desktop` with Blood 0.0.26. The independent headless
controls failed before the fix on Linux. Clicking the margin at (1,1)
allowed an empty query to attach afé/Δ after typing café/Δ, or reuse the
selection made before the click. Both must leave draft 0 untagged at
revision 4. Window and field resume must attach only café/Δ at revision 5.
After a preedit frame, cancellation or a commit event followed immediately
by Down and Ctrl+Enter previously missed confirmation. Both now require
fresh selection and read back the first tag at revision 5. These events
test shortcut routing, not an operating system input method.

The Mac report on 947e240 retained the query but the editor consumed Down.
A separate native test dispatches Down, Down, Up, Down in individual polls
and checks the displayed target, draft ID and stored tag ID at revision 5.
Keep the 20 activation splits independent of that navigation check.
Require Mac verification and a separate integrated desktop run before release.

## Held arrows and optional worker on 67946b2 plus this change

Blood 0.0.26. Run `blood test -k 'held arrows' -k 'model '`. The held
arrow controls failed in both modes before accepting the repeat flag.
Modified repeats and composition leave the list cursor alone. Attachment
checks the final saved ID. Keys in one poll can confirm before a repaint.

Before the fixes, native controls failed for first Down, immediate query
replacement, Enter after worker failure and a blocked child past its
deadline. The replacement control delivers an older completion after
the new serial starts. The deadline test holds a pipe open to /bin/cat,
requires TimedOut and aborts the child on scope exit. The desktop-model
probe now emits 128 KiB of diagnostics before completing. Rebuild it with
`blood build probe.main` in lab. The worker is trusted to bound its output.

Avidity's invented 4096-byte pool uses U+1D160 repeated 455 times per
paragraph and 111 times plus U+0F81 for the query. Avidity reported
1005 query rows and 4096 rows per document. Native tests reject a partial
answer and discard late results after lexical lookup. A disposable Linux
trial replaced the headless window poll with a 16 ms step and shortened
the deadline to 1.2 seconds. A Blood stand-in checked those exact bytes,
wrote one row, filled stderr and delayed the second row. Zero-duration
waits reached the deadline without finishing the diagnostic write.
With a 1 ms wait, the diagnostic write finished. Timeout and a separate
Escape after that write left no preview, allowed immediate lexical Enter
and left neither child PID in /proc nor a delayed completion marker.
No full inference or production latency measurement was performed.

## Search navigation after preedit on 4b38960 plus this change

With Blood 0.0.26, `blood test -k 'first Down after preedit'` failed
before the change with cursor 0 instead of 1. Search highlights its
current row already, so Down moves immediately after cancellation.
Attachment still needs a fresh selection. The separate native
`intact text in one poll` test starts active and routes blur, focus,
Ctrl+K, café/Δ, Down and Ctrl+Enter together. It verifies the exact query,
tag and revision 5. The `missing activation trial` test rejects cancellation
for ImmediateChord. Earlier hotplug counts used a weaker criterion and do
not establish that every activation succeeded. No new release trial.

## Queued confirmation and shared checks on 5c05341 plus this test

Run `blood test -k 'queued confirmation'` with Blood 0.0.26. The native
headless picker resumes after blur and receives the complete café/Δ query,
Down and Ctrl+Enter in one poll. A second caller merges café/Δ into afé/Δ
between selection at revision 4 and attachment. The original selection
must return stale, leave the post-merge catalogue byte-identical and leave
the original draft untagged at revision 5. Never resolve the old spelling
again on behalf of the user. A new choice requires fresh review.

[Marrow’s Linux trial](https://github.com/phren0logy/blood-marrow/blob/1df97d6ebb1b7532ff3d2e3e01c98af473064616/CLAIMS.md#revised-picker-integration--sampled-locally-rollout-on-hold)
paired 2f4b2a8 with Fibril 4b38960 on beefmarchy. Of 100 replacements,
49 focused attempts attached the intended tag immediately, 42 inactive
attempts cancelled and nine partial deliveries cancelled safely. The nine
remain inconclusive for input delivery. Both stale traces passed and the
diagnostic caller matched nine confirmations to the draft and tag IDs.
This sample establishes neither a repaint before confirmation nor delivery
on another host. The follow-up test changes no release pin.

## Scoped Unicode readback on 947e240

Observed on beefmarchy with Blood 0.0.26 and the optional worker built
with `--opt 1`, Avidity 425325b and Affinity f964c39. A disposable native
caller used `#home` with café first composed and then decomposed. File 0
was granted but outside the tag, so its p1 never crossed the worker pipe.
File 1 supplied p2 café, p3 cafe followed by U+0301 and p4 bicycle shed.
Both replies put p2 then p3 at 2.136215285078994, then p4 at
1.794974440802931. Previews retained original byte ranges [8..13],
[24..30] and [40..52]. Avidity independently checked both captured
requests, scores, order and readbacks and rejected the reversed tie.
This invented sample used no held-out material. It establishes no latency
bound. Keep the model optional and lexical lookup independently usable.

## Optional worker upgrade from 2329cc9

On beefmarchy, Blood 0.0.26 at O1, the HOME-only PoolTasks width was 24.
Affinity independently observed widths 24, 4 and 1 with the default and
two explicit settings. The picker now requests four runnable tasks for
its optional process. This limits contention without imposing a policy on
either library. It does not cap OS thread count or guarantee latency.

For the short scoped Unicode trial above, keep Avidity 425325b and use
Affinity acf8e09 for its verified packed projections and attention changes.
A disposable Fibril caller ran prepare, launched a fresh worker for each
spelling from / with no arguments, HOME and BLOOD_THREADS=4, and checked
finish_job and read_passage. Spawn through stdout readback took 3.378 s
and 3.658 s including model load. Filesystem caches were not flushed.
The entire log matched [Avidity's independent baseline](https://github.com/phren0logy/blood-avidity/blob/a1f4c2b/lab/interop/nfc-readback.txt)
byte for byte. Avidity replayed both requests and confirmed membership,
scores, tie order and original ranges. The rebuilt worker binary matched
the trial binary. No speedup claim, full-window inference or holdout run.

Rebuild probe.main in lab and run the private desktop-model workflow.
The probe rejected a missing thread setting, 24 and an extra environment
entry with exit 5. The real picker passed cancellation with lexical fallback,
revocation and completion. The 180-second whole-process timeout still applies.
This check does not change the installed desktop or release pin.

## Offline receiver replay on 49d18bb plus this change

With Blood 0.0.26 build `blood build cli.main -o build/fibril`. After
Circulation releases the exact reviewed 296-byte pair, run
`blood run workflow.main -- received /absolute/path/to/released.json`.
Circulation owns acceptance of the sender, receiver, run and digest.
The consumer only checks the released bytes and local access behavior.

The verify workflow uses a synthetic pair. Three CLI processes share one
disposable catalogue. The first grants only pond, excludes willow and the
decoy, then revokes pond. The second reopens without a preview or grants
and adds the local tag reviewed. The third sees the same local bindings
and revision 4 after the same export is staged again in a fresh directory.
It must select a collection before granting anything. Selecting it alone
must reveal no passage. The catalogue must remain byte-identical across
replay. In a disposable control, inserting an extra pond grant immediately
after selecting the replay directory changed a successful run to exit 1.
This tests local replay. It cannot establish transport acceptance or
authenticate an arbitrary file supplied on the command line.

## Weftbook reader on ad8d1e0 plus this change

With Blood 0.0.26, the CLI previously exposed a standalone `type: proposal`
without status as Current and excluded a flat `status: stable` note. The
proposal regression failed on the observed Current label before the fix.
Run `blood test -k Weftbook` for the shared reader and desktop paths.
The fixtures check that proposals cannot supply passages, metadata
ambiguities stay in Review, stable text is readable and files are unchanged.
The Marrow writer fixture has 179 bytes including a CRLF, relative source,
approval-looking body and an instruction. Its pinned digest is checked in
the test. With only the draft granted, lookup returns no passage, model
preparation refuses and no preview is available inside or outside Proposals.
The invented source, draft and catalogue remain unchanged.

Use `blood test -k 'editor rejects malformed'` for rejected content fields
and `blood test -k 'desktop lookup separates'` for revoked previews.
These checks cover selected examples of the flat reader grammar. They
do not establish general YAML support, detection of contradictory prose,
editor write safety or remote delivery.

## Observed CPU deadline on b6873cf

On beefmarchy, Blood 0.0.26 default build, nice 19, four runnable tasks, Affinity
acf8e09 and Avidity 425325b, a disposable picker with window polling omitted
ran one fresh worker per request. The short one and eight passage cases
returned all previews in 4.623 and 4.831 seconds including setup. The
4096-byte Unicode pool from the browse test timed out at 180.071 seconds.
No preview remained. Immediate lexical lookup returned no matching passages.

One separate disposable build added clock readings around file reads,
load, each tokenizer and encoder call and ranking. The same invented input
reached load completion at 3.970 seconds, query completion at 23.602 and
first document completion at 138.479. Tokenization took under 0.2 ms per
call for 1005, 4096 and 4096 positions. The external 180-second limit
interrupted second document encoding after tokenization and before ranking.
Stdout was empty. Brief test builds overlapped this diagnostic. These are
single observations on a shared host with uncontrolled caches.

## Desktop access and resume checks on 21a6380 plus this change

Blood 0.0.26 native headless tests use invented notes and a disposable
catalogue. Run from the workspace root.

```sh
blood test -k 'search revoke during' -k 'open preview expires' -k 'resume forgets' -k 'no keyboard leave'
```

Before the fix, queued Enter opened an excerpt after a composing revoke,
an equal-size edit outside the displayed passage left the preview visible,
and the resumed query selected the wrong candidate (ID suffix
`:4` instead of `:3` at the assertion before attachment). The regressions
now require the normalized Ctrl/Cmd+R event to revoke during preedit,
a pending job to be superseded and idle polling to discard stale content.
The preview poll requests a 250 ms idle wait and reuses whole-source and
catalogue validation. Scheduling and filesystem time can delay refresh.

With cafe and cafeteria, activate, type caf, press Down twice, blur,
refocus, resume, type e and press Down then Ctrl/Cmd+Enter. The test
checks cafe ID `:3` before attaching and reads back cafe at revision 5.
The [missing leave case](docs/wayland-keyboard-loss.md) exercised only
the delivered suffix and stopped before writing. A
[later check](#missing-keyboard-leave-on-a405ca4-plus-this-change--observed)
covers the write. This Linux checkpoint
does not verify native macOS delivery or unobserved keyboard removal.

### Independent Mac composition and preview recheck

The original composition revoke failure was reported independently on
Mac arm64 at 21a6380. The Linux reproductions above and the 121 uncached
workspace passes at 5bf044a were local. The independent Mac recheck
reported 12/12 external probes and 25/25 desktop tests passing at 5bf044a
with Blood 0.0.26. Its 21a6380 control passed 6/12 probes with the six
intended assertion failures. Headless routing with an in-memory filesystem
covered Cmd+R across 54 schedules, invalidation on the next poll and cafe
ID suffix `:3` at revision 5 across 13 split points plus individual events.
No native keyboard delivery, real disk or refresh latency was tested there.
The desktop hold remains in effect.

## Request-local document reuse on 5bf044a plus this change

For one worker invocation, the same model and document role receive the
same input bytes for exact repeats. Encode the first occurrence of each
distinct body and borrow its completed embedding for each original ID.
Keep query encoding independent. Check the complete pool before returning
scores. No cross-request storage, normalization-based matching or new limit.

Run `blood test` in lab for nonadjacent repeats, independent signed score
and tie comparisons, duplicate IDs, different Unicode spellings and the
two 1820-byte bodies. At the root run `blood test -k 'model full Unicode'`
for the 4096-byte request, both original preview ranges, partial reply
refusal, supersession and revocation.

Observed on beefmarchy with Blood 0.0.26. Disposable builds substituted a counting
encoder with synthetic unit rows. The exact boundary fixture went from
two document calls to one. A one-byte difference took two. A/B/A took
two instead of three, plus a separate query call for A. The exact repeat
and A/B/A outputs matched baseline bytes. A truncated unique encoding,
duplicate ID and cancellation during the second distinct encoding each
left stdout empty. The real worker rejected a repeated reserved `[D] `
input with TokenError after a valid first document and wrote no scores.
These are call counts and refusal checks. The long inference was not
replayed. No claim of a speedup or meeting the 180-second deadline.

## Distinct document worker on 9440e29 plus the lab pin

One standalone run used the [optional worker](lab/README.md) with Affinity
7acff29 and Avidity 425325b. Blood 0.0.26 (#9278c48e), Clang 23.1.5,
Linux x86-64 on shared beefmarchy, explicit `--opt 1 --symbols`, nice 19,
`BLOOD_THREADS=4`, existing local assets and a 180-second external deadline.
The compiler warns about loop vectorization at O2 and O3. Stick to the
tested O1 invocation. This does not establish compiler correctness.

The invented 4096-byte request uses the Unicode fixture above with the
final scalar of p2 changed to U+1D161. Tokenizer checks confirmed 1005
query positions and two distinct 4096-position documents without truncation.
The worker exited 0 in **141.690 seconds** with empty stderr. A separate
native Blood check fed the captured output into `finish_job`, confirmed
the exact request and both complete excerpts, then rejected late replies
after revocation and a same-size edit. The authorized source stayed
unchanged on revocation.

| ID | Score | Original bytes, end exclusive |
| --- | ---: | --- |
| p1 | 964.161186786858 | [0, 1820) |
| p2 | 964.0759290230809 | [1822, 3642) |

SHA-256 digests for this observation

- Worker `52cd842a26737022382a79a33efbcad211aaea9fc228c3472da325fff95b18e1`
- Request `3d77a738ceaf119a817f480775638ad631669a62fb9ac895ee91269bcd296800`
- Response `5b40aa40b428a7abbc90d7ffb6e9f09a8ac9d1cf11c8ee032e713d0d0d4fa840`

Frozen builds reproduced the complete worker at the same path, including
with a separate compiler database. Other checkout paths appeared in DWARF
and changed the binary digest. Copies compared byte-identically after
removing debug sections and the GNU build ID. The worker source stayed
unchanged. Native tests check document slots and independently scored
rows. Main-loop call counts were observed with a disposable counting
encoder. The checked-in tests cannot detect every redundant encoder call.

The separate 105.441-second duplicate-body observation used Affinity
acf8e09 and the compiler default. Its retained binary matched an explicit
`--opt 3` rebuild, correcting the earlier O1 attribution. These observations
do not measure picker latency, establish a general deadline guarantee or
support a speed comparison.

## Collection revocation on 422b6f8 — observed

Blood 0.0.26, Linux x86-64. Before 422b6f8, a refused `collection`
command or a line of invalid UTF-8 left the earlier directory and grants
usable. Search could still return passages from the previous collection.

Run `blood test -k 'Weftbook refused collection' -k 'Weftbook undecodable'`.
The [tests](tags/picker_tests.blood) use invented notes in MemFs.

| Case | Checked result |
| --- | --- |
| Eight refused forms: missing, relative and absent paths, a tab or slash after the word, an embedded NUL, a file and a `..` path | Revoked reply, no preview, no search results and `allow` refused |
| Invalid UTF-8 through `run_cli` with an open preview | Same, and `more` returns nothing |
| Valid reselection after either failure | Search reports no grants until `allow` is repeated |
| Whole refused-form sequence | Catalogue and source bytes checked in the test are unchanged |

As negative controls, removing only the revocation call from each path made
the matching test fail on its access assertions. The altered copies were
disposable and are not part of the workflow.

A disposable Blood program also ran the built CLI with real files and
pipes. It is not tracked, so repeat these checks after a relevant change.

- Unknown commands, including `Collection /x`, left the open preview usable.
  A later change below revokes on `collection` in any letter case.
- Selecting the same directory again dropped its grant and preview.
- A pending catalogue edit survived a refused collection switch and
  `confirm` applied it.
- An interactive session with a refused switch exited 0. Damaging the open
  catalogue made the next command exit 1. Invalid arguments exited 2. A
  repeated `--init` and a missing catalogue exited 4.
- `--api` exited 1 for malformed JSON, invalid UTF-8, a missing store and a
  missing directory argument, each with one JSON reply and empty stderr.

The workflow separately covers a busy API request, a repeated `--init` and
an invalid catalogue. Exit 3 for a busy `--init` comes from reading the source
and was not run. These are selected examples, not a proof over all input.
The nonzero exit that Weftbook asks for on refusal remains open for the
interactive CLI. Fibril ships no skill or MCP server of its own, so their
rules in the [guide](docs/weftbook.md) are requirements without evidence.

## Refusal exit status on d39fdf7 plus this change — observed

Blood 0.0.26, Linux x86-64. An interactive session previously exited 0
after refused commands. It now exits 5 if any command was refused. This
closes the exit status gap recorded in the previous section.

Invariant: the status is 5 exactly when a command raised the typed
`Refusal`, unless the session ends with a store failure. Output text is
never inspected. The compiler requires each caller to handle a `Refusal`.
Choosing which replies are refusals remains a reviewed decision.

`blood run workflow.main -- verify` runs [the drill](workflow/refusal.blood)
against the built CLI with real pipes and a disposable catalogue.

- One accepted sequence, including empty results, a repeated binding,
  removal of an unknown tag and cancellation, exits 0.
- Seventeen refused commands each exit 5 at end of input, before `quit`, and
  after a successful reselection, grant and preview. The catalogue file stays
  byte-identical.
- Invalid UTF-8 exits 5 and the next command still works.
- An accepted edit followed by a stale edit exits 5. The accepted edit is
  present in a fresh process.

The recovery and received-note drills now expect 5 where they include a
refusal. JSON API checks are unchanged.

As a negative control, forcing the status to 0 in a disposable copy made
the process drill fail. Restoring only that value made it pass.

Marrow's owner reviewed 499e918 and agreed to status 5 and this split. Its
`editor` workflow, run from a disposable copy of 499e918, passed against
the built candidate. That workflow uses the JSON API and an idle session. Its
desktop tests were read, not run. Two of their failure diagnostics can now
print an empty report when the requested draft does not exist.

The desktop picker shares the typed refusal. Its startup behavior is
unchanged from d39fdf7. If the last startup grant collides with an earlier
one by ASCII case, the picker opens with every grant revoked. Tags remain
searchable. A grant after a collision, or any other refused grant, prevents
opening. `blood test -k 'startup case collision'` checks this headless
through the picker's input events, then reopens with distinct grants. The
test passes on d39fdf7 and fails on the unpublished fa2c693, which refused
to open.

A disposable probe on fa2c693 showed a hazard. After selecting an old
directory, `Collection NEW`, `allow 1 plan.md` and a search returned the old
directory's `plan.md` with exit 5. The next section covers that command.

## Collection letter case on a689a8b plus this change — observed

Any line whose first ten letters are `collection` in any ASCII case now
revokes the directory, grants, previews and pending search. Only lowercase
`collection DIR` selects a directory. Other spellings exit 5.

`blood test -k 'any other case'` and the process drill use two invented
directories, each with its own `plan.md`. After a refused switch, `allow`,
`search-all`, `show` and a delayed `finish` return nothing from the old
directory. Selecting the new one and granting again returns only its note.
The drill repeats this with and without an earlier grant for three spellings.

Unrelated typos keep the scope and an open preview. That includes
`colection NEW`, after which `allow` still reads the old directory. Exit 5
reports it at the end of the session. This is a deliberate limit, because
revoking on any typo would discard valid grants.

Catalogue edits are separate. Edits accepted before and after a refused
switch, and one staged across it, were all present in a fresh process.

As a negative control, keeping the refusal text but skipping its revocation
in a disposable copy made both the native test and the process drill fail.
Restoring the source made the drill pass.

## Picker retrieval on 9092741 — observed

One headless trial ran the real picker job path with the O1 worker from
[Distinct document worker](#distinct-document-worker-on-9440e29-plus-the-lab-pin)
and the same two invented passages. The picker showed
`Local MaxSim · check the source` **154.382 seconds** after Ctrl+Enter was
posted, inside its unchanged 180-second limit. There was one attempt.

| Shown as | Expected and shown score | Original bytes, end exclusive |
| --- | ---: | --- |
| passage 1, recorded p1 | 964.161186786858 | [0, 1820) |
| passage 2, recorded p2 | 964.0759290230809 | [1822, 3642) |

A disposable native Blood test opened `ui.Window.open` with `.Headless {}`,
typed the query as posted events and called the shipped `frame`, `compute`,
`poll_worker` and `finish_job`. Both full excerpts opened, and no child was
left. The worker digest `52cd842a…b18e1` was checked before launch. After
the run, `prepare` on the same query and note rebuilt request
`3d77a738…6800`. The request on the pipe and the raw reply were not
captured, so response digest `5b40aa40…a840` was not rechecked.

Blood 0.0.26 (#9278c48e), Linux x86-64, shared beefmarchy with 24 threads,
nice 19, `BLOOD_THREADS=4`, existing local assets and software Vulkan. At
launch the host was 98% idle with a one-minute load of 4.37. The load was
7.52 at the end. Samples every five seconds showed no memory pressure and
about 2.1 GB resident in the worker.

The same test with a Blood stand-in worker passed seven cases. They cover
the recorded reply, a partial reply, exit 4, a same-size edit during the
run, and Ctrl+R, Esc or typing during the run. These captured the exact
request on the pipe. Lexical fallback ran but found no match for this query.
Ignoring cancellation, skipping revocation or skipping the revision check at
finish each failed the intended assertions in a separate copy.

Limits

- The test repeats the body of `main`'s window loop. It does not run `main`,
  its arguments, a standard window, a keyboard, a compositor or a seat.
- Polls were not counted. The 180-second limit was not reached here. A later
  [test](#power-cuts-and-the-model-time-limit--simulated) covers expiry with a shorter limit.
- Asset files were not hashed for this run.
- This is one sample on a shared host. It supports no latency guarantee,
  speed comparison or claim about search quality.
- The trial's test is not checked in, so `workflow.main -- verify` does not
  repeat it. The next section covers the polling path without a model.

## Picker polling with the lab probe — observed

`blood test -k 'model polling'` builds [the lab probe](lab/probe/main.blood)
and runs it as a real child through `run_model`, the private function that
`main` also calls. Each turn uses a headless scene instead of a window. The
full workflow includes these five cases on Blood 0.0.26, Linux x86-64.

- A complete reply shows its score and opens the excerpt, after the probe
  fills its stderr pipe.
- A same-size edit after the child starts is refused, with later polls seen.
- Escape after the child starts ends polling at once and shows no result.
- A closed window, simulated by the turn callback returning false, ends
  polling at once. No passages appear and a late completion is refused.
- Exit 4 reports a failed worker. Enter then finds the note lexically.

The probe rejects any other request, argument or environment. In separate
copies, ignoring cancellation failed the Escape case, skipping the finish
revision check failed the edit case, and polling only once failed both.
Ignoring the callback's answer failed the closed window case. Detaching
the child instead of aborting it failed the Escape and closed window cases.

On Linux the edit, Escape and closed window cases also require the running
child to be listed while polling, then to be gone afterwards. Other systems
skip that check.

An independent Mac M2 Max run, arm64, Blood 0.0.26 (#26b18274), used matching
trees. The first run of 49e6298 failed. The complete reply and worker
failure cases stopped with `std.sys.Nonzero` before any polling, while the
edit and Escape cases passed. The nested probe build is the only step there
that can report it. Its output was captured and lost, so the cause is
unknown. An unchanged rerun passed 4/4 and a warm run of a2b68fd passed 5/5,
including the closed window case. Trying to reproduce the failure with empty
caches and parallel builds was inconclusive. The Linux child checks did not
run there.

The nested build now inherits stderr. In a disposable copy with a broken
probe, the earlier helper reported only `Nonzero` and the new one also showed
the compiler error. This explains a future failure. It does not fix this one.
Probe stderr at run time is still piped and drained by the picker.

A later Mac run of 4ae94b6 with a fresh compile cache failed 1 of 5, before
the Escape case polled. The inherited stderr showed the nested build
`refusing build cursor lock at …/k2-cache/build.lock: it must be a
single-link regular file only you can write`. The file met that rule when
checked afterwards. All five cases then shared the lab's build store.
First-use contention is plausible but unproved. The first Mac failure may
have had another cause.

Each case now builds the probe with `--db` in its own temporary directory,
as Marrow's tests do, and with `--dev`. Blood's lock check is unchanged. On
Linux, five fresh-cache runs of the earlier helper each left one shared lab
build lock, and seven of the new helper left none, two of them side by side.
All twelve runs passed 5/5, so Linux did not reproduce the refusal. A broken
probe still shows its compiler error.

One isolated probe build took about 0.4 seconds and 18 MB of temporary
space. Five fresh runs of all cases took about four seconds with either
helper. Builds still share Blood's compiled object cache.

An independent check of 5ac5152 ran on a Mac M2 Max, arm64, macOS 27.4,
Blood 0.0.26 (#26b18274). It made five runs, each with a separate fresh
compile cache holding only the 18 fetched packages. The source tree matched
before and after each run. All five polling cases passed every time without
a retry, including the simulated close. No shared lab build lock remained.
Runs averaged 21.6 seconds including compilation.

This is five samples after one observed lock refusal on 4ae94b6. The shared
lock is gone, but the cause of that refusal remains unproved. The Mac runs
covered only `blood test -k 'model polling'`, skipped the Linux process
checks and used no live window or model. The full 133-test workflow result
for 5ac5152 is separate and comes from Linux x86-64.

The edit, Escape and closed window cases need the test process to run within 900 ms of the
probe starting. The tests need `blood` on PATH. They do not cover `main`'s
window loop, `frame`, closing a real window or a real model. A later
[test](#power-cuts-and-the-model-time-limit--simulated) covers the time limit. Seven disposable offscreen window cases also
passed after `run_model` was extracted. They are not checked in because they
need wgpu headers and a software renderer.

## Lookalike attachment names — sampled headless

On the change based on 7eea320, Blood 0.0.26, run
`blood test -k lookalike --engine native`. The original selected-row
assertion failed before the formatter. Four fresh MemFs catalogues cover
plain pq, an internal U+200B, an internal U+202F and literal escape text.
The tests check an alias hint, each Down selection and its confirmation,
unchanged draft readback before applying, then the original name and exact
ID via API get after attachment. A second test covers individual escapes,
joined emoji, Persian, Japanese and accented text. This checks label strings
and routing. It does not establish font rendering, visibility of long names
in a narrow window or distinction of every Unicode lookalike.

The independent Mac arm64 headless check of 2db4cc3 with Marrow fbd6b20
reported 49 distinct IDs and unchanged names through picker attachment
and CLI readback. It used café/Δ because the store command rejected a
space. It also found invisible controls still displayed raw.

On the follow-up based on 2db4cc3, the same focused command includes a
fifth catalogue for U+2062 and a third test for control boundaries and
preserved script and emoji sequences. Before the change, the selected row
for U+2062 and the U+034F label failed. The Mac result applies only to
the earlier pair.

## Interrupted Strix transfer on 0d8de63 — reported by Circulation

Run `cut-strix-1229-01`, 2026-12-29, beefmarchy to Strix, Blood 0.0.26.
Circulation 444a66e carried out the transfer and reported every result
below. Fibril did not independently inspect the files on Strix.

The transfer was killed with SIGKILL just after the file was linked into
place. An attempt with the wrong recipient was refused and changed nothing.
One separate explicit accept then exited 0. The 296 accepted bytes matched
SHA-256
`8ce26c7cd58ac9f97cf0379c28cfdafa733860ccda8a30726c4a643e06f1277e`.

Fibril 0d8de63 then ran `blood run workflow.main -- received` once on the
accepted file. It exited 0 with empty stdout and the expected `ok:` line on
stderr. That check makes pond readable only after a local grant, revokes it,
and keeps willow and the withheld decoy out of results. After a restart and
a local replay of the same file, a locally added tag remained and no grant
or preview returned. Marrow a507205 ran its own receiver once and exited 0.

This was one run over one existing private route with invented data and
disposable stores. The replay was local, not a second transfer. It does not
establish independent-network behavior or power-loss safety.

## Missing keyboard leave on a405ca4 plus this change — observed

Blood 0.0.26, Linux headless, with invented tags in MemFs. The
[missing leave case](docs/wayland-keyboard-loss.md) now follows the
picker's attachment call through to saved data. Run
`blood test -k 'no keyboard leave' -k 'picker blur' -k 'activation and first character' -k 'truncated text' --engine native`.
All four tests passed.

With only the suffix of `café/Δ` delivered and no blur, the picker saves
`afé/Δ` at revision 5. API readback confirms the shorter tag's exact ID and
name. Removing the attachment call makes the test fail because no tag is
saved. The pass documents a remaining risk and is not a safeguard. The same
events also describe intentional input, so Fibril cannot detect the missing
character. This does not exercise a compositor or show that a real host
drops one.

## Strix retry failure on 90baa57 — likely explained

Marrow reported two failures on Strix with Marrow e3d8c3e and Fibril
90baa57. Iteration 8 reached revision 5 without the draft under café/Δ.
In a separate run iteration 84 timed out with the draft untagged at
revision 4. The tag saved in iteration 8 was not recorded.

Even iterations of that fixture must cancel at revision 4 before retrying.
The wrong save in iteration 8 therefore came from the retry, which sent
Ctrl+K, café/Δ, Down and Return without a pause. At 90baa57 the picker
routed a whole poll before mounting its field, so letters queued behind
Ctrl+K were dropped.

On 2026-12-29 a disposable Linux export of 90baa57, Blood 0.0.26, moved that
loop unchanged into a function. The real headless UI routed the nine events
with the first poll ending at each of ten boundaries.

| Events in the first poll | Saved result |
| --- | --- |
| 1 | café/Δ at revision 5 |
| 2 or 7 | afé/Δ at revision 5 |
| 0, 3 to 6, 8 or 9 | Untagged at revision 4, still waiting |

This one defect can produce both reported symptoms. 9701c9f fixed it by mounting
and focusing the field before routing the next event. Run
`blood test -k 'activation and first character'` for all ten boundaries on
first activation and on resume. Marrow later reported 100 unpaced
replacements on Strix with 21a6380, which includes the fix, and no wrong
assignment. Its separate paced trial hit the time limit in the fifth case,
whose final state is unknown.

The cause remains an inference because the original tag was not recorded.
The reproduction used no compositor, physical keyboard or Strix run. It is
separate from [removal without leave](docs/wayland-keyboard-loss.md), which
still holds general release.

## Keyboard loss with a patched Blood host — observed, synthetic server

On 2026-12-29 the [#11641](docs/wayland-keyboard-loss.md) sequence ran against the real
picker built from 0344fae, Blood 0.0.26, Linux x86-64. A synthetic Wayland
server sent the keymap, focus and key events. Each case used a new catalogue
holding afé/Δ and café/Δ and an untagged draft at revision 4. CLI readback
followed the picker's exit. The two builds differ only in Blood UI. The patch
adds `set_focus(s, false)` at the end of `release_wl_keyboard`.

| Keys and keyboard events after Ctrl+K | Blood 0.0.26 | Patched |
| --- | --- | --- |
| Full name, no loss | café/Δ | café/Δ |
| Short name typed on purpose | afé/Δ | afé/Δ |
| Loss without leave, then the name without its first letter | **afé/Δ saved** | Untagged, cancelled |
| Leave, loss, then the name without its first letter | Untagged, cancelled | Untagged, cancelled |
| Loss without leave, Ctrl+K again, full name | café/Δ | café/Δ |

Every save reached revision 5. Four recorded runs of each build gave identical
results. The separate host event fixture failed one of five cases on 0.0.26,
loss without leave, and none with the patch. It found one blur per loss, none
repeated after leave, none while unfocused and one focus on re-entry.

The server omitted the first letter on purpose. This does not show that a
real compositor drops one or sends this sequence. No compositor, physical
keyboard, Marrow window or Mac was used. The readback checked tag names, not
IDs. The patch is private and unreleased, so Fibril still ships on the
affected host and the desktop hold remains. The fixture needs a small C helper
to pass the keymap descriptor and is not checked in.

### Marrow and the picker together

Marrow built and ran a two-client version on 2026-12-29 with Marrow eee7ad1,
Fibril ad04e85 and the same private patch in both. Fibril reviewed the driver
before the run and the logs afterwards. Marrow saved an invented draft and
opened the picker, all through one synthetic server.

| Case | Before resuming | Final readback |
| --- | --- | --- |
| No loss, short name on purpose | Not applicable | afé/Δ, revision 5 |
| Loss without leave, first letter omitted | Untagged, revision 4 | café/Δ, revision 5 |
| Leave, then loss, first letter omitted | Untagged, revision 4 | café/Δ, revision 5 |

Each loss case ran once. Before resuming, the picker answered a ping, and the
catalogue bytes and draft were unchanged. After Ctrl+K and the full name, the
readback matched the expected tag ID and the one draft was unchanged. Marrow
received one leave and one re-entry and closed with exit 0. The first run
saved correctly, then its driver failed while closing Marrow because the server
stopped answering. Only the unrun loss cases ran with that driver fixed.

This pair was not run on unpatched Blood. The picker-only table above is the
unpatched comparison. Focus and blur events inside the apps were not counted.
Marrow was not served while the picker was open. No real compositor, physical
keyboard, Mac or installed app was used, so the desktop hold remains.

## Power cuts and the model time limit — simulated

Run `blood test -k 'power cut'`. [The tests](tags/power_tests.blood) replace a
saved catalogue on Blood 0.0.26's simulated disk. Cutting power on either side
of every disk change, with every built-in crash seed, left the complete old or
new catalogue readable. After a save was reported, all 64 seeded crashes kept
the new one. An unsynced replacement lost it in some of the same crashes.
Removing the syncs from `publish` in a disposable copy failed both tests.
A cut while creating the first catalogue left either no file or a readable one.
The directory already existed. This does not cover real hardware or a disk
that ignores syncs.

Run `blood test -k 'time limit'`. The picker's real job path starts the lab
probe with a 300 ms limit. The worker is stopped and reaped, the picker shows
Model timed out, and Enter returns to lexical search. The test also checks
that the default remains 180 seconds. It does not wait that long.

## Catalogue size timings — observed

A release CLI built from 0344fae opened disposable catalogues on beefmarchy,
Linux x86-64, while other work was running. Each time is the median of five
fresh processes that ran `get 0` and `quit`.

| Items | File size | Whole process |
| --- | --- | --- |
| 100 | 37 KiB | 1.3 ms |
| 500 | 189 KiB | 7.8 ms |
| 1,000 | 380 KiB | 19.7 ms |

Each command reads the whole catalogue again, so a long script slows as it
grows. Creating 1,000 items in one session took 6.9 seconds. Single commands
stay quick at this size, so no index or cache was added. Search time was lost
in the noise and is not claimed. Larger catalogues and picker rendering time
remain unmeasured.

## Selected export as exact text — simulated

Run `blood test -k 'exact bytes'`. An invented catalogue of 20 items and 20
tags selects 30 operations. A fresh relay holding only those operations turns
them into text of more than 384 bytes and under the 4 MiB envelope limit
agreed with Circulation. The text contains no private binding or unselected
tag. A receiver with its own item adds all 30, keeps its item, and adds
nothing on replay. Removing the last byte makes the text unreadable as a whole.

Fibril has no export command or size check of its own. This does not exercise
Circulation's envelope, a file transfer or a selection near the limit.

## Long names in the picker — sampled headless

Run `blood test -k 'long name stays'`. Before the fix, six wrapped names of about
70 characters pushed the last row to 422 points in a 380 point window. A
highlighted tag could be off screen. The full name still appeared beside the
attach shortcut, so this hid the row and did not change which tag was saved.

When any row on the page exceeds 60 bytes, the list now starts at the
highlighted row. The test moves through eight attachment and search rows at
eight name lengths up to about 300 characters. Each highlighted row stays
inside the window with its full name. Disabling the change fails the test.
Headless text widths are approximate. Real fonts, wide scripts, longer names
and a resized window are untested.

## Online and combined search on ad04e85 plus this change — observed with a local server

Run `blood test -k 'picker search sends'`. The picker's real job path starts the
built online worker against a server on the same computer. The lab probe, which
returns fixed scores, stands in for the local model.

| Case | Text sent | Picker |
| --- | --- | --- |
| Online | Once | Online ranking |
| Local + online | Once | Combined ranking |
| Local worker fails | None | Model worker failed |
| Note edited during the local step | None | Source changed |
| Escape or note access revoked during the local step | None | Cancelled, or access revoked |
| Server answers 503 | Once | Online search failed, then Enter finds the passage by words |
| Server never answers, with a 300 ms limit | Not checked | Online search timed out |

The request held the key, model, words and passage text. It held no file name,
reference, tag, passage ID or directory. Removing the second source check in a
disposable copy sent the text of the edited note and failed this test.

An independent review then found that holding Ctrl+Enter repeated the request
after each quick reply, and that Ctrl+T and Ctrl+Enter in one poll could start
before the host was drawn. Held keys now start nothing, and an online method must
have been drawn first. `blood test -k 'new key press'` covers both, and removing
either guard fails it. Key repeats were simulated events. The review also found
no difference between the shown host and the one Blood's client uses in 23,530
generated addresses that both accept. That comparison is not checked in.

Other tests cover the combined order with ties, a missing or bad half, edits,
revocation and a new search before the next step, misleading addresses, bad
replies, and one request on a redirect or refusal. These use canned replies.

Outside the test suite, on Linux with Blood 0.0.26, a local TLS 1.3 server with
an untrusted certificate was refused. A later check gave the unchanged worker
from c95d6fb a private network, name lookup and trust store. It completed a request
to the right host. It refused a trusted certificate for another name, an
unknown issuer and an expired certificate, and the server received no request
from those three. Blood calls its TLS early pre-alpha and unaudited.

## Online request formats and first live trial on 79ececa plus this change

Run `blood test -k online`, `blood test -k embedding` and `blood test -k vector`.
Canned replies check the exact request for each of the four formats, its key
header, vectors in any order and of any length, base64 signed bytes, and
refusal of missing, repeated, uneven, zero or unusable vectors. With roles, a
refused query stops the passages from being sent.

On 2026-12-29, with the user's key and only invented notes, the built worker
called Cohere. `rerank` with `rerank-v5.0-pro` and `embeddings` with
`embed-v5.0-fast` were each accepted. OpenAI, Perplexity, Voyage, Gemini and
Ollama have not been called. Their formats come from their documentation. Google's
batch reference and Perplexity's embeddings reference, read on 2026-12-29,
state the request and reply shapes used here.

A trial then asked 12 questions over two sets of eight one-line notes. The
questions and answers were written before any ranking of them was seen, by the
agent that built this. Ten had one right passage. Combined order reused the
same replies.

| Method | Right passage first | Listed at all |
| --- | --- | --- |
| Words | 3 of 10 | 6 of 10 |
| Local model | 10 of 10 | 10 of 10 |
| Online, `rerank-v5.0-pro` | 10 of 10 | 10 of 10 |
| Local + online | 10 of 10 | 10 of 10 |

Afterwards two fresh sessions, Claude Fable 5.2 and GPT-6.3 Astra, judged the
shuffled notes and questions separately. Neither was given the author's answers,
a ranking or the other's work. Both chose the author's answer for all 12,
including no answer for two. Both called two questions ambiguous, about which
key and which bin. Astra added a third, about the cause of cold radiators. This
supports the answer key. It does not make the questions harder, and the author
still chose them.

Model methods always list every passage, including for the two questions with
no answer. The online top score was 0.007 for one of those and 0.117 for the
other, against 0.155 for the lowest right answer, so no cutoff is supported.
Each online call took about 0.2 seconds. The local model took 5 to 11 seconds,
measured once on a busy machine. The set is too small and too easy to rank the
three model methods or to show a gain from combining. The first run stopped on
a 30-second test limit after two questions. The other ten ran once, separately.

## Harder search comparison on c95d6fb — sampled

GPT-6.2 Sol, told not to read this repository, wrote four sets of eight
invented notes and 24 questions. Notes in a set share names and
objects but differ in the fact that matters, such as an old plan and the final
one. Three questions are in English about a note in another language. Claude Fable 5.2
and GPT-6.3 Astra then judged shuffled copies separately, without the answers.
Both matched the author on all 24, including no answer for four. This all
happened before any search ran. Each question ran once on 2026-12-29, with one
Cohere request each. Combined order reused the same replies.

| Method | Right note first | Listed at all |
| --- | --- | --- |
| Words | 14 of 20 | 17 of 20 |
| Local model | 19 of 20 | 20 of 20 |
| Online, `rerank-v5.0-pro` | 19 of 20 | 20 of 20 |
| Local + online | 19 of 20 | 20 of 20 |

Words listed none of the three notes in another language. The three model
methods missed the same question, about what was done instead of cutting a door,
and put the same wrong note first. Combining them therefore gained nothing here.
The top online score reached 0.356 for a question with no answer and was 0.249 for
one with an answer, so a score still cannot show that the notes lack an answer.

An online call took a median of 0.19 seconds. The local model took a median of
9.7 seconds and up to 24, on a busy machine. Each search ranked eight short notes
from one topic. Larger collections, real notes, longer passages and other
services are untested, and 20 questions cannot separate methods this close.
The set, judgements and scores are kept privately, outside this repository.

## Real windows, macOS and clearer failures on c95d6fb plus this change

On Linux, private Sway sessions with a software renderer ran the picker from
c95d6fb. The `desktop` and `desktop-model` workflows passed, as did ten of ten
`hotplug` pairs. The new `desktop-online` workflow uses real windows, the built online worker
and a server on this computer.

| Keys | Requests received |
| --- | --- |
| Enter | 0 |
| Ctrl+Enter | 1 |
| Ctrl+T, then Ctrl+Enter | 1, and the local worker did not run |
| Ctrl+Enter held for 1.5 seconds | 1 |

Each request held exactly the model, words and passage text. The excerpt
opened afterwards and the catalogue was unchanged. With the repeat guard
removed, the held keys sent 24 requests and the workflow failed. Screenshots
showed the host for both online methods and no host for the local one. These
keys came from a virtual keyboard, not a physical one.

On an Apple M2 Max with macOS 27.4, a separate session ran `verify` on c95d6fb.
All 155 tests, the VM runs and the drills passed, and the lock was unchanged.
The picker built but was not opened. The online worker completed HTTPS to Cohere
without a key and was refused with 401.

That check could not tell a failed connection from a refusal. The worker now
reports `Connection` or `Status` with the code. `blood test -k online` covers
the codes, and a closed local port gave `Connection`.

On Strix, x86_64 Linux, a separate session ran `verify` on cc1ebce. All 155 tests,
the VM runs and the drills passed. The picker and workers built. The window
workflows were skipped there because wgpu-native is not in `/usr/local/lib`.
Both Linux machines use Clang 23.1.5. Blood warns that this version can
miscompile optimized loops and asks for 23.1.8. No failure was traced to it.

## Faster local worker on 9d131e8 plus this change — observed

The [ONNX worker](lab/onnx/src/main.rs) replaces the Blood worker as the one to
use with the picker. Both ran the same invented requests in turn on beefmarchy
(i7-13700K, Linux x86-64) on 2026-12-29, with `HOME` and `BLOOD_THREADS=4`, files
already in the disk cache and other work running. Each run is a new process.

| Request | Blood worker | ONNX worker | Runs each |
| --- | --- | --- | --- |
| One short note | 3.86 s | 0.83 s | 5 |
| Eight short notes | 5.06 s | 0.98 s | 5 |
| Two notes, 4 KB in all | 15.9 and 18.1 s | 2.03 s | 2 and 5 |
| Peak memory, eight notes | 4172 MB | 580 MB | 1 |

Times are medians, except that both Blood runs are listed for the long request.
Under heavier load, eight notes took the Blood worker 5.4 to 10.0 seconds.
Eight threads instead of four saved little and used more processor time.

In a timed copy of the Blood worker, loading took about 3.8 of its seconds:
1.9 to read 2.4 GB, 0.9 to check it and 1.0 to convert it and the tokenizer.

On the 24 questions from the [harder comparison](#harder-search-comparison-on-c95d6fb--sampled),
both workers put the same note first every time, so 19 of 20 answers stay right.
The full order matched for 23. In the other, two notes the Blood worker scored
within 0.001 of each other changed places. No score moved by more than 0.012. Order also
matched for notes in French, Chinese, Russian, Arabic and symbols.

The shipped picker path ran the real worker headless. A search finished and
opened the right passage in 0.8 seconds. Escape during loading stopped it, with no
process left. Both workers refused a malformed request, a reserved token and
a note with nothing to score, with the same exit codes. A missing file and one
changed byte in the weights were each refused.

`cargo test --release --locked -- --include-ignored` in `lab/onnx` covers the
protocol, limits, file checks, score rule, ties and the pinned tokenizer.
The `verify` workflow does not build this worker.

Limits

- The 8-bit conversion comes from a third party. Its digests are pinned, but
  only the comparisons above check it against the original model.
- Longer notes were compared once. First use after a restart was not tested.
  These times came from one busy machine. See the [Mac check](#local-worker-on-a-mac-at-a96da2f--observed).
- `ort` is a release candidate and downloads its ONNX Runtime at build time.
- `blood-onnx` b8a63c2 lists none of `Scan`, `CumSum`, `ScatterND` or
  `MatMulNBits`, which this model needs. It was not run.

## One picker on three kinds of screen on 17cc838 plus this change

Blood 0.0.26 (`9278c48e`), Linux. All data was invented. The rules for
choosing, searching and layouts moved to [one package](picker/state.blood),
used by the window, a new [terminal picker](console/keys.blood) and new
[phone screens](mobile/touch.blood).

**Shown by tests**, 180 in the full uncached run:

- [Layouts](picker/look_tests.blood): each task keeps its own, one can be used
  for all, and two windows changing different tasks keep both changes. Four
  damaged files and a held lock leave the file as it was and report the layout
  as not saved. Seven incomplete themes keep the last good colors.
- [Tag links](picker/link_tests.blood): follow, return to the same row, say when
  that row is gone, and refuse after the catalogue changes.
- [Window](desktop/layout_tests.blood): changing layout keeps the query, row,
  selection and running search. Held shortcuts act once. All three layouts
  attach the same tag. Composition blocks a layout change.
- [Terminal](console/console_tests.blood), fed raw key bytes: only a selected
  tag attaches, with either key, in each layout. Pasted control characters do
  nothing. Losing focus clears the selection and results. A send key repeated
  every 40 ms, or reported as held, sends once. Escape sequences in names are
  shown as text.
- [Phone](mobile/touch_tests.blood), with synthetic touches at 320 × 560
  points: every target used is at least 48 points and on the screen. A tap
  only selects. Return never attaches. A stale attach changes nothing and asks
  again.

Nineteen deliberate defects, one at a time, each failed the test meant to catch
it. Two were missed at first and led to stronger tests: an unsaved layout being
overwritten by the next reload, and a repeated keyboard line clearing a phone
selection.

**Observed in real programs.** The [window trials](workflow/seat.blood) passed in
a private Sway session: attach, cancel and stale, local model, online requests
including a held key, and 10 of 10 hotplug pairs. The [terminal
trial](workflow/terminal.blood) passed in private tmux sessions: cancel, browse
and attach, with exit codes, captured output and catalogue bytes. Screenshots of
each layout were read by eye. They showed that ▶ and ▷ drew as empty boxes in
the default font here, Liberation Sans, so the markers are now ● and ○. They
also showed rows hidden in wide windows by a rule meant for narrow ones, now
fixed with a regression.

**iPhone simulator trial of 5c72eb8**, iOS 27.3, Xcode 27.3, macOS 27.4. The
documented steps failed: four frameworks were missing from the link command,
and iOS 27 refused an app that did not create its window in a scene. With both
corrected by hand the screens drew, and taps sent by XCUITest changed the
layout, kept it across a relaunch, selected and opened a tag and raised the
keyboard. The terminal picker also ran on that Mac. The trial found two
defects, now fixed. Back from a tag opened in the list left an empty screen,
where it now [returns to that tag in the list](picker/link_tests.blood). The
layout lock was named `.layouts.json.lock.lock`. Undoing either fix fails its
test.

**Retest of 691c8e7**, unmodified, with the same versions. The documented steps
built it, and typing, Back, 30 scrolled tags, **Use for all** across a relaunch
and Close worked. It found two more defects. On a sideways phone the keyboard
covered Back, and going back in a long list left the selected row out of sight.
Both are [fixed here](mobile/touch_tests.blood), checked at four screen sizes in
three layouts with synthetic touches. Removing either fix fails its test.

**Retest of 68b16d4**, unmodified. Both fixes held on iPhone 18 Pro, SE (3rd
generation) and 13 mini simulators. Back stayed fully visible sideways with the
keyboard open. Two drawing glitches remain. The list shows its old position for
about 20 ms before moving to the selected row, because the row's place is known
only after a first draw. The screen is stretched for about 0.3 s while the
keyboard moves. Marrow reports the same stretch in its own app at 33a32d8, on
an instrumented simulator, so Fibril is not the cause. Blood is the likely one.
A flick moves the list but does not glide on.

**Gaps.** No physical iPhone has run this. `/var` is a symbolic link there, and
Fibril refuses paths through links, so the trial app now resolves its path
first. That is reasoned from the path rule and not observed. Attaching,
hiding notes, reading a passage, input methods and VoiceOver were not tried in
the simulator. Android is untested.
Terminal checks used tmux and synthetic bytes, with no physical keyboard and no
other terminal. The Mac window was not run. Whether a terminal
reports focus and pasted text depends on the terminal. Screen readers were not
tested on any of the three. The desktop release hold stays.

## Redesigned window on effcc8f plus this change

Blood 0.0.26, Linux. The desktop view was rewritten to follow the approved
Marrow design in Relay, Sonar and Press. Keys, note grants and the attach path
did not change.

**Shown by tests**, 47 in the desktop package. At two widths, with and without
a model, the [selected row stays whole](desktop/layout_tests.blood) in each
layout with a neighbour in view, and [names up to 300 bytes](desktop/name_tests.blood)
stay whole in the draft window. Synthetic clicks start, select, change layout
and attach the clicked tag. A letter typed while the button is held suspends
the selection and attaches nothing. Four deliberate breaks each failed their
test: suspending on press, not returning the keyboard, ignoring the letter, and
listing the whole page whatever its height.

**Observed.** Captures from a private compositor were compared by eye with the
approved pages in a dark and a light theme. They showed two symbols missing
from the installed font, now drawn or spelled out, and links meant to be
dashed that drew solid.
The private window trials passed with real key events: seven navigation cases,
model cancel, revoke and finish, the online request counts, and ten of ten
hotplugged keyboards.

**Gaps.** Press stacks its count because Blood turns text only on Android. Row
heights are estimated from bytes, so names in some scripts may show fewer rows
than fit. No physical mouse, Mac window or screen reader was tried.

## Real pointer events on 818c8a3 — observed

Blood 0.0.26, optimized picker built from 818c8a3, Sway on Linux x86-64
(beefmarchy). Earlier click tests fed events to the window code directly. Here
a [virtual mouse](workflow/pointer.blood) sends them through the compositor to
the picker process, and the saved catalogue decides each result.

**Observed**, 11 cases in each layout. A click on a row and then ATTACH saved
that tag's ID. Text typed after a click reached the search field. A tag renamed
before the click was refused as stale. A layout click kept the selection.
Nothing was attached when no tag was selected, when a letter or an arrow
arrived while the button was held, when the pointer left the button or moved
to another row before release, after a click on empty space, or after ×. One
browse case per layout typed words after a row click, opened the passage by
click, and left the catalogue unchanged.

**The checks can fail.** Six broken pickers were run in Relay, and each of the
11 cases failed in at least one. Suspending on press, or not returning the
keyboard, failed the cases that must attach. Ignoring keys while the button is
held attached a tag in both held-key cases. Never suspending on lost focus
attached a tag in the held-key, drag, row-to-row and empty-space cases. An
ATTACH button that ignored the missing selection failed the unselected case,
and a × that attached failed its case. The last three were added on 7a8736c,
whose picker code is the same.

**Gaps.** The mouse is virtual, on one compositor at one scale. No physical
mouse, touch screen or Mac was used. The cases are fixed examples with short
pauses, and do not cover every order of events.

## Scores that differ only in 64 bits — tested

On 818c8a3 plus this change with Avidity bd86cf8, a query of 1 and 2⁻¹⁴ gives
two passages the scores 1 and 1 + 2⁻²⁸. They are equal when rounded to 32 bits.
[Fibril's ranking](tags/rerank_tests.blood) puts the better passage first,
does not report a tie, and keeps the order when reading a worker's reply. The
[ONNX worker](lab/onnx/src/tests.rs) scores, sorts and prints the same example
from supplied vectors, given in either order. Fibril reads those exact lines
back to the same 64-bit values. When the scores are truly equal, both put the
lower ID first and Fibril refuses the reverse. Sorting the worker's scores as
32-bit numbers failed its test. This is one invented example. No model was run,
so it says nothing about how close real scores get.

## Replaced and half-published drafts on 0ebae26 plus this change

Blood 0.0.26, Linux x86-64 (beefmarchy), invented notes. No defect was found
and the reader did not change.

**Proved within the bounds listed above.** Every sequence of up to four changes
to a granted draft leaves it unsearchable until the user grants the new version.
The unrelated approved note keeps its grant. Run `blood test -k 'replaced draft'`.

**Tested on real files.** The [workflow](workflow/weftbook.blood) promotes a
granted draft to `approved` while the CLI is open, once by writing into the same
file and once by swapping in a new one. The next search is refused as stale. The
one after finds the approved note and not the promoted draft.

**Observed with Marrow.** Marrow held its own CLI, built from 4d0696d plus a
two-line pause, between linking the new file and removing the staging name.
Fibril refused both names and still searched the approved note. After Marrow
finished, the draft was in Review with no passages. Separately, two finished
drafts named `Pond.md` and `pond.md` were each in Review alone, and granting both
revoked the collection in either order. Names, inodes and hashes did not change
during any read.

**The checks can fail.** Four broken readers failed the model: one that adopts a
changed note, one that drops every grant, one that ignores a second hard link and
one that compares only the file's identity. A fifth, which adopts changes only to
notes in Review, passed the earlier Weftbook tests and drill. It fails the new
drill step.

**Limits.** A new grant of a file marked `approved` makes it searchable. The
reader cannot tell who wrote that status and shows no approval badge. It never
lists the folder, so with one name granted it does not notice another differing
only in case. A collision ends every grant until the user selects the folder
again. No Mac, other case-insensitive disk or power loss was tested. The joint
trial held each stop once.

## Words beside typographic punctuation on 870cb81 plus this change

Blood 0.0.26, Linux x86-64, invented notes. With Avidity bd86cf8, word search
returned no hits for a word touching a curly quote, em dash or ellipsis, such
as saffron in “saffron”. Avidity 79a1f9e also splits words at Unicode spaces,
guillemets, U+2010–2029 and U+202F–205E. [The picker test](tags/search_tests.blood)
failed for all seven queries before the update and passes after it. Each result
keeps its original byte range. A query made only of such marks finds nothing.
Run `blood test -k 'curly quotes'`.

**Limits.** Text is not normalized. [Letter case](#letter-case-beyond-ascii-on-a96da2f-plus-this-change) was fixed later.
A word holding an invisible direction control still misses its plain
spelling. Chinese and Japanese text is not split into words. Avidity's scanner
model covers short inputs only. Avidity saw no clear change in ASCII search
time on a busy machine. The separate lab worker keeps Avidity 425325b, because
it uses only vector scoring.

## Letter case beyond ASCII on a96da2f plus this change

Blood 0.0.26, Linux x86-64, invented notes. With Avidity 79a1f9e, `café` missed
`CAFÉ`. Avidity 5418991 compares words by Unicode simple case folding.
[The picker test](tags/search_tests.blood) missed the accented, Greek and
Cyrillic queries before the update and finds them after it, at their original
byte ranges. Run `blood test -k 'accented Greek'`.

Matching a letter can change its length in bytes, as with `ẞ` and `ß`. Search,
preview range and stale refusal still use the original bytes. A reader that
measured folded text instead failed that test. Run `blood test -k 'folded form'`.

**Limits.** Accents still count, so `cafe` misses `café`. An accent stored as a
separate combining character does not match the single letter. `ß` matches `ẞ`
and not `ss`, and Turkish `İ` and `ı` do not match `i`. Avidity measured
accented text about 40 to 55% slower on a busy machine, near 9 ms more for 32,768
passages, and saw no consistent slowdown for ASCII.

## Local worker on a Mac at a96da2f — observed

A separate session ran the ONNX worker on an Apple M2 Max, macOS 27.4, Rust
1.100.1 and Apple clang 21, with invented text and the three pinned files.

**The documented build failed.** The tests passed, but linking the program
stopped at the missing symbol `___isPlatformVersionAtLeast`, which the prebuilt
ONNX Runtime needs. [A build script](lab/onnx/build.rs) now links Apple's library
that has it. On 7aed7c1 the plain build failed again without the script and
passed with it. The published aa0a319 also builds there, and a second build redoes
nothing. Its script has one more line, meant to make Cargo look again
when that library changes.

**Results**, from a build with the same library linked by hand:

| | Mac | beefmarchy |
| --- | --- | --- |
| p1 and p4, the same text | 6.623470719942658 | 6.621680381958463 |
| p2 | 6.45288745663634 | 6.452673260101369 |
| p3 | 6.4059622717763105 | 6.404384621090589 |

The order was the same in all five runs, in 2.28 seconds and then 1.73 to 1.78,
with a peak of 643 MB. An empty request, a repeated ID, a changed tokenizer byte
and missing files were each refused with no output.

**Limits.** The builds made with the script were only run without model files, and
no compiler update was tried. Strix was tried [later](#local-worker-on-strix-at-6cc2cc4--observed). No
test runs the model, so `cargo test` cannot show that the program links or
scores. Scores depend on the processor, so do not compare them between
machines. The worker reuses the score of repeated text, so the tie does not test
the model. The picker, Intel Macs and other macOS versions were not tried. The
ONNX Runtime was mostly built for macOS 13.4 or later.

## Test installs of 1de4900 — observed

On 2026-12-29 the existing Fibril files on beefmarchy, Strix and a Mac were
replaced with builds of 1de4900 from Blood 0.0.26. The old files were backed up.
Launchers and stores were unchanged. Results per machine are in
[docs/picker.md](docs/picker.md#what-has-been-tested).

**CLI.** On each machine it created an item and a tag in a new store and found
the item. On Strix and the Mac it also read and edited stores made by the
CLIs it replaced.

**Picker on Linux.** All 13 steps of `workflow.main -- desktop` passed on
beefmarchy and Strix. On beefmarchy the same build passed 12 lines in each of
the three layouts of `desktop-pointer`.

**Two bad builds on beefmarchy.** Both reported success.

| Build | Fault | Found by |
| --- | --- | --- |
| Without the wgpu headers | No window opened | The desktop trial, before installing |
| With them, in the build sandbox | Looked for the library only in `/usr/local/lib`, so it exited 127 on the real machine | A check of the installed file, after installing |

The second was installed for a short time. The trial had passed because the
sandbox supplied the library, and Marrow's paired check passed too. With no
library supplied, the same trial fails for that build and passes for the
corrected one, which is now installed. Marrow reports that its paired check with
no library supplied does the same.

On Strix the library was supplied during that trial. A later run of
[the install check](#checking-a-picker-before-it-is-installed--tested-and-observed) opened the
installed picker's windows with only its own library.

**Limits.** No live desktop, real GPU, physical keyboard or Mac window was used.
Going back to the old files was not tried.

## The command renamed to fibril on 273be88 — tested and observed

`workflow.main -- verify` passed with 192 tests and no lint findings. The change
affects the program's name, its help text and where builds are written.

`fibril` was then installed on beefmarchy, Strix and the Mac. The beefmarchy and
Strix builds are identical. The beefmarchy picker rebuilt from this revision is
identical to the one installed there.

On Strix and the Mac, tests with new stores opened the catalogue through its
launchers with `blood-fibril` and every Marrow file absent. With `fibril` missing,
they refused and named the file. The Mac launchers had refused to open without
Marrow's files before this. On beefmarchy only the menu entry's syntax and
the command were checked.

**Limits.** Nobody opened the catalogue from a live menu, or the real Mac app in a
window. `blood-fibril` was kept until Marrow's launchers stopped using it. It is now
gone from all three.

**A test that left its sandbox.** On the Mac, one check of the old Catalogue app
reached Terminal, which used the real home folder and opened the real test
catalogue. Nobody typed in it. It was closed, and the store's size, time and inode
did not change. Later checks blocked the real home folder and `open`.

## A search in several scripts through the picker on 2dfd64e plus this change

The query is `café οδος пруд 東京 café`. Fibril and Avidity worked out the scores by hand
from the published rules before running it, and agreed.

| Passage | Score | Why |
| --- | --- | --- |
| `CAFÉ ΟΔΟΣ ПРУД 東京` | 4 | Left out of the tag search because its note is untagged |
| `ẞ CAFÉ—ΟΔΟΣ ПРУД` | 3 | A dash separates words |
| `K 東京 «CAFÉ» Ⱥ`, with the Kelvin sign | 2 | Ties with the next one |
| `ẞ ПРУД ΟΔΟΣ` | 2 | |
| `cafe 東京駅` | None | No accent, and a longer word |

ẞ, Ⱥ and the Kelvin sign change length when their case is folded. Byte ranges were
computed separately in Python.

**Window code, headless.** The test types the query as key events. It opens the
first passage, then the second, and checks each excerpt and range. An edit of equal
size elsewhere in the note, Ctrl+R, and removing the tag each take the open passage
off the screen. Pressing Enter again does not bring it back. A second test
covers the search without a tag, the order of ties and a tag with no match.

**Real terminal program.** `workflow.main -- terminal` repeats the tag search, the
second choice and the edit in tmux, and reads the screen. It passed five times in a row.

**Controls.** Five broken copies each failed the typed test at the step meant to catch
them: a shortened range, always opening the first passage, not rechecking an open
passage, keeping access after Ctrl+R, and ignoring the tag.

**A fault in the trial.** Ending one tmux session stopped its server while the next
was starting. That failed 29 of 60 bare starts, and one trial. Keeping the server
running failed none of 60.

**Limits.** No model was used and no program changed. Neither the headless window nor
tmux shows how these letters look on a real screen.

## Checking a picker before it is installed — tested and observed

`workflow.main -- install-check NEW INSTALLED` copies the new picker into a disposable
folder with links to the installed one's `lib` folders. It clears
`LD_LIBRARY_PATH`. The picker must print its usage and exit 2, then pass the
13-step desktop trial on Linux. The check never writes to the installed file. It
stops if `/usr/local/lib/libwgpu_native.so` exists, because the build sandbox puts one there.

| Case | Machine | Result |
| --- | --- | --- |
| Installed picker | beefmarchy, Strix | Passed |
| Library path naming only `/usr/local/lib` | beefmarchy | Refused, library not found |
| Built without the wgpu headers | beefmarchy | Refused, no window |
| Run inside the build sandbox | beefmarchy | Refused before starting |
| Installed picker beside no `lib` folder | Strix | Refused, library not found |
| Both installed pickers | Mac | Started. No window was tried |
| A library path changed to a missing one | Mac | Refused |

On Strix, `/proc/PID/maps` was read 28 times during the trial. Each time the picker had
loaded the installed `lib/libwgpu_native.so`. Only a software Vulkan driver was
supplied. A test in the suite covers the disposable folder with a stand-in program.

**Mac launchers.** `workflow.main -- contained HOME PROGRAM` runs a program under
`sandbox-exec`. It denies reading, changing or running anything in the real home
folder, and running `open` and `osascript`. Before each use it runs three commands
to show that the sandbox starts and that `open` and the home folder are denied.
With the home folder rule removed, it refused and ran nothing.

On the Mac both catalogue launchers opened a new store and found its item from piped
commands. The first version dropped that input and could be reached by a link into the
home folder. Both faults were fixed at 1da7f72 and tested again there.

**Limits.** No Mac window, live desktop or real GPU was used. The rules against
opening apps by other means were accepted by macOS but not triggered. A program can still open
its own window. A disposable home named by another spelling of the real one is
not refused, though the sandbox denies its files. `contained` stops a program after
five seconds.

## Bandage clean-up

Bandage 0.2.3 on Blood 0.0.26, run in the root and in `lab` on 2026-12-29 from
`9481cd3`. `lab` had no findings before or after.

| Finding in the root | Before | After |
| --- | --- | --- |
| Unused dependencies | 2 | 0 |
| Duplicate function or block | 2 | 0 |
| Functions over complexity 25 | 22 | 17 |

- `coag.fit` and `coag.report` were listed only to allow file access inside
  `coag.campaign`. Coag has since been [removed](#blood-0027).
- The desktop and terminal pickers share `picker.finish`. Both color helpers gave
  way to `ui.Color.from_rgb`.
- Reading front matter, collecting passages, catalogue edits, editor writes and
  workflow commands were mixed in long functions. Each is now separate.

**Same behavior.** The new command was compared with the installed 273be88 one,
whose production source matches `9481cd3`. In 280 random sessions over invented notes
and 10,400 random editor calls, replies and exit codes matched, with random IDs masked
in the sessions. After each editor call the saved files matched byte for byte.
This is sampled evidence. The full workflow, the revision proof and the private
desktop, pointer, terminal, model, online and hotplug trials also passed.

**What remains.** The 17 functions each do one job. Seven decode input or draw one
screen in each layout. Five route one command or check one request, link, replay or lookup in order,
where a split would hide which refusal comes first. Five are trial scripts that
read as a list of steps. None is suppressed.

**Installed.** `f94d92b` replaced the test installs on all three machines on 2026-12-29.
Each machine passed the suite, a disposable store check and `install-check` before
and after the swap. Old files were backed up. SHA-256 prefixes:

| Machine | CLI | Picker |
| --- | --- | --- |
| beefmarchy | `3814b0b55ff7` | `245f176ec492` |
| Strix | `3814b0b55ff7` | `e54683bee077` |
| Mac | `1dd7f49763f2` | `2e8276640990`, `eaf195897b97` |

## Picker empty and changed states — tested and observed

Checked on 2026-12-29 with Blood 0.0.26, on the tree committed with this section.

| Situation | Before | Now |
| --- | --- | --- |
| Another program edits the catalogue | The open picker could not search again | It closes its notes, says so and searches the new catalogue |
| A listed or open note changes | Listed text could stay on screen | Text goes at the next check, at most 250 ms later on the desktop |
| Nothing found, no notes, no tags | A short status line | A title, one line of advice and a button |
| A tag typed in part | Only names starting with the text | If none do, names containing it. You still have to select one |
| The catalogue cannot be read | The same text as an ordinary change | Its own message |
| A passage in the list | Text without its heading | Heading or file name, then the start of the text |

**Evidence.** [Notice tests](picker/notice_tests.blood) edit a disposable catalogue or
note under an open picker. They check that nothing attaches without a selection and
that backing out during a change leaves the draft and the catalogue unchanged.
The [browse tests](tags/browse_tests.blood) show that a catalogue change stops a
prepared search before anything more is sent. With that check removed, the test
failed at its own assertion.

An independent reviewer read the first version. It found no way to attach an
unselected tag or bring back closed text. Its seven smaller findings are fixed.

The full workflow and the private desktop, pointer, terminal, model, online and
hotplug trials passed. Screens were read at 540×380 and 920×520, and in terminals of
60×18 and 110×24. Bandage reported nothing new. The same 17 long functions remain.

**Limits.** All of this used private headless windows and invented notes. A phone was not used.

**Installed.** `fc1c9b0` replaced the test installs on all three machines on 2026-12-29.
The suite, a disposable store check and `install-check` passed on each. Old files
were backed up. SHA-256 prefixes:

| Machine | CLI | Picker |
| --- | --- | --- |
| beefmarchy | `49c45748a9ce` | `0d6c55538fc4` |
| Strix | `49c45748a9ce` | `0e7de139c1ff` |
| Mac | `c3ff032cb1b8` | `fc3ca03f50e4`, `a998e5840380` |

beefmarchy first received the workflow's own CLI build, `dc9a3547e6ec`, made without
`--opt 1`. The Strix build exposed the difference and it was replaced.

Marrow reports that its paired check with `1064b84` passed on beefmarchy and Strix with
the files above. The check covers cancelling, a stale refusal, a retry and opening the
note afterwards. Strix also passed cancelling input method text. On the Mac, registering,
tagging and finding a note through the command passed and left the note unchanged. The
two Mac pickers were only matched by hash, not opened.

## Combined search across a tag change — tested

Checked on 2026-12-29 with Blood 0.0.26, on the tree committed with this section.

- **Tag change between the two steps.** The [online test](desktop/online_tests.blood) opens a passage,
  starts a combined search and adds a tag while the local step runs. The passage
  leaves the screen when the search starts. The real online worker never connects to
  the test server. Searching again by words lists the tagged item. With the check
  before the online step removed, the server received a request and the test failed.
- **Clearer advice.** A tag change closes every note. The message used to say only to
  reopen a changed note. With no notes left open it now says "Search again to browse
  tags. Reopen to search notes."
- **Rows that look the same.** Two notes shared a heading and their first 80 characters.
  Each [row](picker/notice_tests.blood) opened its own note. After a narrower search
  only the permitted note could be picked. Avidity repeated this with its pinned
  revision and with `8b215b7`. Only the item number tells such rows apart.

**Limits.** The local model was the lab probe and the server ran on this computer.

**Installed.** The picker from `1b91b8e` replaced the test installs on all three
machines on 2026-12-29. The suite and `install-check` passed on each. The rebuilt
CLI was identical to the installed `fc1c9b0` one, so it was kept.

| Machine | Picker |
| --- | --- |
| beefmarchy | `756ede98130c` |
| Strix | `3e3fb95035b3` |
| Mac | `0aefa7608e59`, `4ee1cd977d04` |

Marrow reports its paired check with `c86d73f` (binary `98d414b2e285`), this picker and
CLI `49c45748a9ce`:

- **beefmarchy.** Passed.
- **Strix, first run.** Failed with `std.sys.IoError`. It ran at idle priority on a busy
  machine. The log names no step or path, and does not show whether the picker had
  opened. The cause is unknown.
- **Strix, second run.** Passed at `nice` 15 with the same binaries and time limits. It
  covered cancelling, a stale refusal, a retry, and opening and editing the first note
  after a second had arrived. Cancelling and committing input method text passed in a
  separate run.
- **Mac.** Checked without a window. Neither picker was opened.


## Notes that share a heading — tested and observed

Checked on 2026-12-29 with Blood 0.0.26, on the tree committed with this section.

Two notes could each have a "Plan" section. Their rows differed only by item number,
because a row is cut before the words differ. If a heading appears in more than one
note in the results, those rows now start with the file name. This applies to word
and model results.

The [test](picker/notice_tests.blood) uses two notes with the same heading and first 80
characters. The names were also read in private windows 540 and 360 wide and in
terminals of 60 and 40 columns, in all three layouts.

**Limits.** Long folder names can still be cut alike, leaving the item number. The phone layout uses the same row text but was not viewed.

**Going back to a passage.** Avidity found that following a tag and going back could
select the wrong one of two passages that look the same. The picker compared what
the rows show. It now compares the item, file and byte range, so a changed match count or
file name in the row does not matter either. The [test](picker/link_tests.blood)
opens the second passage again, after a word search and with a model's rank on the
row. It fails with the old comparison.

The full workflow and the private desktop, one pointer layout, terminal, model and
online trials passed. Bandage reported nothing new.

**Installed.** The picker from `875d239` replaced the test installs on all three
machines on 2026-12-29. The suite and `install-check` passed on each. The CLI was
again identical and was kept.

| Machine | Picker |
| --- | --- |
| beefmarchy | `64ef98ef615f` |
| Strix | `ad4da6b84f13` |
| Mac | `8c6ec049eade`, `d38ded6b4a0c` |

Marrow reports that its paired check on beefmarchy passed with this picker, CLI
`49c45748a9ce` and a candidate Marrow build, `1817304da1a4`. It covered cancelling, a stale
refusal, a retry and reopening. Editing or archiving the note after the picker had
opened still tagged only the original item, and Marrow's data was unchanged. An
earlier run failed with `std.sys.IoError` while this picker was being installed.
The log names no step, so the cause is unknown. Strix and the Mac have not run the
paired check with this picker.

## Passages that start alike, and a second model search — tested and observed

Checked on 2026-12-29 with Blood 0.0.26, on the tree committed with this section.

**Rows.** Passages under one heading of a note that share at least 20 bytes now start at the
last word they share, as in "…north" and "…south". Rows that still show the same words end
with their byte range. The [test](picker/notice_tests.blood) covers one passage starting another,
repeated passages, a pair within a group, accents and text without spaces. It opens every
row and checks its range. Avidity found the case where two shortened pairs matched each other.
Repeated and near-identical rows were read apart in private windows 540 and 360 wide
and in terminals of 60 and 40 columns.

**Model searches.** Affinity wrote a [test](desktop/polling_tests.blood) in which the first
worker prints valid scores and then fails. None of them appear. A different search then
succeeds, a late reply for the first is ignored and the right passage opens.

**Limits.** The terminal's shortened rows are covered in the next section. The worker is the lab probe. No phone layout was viewed.

The full workflow and the private desktop, one pointer layout, terminal, model and
online trials passed. Bandage reported nothing new in either workspace.

**Installed.** The CLI and picker from `ba5efc6` replaced the test installs on all three
machines on 2026-12-29. The suite and `install-check` passed on each. Old and new CLIs
read each other's disposable stores. Old files were backed up.

| Machine | CLI | Picker |
| --- | --- | --- |
| beefmarchy | `e7c38516f310` | `30371c74ebb9` |
| Strix | `e7c38516f310` | `46b2491f713c` |
| Mac | `47f2f492ce73` | `0eb51e22a9c7`, `639c9ec3ab2a` |

Avidity repeated the row checks on `ba5efc6` with its pinned revision, without a window.
Marrow reports that its paired check passed on beefmarchy with these files and a
candidate Marrow build, `e6ca323f1d8b`. It has not reported one for Strix or the Mac.

## Shortened rows in the terminal

Blood 0.0.26, after `3528e66`. The terminal picker cuts long rows in the middle, so
passages of one section that share fewer than 20 bytes could look the same. Avidity
reproduced this at 44 by 18, above the smallest supported size of 40 by 18. Desktop and
phone rows wrap, so they were not affected.

**Rule.** Two passages of one item on the same page never show the same row at a supported
size.
When a cut would make them match, each [row](console/rows.blood) starts where the words
differ and ends with its range. This is worked out for every frame.

**Evidence.** One [test](console/rows_tests.blood) draws three such passages at every
width from 120 down to 40 columns in all three layouts, and beside an open passage. The
selected row still opens its own passage, and closing the notes clears the words and
ranges. A [second test](console/rows_tests.blood) checks a list of eight across two pages.
Avidity's [test](console/wide_tests.blood) uses wide characters and offsets above
100,000. Both fail when rows use their plain names. These are chosen examples, not a proof.
Rows of different items may share words. Their item numbers tell them apart.

**Partial model output.** Affinity extended the [stop test](desktop/polling_tests.blood) so
the worker has printed one whole score and part of the next before Escape, closing or
expiry. No score appears, the worker never finishes and its process is gone. Affinity's
controls, one detaching the worker and one waiting longer, each fail at the matching check.

**Checks.** The full workflow and the private terminal trial passed. Bandage reported
nothing new in either workspace. The optimized command line build is identical to the
installed one, and no desktop code changed, so no machine needed a new install.

## Looking up an app's own drafts

Blood 0.0.26, after `999117b`. Marrow lists shared tags for the drafts it shows, and keeps
only its own draft keys. The editor API gained [`lookup`](docs/editor-api.md), which
answers up to one 16 KiB request of keys from one read of the store.

**Rule.** The reply has one object per key, in order. A key with no draft under that app
and account has an empty ID and no tags. Lookup never writes, and never returns another
account's drafts or tags.

**Evidence.** A [test](tags/editor_tests.blood) mixes registered, unregistered and
another account's keys, tries another app and account, and follows a tag through a rename.
Eight malformed requests are refused without repeating their content. The two-process
[drill](workflow/editor.blood) checks the exact reply and that the store file is unchanged.
Removing the account check, or putting results in the wrong place, fails the test. These
are examples, not a proof. The caller is still trusted with the whole store.

## Word search after the scorer fails

Blood 0.0.26, after `752a7bd`. **Rule.** When the optional scorer fails, searching by
words gives the same passages, in the same order, as before it ran.

**Evidence.** The [failure case](desktop/polling_tests.blood) now runs the real
[scorer](lab/worker/main.blood) without its model files, so it stops before scoring. It
compares every row's item, place, text and rank before and after. Avidity worked out the
expected two passages and scores from the notes alone, and they match. A note outside the
tag and a tagged note that is not open both match the words, and neither appears. Giving
the first of them the tag makes the test fail. This covers one search and one kind of
failure. The probe's failed, stopped and timed out replies are separate cases.

**Installed.** On 2026-12-29 the `5cc4d22` command replaced the test installs on all three
machines, for [`lookup`](#looking-up-an-apps-own-drafts). Each copy passed a disposable
lookup, and the old files were backed up. The pickers were not replaced.

| Machine | CLI |
| --- | --- |
| beefmarchy, Strix | `e3ab08a19e36` |
| Mac | `6dbd3dda9f25` |

**Found on the Mac.** The time limit test failed there from `999117b` to `1f05ca4`, when a
newly built program took about 1.1 seconds to start for the first time, longer than the
test's limit. Later that day a first start took 0.17 seconds and the old test passed. With
a 1.1 second first start added on purpose, the old test failed 3 of 3 runs and the new one,
which starts the worker once before timing it, passed 5 of 5. This was a fault in the test,
not in the time limit. All 211 tests then passed on the Mac.

## A change between two lookups

Blood 0.0.26, after `1f05ca4`. Marrow asks about 256 drafts at a time, one process each.
**Rule.** If tags change between two of those lookups, their revisions differ. Starting
again gives one revision for both, with the same draft IDs.

**Evidence.** The editor [drill](workflow/editor.blood) puts an unregistered draft last in
the first batch and tags a draft in each batch before the second. It compares four whole
replies, and the store file is unchanged by lookups. Limiting a reply to 255 drafts makes
it fail. This covers Fibril's replies. Marrow's refusal to join two revisions has a unit
test there, and its real caller across two batches is Marrow's to check.

## One byte over the model limit

Same revision. **Rule.** A request over 4,096 bytes starts no worker, clears the open
passage and leaves word search as it was.

**Evidence.** A [picker test](desktop/worker_tests.blood) runs the search path at 4,096,
4,097 and 4,098 bytes. Cut at the limit, the second would lose its last newline and the
third half of an é. Only the first starts the worker. After each, searching by words gives
the same two passages at their exact places. Raising the limit by one byte makes the test
fail. Avidity chose the case and checked the word order separately. No model ran.

## A catalogue inside a phone app

Blood 0.0.26, after `f020598`. Marrow's phone app cannot start the `fibril` command. The
package gained `create_store` and `ask`, which the command itself now uses.

**Rule.** An app using only [public functions](docs/editor-api.md#inside-a-phone-app) gets
the same replies as the command. Starting a catalogue never replaces a file, and a choice
from an old list changes nothing.

**Evidence.** A [test](mobile/phone_tests.blood) in another package starts a catalogue in
memory, saves two references, picks a tag for one and reads it back. It checks a missing
folder, a second start, an old choice, an oversized request and a damaged file. The command's
own tests and two-process drills still pass. It has not run inside Marrow or on a phone.

**Installed.** On 2026-12-29 the `6144387` command replaced the test installs on all three
machines, with backups. Each copy passed a disposable start, second start, registration
and lookup. The Mac passed all 213 tests. The pickers were not replaced.

| Machine | CLI |
| --- | --- |
| beefmarchy, Strix | `007e62a8d0a9` |
| Mac | `d11942fba3e9` |

## Over-long text stops before the model runs

Blood 0.0.26, after `6144387`, with Affinity `6687516`. The [Blood scorer](lab/worker/main.blood)
now measures the query and every distinct note before running the model on any of them.

**Observed on beefmarchy.** Avidity's 1,846-byte request fits the size limit but
exceeds the document token limit. The new scorer refused it with exit 4 and no output in 4.5 seconds, about
what loading the model takes. The old one was still running when stopped at 15 seconds. A small
search gave the same bytes from both. These are single runs on a busy machine. Affinity
checks the refusal itself. The picker's handling of exit 4 is the
[retry case](desktop/polling_tests.blood).

**The ONNX worker at the exact limit.** With Affinity's two cases, a question of 1,025 tokens
and a note of 4,097 exit 4 with no output. Both are accepted without the last digit.
[A test](lab/onnx/src/tests.rs) now covers the note as well as the question. It uses the
real tokenizer and no model.

## Tags carried between two devices

Blood 0.0.26, after `fe3362c`, with Circulation `b86ec99`. The command can
[carry named tags](docs/cli.md#carry-tags-to-another-device) in a file.

**Rule.** The file holds only the history of the tags named. Neither side acts without
the code from its latest review. A refused file changes nothing. Afterwards the tag has the
same ID on both devices.

**Evidence.** [Five tests](tags/share_tests.blood) cover a round trip with renames, separate
tags with one name, a received merge, a changed file, tag or catalogue, and disguised names.
Refused files include ones that carry items, are cut short, claim to come from the receiving
device, or have a clock high enough to block its later saves. The
[drill](workflow/share.blood) uses one process per step. Four changes each made a test fail:
sending everything about a tag, accepting any code, dropping the clock limit, and accepting
items. The merge rules underneath are the ones in [Exchange](tags/exchange_tests.blood).
These are examples, not a proof. The file is not signed, and there is no undo.

**Writing the file.** `--send` first printed the file, and the guide redirected it. A shell
empties an existing file before Fibril can refuse a wrong code. Now `--send` writes the
file itself, readable only by its owner, and never over an existing name. In the tests an
older file survives both a wrong and a right code, and a wrong code or missing folder
creates nothing. The drill repeats the older-file check on a real disk and checks the
permissions. It needs a disk with hard links, so some USB
sticks are refused. Write the file locally, then copy it.

**An editor with an old view.** The drill also carries a merge and rename while an editor
holds a lookup from before. Its next edit is refused as `stale`, and the merged tag's old ID
as `retired_tag`. A new lookup shows its own draft under the new tag. The other
device's draft, saved under the same app and account, is not there. Marrow opens a note
from its Same tag view only at an unchanged revision, and its
[own tests](https://github.com/phren0logy/blood-marrow/blob/55ecce1/desktop/shared_boundary_tests.blood)
cover that. The two halves have not been run as one.

**Between two machines.** On 2026-12-29 the installed `3722582` command carried an invented
tag from beefmarchy to the Mac. The Mac renamed it and sent it back. Both ended with the
same ID and name. The Mac's draft, its other tag and the assignment stayed behind. A wrong
code changed nothing. That version printed the file for the shell to save. Strix ran the
same steps between two of its own catalogues.

**Installed.** That command is on all three machines, with backups. The Mac passed all
218 tests. The pickers were not replaced.

| Machine | CLI |
| --- | --- |
| beefmarchy, Strix | `e7d71480f89f` |
| Mac | `a456270d0aff` |

## A full clock refuses the edit

Blood 0.0.26, after `3722582`, with Circulation `8490103`. Circulation orders edits with a
64-bit clock. Before that revision, the last possible edit left a file that could not be
opened again.

**Rule.** When the clock is full, every edit is refused with `revision_exhausted`. The
revision, items, tags and saved file stay as they were.

**Evidence.** [Tests](tags/clock_tests.blood) set the clock by hand and try six kinds of
edit, at the limit and one tick before it, and three through the editor API. The one that
still fits can be saved and read back. An approved edit that is refused cannot be confirmed
again. It has to be typed and reviewed again, and the preview had already printed it in
full. Changing a tag before recording the edit makes the tests fail. No real catalogue gets near this limit. A
[tag file](tags/share.blood) that could cause it is refused.

**Installed.** On 2026-12-29 the `b2c72d1` command replaced `d9c3ed5` on all three machines,
with backups. On each, a wrong code and a taken name were refused with the older file
unchanged, and a new file was private. The Mac passed all 220 tests. A USB stick, a full
disk and an interrupted `--send` were not tried. The pickers were not replaced, and Strix
has not tried its picker with this command.

| Machine | CLI |
| --- | --- |
| beefmarchy, Strix | `da176432ea96` |
| Mac | `b2714e897000` |

## Tag names in capitals, in Greek too

Blood 0.0.26, after `b2c72d1`. When no tag starts with what you typed, the picker offers
names that contain it, ignoring case. It compared lowercase forms, so `οδος` did not find
`ΟΔΟΣ`: Greek writes a final sigma differently. It now compares
[folded names](picker/names.blood). [A test](picker/notice_tests.blood) covers a name and
an alias, and fails with the old comparison. Letters that fold to two, such as `ß` and
`ss`, still do not match.

**Installed.** On 2026-12-29 the picker from `6cc2cc4` replaced `ba5efc6`, with backups.

| Machine | Picker | Checked |
| --- | --- | --- |
| beefmarchy | `c277563624fb` | `install-check`, three pointer layouts, then the private desktop trial on the installed file |
| Strix | `ce2c127d5f5d` | All 221 tests, `install-check` before and after |
| Mac | `156ccbbaad07`, `6224e170a321` | All 221 tests, `install-check`, launchers in a sandbox. No window |

`install-check` needs a graphics driver. On beefmarchy without a software one supplied, the
old and new pickers both opened no window.

On Strix, `οδος` was typed into the picker in a private headless display. The new one
attached `ΟΔΟΣ` to a disposable draft, before and after installing. The old one attached
nothing. No live desktop, real GPU or Mac window was used.

## Local worker on Strix at 6cc2cc4 — observed

A separate session built the ONNX worker with the documented commands on an AMD Ryzen AI
MAX+ 395, Linux x86-64, Rust 1.100.1. The three model files matched their pinned hashes and
all 8 tests passed. One invented request with four passages ran five times.

| | Strix | beefmarchy |
| --- | --- | --- |
| p1 and p4, the same text | 6.669673773561586 | 6.669019761599538 |
| p2 | 6.262300112772035 | 6.260704679073588 |
| p3 | 6.201503272589219 | 6.199080265258772 |

The five replies were identical and in the same order as beefmarchy's. They took 2.26 to
2.85 seconds at low priority on a busy machine, with a peak of 572 MiB. An empty request, a
repeated ID, a missing model and a changed tokenizer byte were each refused with no
output. With networking removed the reply was the same.

**Limits.** This is one small request. Text over the limit, the Blood worker and the picker
with this worker were not tried there. The installed picker is not set up to use it.

## A tag file from the picker

Blood 0.0.26, after `647245b`. In the tag list, Ctrl+S reviews the highlighted tag and a
second key writes its file. The [functions](tags/share.blood) are the ones behind `--share`
and `--send`. Nothing is sent. The phone has nowhere to write, so the key does nothing there.

**Rules and tests.** [Tests](picker/carry_tests.blood) check that

- cancelling writes nothing and returns to the same list,
- the write key does nothing until a painted frame has shown that exact review and path,
- a changed catalogue closes the review, with or without a key, and the new review has a
  new code and file name,
- an earlier approval cannot write after a change, even if the screen missed it,
- the file leaves out another tag, the draft and its account, and never replaces a file.

A [desktop test](desktop/carry_tests.blood) repeats the early key in three layouts at two sizes.
It found a fault: with a model set up, both keys in one burst started a model search in
place of the review. That is fixed. A [terminal test](console/console_tests.blood) does the
same with an online service set up, and holds the key after writing.

**Controls.** Removing the painted-frame rule, the code check, the catalogue check before
writing or the idle check each made these tests fail.

**Real windows.** The [desktop trial](workflow/seat.blood) cancels once, writes a file from
the window, checks that only the owner can read it and accepts it in a second catalogue. The
[terminal trial](workflow/terminal.blood) cancels and writes. Three pointer layouts passed.
Screens were read at 920 by 520 and 540 by 420.

**Circulation.** Its release of an invented tag file from `647245b` was reviewed and accepted on
2026-12-29 with the command. After a local edit the old code was refused. A fresh review said
"nothing new", and accepting it kept the edit and changed no bytes.

**Accepting.** After `d7163a6`, Ctrl+O lists the tag files in the home folder by name. Enter
reviews one and the second key accepts it, through the function behind `--accept`.
[Tests](picker/carry_tests.blood) check that nothing is saved when the review has not been
painted, when Escape is pressed, when the file is swapped, when the catalogue changes or when
the file is not exactly what Fibril writes. Other files in the folder are not listed. Accepting
closes open notes and leaves the file alone. Ignoring the code made the swapped-file check
fail. In the desktop trial a second window with its own catalogue accepts the file the first
one wrote, and a new review by the command then says "nothing new". The terminal trial lists,
reviews and goes back, but does not accept. On the Mac, two disposable home folders carried a
tag there and a rename back in the terminal picker. A file swapped, or a catalogue edited, during a
review saved nothing. That run also found "No further tags from here" beside a tag file. That is
[fixed](console/console_tests.blood) after `d06b58d`, in the terminal picker only.

**Installed.** On 2026-12-29 the `eb8a709` command and picker replaced the earlier test builds on all
three machines, with backups. All 238 tests and `install-check` passed on each. Each machine carried
tags made on the draft and on another item, or ran the test that does, and found no item ID.

| Machine | CLI | Picker | Checked |
| --- | --- | --- | --- |
| beefmarchy | `3dbe23240437` | `31c7524b968e` | `verify`, then the desktop trial on the installed file |
| Strix | `3dbe23240437` | `e86f8a221a77` | `install-check` before and after. The same ID check found the IDs in files from `7499e3d` |
| Mac | `576a63ce6d45` | `d0e724781645`, `7c8e4fc7fd34` | Both jobs in the terminal, launchers through `contained`. No window |

**Going back.** Strix and the Mac both found that once `eb8a709` creates a tag in a store, earlier versions
exit 4 on it and change nothing. The versions also refuse each other's tag files. The message says the
file is damaged, which is misleading. Marrow's paired check with the installed `eb8a709` files passed for carrying a tag,
keeping item IDs out and retrying the editor. It failed for composed text. The [cause](#blood-0027) was the build.

**One job at a time.** After `5c80939`, `--carry DRAFT_ID` opens on one draft's tags and
`--receive FILE` on one named file. Tests in [the picker](picker/carry_tests.blood),
[desktop](desktop/carry_tests.blood) and [terminal](console/console_tests.blood) check that only the draft's own
tags are offered, that no draft ID, account or second tag is written, that leaving the window closes the
review, and that a cancelled, changed or damaged file saves nothing. A save stopped before its last step answers `unknown`, not
`cancelled`, until a fresh review is accepted. Offering every tag, or approving
an unpainted review, made the picker tests fail. The desktop trial does both jobs in windows of their own.

**Marrow, Fibril and Circulation.** On 2026-12-29 the picker wrote `radio/field` from an invented
draft. Circulation `5e2a65a` released those 310 bytes, and the picker opened the released file where
it was. Cancelling, changing a copy of the file and changing the catalogue saved nothing. After
acceptance the tag was put on a local item and given an alias. Replay said "nothing new" and changed no
bytes. All of it ran on beefmarchy in private windows. Circulation reports that a wrong label released no file.

**No item IDs.** The Mac check of `7499e3d` found that a carried file could hold the ID of the item
its tag was first put on, although the review said it held no list of what was tagged. The ID is a
number that says nothing by itself, but it is still an assignment. `d06b58d` and the command had the same
fault. Creating a tag now saves two entries, the tag and its first use, together or not at all, and only
the first can go in a file. A [test](tags/share_tests.blood) makes, merges and carries tags on two items and finds
neither item's ID nor any entry about their use. The desktop trial and the two-process command check look for
the draft's ID as well. Putting the old single entry back made that test fail. A tag made earlier still
opens and works, but writing or accepting a file that names its item is refused. All 238 tests,
the desktop and terminal trials, three pointer layouts and `verify` passed on beefmarchy. When one edit is
left before the clock is full, a new tag is refused and nothing is saved.

**Limits.** A picker without a named file reads only the home folder, and files are always
written there. No Mac
window was opened. The trial sends one shortcut at a time, because its key tool delivers only
the first Ctrl shortcut of a run.

## Blood 0.0.27

Checked on 2026-12-29 on beefmarchy, Linux x86-64, with invented notes, on the tree committed with
this section. It uses Avidity `92f407c`, Affinity `26dbdc8` and Circulation `969b4e2`. The release
notes, `UPGRADE.md` and the signature changes for the packages Fibril uses were read in full.

**Coag is gone.** It does not compile on 0.0.27, and its newest commit has the same fault. The
[longer histories](#sampled-evidence) now use Blood's own seeded tests.

**Line feed is not Enter.** Terminals can send it for Ctrl+J, and some send it for Ctrl+Enter. Blood used to
report it as Enter, which could start a search. [Tests](console/console_tests.blood) send line feed, Ctrl+J and
Alt+Enter while a tag is selected, a search is typed and a tag file is under review. Nothing is
attached, searched or written, and the right key still works afterwards. Counting Enter as one of those
keys made the test fail. A paste split between reads, with attach keys inside it, stays text.

**Single high bytes.** An old terminal can send Alt with a key as one byte, such as 0x8A for Alt with line feed.
Blood ignores these bytes unless that mode is on, and Fibril leaves it off. A test sends the ones for line
feed, Enter, Ctrl+S and Ctrl+G through the real decoder with the mode off and on. Nothing is attached,
searched or written, and typing and the right keys work afterwards. Letters that end in 0x8A, such as Ċ, 上 and
😊, arrive whole when split at any byte. If the rest comes a second late the letter may be lost, but
nothing starts. Closing on an unknown byte, or attaching on Alt+Ctrl+S, made the first test fail.

**Shortened passages.** A row could cut an accent from its letter and show "café" as "cafe". Fibril now cuts
between whole characters. The [test](tags/search_tests.blood) failed without the change.

**Input methods.** Marrow found that the installed Linux picker ignored composed text. The build
had no `text-input-v3` files, and Blood UI leaves the feature out silently. `install-check` now
refuses such a picker, and refused the installed one. The new build has it and passed the check. The desktop
trial does not compose text, so Marrow's own test is the evidence for that. Marrow `278bfe0` reports
13 of 13 desktop tests with the installed `c086200` picker (`0dc2d595654d`), including 24 paced and 24 fast
composed entries that were read back. An earlier run stopped at the 11th fast entry with the draft untagged. Marrow
traced that to its test: cursor updates overtook the composed text before it reached the picker. The test now sends
it again only when the compositor did not forward it. This used a simulated input method in a private window.

| Changed in 0.0.27 | In Fibril |
| --- | --- |
| Redirects no longer repeat a key to another host | Fibril follows none. [Tested](online/main_tests.blood) |
| TLS is chosen by the program | Chosen once, in the [online worker](online/main.blood). One real Cohere request worked |
| Borders inset scrolling lists | Fibril uses no such list. The desktop trial and three pointer layouts passed |
| Mouse pixel origin in terminals | The terminal picker takes no mouse input |
| Message size limits for agent servers, static files, telemetry, YAML, SQLite | Not used |

**Not adopted.** Native alerts would add a second way to confirm. The text length limit belongs to the
window library and nothing in Fibril limits typed text by characters. Neither improves a current task.

The revision proof was [repeated with Oath 0.7.5](#revision-rule--proved-by-blood-oath) on 2026-12-30.

## Nested commands and a trial of Blood 0.0.28

Checked on 2026-12-30 at 9361523 on beefmarchy, where both workspaces pin 0.0.27 and the default is 0.0.28.

**Nested commands.** `blood run` and `blood test` start the pinned compiler, but any `blood` they start
is the default one. A small Blood program that ran `blood --version` printed 0.0.28 this way, and 0.0.27 with
the pinned version first on `PATH`. Without that, `verify` and `campaign` stopped at the package lock before
running a test, and 8 of 53 desktop tests failed on their inner build. Nothing passed on the wrong
compiler, so no earlier result changes. The [README](README.md#verification) gives the setting. With it, `verify` passed 244 tests.

**Blood 0.0.28 in a disposable copy.** Only the pin and lock changed. `verify` passed 244 tests, and the
desktop trial, three pointer layouts, `install-check` and the Oath proof (0.7.6) passed with a picker built there. Nothing was
adopted or installed.

| Changed in 0.0.28 | In Fibril |
| --- | --- |
| Phone screens glide after a flick and should not stretch on resize | Both are [recorded faults](#one-picker-on-three-kinds-of-screen-on-17cc838-plus-this-change). The glide works. The stretch remains, as shown below |
| Double-click and word delete stop at Unicode punctuation | Should apply to the search field. Not tried separately |
| Mouse wheel scrolling is smoothed | Should apply to the tag list. Not tried with a wheel |
| OpenSSL replaced by AWS-LC | Not used. The online worker uses Blood's own TLS |

**On the phone.** The Mac helper compared 9361523 on 0.0.27 and 0.0.28 on one iPhone 18 Pro simulator, iOS 27.3, with the
same scripted touches, three runs of each move and each flick speed. Tests on 0.0.28 passed 244 of 244 once both lock files were updated.

| Check | 0.0.27 | 0.0.28 |
| --- | --- | --- |
| Screen stretched while the keyboard moves | 223 to 333 ms, text up to 2.16 times too tall | 230 to 313 ms, up to 2.16 times |
| List movement from a 300 point flick | 300 points | 660 to 1,101 points, over about 2 seconds more |
| Tap up to 1.73 s after a flick | Selects the row | Stops the list and selects nothing |
| Back sideways with the keyboard open, selected row in sight on return | Hold | Hold |

**The wrong tag, now fixed.** After such a tap the earlier selection stayed, so Open went to the earlier tag. The simulator showed it
once, but it happens every time: Blood gives the app the touch and its lift, and withholds the choice. With the same events and two rows
in a [synthetic test](mobile/touch_tests.blood), Open opened the first row's tag and Attach **saved it to the draft**. A tap after the list had
settled used the second row. Now a touch anywhere on the list that chooses nothing drops the earlier choice. Open, Attach, the tag links and Return do nothing until
a row is tapped, and the screen says so. Scrolling alone keeps the choice. Removing any part of this fails a test. Blood 0.0.27 has no
glide on the phone, so the fault could not be reached there.
**In the simulator.** The Mac helper ran `35f9276` and `48f535f` with Blood 0.0.28 on a new iPhone 18 Pro simulator, iOS 27.3, five runs a case.
The tap came 0.5 s after the finger lifted. Before the fix the earlier tag opened in 5 of 5 runs. After it, nothing opened in 5 of 5,
the message showed, and tapping the row again opened the right tag. A tap after the list stopped, and Open after scrolling
alone, worked in both.

**Attach, and a hole in the first fix.** A disposable harness pointed the controller's `blood_ios_open` at the exported `fibril_open`, so the
unmodified library opened an invented draft. Tags were read back with the command. On `35f9276` the earlier tag was saved in 5 of 5 runs.
On `48f535f` it was still saved in 1 of 5, because the tap landed in the 2 point gap between rows and that fix looked only at rows. Aimed at the
gap or a row's lower edge, it was saved in 6 of 6, and on a row in 0 of 8. The check now covers the whole list, and the synthetic test
taps a row, its edge and the gap for both Open and Attach. It failed on the gap before the change. Tapping the row again, tapping after the list
stopped, and a catalogue changed before Attach all gave the right result: only the new tag, only the new tag, and a refusal with no tag saved.
The earlier Open runs all landed on rows, so they could not show the hole.

**Not covered.** A tap near the end of a glide was not tried again. Only upright Sonar and Relay were used, and no physical phone.

The likely cause of the stretch is that Blood
draws at the new size while iOS is still animating the old one. That is not confirmed. No physical iPhone was used.

The Linux window code changed only in scrolling, so [#11641](docs/wayland-keyboard-loss.md) is still not fixed.

## Tag files from another version

Checked on 2026-12-30 with Blood 0.0.27, after `3dd90d2`. The first line of a tag file gives a format number.
It did not explain the [one real refusal](#a-tag-file-from-the-picker) between versions, because `eb8a709` stopped
accepting files that name items and kept the number 1. Fibril called those files damaged.

| File | Refusal |
| --- | --- |
| Marked 1, a sound history that also names an item | It names items. Update the other device and make the file again |
| Marked with another number | It is marked as another version of the format |
| Anything else | It is not a tag file, or it is damaged |

The first is known only after the whole file has been validated. The second trusts nothing: a damaged digit looks
the same as another version, so the words say only how the file is marked. Neither repeats anything from the file.
A digest is still checked first. No file is newly accepted, and the exit codes and format are the same.

[File](tags/share_tests.blood) and [picker](picker/carry_tests.blood) tests cover each case and leave the catalogue
unchanged. Removing either check fails two tests. A file made by the saved `7499e3d` command from invented tags got the first
message, the same file renumbered got the second, and a cut one the third. Both new messages fit in the desktop window at 920
and 420 pixels and the terminal at 80 and 50 columns.

**Installed.** On 2026-12-30 `35f9276` replaced `c086200` on beefmarchy, with a backup: CLI `d7d92a1b7857`, picker
`c65787b2ab63`, Clang 23.1.5. `install-check` passed before and after, then the desktop trial. Strix was too busy
three times and keeps `c086200`. The Mac has CLI `3e936ec6de61` and pickers `c0c1c13ca82a` and `341d0a9d72f1`, with 245 tests, `install-check`
before and after, and all three refusals from the installed command. It used a file made by the saved `d06b58d` command.

**Limits.** Versions installed before this one still say damaged. A later change to what the files hold must also
change the number, or this confusion returns.

## A released file swapped before review

Checked on 2026-12-29 with Blood 0.0.27, after `b0711d1`. Circulation can check a file before releasing it, but
nothing tied the file the picker then opened to that check. Circulation showed one valid tag file replaced
by another of the same size. `--receive FILE BLAKE3` now takes the approved digest and checks it on the
bytes about to be reviewed, at every read.

[Picker](picker/carry_tests.blood) and [file](tags/share_tests.blood) tests check that

- a swapped file of the same size is never shown, and approving does nothing,
- putting the released file back allows a review, and swapping it again saves nothing,
- a missing file, or a digest that is short, long or not lowercase hex, opens no review,
- approval compares the whole file. Before, it compared a 48-bit code that also covers the catalogue,
- without a digest, a file chosen by hand is reviewed as before.

Ignoring the digest, or comparing only the code, made these tests fail. The desktop trial swaps a file too.

**Limits.** The digest is only as good as its source. A caller that works it out from the released file just
before opening the picker proves nothing. `fibril --receive` reads standard input and takes no digest, and `--accept` still checks the short code.

**Installed.** On 2026-12-29 the `c086200` command and picker replaced the earlier test builds on all
three machines, with backups. All 244 tests and `install-check`, before and after, passed on each.

| Machine | CLI | Picker | Checked |
| --- | --- | --- | --- |
| beefmarchy | `a8d3551af2d3` | `0dc2d595654d` | `verify`, then the desktop trial on the installed file |
| Strix | `a8d3551af2d3` | `7ef269ac798c` | A right digest, a file swapped before and during review. The old picker was refused for lacking input method support |
| Mac | `59947e699742` | `9fa9906f1c98`, `19cb123a86b8` | In the terminal picker, a right, wrong, malformed and missing digest. No window |

Both Linux builds used Clang 23.1.5. Strix also has 23.1.8, which gives the same source another CLI hash,
`5657fde50a80`, so compare hashes only between equal compilers. All 244 tests passed with both. On the Mac,
`b0711d1` opened a store after `c086200` had added a tag, so going back that far works.

**From Marrow.** Marrow `aa09650` passes the digest its user supplied, separately from the file, to
Circulation `e950c90` and then to the installed `c086200` picker. Marrow reports 13 of 13 desktop tests on
beefmarchy, in private windows. Cancelling left the file and catalogue as they were. A different valid tag
file could not be approved, and putting the released one back allowed another try. No notes were received.
