# Optional local search workers

Hound is a local catalogue that can search notes you allow. Its ordinary
search matches words and needs nothing from this folder. A **worker** here is a
separate program that uses a language model to match by meaning. It runs on
your own computer. Hound starts it only when you ask, and sends it your
question and the permitted passages.

Use the [ONNX worker](#onnx-worker) for searching. Keep the
[Blood worker](#blood-worker) as the reference its scores are checked against.
Both read the same request and print a reply in the same format, so either can be
passed to the picker's `--worker`. Scores differ slightly, and close results can
change places. The later sections record past trials and debugging
steps. You do not need them to search.

## ONNX worker

[This worker](onnx/src/main.rs) is Rust, a stopgap until a Blood library can
run the model as fast. It runs a third-party 8-bit conversion of the same MIT
licensed model on ONNX Runtime. It needs about 600 MB of disk for the model and
580 to 650 MB of memory during a search. Run these commands from this directory. On
a Mac the build also needs Apple's command line tools. The
downloads are the only step that contacts Hugging Face.

```sh
FROM=https://huggingface.co/nynefold/pplx-embed-v2-late-0.6b-ONNX/resolve/3256b8e267521ff0ea01c32477483fb46af73819
TO="$HOME/.cache/blood-fibril/pplx-late-int8-3256b8e"
mkdir -p "$TO"
curl -fL "$FROM/tokenizer.json" -o "$TO/tokenizer.json"
curl -fL "$FROM/e8-w8-rtn-a4/model.onnx" -o "$TO/model.onnx"
curl -fL "$FROM/e8-w8-rtn-a4/model.onnx.data" -o "$TO/model.onnx.data"
(cd onnx && cargo test --release --locked -- --include-ignored && cargo build --release --locked)
```

The first build also downloads a prebuilt ONNX Runtime through the `ort`
crate. The finished worker makes no network requests. It checks the SHA-256
of all three model files on every search and refuses any other bytes. This
catches damage and mix-ups. It does not protect against a program that can
already change your files.

It refuses a repeated passage ID, a reserved model token or text with nothing
to score. It exits 4 if the question or a note has too many tokens for the model, and
2 if the whole request is over 4096 bytes. Messages never quote notes. See the
[measurements](../CLAIMS.md#faster-local-worker-on-9d131e8-plus-this-change--observed).

## Blood worker

The [Blood worker](worker/package.blood) uses Hound’s local embeddings and
ranking packages. Run these commands from `tags/lab/`.

```sh
blood pkg fetch --frozen
blood check . --offline
blood test .
blood build worker.main --opt 1 --symbols --offline -o "$PWD/local-search"
```

The tests use synthetic rows and require no model files. Follow the
[picker instructions](../docs/picker.md#optional-local-search)
for explicit grants, with `lab/local-search` as the worker. The [worker](worker/main.blood) reads `tokenizer.json`,
`1_Dense/model.safetensors` and `model.safetensors` from
`~/.cache/blood-affinity/7bba8e7cf2075dec747fa8557f41eb90e70361ed`.
There is no automatic download. The [standalone
measurement](../CLAIMS.md#distinct-document-worker-on-9440e29-plus-the-lab-pin)
covers one request. Keep the deadline and lexical fallback.

## Search a tag and read a passage

Run this example from the Hound repository root. The `words` command
needs no model files. Both invented notes contain “pool”, but only the
first has the `trip` tag.

```sh
mkdir -p build
blood build cli.main --offline --opt 1 -o build/tags
blood build worker.main --offline --opt 1 -o build/local-search
demo=$(mktemp -d)
mkdir "$demo/store" "$demo/notes"
printf '# Hours\nThe pool opens at six.\n\nTowels are on sale.\n' > "$demo/notes/visit.md"
printf 'Swim in the pool outside the tag.\n' > "$demo/notes/other.md"
./build/tags --init "$demo/store"
printf 'create 0 file local - visit\ncreate-tag 1 0 trip\ncreate 3 file local - other\nquit\n' |
  ./build/tags --store "$demo/store"
printf '#trip pool\n' |
  ./build/local-search words "$demo/store" 22 "$demo/notes" 0 visit.md 1 other.md
```

The command reads one `#tag question` from standard input, up to 4,096
bytes including any final newline. After the store and text budget, give
the notes directory and one local handle and relative filename per grant.
Each note can be up to 1 MiB. `words` searches every current paragraph in
the granted files matching the tag. Even if only paragraph nine matches,
you can read it with a budget just large enough for that paragraph.

The example shows “The pool opens at six.” under “Hours”
in `visit.md`, from byte 8 up to but excluding byte 30. It includes the
whole-file SHA-256 so you can check the revision. Strings are JSON quoted.
Changing 22 to 21 leaves out the whole passage. You still see its source,
rank, length and the number of bytes left when it was skipped.

To open a skipped passage later, put `--citations` before `words` or
`answers`. This adds one JSON line per omission. Try it with 21 bytes.

```sh
printf '#trip pool\n' |
  ./build/local-search --citations words "$demo/store" 21 "$demo/notes" 0 visit.md 1 other.md
```

Copy the JSON after `Citation` into `$demo/citation.json`. Check that you
still have permission to read `visit.md`. Give `open` only that file and
its original catalogue handle. The `p1` label belongs to the search.

```sh
./build/local-search open "$demo/store" "$demo/notes" 0 visit.md < "$demo/citation.json"
```

This separate read prints the checked citation and “The pool opens at six.”
It leaves the first results in place and runs no model or ranking.
Keep the same store and collection. The citation identifies a tag, local
handle, relative file, whole-file SHA-256 and exact paragraph range. It
grants no access and cannot prove which results a previous search omitted.
Supply one JSON object on standard input (up to 65,536 bytes). A stale
revision, removed tag, mismatched grant or invalid citation gives status 5
and empty stdout. Check access and search again. Missing or extra file
arguments give usage and status 2.

### Which section does the paragraph belong to?

If two sections use the same title, put `--headings` immediately after
`open`. This reveals the enclosing titles from the same checked note.
The [garden example](worker/open_tests.blood) has two “Water” sections
that both say “Use mist.” The extra line for the second passage reads
`Headings ["Glasshouse","West bed","Water"]`. The first says “East bed”
in place of “West bed”. An unheaded passage gives `Headings []`.

The titles follow the [reader’s Markdown rules](../DESIGN.md#source-and-handoff-rules).
Even a full path can repeat. Keep the citation’s file digest and byte
range to identify the passage. A change to a parent heading invalidates
the old citation. See `local-search --help` for argument order.

### Preview a handoff

To select a passage you can already see, use `--all-citations` before
`words` or `answers`. Keep the same text budget. Each shown or omitted
match gets a `Citation` line. Use `--citations` for omissions alone.

```sh
printf '#trip pool towels\n' |
  ./build/local-search --all-citations words "$demo/store" 22 "$demo/notes" 0 visit.md 1 other.md
```

The opening time fits. The towel paragraph does not. To point someone
to the hours alone, take the JSON after the first `Citation` and put it
in the `citations` array. Save this example as `$demo/plan.json`. To
select both, add the second object after a comma in the same array.

```json
{
  "task": "Plan a swim",
  "constraints": "Stay within opening hours",
  "citations": [{
    "tag": "trip",
    "item": 0,
    "relative": "visit.md",
    "digest": "5614711efcd27ae0b23d1fd36eede220ef2183d5a3702ec527ced41707ebe404",
    "start": 8,
    "end": 30
  }],
  "gaps": "Closing time unknown",
  "return_to": "Trip planner"
}
```

```sh
./build/local-search gather "$demo/store" "$demo/notes" 0 visit.md < "$demo/plan.json"
```

The local preview shows your four text fields, the checked reference
and `Headings ["Hours"]`. Use nonblank strings and one to eight citations
in the order you want, within 65,536 bytes of JSON. Grant each selected
file once, even if you chose several paragraphs from it. A grant alone
never adds a reference.

The destination is a label. Gather sends nothing and leaves the notes
alone. Keep the plan and preview local. They reveal your own input,
relative filenames and titles. Sharing requires separate permission.
If any check fails, the command prints no preview and exits 5. Check
the grants, repeat the search and select again. Even changing just the
towel sentence invalidates the reference to the hours.

### Check other matches

For one omission, use `--citations` at the original budget to get its
`Citation` JSON, then use [`open` with a current grant](#search-a-tag-and-read-a-passage).
This reads the passage separately and keeps your first results in place.

For every ranked occurrence in one result, repeat the same search with
the same inputs, permissions, ranks and cutoff. Set `TEXT_BYTES` to
the sum of whole UTF-8 passage lengths for every shown and omitted
occurrence, once each. Subtract the start from the end of each checked
byte range or use the original passage length. Leave out JSON encoding,
labels and other output.

In the [bell example](worker/fixture_tests.blood), the ranked passages
for “bell gong peal” are “Bell gong peal by the café.” (28 bytes), “Bell gong at dusk.”
(18 bytes) and “Bell at noon.” (13 bytes). With 20 bytes, the dusk match
fits and the noon line reports 13 needed, 2 left. Adding that 11-byte
shortfall gives 31 bytes. The first passage now fits and leaves 3 bytes,
so dusk disappears and noon is still omitted. At 58 bytes, noon still
falls one byte short. At 59 bytes (28 + 18 + 13), all three fit.

In the [ferry example](worker/fixture_tests.blood), two notices tie for
first place. A 12-byte search shows “Ferry runs.” and points to the Dock
section in `radio.md` at bytes 7 through 33. Open that revision or repeat
with 38 bytes to see “Ferry cancelled due to ice.” Even a zero-byte
search shows both citations. “No matches in the searched passages” means
neither list has entries. A failed search or unavailable note cannot
establish that the ferry is running.

To also search by meaning, use the cached files described above and run
this in the same shell. Here “swim” finds the pool passage even though
the tagged note never uses that word.

```sh
printf '#trip swim\n' |
  BLOOD_THREADS=4 ./build/local-search answers "$demo/store" 22 "$demo/notes" 0 visit.md 1 other.md
```

If the model cannot load, `answers` exits with status 3 and prints no
passages. To search without the model, use `words` and leave out `--depth N`.

By default, [answers](worker/answers.blood) combines every word match with
the passages tied for first by meaning. To include second place as well,
put `--depth 2` immediately after `answers`.

```sh
printf '#trip swim\n' |
  BLOOD_THREADS=4 ./build/local-search --all-citations answers --depth 2 "$demo/store" 64 "$demo/notes" 0 visit.md 1 other.md
```

Give the option once, with a positive decimal rank. Equal scores share a
place. If two passages tie for first, the next ranks third. Depth 2 then
keeps the same semantic matches as depth 1. Every permitted passage in the
tagged set is still scored. Rank measures position within that set and
cannot establish relevance. Check the source before relying on it.

The text budget applies after ranking and may omit even a tied passage.
It excludes labels, quotes and source details. The complete model request, including
the question, passage IDs, text and separators, must fit 4,096 bytes and
contain at most eight passages. If either limit is exceeded, `answers`
exits 5 before loading the model. Use `words` to search the same files
by word. Reducing the output budget cannot shrink the model request.
Both modes recheck access before delivering results. The CPU path also
checks after loading the model. On a change, reopen the permitted notes
and start a fresh search.

With no arguments the worker still reads the picker's request and writes
only scores. Ordinary word search never loads the model.

## Historical scoped CPU trial

The frozen disposable test uses the invented notes, prompts and borrowed embedding
views from [Avidity's joint trial](https://github.com/phren0logy/blood-avidity/tree/ba49a0683927d5c9e6aa9f878628477019a38299/lab/interop).
It exercises a separate, explicitly requested search over a bounded pool.
A lexical miss never starts inference. The default word search has no model
dependency. The current picker can launch the separately built worker above
only on explicit request. The historical trial below uses a different worker.

### Reproduce the historical trial

This trial ran on Blood 0.0.26 and has not been repeated on another version.
Use fresh disposable copies of Hound and Avidity. Check out Avidity
`ba49a0683927d5c9e6aa9f878628477019a38299`. Its joint workspace pins
Affinity `1678ff154814ccca0fce9e22df198182f50bb532` and Avidity
`bd86cf8c4894df9bdda2b35075192be83ad6556f`. Use the existing, locally
provisioned model cache described by that trial. The worker reads only
the tokenizer, dense and base files under
`~/.cache/blood-affinity/7bba8e7cf2075dec747fa8557f41eb90e70361ed`.
It does not download assets.

1. In the `tags` workspace and Avidity's `lab/interop`, run `blood pkg fetch`,
   check `git diff --exit-code HEAD -- package.lock`, then run
   `blood pkg fetch --frozen` and `blood check --offline`.
2. In the disposable interop workspace copy [cpu.blood](cpu.blood) into
   `joint/`. Rename the three `*_tests.blood` files there to `*.blood`
   so the worker can use the fixture helpers. In `joint/package.blood`
   rename `test_deps` to `deps` and set `caps` to
   `[.Fs, .Env, .Stdio, .Clock]`. Move the disposable lock aside, run
   `blood pkg lock`, and confirm the only differences are removal of
   three `test_only` flags. Run `blood pkg fetch`, `blood pkg fetch --frozen`,
   `blood check --offline` and `blood build joint.main -o "$PWD/worker"`.
3. In the disposable Hound copy, add `.Process` to `test_caps` in
   `tags/package.blood` and copy [scoped_tests.blood](scoped_tests.blood)
   into `tags/`. Run from the `tags` workspace with the worker's absolute path.

```sh
FIBRIL_CPU=/absolute/path/to/worker BLOOD_NO_VERDICT_CACHE=1 \
  blood test -k 'optional CPU scope' --show-output
```

This case sends the exact fixed question and two authorized
passages. It reports when model loading finishes. The parent checks that
lexical search completes while the child is live, aborts the first child
and lets the second finish. One result is checked against three independent
copies of the original session. Only the still-authorized copy may display
it. Neither revocation nor supersession can advance the old cursor. These
are simulated intervening actions in the parent and actual CPU inference
in a separate process. No user notes, network service or runtime model
installation are involved.

## Received pond acceptance

The [recorded run](../CLAIMS.md#five-project-pond-acceptance) used the same
worker and original pins. The worker accepts exactly two frozen input
batches. The delivery case uses the recovered Circulation output, never a
reconstructed note. The explicit approval below is scoped to the three
invented files in a disposable directory. For a future authorized run, use
the same setup above and select just this test.

```sh
FIBRIL_DELIVERY=/absolute/path/to/recovered-output \
FIBRIL_APPROVE=garage,pond,orchard \
FIBRIL_CPU=/absolute/path/to/worker BLOOD_NO_VERDICT_CACHE=1 \
  blood test -k 'delivered pond' --show-output
```

Without that approval the test stops before worker launch. A changed
envelope also stops the test. The local query and opaque passage IDs with
their text travel over stdin. Only the load signal and ranked IDs with
scores come back. Hound validates the result against its scoped request
and checks local authority before rendering. The worker has filesystem
access for the model and is a trusted lab process, not a sandbox.

## Picker confirmation probe

Use only a private disposable checkout and private invented stores. The
[probe](picker_trace.blood) records typed text and stable identifiers.
Keep it out of installations and live profiles.

Copy `lab/picker_trace.blood` into `tags/` in the disposable checkout.
In `desktop/main.blood`, directly after `let code = tags.attach(source, i)`
and before writing the reply, insert the following line.

```blood
tags.trace_attempt(source, i, p.query, code)?
```

For the original `90baa57` investigation the first argument is `p.source`,
matching the attach call there. Build with the private renderer and
`blood build desktop.main -o diagnostic-picker`. The invocation and stdout
stay the same. Each completed confirmation appends a JSON line to
`STORE/picker-trace` with query, draft ID, tag ID, canonical name, displayed
revision and transaction code. Cancellation writes no row. Compare the
selected ID with the editor API readback before interpreting a failed
path lookup. A missing row is inconclusive if the process was interrupted
or writing the trace failed after the transaction.

To check the trace in the [desktop process trial](../docs/picker.md#linux-process-checks),
insert this in `workflow/seat.blood` just before the line that calls
`first_key(host, binary, .Existing)`. Cancelling adds no row. The refused stale
attempt names `kitchen/a`, because losing focus clears the choice and one Down
arrow then selects the first match.

```blood
    let expected = ""
    for (tag, name, revision, code) in [("4", "kitchen/a", 5u32, "stale"), ("5", "kitchen/b", 6u32, "ok")] {
        expected.push("{\"query\":\"kitchen\",\"draft\":\"$id\",\"tag\":\"${id.replace(":1", ":$tag")}\",\"name\":\"$name\",\"revision\":$revision,\"code\":\"$code\"}\n")
    }
    let trace = std.sys.Fs.read_text("$dir/picker-trace")?
    if trace != expected { std.sys.Stdio.eprintln(trace); return false }
```
