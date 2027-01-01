# Hound ranking

Hound’s `ranking` package ranks passages by counting how many distinct search words
each one contains. Search for `keys` and two notes tie. Add `bike` and
the note about bike keys moves ahead of the note about house keys.

Your app chooses the passages the reader may see and gives each one a
unique ID for this search. The package returns matching IDs and scores,
best first. Your app uses the IDs to show the original passages.
The optional [context package](#collect-source-linked-passages) collects
whole passages that still fit the reader’s permissions and your byte budget.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/media/avidity.png">
  <img src="docs/media/avidity.gif" width="960" alt="Both notes match “keys”. For “bike keys”, the bike note ranks first with two matching words. The house note matches one.">
</picture>

[Open the 15-second GIF](docs/media/avidity.gif?raw=true)
· [Still image](docs/media/avidity.png)
· [Silent MP4](docs/media/avidity.mp4?raw=true)
· [Animated WebP](docs/media/avidity.webp?raw=true)

The film uses the former name Avidity.
[Run the example](#try-lexical-search) to see both scores and how the package
breaks a tie using the IDs.

Hound ranking is an experimental library for programmers using
[Blood](https://github.com/anomalyco/blood), an early-stage programming
language. Use invented text while trying it out.

**Ordinary search matches words.** It needs no model, cannot read files or use
the network, and the [library](ranking/package.blood) has no runtime
package dependencies. An optional second step can reorder passages using numbers from a
language model that you run separately.

## Quick start

Start in the `ranking/` directory of the Hound checkout. This directory
shares the [root workspace](../workspace.blood). The library lives in the
[ranking subdirectory](ranking/package.blood) beside the optional context
package and the verification workflow.
Use Blood 0.0.30 and Clang 16 or later. See the [Blood setup guide](https://github.com/anomalyco/blood#get-started).

Fetch the [test dependency](../package.lock) and check the [word search tests](ranking/lexical_tests.blood).
If the lock changes, review the diff before continuing.

```sh
blood --version &&
blood pkg fetch &&
git diff --exit-code HEAD -- ../package.lock &&
blood pkg fetch --frozen &&
blood test ranking/lexical_tests.blood
```

The last line should report `passed=19 failed=0`. The examples check, for
instance, that `sink` finds “Sink!” and misses “sinking”.

## Verification

To check ranking, context and the joint lab, run the [workflow](workflow/main.blood).
Run `blood run ranking_workflow.main -- verify` or build and launch it separately
as shown below. The workflow prints both compiler identities and stops
before the replay tests if the temporary package uses a different compiler.

```sh
mkdir -p .blood &&
blood build ranking_workflow.main -o .blood/verify-pin &&
.blood/verify-pin verify
```

This tests the ranking component and looks for style problems. It also checks a
[recorded exchange with a model program](workflow/readback.blood) and
[repeats the festival experiments](docs/experiments.md#replay-the-lexical-experiments)
in a temporary package. Only the tests use Blood's `verify` package to
[check word boundaries](CLAIMS.md#scanner-cursor-and-utf-8-boundaries).

## Collect source-linked passages

Use the optional [context package](context/package.blood) when you want
the text behind word search results. It needs only `ranking`. Neither
package needs a model, file access or a network connection.

Pass the hits from `ranking.lexical`, the passages still allowed **for this
request**, and a UTF-8 text byte limit to [`context.select`](context/lib.blood).
Keep a separate ID for each occurrence, even when two passages say the
same thing. Your app keeps the link from each ID to its source, revision
and range. Recheck access and freshness before sharing the result. Never
reuse an ID for a changed passage.

The selector considers each hit ID once, in first-hit order. It ignores
hits missing from the allowed list and never adds passages beyond the
original search cutoff. Empty or duplicate IDs in the allowed list fail
the request.

- `passages` contains whole passages that fit, in hit order. The selector
  keeps looking after a skip. Allow extra space for IDs, separators and
  formatting because the byte limit counts only text.
- `omitted_ids` lists the request-local IDs of allowed hits skipped for
  space, in hit order. It carries no skipped text, source details or scores.
  `omitted_for_budget` is true exactly when this list has entries.

In the [runnable example](context/lib_tests.blood), a search for “café hours”
ranks a draft first. Access to the draft expires. With 32 bytes left, the
app gets “Café closed” from the board and “Café open” from both the desk
and the gate. With 10 bytes, only the desk note fits. The app can ask
the caller to recheck `board` and `gate` by ID. A partial result cannot
settle the disagreement.

The “gate hours” example shows why the original cutoff matters. After
access to `x` expires, nine bytes fit only `b` (“Gate open”). A three-hit
search leaves out `a` (“Gate closed”) for space. A four-hit search also
leaves out `c`, a separate copy of “Gate open”. The reader gets `["a"]`
or `["a", "c"]` respectively. Neither list includes `x` or the allowed
passage `d` that fell below both cutoffs.

```sh
blood test context/lib_tests.blood --engine native
```

## Try lexical search

Word search matches whole words. To try the local package without editing
your checkout, start in the component directory after the quick start.
These commands copy the library into a temporary workspace and give the
example a local dependency on `ranking`.

```sh
demo=$(mktemp -d) &&
mkdir "$demo/ranking" &&
cp ranking/package.blood ranking/lib.blood ranking/maxsim.blood "$demo/ranking/" &&
cp ../package.lock "$demo/" &&
cd "$demo" &&
printf 'Workspace { members: ["ranking", "search_demo"], toolchain: "0.0.30" }\n' > workspace.blood &&
blood new search_demo &&
cd search_demo &&
blood pkg add ../ranking --offline
```

Replace the generated `main.blood` with this example. The package sees
only the three passages you supply.

```blood
namespace search_demo

priv fn search(query: str, limit: u64) -> Vec<ranking.Hit> fails { ranking.InputError } {
    let passages = [
        ranking.Passage { id: "p1", text: "House keys by the door." },
        ranking.Passage { id: "p2", text: "Bike keys in the blue bowl." },
        ranking.Passage { id: "p3", text: "Last train at six." }
    ]
    ranking.lexical(query, limit, passages)?
}

pub fn main() needs { std.sys.Stdio } fails { std.sys.IoError, ranking.InputError } {
    for query in ["keys", "bike keys"] {
        std.sys.Stdio.write_out("$query\n")?
        for h in search(query, 3)? {
            std.sys.Stdio.write_out("${h.id} ${h.score}\n")?
        }
    }
}

test "adding bike breaks the tie and removing it restores both results" {
    let tied = search("keys", 3)?
    assert tied.len() == 2 && tied[0].id == "p1" && tied[1].id == "p2"
    assert tied[0].score == 1 && tied[1].score == 1
    let best = search("bike keys", 1)?
    assert best.len() == 1 && best[0].id == "p2" && best[0].score == 2
    assert search("keys", 3)? == tied
}
```

Run `blood test main.blood` to check the tie, the one-result limit and the return to
the original search. Then `blood run search_demo.main` prints

```text
keys
p1 1
p2 1
bike keys
p2 2
p1 1
```

**The first row changes meaning.** After you remove `bike`, the first row
refers to the house keys again. Clear the previous preview when the query
changes. If searches run asynchronously, give each request a fresh ID and
ignore replies to earlier requests, even when the query text repeats.
Resolve the selected passage ID within the current request and recheck
access before displaying the text.

[`lexical`](ranking/lib.blood) splits questions and passages at whitespace,
ASCII punctuation and [common typographic marks](DESIGN.md#word-boundaries).
For example, `saffron` matches “saffron” inside curly quotes and `tile`
matches `sink—tile`. Search ignores simple case differences, so `café`
finds `CAFÉ`. Accents still matter. Plain `cafe` misses both, and an
`e` followed by a separate accent still differs from `é`.
Each distinct word of the question counts once, however
often it appears. Passages with no matching word are left out. Equal scores are
ordered by ID, comparing bytes. The limit applies last. Keep the original
passage and its byte range for display. Case folding can change the length
of a word, and two IDs that look alike can have different bytes.

## Handle a miss or refusal

- **No hits.** Say that no words matched in the passages you searched. This
  does not show that the answer is absent. Do not widen the selection to compensate.
- **The source changed.** Your program must remember which file, version and
  range each ID stands for. If any of these changed, or access did, discard the
  results and start again with passages the user may still see.
- **Invalid request.** A zero limit, an empty ID or a duplicate ID rejects the
  whole call. Fix the input and retry. See the [contract](DESIGN.md#lexical-v1-contract).

A high score means the words match. It does not mean the passage is correct,
current or approved. The [rules for showing and sharing results](docs/weftbook.md)
cover drafts and disputed claims. They come from Weftbook, a separate set of
rules for shared notes. You do not need its repository.

## Reorder results with a model

This step is optional. Some language models turn each piece of a text into a
**vector**, a list of numbers. [`maxsim` and `rerank`](ranking/maxsim.blood)
compare the vectors of a question with those of each passage. For every piece
of the question, MaxSim takes its best match in the passage and adds these up.

The ranking package does not run a model. You supply the vectors, and both sides must come
from the same model setup. [Hound embeddings](../embeddings/) can produce
them. The
[joint lab](lab/interop/joint/package.blood) shows the two together.

- [Limit how many passages you score](DESIGN.md#supported-opt-in-reranking).
- Scores can be zero or negative, and those passages are kept.
- If a vector is invalid, discard the result and rebuild the inputs. Word
  search is a separate call and still works.
- Reordering cannot bring back a passage that was never in the list.

### What the trials found

Word search remains the default. The trials are small and use invented text.

| Trial | Result |
| --- | --- |
| [50 festival questions](CLAIMS.md#festival-baseline--observed) | Word search put 23 of the wanted passages in the first five. [Changing only the IDs](CLAIMS.md#expansion-cost-and-id-sensitivity--observed) moved that between 22 and 32, because IDs settle ties. |
| [12 repair questions](CLAIMS.md#first-model-trial) | Reordering raised the number in first place from **7 to 10**. Two wanted passages were not in the list to reorder. |
| Six questions with no answer, in the same trial | Every one still returned results. A result does not mean there is an answer. |

An independent custodian graded the repair trial. The answers were already
public and the ranking team had received them, so it was not a blind test. The
[upstream comparison](CLAIMS.md#independent-final-row-scoring--observed) found
that two ways of computing MaxSim gave the same score on vectors from the
original model for one pair of texts. For that same invented pair, the
[native CPU comparison](CLAIMS.md#native-cpu-score-comparison) found a
score difference below 0.000000084. One pair cannot tell us whether
two encoders will rank a list of passages in the same order.

To repeat the development results and test the grader's refusals, use the
[experiment guide](docs/experiments.md).

## Where other projects fit

[Hound tags](../tags/) gives the local ranking package only permitted
passages under temporary IDs. It rechecks access before showing a result.
The [joint lab](lab/interop/joint/package.blood) uses the same local
ranking and embeddings libraries.

For [local search in the picker](../tags/docs/picker.md#optional-local-search),
start the picker with `--worker ABSOLUTE_PATH` and name the allowed files
with `--notes`. Type `#tag words` and check that **Local model** is selected.
Press Ctrl+Enter on Linux or Command+Return on macOS. Online and combined
searches also send the question and passage text to the configured service.

The local program receives the question and all permitted passages under
that tag, even those that share no word with it. The picker rejects requests
over eight passages or 4,096 bytes before sending them. Press Enter or Return
to search by words. A miss or failure never switches methods automatically.
The [Blood worker](../tags/lab/worker/package.blood) uses both local packages.
See the [earlier recorded check](CLAIMS.md#scoped-unicode-worker-replay--observed).

See [how Marrow, Hound and Circulation fit together](../docs/blood-ecosystem.md), the
[design](DESIGN.md), the [evidence and its limits](CLAIMS.md) and the
[contributor instructions](AGENTS.md).

## License

[MIT](LICENSE) © 2026 Andrew Nanton.
