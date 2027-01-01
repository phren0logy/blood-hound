# Catalogue and search

Use Hound’s `tags` command to group references and search Markdown notes
you allow. A **reference** stands for a file, web address or draft. It
does not contain the original.

[Build the program](../README.md#quick-start) from the `tags/` directory, then run
`./build/tags`. This starts an empty catalogue in memory. Use invented data
only. Type `demo` to find a file, URL and saved draft under the tag `home` in a
separate example. The item tagged `homework` stays out.

Each command that edits takes the current revision first, shown as `rev`. This
prevents an edit based on an old view.

## Edit tags

Start with an empty session and enter one command per line.

```text
create 0 file local - contractor-42
create 1 url web - https://supplier.invalid
create 2 draft editor alice draft-7
create-tag 3 0 home/kitchen
assign 5 1 home/kitchen
assign 6 2 home/kitchen
alias 7 home/kitchen kitchen
find home
preview remove 8 0 kitchen
cancel
get 0
quit
```

`find home` lists all three references, each marked `[home/kitchen]`. The
catalogue ends at revision 8, and `get 0` shows the tag is still there.

- Use the displayed revision after each edit verb. Only changes advance it.
  Creating a tag advances it by two, once for the tag and once for its use.
  Direct edits apply immediately. Prefix an edit with `preview` to stage it,
  then `confirm` or `cancel`. If another edit changes the revision, inspect
  the catalogue and submit a new edit. Confirmation never retries automatically.
- `create REV KIND NAMESPACE ACCOUNT KEY` accepts `file`, `url`, `draft` or
  `app`. Use `-` for no account and a stable owner key for files. The same
  tuple returns the same session ID. Enter the number without the displayed
  `#`. Arguments are space-separated single tokens.
- `create-tag REV ID TAG` creates a new tag and attaches it. `assign REV ID TAG`
  requires an existing tag or alias. `remove REV ID TAG` removes one
  assignment. `alias REV TAG ALIAS` adds a spelling for an existing tag.
  `find PATH` resolves exact aliases and matches case-sensitive canonical
  paths at slash boundaries. Use `get ID` to inspect the local
  **binding**, the record of what this reference stands for on this computer.
- `help` lists commands. EOF or `quit` discards the default memory-only session.
  The exit status is 5 if any command was refused, even if later ones worked.
  See [refusals and exit status](weftbook.md#refusals-and-exit-status).
- `rename REV TAG NAME` preserves the ID and old spelling. `merge REV TAG SURVIVOR`
  keeps the survivor's ID and combines assignments. Both accept aliases.
  Child paths stay unchanged. Preview a merge with `preview merge REV TAG SURVIVOR`
  before confirming. Both tags must exist. A parent path used in a search
  may have no tag of its own.

## Reopen a local catalogue

Choose an existing private directory for disposable data. Use an absolute
path with no symbolic links. This example uses a new folder inside the ignored
`build` folder. Initialize it once, then use the last command each time.

```sh
mkdir -m 700 build/catalogue
store=$(cd build/catalogue && pwd -P)
./build/tags --init "$store"
./build/tags --store "$store"
```

`--init` prints nothing when it succeeds. To check that edits last, add a
reference, `quit`, reopen with `--store` and run `get 0`.

Each changed edit replaces `catalogue.fibril` before reporting success.
Local handles, bindings, tags and the writer ID survive a restart. Pending
edits, source grants, excerpts and previews do not. Select notes again
after reopening. The file contains **plaintext** reference metadata.
Keep the directory private. Never copy a writer's file to another device
or remove the lock sentinel while the store is in use.

Idle sessions leave the writer lock free. Each write reloads under the lock
and checks its revision. On contention retry after reviewing current state.
Initialization refuses an existing file,
and opening refuses a missing or invalid file (code 4). On an uncertain
save, reopen and check the revision before retrying. The current format is
experimental, limited to 16 MiB and has no migration or backup recovery.
The rename and merge checkpoint uses `fibril-2`. Initialize a fresh,
disposable directory for it. Older images are refused and left intact.

## Try scoped passage search

Type `kitchen` for the complete four-step trial in a disposable memory
filesystem. The contractor note first matches without a tag. The kitchen
filter excludes it until assignment. Revoking access discards a delayed
reply and closes the preview. All four references remain tagged.

The [ranker](../tags/ranker.blood) calls the [local word search library](../../ranking/ranking/lib.blood)
in process. It scores distinct whole query terms and ignores letter case.
Curly quotes, dashes, ellipses and Unicode spaces separate words, as ASCII
punctuation does. Accents still count, so `cafe` misses `café`.
Only authorized passages within the chosen tag scope reach ranking.
Lexical matches can appear even when no source answers the question.
Shared leaders and ties across the display limit are flagged. Type `more`
to show up to ten new passages after rechecking grants, revision and the
previous ranking. Earlier passage numbers remain available through `show`.

### Try supplied-vector reranking

Type `rerank-demo` for an isolated example using invented cabinet quotes
and fixed token vectors. The ranker retrieves four lexical candidates from the
authorized scope and reranks all four before showing two pages of two.
The signed MaxSim score sums the best document-token match for each query
token. Higher scores come first, then ascending passage ID on ties. Zero
and negative scores remain eligible. Scores describe these supplied
vectors only. The demo never loads a model or reads your notes. Ordinary
searches remain lexical.

### Search one note

Create an invented note in the ignored `build` folder. The last command prints
the absolute path to use after `collection` below.

```sh
mkdir -p build/notes
printf '# Kitchen\n\nThe contractor pays to move the sink.\n' > build/notes/quote.md
(cd build/notes && pwd -P)
```

Then start `./build/tags` with an empty session.

```text
create 0 file local - note
collection /absolute/path/to/notes
allow 0 quote.md
search-all move the sink
create-tag 1 0 home/kitchen
search home move the sink
show 1
start home move the sink
revoke
finish GENERATION
find home
quit
```

`search-all` finds the passage before the file has a tag. `show 1` prints its
source, `quote.md`, and the full sentence. A **generation** is the number that
identifies one pending search. Replace `GENERATION` with the one printed by
`start`, for example `10` after `pending search 10`. This simulates delayed
delivery. Expect `discarded`, then `#0 file [home/kitchen]` at revision 2.
The refusal makes the session exit 5 on `quit` even though `find` worked.
The [grant checks](../tags/picker.blood) run on each search or preview.

`search TAG QUERY` and `start TAG QUERY` always take a literal
tag, including `-`. Only `search-all QUERY` and `start-all QUERY` search
all allowed notes. `cancel` and `abort` discard pending edits, searches
and passage previews and report which were present. Rows show at most
160 bytes of each passage. Use `show NUMBER` to inspect full local evidence.

Selecting a directory never scans it. Each `allow` binds one file reference
and authorizes reading the named note. Use `revoke ID` to drop one grant
or `revoke` to clear the collection. Neither cancels a staged catalogue edit.
Use `cancel` to discard that edit.
Both forms of revocation discard pending search results and previews.
Changing a note clears pending evidence and removes that grant on the next
check. Allow it again explicitly. Losing the collection revokes all grants.
Use only trusted disposable directories. See [collection changes](weftbook.md#changing-or-losing-the-collection)
and [source limits](../DESIGN.md#source-and-handoff-rules).

## Carry tags to another device

Each device has its own catalogue. To use the same tag on two of them, carry a
file yourself. There is no networking and nothing is sent on its own. This is
experimental, so use disposable catalogues.

On the first device, name the tags. The review lists everything the file would
contain, **including names a tag no longer uses**. The [desktop and terminal
pickers](picker.md#carry-a-tag-to-another-device) can write this file too, one tag at a time,
and can review and accept one on the other device.

```text
$ ./build/tags --share "$store" sea
tag harbor
harbor is renamed sea
code 4be1d0c2a97f
$ ./build/tags --send "$store" 4be1d0c2a97f tags.txt sea
wrote tags.txt
```

`--send` writes a new file only you can read. It never replaces a file, and a refusal
writes nothing. If the name is taken, choose another. Some USB sticks cannot hold
a file made this way, so write it on your own disk and copy it over.

Move `tags.txt` any way you like. Check that the copy is private too. On the
second device, review what would change there, then accept it. `$store` is now that device's own catalogue.

```text
$ ./build/tags --receive "$store" < tags.txt
new tag sea (also harbor)
code 91c6f03be5d8
$ ./build/tags --accept "$store" 91c6f03be5d8 < tags.txt
saved
```

- Only the tags you name travel, with their other spellings and merges. Files,
  drafts and what you have tagged stay where they are.
- If both devices already had a `home` tag, accepting joins them. A rename or
  merge from the other device can change tags you use. The review lists each
  tag and item that would look different.
- A code covers exactly what you reviewed. If the file or your catalogue changes
  first, the command refuses and you review again. `--accept` with the wrong
  code changes nothing.
- To send changes back, do the same in the other direction. Accepting a file
  twice does no harm. The second review says `nothing new`.
- If the file was made by a different version of Hound, the refusal often says so and what to do.
  Use the same version on both devices and make the file again. Hound does not convert old files.
- A refusal exits 5, says why on stderr and leaves stdout empty. If a save may
  not have finished, run `--receive` again with the same file. `nothing new`
  means Hound can read the changes, even if the directory flush failed.
  Review the result and, if you approve, run `--accept` with the code from
  that review. For a duplicate, this retries the flush without rewriting
  the catalogue. Only `saved` confirms the save.

The file is plain text, and tag names can be private. The code catches changes,
not impostors: accept files only from your own devices. There is no undo.
After sharing, never go back to an older copy of `catalogue.fibril`. Its next
edits would reuse IDs the other device already has, and later files would clash.

## Try offline replication

Type `history` to inspect the current session's operations. Type `exchange`
to run two separate invented catalogues through the pinned
[Circulation](https://github.com/phren0logy/blood-circulation) library.
The first device sends a file reference and one tag. The second receives
an unbound reference, retries the batch and sends a new assignment back.

```text
received 2, retry 0
left: #0 file [home/kitchen, private, quotes]
right: #1 file (unbound) [home/kitchen, quotes]
```

Lists leave out the first device’s local binding (`laptop - local-key`). In an
open session, `get ID` shows a local binding. The receiver never gets the
sender’s. The [regression](../tags/exchange_tests.blood) checks this exact output.

The demo never shares or persists your session. There is no networking.
See the [replay rules and assumptions](../DESIGN.md#circulation-prototype).
