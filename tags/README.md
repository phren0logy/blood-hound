# Hound tags

The `tags` component of Hound keeps a local catalogue of references to
files, web addresses and saved drafts. You can find related items by tag
even when the originals are unavailable. The catalogue stores references
and leaves the originals in place.

Tag a checklist and a studio plan with `radio`. In the
[picker](docs/picker.md#browse-without-writing), search for `#radio` to
find both notes where you saved them. **A tag never grants read access.**

Allow Hound to read the checklist and search for `#radio batteries`.
You can now see the matching passage. Close access and run the same
search again. Both notes stay listed, but the passage disappears.

Blood apps can also [collect whole passages](#collect-whole-passages)
under a tag, with a byte limit and a link back to each source.

**Use invented data and private disposable folders only.** Start with the
command line program. The desktop window is for testing. A
[Linux keyboard problem (Blood #11641)](docs/wayland-keyboard-loss.md) blocks
its general release.

## Collect whole passages

The [local search example](lab/README.md#search-a-tag-and-read-a-passage)
shows how to read matching passages by word without a model or add CPU
embeddings with an existing model cache.

In the [invented example](tags/answers_tests.blood), a word search for
`#home borrow` finds nothing. A note outside the tag contains “borrow”.
Inside the tag, supplied vectors put “library desk” first. A 12-byte
budget fits that passage and leaves out “bicycle shed”.

1. Open a [browser](tags/browse.blood) with the reader’s current file grants.
2. For words alone, call [`tags.with_words`](tags/answers.blood) with
   `#tag words`. It searches every current paragraph in the granted files
   matching the tag. For combined search, call [`tags.prepare`](tags/semantic.blood)
   first. The complete model request must fit eight passages and 4,096 bytes.
   Move the job into [`tags.with_answers`](tags/answers.blood) on the same
   browser with [vectors](../retrieval/README.md) for the exact query and
   each passage ID. Passing `.None` searches only the words in that bounded
   job. The library runs no model and sends nothing to a worker.
3. Give the call a UTF-8 text byte limit and a callback. The callback gets
   two ordered slices, `Cited<retrieval.Match>` and `Cited<retrieval.Omission>`.
   Both carry the occurrence ID and ranks in `hit`, plus the relative
   filename, heading, whole-file digest and half-open byte range. Only
   matches include passage text. Omissions show how many bytes the passage
   needed and how many remained. Budget separately for these source details.
4. Call `tags.citation(row)` inside the callback to get a citation with the
   tag and catalogue handle. Rows without a tagged source give `.None`.
   When the reader asks for an omitted passage, open a browser with a fresh
   grant for that file in the same store and collection. Pass the citation
   to `tags.read_citation`. It returns the whole paragraph or `.None` if the
   source or scope no longer matches. The earlier selection stays intact.
   If the reader also wants the [enclosing titles](lab/README.md#which-section-does-the-paragraph-belong-to),
   use `tags.read_citation_with_headings` instead. It returns the paragraph
   and a list of titles, outermost first, with the same refusal checks.
   For a [local handoff preview](lab/README.md#preview-a-handoff),
   `tags.citation_headings` returns just those titles. An empty list means
   the passage has no heading. `.None` means the reference failed its check.

The browser checks access and revisions before ranking and again before
the callback. A changed note or revoked grant prevents delivery. Discard
stale jobs and start a new search. If your app saves a copy, check access
and freshness again before showing it later.

## Quick start

This builds the command line program and tags one invented file. It needs no
notes, no model and no other project installed.

From the root of the `blood-hound` checkout, use the commands below.
You need Blood and the Clang C compiler, version 16 or later, to build Hound,
but not to run the finished program. Follow Blood's
[setup steps](https://github.com/anomalyco/blood#get-started). The repository pins
Blood 0.0.30. On POSIX, install it with `blood toolchain install 0.0.30`
and check `blood --version` inside the checkout. The first
`blood` command downloads the packages Hound uses. Each step runs only if the
one before it worked, so a change reported by `git diff` stops the build.

```sh
cd tags &&
blood pkg fetch &&
git diff --exit-code HEAD -- ../package.lock &&
blood pkg fetch --frozen &&
blood check . --offline &&
blood build cli.main --opt 1 -o build/tags &&
./build/tags
```

`--opt 1` avoids a bug in Clang 23.1.5. The last command prints a list of
commands and starts a session that lives only in memory. Enter one line at a
time.

```text
create 0 file local - contractor-42
preview create-tag 1 0 home/kitchen
confirm
find home
preview remove 3 0 home/kitchen
cancel
get 0
quit
```

The first line adds a reference to an invented file. `local` names where it is
kept, `-` means no account and `contractor-42` is a name you make up for it.
Hound does not look for a real file. The number after each edit
command is the catalogue's current revision, shown as `rev`. It stops you from
editing a version you have not seen. The other `0` is the entry's ID.

`find home` prints `#0 file [home/kitchen]`, because `home` includes everything
below it. Cancelling the removal keeps the tag, so `get 0` prints
`#0 file local - contractor-42 [home/kitchen]`. Quitting discards the catalogue.
To keep one on disk, see [Reopen a local catalogue](docs/cli.md#reopen-a-local-catalogue).

- An edit without `preview` applies at once. With `preview`, check it and then
  `confirm` or `cancel`.
- If the revision is out of date, look at the current state and try a new edit.
- Type `kitchen` in a new session for a guided example of note search. It shows
  that taking access away closes an open passage and keeps the tag.

**Exit status 5 means Hound refused at least one command.** Commands after it
still ran, and saved edits stay saved. Read the affected entries back before
retrying. Never replay the whole session. See
[all exit codes](docs/weftbook.md#refusals-and-exit-status) and the
[process test](workflow/refusal.blood).

## What Hound stores and shares

| Information | What happens to it |
| --- | --- |
| Tags and references | Kept in memory, or in a folder you choose with [`--store`](docs/cli.md#reopen-a-local-catalogue). The file is not encrypted. |
| Permission to read a note | Lasts for one session. You choose files again next time. |
| Text of allowed notes | Read when you search or preview. Not saved in the catalogue. |
| Your search words and passages | Stay in Hound for word search. The optional methods below send them to another program or service. |

## Choose a workflow

- **[Tag and search from the command line](docs/cli.md).** Save a catalogue,
  edit tags and allow notes. `collection DIR` chooses a folder without reading
  it. `allow ID RELATIVE.md` allows one file. `revoke ID` ends that access and
  `revoke` ends all of it.
- **[Use the desktop or terminal picker](docs/picker.md).** The picker chooses a
  tag for a saved draft, browses the catalogue, or [carries a tag to another
  device](docs/picker.md#carry-a-tag-to-another-device). To
  attach a tag, check its full name, then press **Ctrl+Enter** on Linux or
  **Command+Return** on macOS. Plain Enter never attaches. [In a terminal](docs/picker.md#in-a-terminal)
  the key is **Ctrl+S**. Another program can [open it for one job](docs/picker.md#from-another-program):
  carry one draft's tag, or review one named file. A [phone version](docs/mobile.md) is an early trial.
- **[Connect an editor](docs/editor-api.md).** Another program can register a
  saved draft and change its tags by exchanging JSON. If tagging fails,
  [check the same draft first](docs/editor-api.md#recovery-and-privacy) and retry
  only the tag.
- **[Carry tags to another device](docs/cli.md#carry-tags-to-another-device).**
  Name the tags, or pick one in the picker. Review them, and move one file yourself. The other device shows
  what would change before you accept. Nothing is sent on its own.

### Search methods

[Word search](docs/picker.md#choose-a-search-method) is always available and
needs no setup. The others are experimental. They run only when you ask, in the
desktop and terminal pickers.

| Method | What you add | Where your words and passages go |
| --- | --- | --- |
| Words | Nothing | They stay in Hound |
| Local model | A [separate program](lab/README.md) and about 600 MB of model files | That program, on your computer |
| Online | The [online program](online/package.blood) and a service account | The service you name |
| Local and online | Both | Both |

Online search sends your words and up to eight tagged passages. Use invented
notes only. Blood's encryption code has not been audited.

The recommended local program is written in Rust and uses ONNX Runtime, a
library for running models. A slower Blood version is the reference. Type
`rerank-demo` in the command line program to see model-style ranking with fixed
invented numbers and no model.

A search result shows that a passage matched. It does not show that someone
approved what it says. Hound keeps notes marked as drafts or proposals, and
conflict copies it recognizes, out of current results. It cannot detect every
conflict. These rules come from Weftbook, a separate set of rules for shared
notes. Its repository needs permission to open, so the
[parts Hound follows are written here](docs/weftbook.md).

## Where other projects fit

You do not need to install any of these yourself.

- The [catalogue](tags/package.blood) uses [local ranking](../ranking/) to
  score only permitted passages. Word search needs no model files. The
  [online caller](online/package.blood) uses the same local ranking code
  for vectors. [Circulation](https://github.com/phren0logy/blood-circulation)
  is a pinned external dependency for the history of edits.
- **Optional.** [Marrow](https://github.com/phren0logy/blood-marrow) is a
  scratchpad that can pass Hound a reference to a saved draft, and open the
  picker to carry that draft's tag. It never sends the draft's text for tagging.
- The optional [Blood worker](lab/worker/package.blood) uses Hound’s
  [embeddings](../embeddings/) and ranking packages.

See [how Marrow, Hound and Circulation fit together](../docs/blood-ecosystem.md).

## Verification

Run from the `tags/` directory. The [workflow](workflow/main.blood) uses
disposable data. The [claims ledger](CLAIMS.md) records what each check covers
and what remains open.

The workflow starts child commands in this directory. They use the shared
Blood pin. The `verify` command scopes checks, tests and lint to this component.
For tools such as Oath that check the compiler on your path, put the
pinned release first in the shell running the check.

```sh
export PATH="$HOME/.blood/toolchains/v0.0.30:$PATH"
```

| Command | Scope |
| --- | --- |
| `blood run tags_workflow.main -- verify` | Locked dependencies, component checks, tests, small proofs, random edit histories, style, builds, and recovery tests of the real programs |
| `blood run tags_workflow.main -- campaign` | 512 longer random edit histories, from seed 42 |
| `blood run tags_workflow.main -- replay TOKEN` | Repeats one failed history exactly |
| `blood run tags_workflow.main -- oath` | A separate proof of the revision rule, with a deliberately wrong version that must fail |

When a random history fails, Blood prints a token that starts with `bt1_`. Put it in
quotes, because it contains spaces. Replay it before changing anything, then add a named
test with the shortest version and an answer worked out independently.

The optional Oath command needs [Blood Oath](https://github.com/komplexkonjugat/blood-oath),
a proof checker whose embedded Blood version matches the workspace.
[Oath 0.7.5](https://github.com/komplexkonjugat/blood-oath/releases/tag/v0.7.5)
used Blood 0.0.27 for the [historical comparison](CLAIMS.md#revision-rule--proved-by-blood-oath).
It cannot run this workflow on Blood 0.0.29.

See [the design](DESIGN.md) for storage assumptions and open work.

## License

[MIT](LICENSE) © 2026 Andrew Nanton
