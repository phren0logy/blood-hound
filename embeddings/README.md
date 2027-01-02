# Hound embeddings

A search for “Where can I swim?” can find “The pool opens at six.”
The two sentences share no words. Hound’s `embeddings` library turns
pieces of each sentence into lists of numbers called vectors. A search
app can compare those vectors to find passages with a related meaning.

Your app chooses which passages the reader may see, supplies the text
and model files, and ranks the results. The library runs the model on your CPU.
It uses Hound’s ranking package for vector types. You can use your own
scorer and leave out tags.

The short film uses the library’s earlier name, Affinity.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/media/affinity.png">
  <img src="docs/media/affinity.gif" width="960" alt="The app compares numbers from Affinity and picks the pool hours over the towel sale, even though neither note says “swim”.">
</picture>

[Open the 15-second GIF](docs/media/affinity.gif?raw=true)
· [Still image](docs/media/affinity.png)
· [Silent MP4](docs/media/affinity.mp4?raw=true)
· [Animated WebP](docs/media/affinity.webp?raw=true)
· [Follow the examples](#how-the-examples-work)

This experimental [Blood](https://github.com/anomalyco/blood)
library supports [Perplexity Late 0.6B](https://huggingface.co/perplexity-ai/pplx-embed-v2-late-0.6b)
for embeddings and needs no network connection or graphics card for inference.

| To do this | You need |
| --- | --- |
| [Check the library](#try-the-embedding-contract) | Git, Blood and the build tools for your platform |
| [Turn text into vectors](#opt-in-cpu-inference) | Also 2.4 GB of model files. Peak memory was about 4.4 GB in our runs. |
| [Score one question against one passage](lab/PAIR.md) | A different, 91 MB model. Plain ASCII text only. |

## How the examples work

Imagine searching for **Where can I swim?** Your app supplies the question
and two passages. The encoder produces vectors for all three texts.
The bars in the film represent invented values. The table below uses
[invented vectors](DESIGN.md#shared-synthetic-examples) with
two numbers each so you can check the arithmetic. The real model uses 128.

| Text | Example vectors | Best matches for the two question vectors |
| --- | --- | --- |
| Where can I swim? | `[1,0]` and `[0,1]` | — |
| The pool opens at six. | `[1,0]` and `[0,1]` | 1 + 1 = 2 |
| Towels are on sale. | `[1,0]` | 1 + 0 = 1 |

The app finds each question vector’s best match in a passage and adds
the two scores. In this example only, the two different vectors score
zero against each other. The pool passage matches both question vectors.

**What if the last digit gets cut off?** In a separate word search for
`move 1`, passage A says `move` and passage B says `move … 1`. The dots
stand for a long run of musical symbols. Without the final digit the
passages tie and A comes first. With it, B matches both terms and comes
first. The same thing happens if the long text is the question instead.
In [both tests](https://github.com/phren0logy/blood-avidity/blob/6b4ae577b70815bbca5757fafb8a316ed29f5d2e/lab/interop/joint/unicode.blood),
the model would see the same token IDs with or without that last digit.
Both long texts [already exceed the token limit](CLAIMS.md#observed--how-many-ids-the-final-digit-costs)
before the final digit. It matters because it changes the word search.

In this [worker example](CLAIMS.md#observed--worker-refusal-before-the-first-lookup),
the app loads the model and asks the encoder to check the question and
each distinct passage before computing vectors.
Passage A fits, but B is too long. The worker
[returns no scores for either passage](CLAIMS.md#observed--worker-refusal-before-the-first-lookup).

**Try a shorter input.** Keep the question and A unchanged. Supply just
`move 1` for B in a new request. [All three texts now fit](CLAIMS.md#observed--worker-refusal-before-the-first-lookup).
The worker never silently shortens your text or switches to word search.
You can choose word search to keep the original.

## Try the embedding contract

Here an **embedding** is an ordered list of vectors for one text.
The contract describes the format of the vectors and the information that
travels with them. You can check it on your computer without model files.

To build the library or a program that uses it, follow Blood's
[setup steps](https://github.com/anomalyco/blood#get-started).
Linux needs Clang 16 or later. On macOS, install the Xcode Command Line
Tools. Start in the `embeddings/` directory of your `blood-hound` checkout.
Run the commands here. The shared [workspace file](../workspace.blood)
pins Blood 0.0.30. On a trusted POSIX checkout you can install that version
with `blood toolchain install 0.0.30` if it is missing.

```sh
blood --version &&
blood pkg fetch &&
git diff --exit-code HEAD -- ../package.lock &&
blood pkg fetch --frozen &&
blood test . -k 'axes-v1'
```

`blood pkg fetch` checks the workspace dependencies, including
[Blood's regex package](embeddings/package.blood). If `package.lock` differs from the committed version,
Git shows the change and the commands stop before testing. Review the
difference before continuing. On success, look for `passed=1 failed=0`.

The [test](embeddings/embedding_tests.blood) uses invented vectors with two
numbers each. It checks that a question and three passages keep their values,
their role and the position of each token. A **token** is a word or part of a
word as the model sees it. This checks the format without running a model.
Hound’s ranking package checks the same examples from its side.
See the [expected scores](DESIGN.md#shared-synthetic-examples).

## Use the library on its own

The [library package](embeddings/package.blood) lives in
`embeddings/embeddings/` relative to the repository root. The outer directory
contains the examples and checks. Hound keeps the pin and lock at the
repository root. To add the library to another Blood workspace, copy
the inner `embeddings/` package with its [MIT notice](LICENSE) and
[Unicode license](embeddings/unicode9.LICENSE.txt). Copy
[`package.blood`](../ranking/ranking/package.blood),
[`lib.blood`](../ranking/ranking/lib.blood),
[`maxsim.blood`](../ranking/ranking/maxsim.blood) and the
[ranking license](../ranking/LICENSE) into a sibling `ranking/` directory.
List `"embeddings"` and `"ranking"` in the workspace’s `members`. An
encoding-only caller needs this entry in its `deps`.

```blood
Dep { name: "embeddings", caps: [.Scheduler] }
```

Include `.Scheduler` in the caller’s capabilities for parallel inference.
See the [example manifest](examples/encode_demo/package.blood) and
[caller](examples/encode_demo/main.blood). Update your workspace lock with
`blood pkg lock` and review the dependency before building.

If your app used the former `affinity` package, change the dependency name
and code references such as `affinity.Embedding` to `embeddings.Embedding`.
Keep the [vector space identifier](DESIGN.md#unicode-input) exactly as stored.
The package rename leaves the model and vector format unchanged.

## Verification

The [workflow](workflow/main.blood) checks the shared lock and the
embeddings packages, runs the tests without cached results, checks style
and builds `encode-demo`. It needs no model files. Each child command
uses the workspace pin even when the host default differs.

```sh
blood run embeddings_workflow.main -- verify
```

## Opt-in CPU inference

The library never downloads a model. Get these three files yourself from the
[exact version it supports](https://huggingface.co/perplexity-ai/pplx-embed-v2-late-0.6b/tree/7bba8e7cf2075dec747fa8557f41eb90e70361ed)
and keep the same folder layout. The [loader](embeddings/cpu.blood) checks each
size and SHA-256 fingerprint and refuses any other file.

| File | Bytes |
| --- | ---: |
| `model.safetensors` | 2,377,321,184 |
| `1_Dense/model.safetensors` | 524,376 |
| `tokenizer.json` | 19,989,705 |

The [example program](examples/encode_demo/main.blood) reads those files,
loads the model once and encodes “café” as a query and “A café nearby.”
as a passage. Build it from the embeddings directory and pass the folder
containing the three files.

```sh
blood build encode_demo.main --dev -o encode-demo
./encode-demo /absolute/path/to/model-folder
```

For these two texts it should print

```text
query 3 rows of 128, truncated false
passage 4 rows of 128, truncated false
```

Each row is one vector of 128 numbers. `truncated false` means no text was cut
off. The program shows only the sizes. To score a passage against a question,
pass both sets of vectors to Hound’s ranking package or another compatible scorer.

Keep the loaded model if you have more text to encode. Loading is the slow part
for short text.

If every input must fit, call `model.prepare_complete(role, text)?` for
the question and each distinct passage first. Stop on `.None` if any input
would be cut off. Otherwise pass each saved input to
`model.encode_prepared(move input)?` in the task pool. This checks the
whole request before inference and tokenizes each input once.

### If it fails

- **`std.sys.IoError`** while reading a file means the program could not read
  it. Check the folder path, the `1_Dense` subfolder and file permissions.
- **`embeddings.AssetError`** means a model file is missing data, damaged or from
  another version. Replace it with the exact file. The loader never substitutes one.
- **`SpecialToken`** means the text contains a reserved marker, for example
  `[D]` followed by a space.
  Pass plain text. The encoder adds the marker for the selected role.
- **`truncated` is true** when the text was too long and its end was ignored.
  Check this on both sides before comparing. Use a shorter passage.
- **It is slow.** One short question took about 0.1 seconds once loaded, using eight
  threads on one desktop processor. One passage at the 4,096-token limit took
  [147 seconds](CLAIMS.md#observed--one-full-unicode-document-by-stage) with
  four threads. Set a time limit in your program.

Pass only [text the user selected](docs/weftbook.md). Treat the vectors as
private too, since they are made from that text. The caller also sets the
[number of threads](CLAIMS.md#observed--native-worker-task-budget).

## How callers use the vectors

Hound’s ranking package can compare vectors with a method called MaxSim.
It adds up the best match for each token of the question. The app still
needs to check access and source freshness before it shows a result.

To call the scorer or name `ranking.Role`, add `Dep { name: "ranking", caps: [] }`
to your caller’s `deps`. Pass `.Query` and `.Document` to the encoder, then
call `ranking.maxsim(query.as_tokens(), document.as_tokens())?`. The views
borrow both embeddings, so keep them alive through scoring.

The [local Blood worker](../tags/lab/worker/main.blood)
checks the question and every distinct passage before running inference.
If any would be cut off, it rejects the whole request. Otherwise it encodes
the inputs and asks the ranking library to order the passages.

The [MiniLM scorer](lab/PAIR.md) reads one question and one passage together
and returns a score. [Comparing it with MaxSim ranking](DESIGN.md#outstanding-work)
remains open.

See [how Marrow, Hound and Circulation fit together](../docs/blood-ecosystem.md).

## What has been checked

These checks compare numbers with other implementations. They do not show that
the model finds the right passage for your text.

- **The supported model.** The [CPU replay](DESIGN.md#pinned-cpu-replay) checks
  seven more configuration files. [Separate calculations in Blood](CLAIMS.md#observed--independent-passage-vectors)
  agreed on the tested passages. A [comparison with the original code](CLAIMS.md#sampled--upstream-f32-replay)
  passed for two fixed inputs. [Twelve Unicode examples](lab/tokenizer_tests.blood)
  split into the same tokens as the original, as questions and as passages.
- **Graphics card experiments.** These are not part of the library. They cover
  [one projection step](CLAIMS.md#sampled--webgpu-projection-and-readback) against
  a [CPU reference](embeddings/signed_projection_tests.blood),
  [seven operations of one layer](CLAIMS.md#sampled--hybrid-06b-layer-on-rtx-4090)
  and a [program that stays loaded](CLAIMS.md#sampled--persistent-gpu-worker)
  across texts of different lengths.
- **A larger 9B model.** This is a [study](DESIGN.md#bounded-9b-feasibility), not
  a supported option. Checks passed on one [document](CLAIMS.md#sampled--9b-document-replay)
  and on [four-row](CLAIMS.md#sampled--9b-query-replay) and
  [nine-row](CLAIMS.md#sampled--9b-tile-boundary) questions. A
  [65-row question](CLAIMS.md#observed--9b-attention-boundary) exceeded the error
  limit at layer 32. An [RTX 4090](CLAIMS.md#observed--persistent-9b-gpu-buffers)
  could keep part of 16 layers in memory. Keeping all 32 ran out.

See the [vector format](DESIGN.md#embedding-contract-v1),
[claims and measurements](CLAIMS.md) and [project instructions](AGENTS.md).

## License

[MIT](LICENSE) © 2026 Andrew Nanton. Model weights are distributed separately under
their respective terms.
