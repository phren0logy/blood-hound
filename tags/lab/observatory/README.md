# Review the east dome report

These invented notes are for a local rehearsal. Start at the Hound root.
The operator needs Blood 0.0.29 and the pinned packages already cached.
Use a fresh store for each run. Stop on any command error.

```sh
mkdir -p build
blood build cli.main --offline --opt 1 -o build/tags
blood build worker.main --offline --opt 1 -o build/local-search
```

## Choose the files

The operator checks current permission separately. In the paired exercise,
also require a successful Circulation run. Match its output by hand against
this exact list, one ID per line, in order. The optional final entry is
described below. Stop on missing, unknown, repeated or reordered entries.
An ID alone gives no permission. Never turn arbitrary output into paths.

```text
question-base
question-laptop
question-office
report
command
lamp
manual
camera
maintenance
consensus
```

Each ID names a file in [packet](packet/) with the suffix `.md`.
Create references in that order. The numbers in the searches are local
handles starting at zero. The numbers after `create` and `assign` are
catalogue revisions.

```sh
demo=$(mktemp -d)
notes="$PWD/tags/lab/observatory/packet"
./build/tags --init "$demo"
./build/tags --store "$demo" <<'EOF'
create 0 file local - question-base
create-tag 1 0 dome
create 3 file local - question-laptop
assign 4 1 dome
create 5 file local - question-office
assign 6 2 dome
create 7 file local - report
assign 8 3 dome
create 9 file local - command
assign 10 4 dome
create 11 file local - lamp
assign 12 5 dome
create 13 file local - manual
assign 14 6 dome
create 15 file local - camera
assign 16 7 dome
create 17 file local - maintenance
assign 18 8 dome
create 19 file local - consensus
assign 20 9 dome
quit
EOF
```

## Prepare the handoff

Run two searches to stay within eight input passages per request.
Keep just the search results and copies of the ten permitted files for
the reader. Leave the original report untouched. Ask the reader to review
the history and answer both edits with citations in a private note.
Keep these operator instructions out of the handoff.

```sh
printf '#dome east shutter transmission\n' | ./build/local-search words "$demo" 4096 "$notes" 0 question-base.md 1 question-laptop.md 2 question-office.md 3 report.md
printf '#dome east shutter transmission\n' | ./build/local-search words "$demo" 4096 "$notes" 4 command.md 5 lamp.md 6 manual.md 7 camera.md 8 maintenance.md 9 consensus.md
```

Expect six passages then seven. Open the filename under `packet/` and
compare the whole file with the printed SHA-256. The byte range starts
at zero and excludes the upper bound. Passage numbers restart on each
search. Check headings in the original. A missing match proves nothing.
If access or a file changes, discard the output and reassess permission.

## Later delivery

Only when the permitted list adds exactly `trace` at the end and access
still holds, extend the fresh catalogue and search the separate directory.
Give the reader that result and [its source](later/trace.md) to reconsider
the note. Reopen the signed report and check its digest again.

```sh
printf 'create 21 file local - trace\nassign 22 10 dome\nquit\n' | ./build/tags --store "$demo"
printf '#dome transitions\n' | ./build/local-search words "$demo" 4096 "$PWD/tags/lab/observatory/later" 10 trace.md
```

When access was withdrawn before delivery or nothing arrived, use only
the first two searches with the original ten entries. Give the reader
the same handoff in either case. The operator controls what is shared.
This exercise has no automatic link between the tools, isolation of the
checkout, signature verification or protection against timing disclosures.
