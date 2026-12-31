# Review the east dome report

Use only these invented notes in a trusted, disposable checkout. The
[demo caller](../worker/observatory.blood) accepts the observatory
producer's exit status and unedited stdout. It runs Hound's word search
without a model, network access or a Circulation dependency.

From the Hound root with Blood 0.0.29 and the pinned packages cached,
run the offline check or build the separate demo. Stop on a failed step.

```sh
blood test tags/lab/worker -k observatory --engine native --offline
mkdir -p build
blood build worker.observatory.main --dev --offline -o build/observatory
./build/observatory --help
```

## Prepare a fresh handoff

In Bash, put the complete command for one invented observatory run in
the `producer` array, including its mode. For example, for a standalone
producer that takes one mode, use `producer=("$binary" absent)`. Keep its
stderr separate. Choose the simulated permission independently before
each run. Use `packet` for the ten [packet files](packet/) or
`packet+trace` to also allow [the later note](later/trace.md).

```bash
run=$(mktemp -d) &&
printf 'packet\n' > "$run/permission" &&
(
  status=0
  "${producer[@]}" > "$run/ids" || status=$?
  ./build/observatory "$status" "$PWD/tags/lab/observatory" "$run/permission" < "$run/ids"
)
```

Only use stdout from a successful handoff. Keep the ID list, permission
file and these instructions with the operator. A refusal exits 5 without
passages. Check the delivery, permissions and notes and start over in a
fresh directory. Never reuse an earlier result after a change.

The producer can exit zero after an interruption. Hound also requires
these exact lines in order, each ending in LF, with only an optional
final `trace` line. It builds a fresh catalogue and uses fixed local
filenames. Received text never supplies a path or grants access.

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

## Check the reader's copy

The two packet searches for `east shutter transmission` return six and
seven passages. Each search has room for eight input passages and a
4,096-byte text budget. Passage numbers restart each time. An absent
or withdrawn trace and a delivered trace revoked before release all
give the same packet output. With delivery and continuing permission,
the separate `transitions` search adds one passage from `trace.md`.

The caller rereads the permission file before reading, before checking
sources and before releasing the combined output. A missing or malformed
permission denies the whole handoff. Hound reopens the permitted sources
and checks their identity and contents, including the original report.
The reader can verify each whole-file SHA-256 and inspect the cited
UTF-8 bytes from the start up to, but excluding, the end. Review both
question edits and cite the original headings. A missing match proves
nothing. Leave the signed report unchanged.

This is a local simulation. The operator supplies the status and pairs it
with the correct output. The caller cannot authenticate that pair, verify
signatures, isolate the checkout, prevent timing disclosures or make a
permission check atomic with writing stdout. It has no real permission
service or delivery receipt.
