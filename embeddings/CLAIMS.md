# Claims and evidence

## Observed · Borrowed token views

On Blood 0.0.30 (`b47e811c`), the [native truncation test](embeddings/embedding_tests.blood)
at blob `1b5868aa` checked the role, clipping flag, identities, shape, values
and positions of two invented rows. Forcing the flag to false failed the
assertion. Restoring [the conversion](embeddings/embedding.blood) at blob
`fd7d989d` passed. The [joint scoring test](../ranking/lab/interop/joint/axes_tests.blood)
also passed with its zero allocation and buffer copy budgets. These examples
cover the handoff to ranking. They do not establish trained model accuracy.

## Blood 0.0.29 · observed

On Linux at `fcda72a` with the upgraded pin and lock, Blood 0.0.29
(`60aab0c7`) passed 110 tests in the [workflow](workflow/main.blood) and
built the encoding demo. No model weights or Oath proofs were revalidated.

## Observed · Package rename and vector identity

The public package and namespace are now `embeddings`. Earlier results
below retain their original project names, blob IDs and diagnostics.
Relative links point to the corresponding sources in Hound.

On Linux with Blood 0.0.27 (#b574eb11), the [native retry test](embeddings/stack_tests.blood)
at blob `5f727f2a` checked the original model revision and exact
[space identifier](DESIGN.md#unicode-input) on both roles using invented
weights. Changing only the `affinity` portion to `embeddings` in a disposable
copy of the [encoder](embeddings/cpu.blood) failed the space assertion.
Restoring blob `4f8ba084` restored the passing result.

The [example program](examples/encode_demo/main.blood) at blob `f9fa13a3`
built against the local package. With three invented files and an undersized
projection it exited 1 with `blood failure: embeddings.AssetError`, wrote
nothing to standard output and left all three files unchanged. These checks
cover metadata and refusal before inference. They establish no trained-model
accuracy or retrieval quality.

## Earlier verification records

Use the [pinned release](AGENTS.md#embeddings-workflow) and run
[the pinned verification workflow](README.md#verification). The then-unpinned workspace was checked
on 2026-12-29 with the default Blood 0.0.27 (#b574eb11) and first-party
regex locked in [package.lock](../package.lock). Compiler versions below
identify the runs that produced the evidence. Local source revisions
by Git blob follow.

| File | Blob |
| --- | --- |
| [Matrix](embeddings/lib.blood) | `6c7d4487ce913b994bb8d6133f0b13bb61577408` |
| [Embedding](embeddings/embedding.blood) | `33c0f4b9e0e585f80482c687123d00a7bd1dc873` |
| [Matrix tests](embeddings/lib_tests.blood) | `3f3009a4c23b43b4848003ecf40f0b38b577555c` |
| [Embedding tests](embeddings/embedding_tests.blood) | `b0f2516234f9fe4c94b2a59e7c948e0eb7b420e7` |

## Observed · Pinned verification subprocesses

On Linux with Blood 0.0.28 (#de7e0ab5) as the host default and 0.0.27
(#b574eb11) pinned, `blood run workflow.main -- verify` at 055307d
started under 0.0.27 but the nested frozen fetch expected 0.0.28.
The [workflow](workflow/main.blood) now omits the launcher's internal
`BLOOD_TOOLCHAIN_ACTIVE` recursion marker from each child environment.
The same command passed all 110 uncached tests without changing the
lock. In a disposable copy, substituting a 0.0.28 regex ref failed
with exit 1 and left the altered lock untouched. Restoring the original
lock restored verification. Recheck this launcher behavior on upgrades.

## Sampled · Blood 0.0.27 behavior

Native Linux checks over 26dbdc8 used Blood 0.0.27 (#b574eb11).
The [NFC test](embeddings/nfc_tests.blood) uses the new Unicode 18
`std.text.compose` and `combining_class` as controls. They compose
U+11935 and U+11930 into U+11938 and assign class 220 to U+08D3.
The pinned Unicode 9 encoder keeps the pair separate and treats U+08D3
as a starter. Replacing its tables would change model inputs.
The [scanner](embeddings/late.blood) uses Unicode categories through
`regex.pattern_unicode`. It never requests a PCRE script property.
The [mixed-script test](embeddings/late_tests.blood) keeps あーア together
and separates the following digit.

The [synthetic MiniLM test](embeddings/bert_tests.blood) calls `score` with
zero embeddings, no transformer blocks and a classifier reading lane zero.
It rejects classifier overflow. After restoring the classifier it checks
the f32 result of f64 tanh at both signs of zero, 2⁻²⁰, 1 and 20 by
numeric equality. Removing tanh in a disposable copy failed at −1.
GELU calls f64 erfc, outside the changed f32 path. These checks need
native task support and establish no trained-model parity.

The [9B lab](lab/nine_tests.blood) passed its synthetic role, replay
refusal and 65-row attention tests. Serial and parallel outputs agreed
bit for bit. No model files or GPU were used for these checks.

## Observed · Projection refusal in Fibril's optional worker

The [worker](https://github.com/phren0logy/blood-fibril/blob/b785d981c4c8328d83a486d8376655d16d6a34eb/lab/worker/main.blood)
must return no ranked rows when the projection digest fails. On 2026-12-29
on beefmarchy, the [process test](lab/worker_tests.blood) passed with
Fibril b785d98 and both its Affinity pin 7acff29 and candidate 056ca9a.
The candidate lock changed only Affinity's revision and content hash.
Both workers exited with a nonzero code, empty stdout and only
`blood failure: affinity.AssetError` on stderr. All three invented
files remained byte-identical. The [loader](embeddings/cpu.blood)
checks the 524,376-byte projection before parsing any tensors.
The [unit test](embeddings/cpu_tests.blood) checks the specific
`WrongDense` variant. This process check ends before inference.
Fibril owns clearing visible results and handling lexical retry.

To repeat with Blood 0.0.26 on Linux, build the
[optional worker](https://github.com/phren0logy/blood-fibril/blob/b785d981c4c8328d83a486d8376655d16d6a34eb/lab/README.md#blood-worker)
with `--opt 1 --symbols`. Use a separate disposable lab copy for the
candidate, replacing only the Affinity revision and running `blood pkg lock`
before frozen fetch. In a disposable Affinity checkout, copy
`lab/worker_tests.blood` into `workflow/` and add `test_caps: [.Fs]`
to `workflow/package.blood`. For each trusted executable, set
`AFFINITY_TEST_WORKER` to its absolute path and run
`BLOOD_NO_VERDICT_CACHE=1 blood test --engine native -k 'worker refuses'`.
The child gets a fresh temporary home and a five-second deadline.

## Observed · Reusing an encoder after partial projection

On Linux with native Blood 0.0.26, the [CPU retry test](embeddings/stack_tests.blood)
at test blob `cec6730a4e75139e386c9aaf8e1459ffbe6b6d8f` called
`LateCpu.encode` three times on one invented encoder. A single scalar
per token, no attention layers and a unit projection make each nonzero
output the sign of its input. Query `a` returned `[1, 1]`. Document `ac`
failed with `ZeroProjection` on the final token after two nonzero rows.
Document `!ba` then returned exactly `[-1, -1, 1]` at positions
`[0, 2, 3]`, and the original query still held `[1, 1]`.
This checks an in-process retry. Fibril starts a separate worker for
each request. No trained model or process cancellation is involved here.

## Proved · Document punctuation predicate

On 2026-12-30 on beefmarchy, Blood Oath 0.7.5 proved and replayed
[the live predicate](embeddings/late.blood) at f152ee5 (blob `9b7067af`)
against the [reviewed policy](lab/oath/policy.blood). For every u64 ID
it returns true exactly in 0–14, 25–31, 58–63 or 90–93 inclusive.
The [replay instructions](lab/oath/README.md) include a counterexample
at ID 15. Generation and replay both refuted the changed boundary.

This covers x86-64 Linux BIR 33 from Oath's embedded Blood 0.0.27
(`635fdfc3`, image `9c5f3ea9`). The workspace then selected Blood 0.0.27
(`b574eb11`). The proof does not certify native code, the
mapping of bytes to token IDs, the vocabulary or the full tokenizer.

## Observed · Token matrix element count

For positive unsigned 64-bit dimensions the intended result is the exact
product if representable. Empty axes and overflowing products return None.
This relies on Blood's checked unsigned multiplication. The function performs
no allocation of matrix storage.

| Named test in [lib.blood](embeddings/lib.blood) | Inputs and expected observations |
| --- | --- |
| three tokens of width 128 occupy 384 elements | 3 × 128 returns 384 |
| either empty axis is rejected | (0, 128), (1, 0) and (0, 0) return None |
| the largest count fits but the next power of two is rejected | MAX × 1 succeeds, 2³² × 2³² and MAX × 2 return None |

These seven examples cover selected boundaries. Byte size, allocation
limits and data length remain unchecked by this helper.

## Inconclusive · Matrix and index safety

At f152ee5 the [Oath 0.7.5 safety checks](lab/oath/README.md#matrix-and-index-checks)
returned `UNKNOWN` on all seven targets. The checker could not model
`checked_mul` in `element_count`, the call to `row_slice` in `Matrix.row`,
or the slice operations inside `row_slice`. Validation, position selection,
token lookup and projection also contain unmodeled operations. The tests
below remain sampled evidence. No numerical or index proof follows from
the punctuation result.

## Observed · Checked storage and embedding interchange

Assume valid Blood slices, checked u64 multiplication and four-byte f32.
The intended invariant is exact finite rectangular storage within a caller's
logical payload limit. [Matrix tests](embeddings/lib_tests.blood) exercise
2 × 3 at 24 and 23 bytes, independent copies, second-row order, invalid
indices 2 and MAX, empty axes, product overflow, byte counts at 2⁶² − 1 and
2⁶² elements, short and trailing buffers, NaN and both infinities.
Huge shapes use empty inputs. No huge allocation was attempted.
The borrowed subrange test places NaN and infinity outside a 2 × 2 slice,
clears the source after construction and checks all four stored values.
Zero VM allocation and copy budgets cover rejection at 15 bytes and
rejection of a shifted slice containing infinity at 16 bytes.

[Embedding tests](embeddings/embedding_tests.blood) check the four
[axes-v1 examples](DESIGN.md#shared-synthetic-examples), missing identifiers,
position counts and ordering, clipping and per-row squared norm tolerance.
Single components 1 ± 0.000004 pass unchanged and 1 ± 0.000006 fail.
A leading 1 followed by 300 components of 0.0002 adds about 0.000012 to
the squared norm and must fail even though f32 accumulation could lose
each term. Position provenance and space identity rely on the producer.
Validation cannot authenticate those declarations.

“widen before squaring at the upper unit tolerance” checks rows
`(1 + 82/2²⁴, k/2²⁴)` for k = 7954 and 7955. In units of 2⁻⁴⁸ the
exact squared norm excess is 82 × 2²⁵ + 82² + k². Only the first fits
within 2⁴⁸ / 100000. Temporarily squaring in f32 before widening caused
the rejection assertion to fail in the VM. Restoring f64 products passed.

The adjacent f32 test accepts 1 + 82/2²⁴ and 1 − 83/2²⁴ and rejects
1 ± 84/2²⁴. Adding a second component of 2⁻¹³ brings the low rejected
row inside tolerance. A component of 2⁻¹⁴ leaves it outside. The binary
fraction test checks exact excesses of 34 × 2⁻²² and 42 × 2⁻²² on
opposite sides of the threshold. These fixtures ran on Linux x86-64
with both Blood engines. The macOS arm64 review covered public baseline
`692b886fc33d70468e952e9aba60c9c617b99699` only. Blood was unavailable
there, so native macOS behavior remains unverified.

## Observed · Moving projected rows

“adopt two projected rows without allocating or copying a buffer” in
[embedding tests](embeddings/embedding_tests.blood) places zero heap allocation
and buffer copy budgets around adoption and validation of two preallocated
128-component rows and metadata. The vector reserves 512 components
for 256 values under a 1,024-byte logical payload limit. The VM accepted the move path. Temporarily
substituting the copying constructor triggered `heap_budget_exceeded` in
the VM. This is a budget check on one fixture. It excludes input construction,
spare capacity, allocator overhead and process memory. No speedup measured.

## Open work

No exhaustive proof. Avidity reported a joint consumer run against Affinity `434e31a`. General model loading, tokenization, CPU
numerical parity, retrieval quality and GPU performance remain unverified.
The synthetic examples provide no evidence of real-model accuracy.

## Observed · SafeTensors structural checks

Blood 0.0.26, [parser](embeddings/tensors.blood) blob
`72e677f14184957f4c05ed6bfb14aed1fbd55664`,
[tests](embeddings/tensors_tests.blood) blob
`3ed5096a2106d29db5bb954eb0ee5a4fa0c07d1c`.
Given trusted exact specs and a caller-bounded input, only expose complete
nonoverlapping payloads. Seven invented tests exercise small payloads,
reordered keys, escaped duplicates, repeated attributes, header limits,
malformed framing, sizes, gaps, overlaps, shapes, types and missing names.
The header limit bounds encoded bytes only. No exhaustive parser proof,
file authenticity, numerical validation or real asset compatibility claimed.

The [worker refusal](#observed--projection-refusal-in-fibrils-optional-worker)
stops at the digest check. A separate native and VM test on 2026-12-29
checked two 171-byte files against their own fixed fixture digests.
Both matched. `Tensors.open` rejected `a` and `\u0061` as duplicate keys
inside `__metadata__` with `TensorError.Header`. Changing the last digit
to `2` gave a distinct key and the next read returned bytes 8 through 11
for tensor `y`. In a disposable native build, ignoring the key insertion
result failed the expected header-refusal assertion. This exercises the
reader directly and leaves all model pins unchanged.

## Observed · Late byte-pair encoding

Blood 0.0.26, [implementation](embeddings/late.blood) blob
`674907f5519c9d179f99ac2b645c3572abc2e12e`,
[synthetic tests](embeddings/late_tests.blood) blob
`4a262c1da4fba4b1dcbb6a3cb8955be8cac0f215`.
Four invented tests check rank and leftmost ties, boundaries between pieces,
invalid rules, roles, masks and exact versus one-over lengths for each role.

The [optional native probe](lab/tokenizer_tests.blood) blob
`450cef774ff27d6bcd4cbe6475bbb0914e536d16` passed on Linux x86-64 using
the [pinned asset and assumptions](DESIGN.md#late-tokenizer-milestone).
The hand-derived vocabulary IDs for separate pieces `a`, `!`, ` a`,
`!!`, ` !` and composed `é` were 64, 0, 264, 2834, 729 and 933 after
each role prefix. No reference runtime or model ran. Raw-text equivalence,
truncation direction and reference mask parity remain open.

## Observed · Worker bytes and document tokens

[Fibril](https://github.com/phren0logy/blood-fibril/blob/1f05ca49cf263263a826a6515a9734d36010047c/fibril/semantic.blood#L28-L34)
limits the whole request to 4,096 UTF-8 bytes, including IDs and newlines.
[Affinity](embeddings/late.blood) counts each field separately, including its
role marker, up to 1,024 query IDs or 4,096 document IDs.

The [native probe](lab/tokenizer_tests.blood) at blob
`dd3eeb49085cbd55dc1c63df2c3a35c56083dbf8` passed on Linux x86-64 with
Blood 0.0.26, tokenizer implementation `9b7067a` and the
[pinned vocabulary](DESIGN.md#late-tokenizer-milestone). With query and
second passage both `move café` and first passage `move ` followed by
4,062, 4,063 or 4,064 copies of `x`, the requests measured 4,096, 4,097
and 4,098 bytes. Only the first fits the pipe budget. Encoding the fields
directly gave 511, 511 and 512 first-passage IDs and three IDs each for
the other fields, all untruncated.

Conversely, 455 copies of U+1D160 occupied 1,820 bytes and filled all
4,096 document positions. Appending `1` set `truncated` with the same IDs
and positions. Retrying the original on the same tokenizer returned those
IDs and positions with the flag clear. The
[worker](https://github.com/phren0logy/blood-fibril/blob/1f05ca49cf263263a826a6515a9734d36010047c/lab/worker/main.blood#L76-L89)
checks this flag before ranking. This probe ran only the tokenizer.

### Observed · How many IDs the final digit costs

The [tour examples](README.md#how-the-examples-work) use long inputs that
already exceed the limit before the space and final `1`. The [optional
probe](lab/tokenizer_tests.blood) at blob `bd1bc43` counted every piece
with the pinned tokenizer on Linux x86-64, native Blood 0.0.26. These
counts include the role marker and exclude request framing.

| Long field | Copies of U+1D160 after `move ` | Before adding ` 1` | With ` 1` | Limit | IDs omitted |
| --- | ---: | ---: | ---: | ---: | ---: |
| Query | 114 | 1,028 | 1,030 | 1,024 | 6 |
| Document | 455 | 4,097 | 4,099 | 4,096 | 3 |

To isolate the digit, remove one symbol and insert four `2` digits
for the query or seven for the document immediately before the final
space. Each field then fits exactly through that space (ID 220).
Adding `1` sets the truncation flag while leaving all IDs and positions
unchanged. Removing just that digit from the overflow call in a disposable
copy failed the flag assertion. This control preserves the trailing space
at the tokenizer boundary. It does not assume callers preserve whitespace.
The count uses Affinity's own splitting and merging rules and establishes
no independent numerical parity.

### Observed · A document with only punctuation before the cutoff

The [native tokenizer probe](lab/tokenizer_tests.blood) at blob `ded7df7`
used Blood 0.0.26 on Linux x86-64. Alternate `!` and `@` starting with `!`
so each mark stays a separate masked ID (0 or 31). Append `x` (ID 87).
The request `q\np1 <document>\n` adds six bytes. Positions include the
document marker at zero.

| Marks before x | Request bytes | Blood tokenizer result |
| ---: | ---: | --- |
| 4,089 | 4,096 | Keeps positions 0 and 4,090 |
| 4,094 | 4,101 | Keeps positions 0 and 4,095 |
| 4,095 | 4,102 | `EmptyInput` |

In the last row the marker and marks fill the token budget. The
[Blood tokenizer](embeddings/late.blood) clips away the only scoreable
character and refuses a marker alone. Allowing that result when truncated
in a disposable build failed the `EmptyInput` assertion. Removing `x`
from either shorter control also gave `EmptyInput`.

By inspection, given these IDs, the [ONNX worker's tokenizer](https://github.com/phren0logy/blood-fibril/blob/7a8736c6993b7a58ac8ca4b09e8f85d0d24064a6/lab/onnx/src/main.rs#L116-L139)
keeps the same positions on the first two rows but checks length before
masking, so the last gives `TooLong`. Only the first request fits the
[Blood](https://github.com/phren0logy/blood-fibril/blob/fe3362c51e1923b2cfe9f1c5dbe5c9b025319173/lab/worker/main.blood#L60-L87)
and [ONNX](https://github.com/phren0logy/blood-fibril/blob/7a8736c6993b7a58ac8ca4b09e8f85d0d24064a6/lab/onnx/src/main.rs#L48-L55)
workers' byte limit. The diagnostic difference cannot produce partial
scores for this example. No ONNX execution, inference or picker state
was tested. Replay the [optional probe](DESIGN.md#late-tokenizer-milestone)
with `-k 'masked prefix'`.

## Observed · Rejecting truncation before CPU inference

On Linux x86-64 with native Blood 0.0.26, the [pinned probe](lab/tokenizer_tests.blood)
at blob `039542d` used [LateCpu](embeddings/cpu.blood) blob `15473ae` with
a tiny table missing both role IDs. The 1,846-byte request had query
`move 1`, first passage `move` and second passage `move ` followed by 455
copies of U+1D160 and ` 1`. Removing the suffix left identical clipped IDs
and positions. Preparing the first two fields succeeded. The second
passage and the 1,821-byte overflow above returned `.None`. Ordinary
`encode` reached table lookup and failed with `RowOutOfBounds` on both.
The 1,820-byte exact fit reached that same lookup via `encode_prepared`.
Removing the truncation guard in a disposable copy failed the intended
`.None` assertion.

The [synthetic CPU test](embeddings/stack_tests.blood) at blob `e441878`
checked document masking, query role, reserved marker rejection beyond
the limit and identical vectors for a complete query and its longer
counterpart clipped by ordinary `encode`. These checks cover the producer.
They exclude trained weights, worker adoption and timing.

## Observed · Worker refusal before the first lookup

The [Fibril worker](https://github.com/phren0logy/blood-fibril/blob/fe3362c51e1923b2cfe9f1c5dbe5c9b025319173/lab/worker/main.blood#L76-L87)
now checks every distinct input before encoding the query. On Linux x86-64
with Blood 0.0.26, the [process test](lab/worker_tests.blood) at blob
`24c750b` ran its unchanged main against Affinity 6687516 with a synthetic
loader and Avidity 425325b. Both the 1,846-byte passage case above and
[Avidity's 482-byte query case](https://github.com/phren0logy/blood-avidity/blob/6b4ae577b70815bbca5757fafb8a316ed29f5d2e/lab/interop/joint/unicode.blood)
exited 4 with empty stderr. Appending `[D] x` to the overflowing field
instead gave exit 1 and `affinity.TokenError` in both roles. The exact-fit
document allowed query lookup to reach the deliberately undersized table
and fail with `affinity.MatrixError`. All five processes emitted no scores
and left the fixture files unchanged. No trained weights or timing claims.

The [shorter retry](lab/tokenizer_tests.blood) over 507aa87 (probe blob
`1ad6e6e2`, native Blood 0.0.26 #9278c48e) reused one synthetic encoder
with the pinned tokenizer. After the second passage failed to fit, the
caller supplied `move 1` in its place. The question and first passage
passed both times. The shorter passage passed with the same content IDs
and positions as the question and a distinct document marker. Removing
the truncation check in a disposable copy failed the expected `.None`
assertion. This checks preparation only. It does not exercise inference,
ranking or an automatic retry. Use the [tokenizer setup](DESIGN.md#late-tokenizer-milestone)
with `-k 'shortening only'`.

To replay, use a disposable workspace with the worker and Avidity sources
above as local members. Keep the worker's Scheduler grant to Affinity.
Build the ordinary worker first for the corrupt projection check. In a
separate disposable build, make the helper definitions through `toy_stack`
in [stack_tests](embeddings/stack_tests.blood) available to the library.
In `LateCpu.load`, require each weight file to equal the bytes of `fixture`,
retain the pinned tokenizer checks and substitute `toy_stack(1,0.0,1.0)?`
for `pinned_stack`. Build `worker.main` and discard the modified sources.
Use the [process test setup](#observed--projection-refusal-in-fibrils-optional-worker)
with the pinned tokenizer at `.affinity-lab/tokenizer.json`, set
`AFFINITY_LOOKUP_WORKER` to the absolute synthetic binary path and run
`BLOOD_NO_VERDICT_CACHE=1 blood test --engine native -k 'worker preflight'`.

## Observed · Scalar projection

Blood 0.0.26, [projection](embeddings/projection.blood) blob
`e88dce601e92fcd658fc88ce911bbc0f7bc95c36`,
[tests](embeddings/projection_tests.blood) blob
`d9c33393908b466f7fe5d0b6a9f26ca73c872e56`.
For finite matrices and valid retained positions, compute each weight-row
dot product in f64 and divide by the row L2 norm before converting to f32.
Reject zero norms. The synthetic map (a,b,c) → (a+c,b−c) yields (3,4)
and (−4,3), checked exactly after rounding the normalized components to f32.
Tests also cover MAX and MIN_POSITIVE products, skipped masked rows, a zero
after a valid row, invalid selections, width mismatch and a 16-byte logical
budget versus 15. These observations cover a scalar kernel only.

## Historical · ASCII scanning before Unicode support

The same Late sources above add three ASCII tests. They check exact split
boundaries for a contraction, spaces, digits, punctuation, CRLF and tab,
retained gaps and rejection of non-ASCII and embedded added tokens even
beyond the clipping boundary. The pinned native probe also matched the
hand-derived IDs for raw ASCII examples and rejected an embedded think tag.
The regex dependency is pinned at Blood commit
`5e39bf1df33b6f948a10ad29dc8060682bf0233d`. A separate scanner test checks
byte boundaries for composed and decomposed accents, Hangul, Arabic-Indic
and fullwidth digits, CRLF and a Han character. No NFC or tokenizer parity claim.

## Historical · Unicode 16 NFC experiment at 5a082f1

On Linux x86-64, Blood 0.0.26 native development ran the [opt-in test](https://github.com/phren0logy/blood-affinity/blob/5a082f1/lab/nfc_tests.blood)
blob `0a6ac872c8c9c7c6cc0596280ee2cff112d2a97a` against the
[original Unicode inputs](https://github.com/phren0logy/blood-affinity/blob/5a082f1/DESIGN.md#unicode-16-nfc-experiment). All 19,965
rows normalized columns 1–3 to column 2 and columns 4–5 to column 4.
Every Unicode scalar omitted from Part 1 normalized to itself. Allowing
composition across an equal combining class failed the column assertion.
Composed and decomposed é followed by !1 produced IDs 933, 0, 16 after
each role prefix. Only the document omitted position 2. The ordinary
synthetic test also rejects an embedded role token after multibyte text.
This covers the published corpus and individual scalars. Arbitrary strings,
the reference tokenizer's Unicode version and model parity remain open.

## Observed · Single-head arithmetic

Blood 0.0.26, [kernels](embeddings/attention.blood) blob
`311a8de9e6d2389ff032bfd0ec525bde09d4477f`,
[tests](embeddings/attention_tests.blood) blob
`c67e56bc7d83cdd9838c8f77e32fb161e0d29747`.
Assume finite unpadded rows, prepared queries and keys, zero initial
state and decay and update gates in [0,1]. Full attention includes later
rows. For logits (0,1), require absolute error below 1e−7 against the
hand-derived weighted sum, allowing final f32 rounding at unit scale.
Equal scores and separated logits of magnitude 1000 and 2000 give exact
fixture outputs. The recurrence checks exact dyadic values, a changed
suffix, independent key directions, query scaling and invalid gates.
Logical payload thresholds are 32 and 40 bytes for selected examples.
No exhaustive causality proof, long-sequence error bound, model parity
or end-to-end inference claim.

## Observed · Header inventory and kernel composition

The [header probe](lab/header_tests.blood) blob
`158d3e9bc9a05e2c1242431897a1354dd5cc36e8` passed on Blood 0.0.26 native
against the [bounded metadata reads](DESIGN.md#header-only-inventory-and-comparison-plan).
All 305 base entries and the single projection matched names, shapes,
F32 types and declared payload coverage. No weight bytes were read.
The synthetic composition test in [attention tests](embeddings/attention_tests.blood)
writes (2,2) and (4,6), averages to (3,4), rotates and normalizes to
(0.8,−0.6). This exercises wiring only. Full layer and model parity remain open.

## Observed · Miniature full-attention layer

Blood 0.0.26, [layer](embeddings/layer.blood) blob
`f4f5dd5fa29ec265b95944d5ffd18c1e3c4fe70c`,
[tests](embeddings/layer_tests.blood) blob
`68174730335f1e5c69f373878dbd54100a3ce462`.
For inputs (1,±1), zero queries, keys and gate logits, unit gains and
identity remaining matrices, an independent Blood f64 calculation on Strix
gave attention residuals (1 + 0.5/√1.000001, ±1). Divide each by its RMS
with epsilon 1e−6 inside the root to obtain p, add p² sigmoid(p) to the
residual and normalize. Compare both residual stages and final vectors to
absolute tolerance 1e−6 for f32 rounding on these small values. A second
antipodal case exercises nonzero logits and asymmetric gates. Other examples
check norm offsets, malformed shapes and a 31 versus 32 byte operation limit.
These are invented examples without learned weights.

## Observed · Token lookup

Blood 0.0.26, [lookup](embeddings/lookup.blood) blob
`28e2272f3b1807a384fc150fa2249e0c698e7e47`,
[tests](embeddings/lookup_tests.blood) blob
`85a0ad37935e2bb02f00532f8c81bdc04871d126`.
Given the validated rank-two F32 table, gather IDs in order under the
output byte limit. A 24-byte fixture includes an unused NaN row between
two selected rows. IDs [2,0] reproduce the independent miniature residuals.
Selecting the NaN row fails. Other cases cover repeated IDs, MAX, same-size
wrong rank or dtype, 15 versus 16 output bytes and reuse after rejection.
The updated header probe passed against the two previously captured JSON
slices. No payload verification outside selected rows or peak memory claim.

## Observed · Text rotary encoding

The layer sources above include a 256-component basis test at positions
zero and one. It checks the first angular frequency against sine and cosine
of one radian within 1e−7, frequency 16 against its small-angle approximation
within 1e−10 and the remaining 192 channels exactly. A two-dimensional test
checks the off-diagonal attention result within 1e−6 and rejects odd or
oversized widths. These selected coordinates give no long-context bound.

## Observed · Grouped attention

Blood 0.0.26, layer and attention blobs above. Require integral nonempty
groups and independent per-head scores. [Attention tests](embeddings/attention_tests.blood)
check four queries against two key heads with opposite preferences and
equal logits, 47 versus 48 bytes, invalid widths and grouping, and every
output channel in an 8:2 one-token case at width 256. [Layer tests](embeddings/layer_tests.blood)
exercise opposite saturated gates and per-head normalization and rotation
within 1e−6. No trained multi-head comparison has run.

## Observed · Learned recurrent preprocessing and output

Blood 0.0.26, [layer](embeddings/recurrent.blood) blob
`047034c13a9a3a7b49df95842c9f651b7a74bacb`,
[tests](embeddings/recurrent_tests.blood) blob
`8e9797c8b0c4320a1abe83eb463a9c86d7cef58b`.
Assume zero history, unpadded text and independent equal-width heads.
Four-tap sums and selective normalization use absolute tolerance 1e−6
at fixture scale. For log rate 1000 and input −1000, require decay within
1e−12 of exp(−1). Two scalar heads yield (50,200) then (62.5,200) after
f32 rounding. Check direct gain with SiLU(z) − SiLU(−z) = z within 1e−6,
malformed bias, gain and convolution shapes, and 47 versus 48 bytes per
operation. These synthetic checks do not bound accumulation over a full
sequence or validate trained parameters.

The changing-direction test checks all six outputs from three two-channel
steps within 1e−6 of an independent Blood 0.0.26 f64 calculation by Claude
Sonnet 5.6 on Strix. Disposable reference source SHA-256 was
`fd3b47b3dcdf5cac08606d805e11d780cfb59c9f3f63e058bba16ef0053b7ce7`.

## Observed · CPU mutation replay

Blood 0.0.26 VM, source revision `99091a6`, [regressions](embeddings/numerical_tests.blood)
blob `771a8718cf20e4931bbe9d048ed6db0e5ff945ef`. Use a disposable clone.
Copy [the mutation driver](lab/mutations.blood) over workflow/main.blood
and grant .Fs to the disposable workflow package. Run
`BLOOD_NO_VERDICT_CACHE=1 blood run workflow.main` before and after adding
the regression file. The driver edits one source at a time and prints test
verdicts. Inspect each named failure for assertion_failed. Driver exit
alone gives no verdict. Compilation errors, traps and timeouts do not count.

| Mutation | Baseline | Assertion after additions |
| --- | --- | --- |
| Clamp positions to one or square them | Survived both | All rotary pairs |
| Replace frequency indices with 0 or 16 | Survived | All rotary pairs |
| Rotate query before gain or substitute key gain | Survived both | Query gain before rotation |
| Restrict attention to distance one | Survived | Distant retained row |
| Substitute up weights for SwiGLU gate | Caught | Delta output signed SiLU |
| Transpose square output projection | Survived | Asymmetric output |
| Route only keys by head modulo group count | Caught | Four queries and identical value heads |

The rotary test uses five square roots to derive the frequency ratio and
complex multiplication through position three, with absolute f32 tolerance
1e−7. The other small analytical checks use 1e−6 or exact saturated values.
These mutation results concern the listed examples only.

## Observed · Reranking producer fixture

Blood 0.0.26, [producer test](embeddings/rerank_tests.blood) blob
`3996c95c58e9f34ceb18bf8b31bf4a0acb5791fc`. In rerank-toy-v1,
query x (q-1) and documents x!y, xy and x (d-1) use synthetic hidden
states and identity projection. Masking removes the only positive x row
in x!y, retaining positions [0,1,3]. An otherwise identical x document
in rerank-toy-v2 keeps a distinct space. Avidity owns compatibility
rejection, borrowing and ranking. No learned semantic result is implied.

## Observed · Serialized stack loading

Blood 0.0.26, [stack](embeddings/stack.blood) blob
`7edfbb442b95ae280e2af4a52348434a48be4da0`,
[tests](embeddings/stack_tests.blood) blob
`aa5fe3969d49329c952f2622a83469a062c4cd04`.
The [inventory](embeddings/inventory.blood) blob
`13fff77e47f647d310c4c6cf20fdec706c810974` now serves both the pinned loader
and the header probe. The probe passed again on bounded metadata only.

Two invented SafeTensors buffers exercise lookup, one delta layer, one
full-attention layer, final RMS gain, reflection and retained projection.
Identical input rows (1,1) become approximately (1.731058116,1) after
the gated residual. The second residual adds half the reversed normalized
row. Assert both stages and final directions within 1e−6. Check 23 versus
32 bytes per operation, missing layers, reuse, malformed depthwise shape,
NaN and rejection of an empty inventory. The caller owns the memory budget
for whole files and concurrent buffers. See the separate trained smoke test below.

## Observed · Twelve synthetic layers

The [stack tests](embeddings/stack_tests.blood) above also exercise six
delta/full pairs on (1,1), (1,−1) and (2,1). Claude Sonnet 5.6 on Strix
computed the frozen expectations independently in Blood 0.0.26 f64
from the equations in [DESIGN.md](DESIGN.md#synthetic-depth-check).
The debug and release runs agreed. Reference source SHA-256 was
`0efddaef42777953fc3ac8c977ac2978f3e7ad7036aef436369f3b364bc31c8d`.
The source ran in disposable scratch. The expected values are in the tests.

Require absolute error below 1e−5 for residuals after layers 6 and 12
and at most 1e−6 after normalization, allowing accumulated f32 rounding
at these scales. Both retained rows match their unfiltered counterparts
exactly. Reversing each pair in run_stack in a disposable checkout failed
the final query-vector assertion on native Blood. Removing the final
attention output weight fails even for a single retained token. Invalid
retention fails before the lookup budget check. This covers depth and
order at width two with repeated weights, uniform attention and zero MLPs.
It does not establish trained-model parity or a general error bound.

## Observed · Pinned CPU execution

The [opt-in test](lab/model_tests.blood) blob
`afb6520046d75949218dfed4eb7ab924a2c51c44` ran against the private stack at
`dad5ab0` on Linux x86-64 with Blood 0.0.26 (#9278c48e). Both complete
SafeTensors files matched the pinned lengths and SHA-256, with 305 base
and one projection F32 tensor. The [two invented inputs](DESIGN.md#pinned-cpu-replay)
each produced three finite width-128 rows within the Embedding squared-norm
tolerance of 1e−5 after twelve layers. Native development and release passed.
Treat release as provisional due to the Clang 23.1.5 vectorization warning.
No cross-build vector comparison, performance measurement or retrieval trial
ran in that smoke test.

## Observed · Blind Blood comparison

On Linux x86-64 with Blood 0.0.26 (#9278c48e), the [native development
probe](lab/model_tests.blood) blob `d9fe4c5c2671baaafad087f774c94018aa6c2b61`
compared Affinity at `fba3880` to a separate implementation by Claude
Sonnet 5.6. It used the same pinned weights, read the model configuration,
Transformers 5.4.0 and Sentence Transformers 6.0.0 sources independently,
and froze its results before seeing Affinity code or outputs. The private
manifest SHA-256 is `9d630a7bde3e08c3cb7862976ac8e5ad91d7ece1712b74c4187d19849e358dca`.
The reference used f64 arithmetic rounded to f32 at export. Blood derived
the IDs and computed the reference and all comparison checks. The delegate
also used jq to inspect tokenizer structure and sha256sum for one rerun.
Blood independently rechecked the hashes.

The [two inputs](DESIGN.md#pinned-cpu-replay) use zero-based positions,
causal delta layers and bidirectional full attention. The manifest prose
misnumbers the document punctuation. Before comparison we verified the
frozen code drops token ID 0 at position 2 and retains [0,1,3].
All components at layers 1, 2, 6 and 12 and all six final rows met the
predeclared absolute error limit 1e−5 + 1e−4 × |reference|. Maximum
absolute differences were 1.526e−5 at layer 12 and 2.981e−8 for final
rows, rounded up. Switching only the reference full attention to causal
first failed at layer 2, with 20,221 components outside tolerance overall.

This samples two short cases on one toolchain. The reference has no
isolated full-attention test. Backend-specific causal masking and
[external runtime parity](DESIGN.md#independent-reference-gap) remain
unverified. No ranking or holdout evaluation ran.

## Historical · Reusable LateCpu at 1678ff1

Blood 0.0.26, [CPU path](embeddings/cpu.blood) blob
`8aed664a0982ad0bfe225d451fdaafa45c8c5d46`. The [ordinary tests](embeddings/cpu_tests.blood)
reject corrupt assets and unsupported text. The [opt-in caller](lab/model_tests.blood)
blob `b23bef4ad635c22ae92c80f845cfe8ed77397dee` checked asset-specific
failures and reused one model after an embedded marker rejection. Both
roles matched the frozen layer and final-row comparison above in native
development. The [tokenizer probe](lab/tokenizer_tests.blood) checked
1024 and 4096 positions including prefixes, one over each cap, and rejection
of non-ASCII beyond clipping. Full-length inference remains unmeasured.

## Observed · Independent passage vectors

The [passage test](lab/passage_tests.blood) blob
`938b01c1bf9b165f9cad633d69b9e70fcac3314d` ran on native Blood 0.0.26
in development mode against `1678ff1`. Claude Sonnet 5.6 reused the blind
f64 kernels, hand-split the three strings, independently applied byte-pair
merges in Blood and froze the private manifest before comparison. SHA-256
was `30906ee9b71ad7b2427c6c4813450015e1a8c68e2b6ffa4f5dda0e59372bac4b`.
The public query and first document and the experimental NFC document
matched the [expected IDs and masks](DESIGN.md#passage-comparison).
Every component met the existing threshold. Maximum absolute difference
was below 1.77e−8. Both accent spellings passed against the same composed
reference. Only the composed spelling was independently encoded.

The pinned tokenizer probe also verified NFC, all 35 added tokens marked
unnormalized and a masked leading punctuation token consuming document
capacity before clipping. These examples do not establish general Unicode
equivalence, upstream runtime parity or ranking quality.

## Historical · Four-row CPU projection at c40f436

[Matched protocol](DESIGN.md#cpu-profiling-and-dense-projections), Blood
0.0.26 (#9278c48e), Linux x86-64, shared i7-13700K, Clang 23.1.5 at
`--opt 1` to avoid the known O2/O3 loop-vectorization issue. Compare
d066906 with [layer](embeddings/layer.blood) blob
`f4f5dd5fa29ec265b95944d5ffd18c1e3c4fe70c` using the [same entry](lab/profile.blood)
blob `5b23ac3c2a4a25ae45b9d69e393cbe275af6844e`. Two processes per build,
three warm repeats each. Observed ranges rounded to milliseconds.

| Operation | Scalar ms | Packed ms |
| --- | ---: | ---: |
| Read three files | 1362–1433 | 1348–1380 |
| Validate and load | 1037–1050 | 1035–1036 |
| First C query after load | 928–1055 | 391–444 |
| Warm C query | 927–1132 | 382–401 |
| Twelve documents | 11240–11290 | 4622–4689 |
| C query after documents and B | 919–953 | 384–390 |
| Single seven-row QKV dense probe | 23–24 | 8–9 |

All four runs produced SHA-256
`e7e1a66a24169d485b429d5c9b23ba12bd10050f6149c17ae5ab6bb0aaa0b431`
for the 15 embedding buffers. The first and repeated C vectors matched
exactly in each process. Avidity's earlier 10.528 s development run uses
different compiler settings and is excluded from this comparison.

Blood profile classified both runs as compute bound. Whole-process wall
time was 19.40 vs 10.29 seconds, instructions 341.76 vs 179.06 billion,
peak RSS 4117.5 vs 4116.6 MiB, and allocation count 76.9k vs 80.0k.
Cumulative allocated bytes and retained bytes were not measured. No
sampling profiler was available. Changing dense alone removed more than
half the warm inference time. The [synthetic benchmark](lab/dense_bench.blood)
reported 19.78 vs 5.22 ms median over five samples. Treat those O3 results
as provisional due to the compiler warning.

The [fallback test](embeddings/layer_tests.blood) checks exact scalar agreement
for one through nine rows, partial blocks and tight budgets on VM and native.
Both frozen comparisons passed in native development. The first reference
also passed at O1 using the same probe body as a disposable main. No claim
about untested machines, long sequences, external runtime parity or ranking.

## Observed · Prepared parallel CPU

Blood 0.0.26 (#9278c48e), Clang 23.1.5 at O1 on the same shared i7-13700K.
[Preparation](embeddings/stack.blood) blob `08517326b703c0c0235cdbf50bad8b67106d5c56`
validates all layers before returning. Only the 1,017,118,720-byte token
table remains in raw storage. The [parallel kernel](embeddings/layer.blood)
blob `05bebd0f67b4232d6be827c465038ca6eec6b6f5` writes disjoint output
chunks. The caller provides Tasks. [Tests](embeddings/layer_tests.blood)
compare 257 outputs and seven input rows against the scalar fallback
exactly. Native PoolTasks checks cover partial chunks and partial lanes.

The [matched runs](DESIGN.md#cpu-profiling-and-dense-projections) used
c40f436 and the eight-worker implementation before extracting the inner
dot product for benchmarking. Two processes per build with three warm
repeats per process, uncontrolled filesystem cache. Milliseconds rounded.

| Operation | c40f436 | Prepared, eight workers |
| --- | ---: | ---: |
| File reads | 1433–1472 | 1437–1455 |
| Load including verification | 1036–1044 | 1746–1761 |
| First luggage query | 417–433 | 76–85 |
| Warm luggage query | 395–467 | 74–85 |
| Twelve documents | 4902–4957 | 1238–1333 |
| Luggage query after documents and B | 404–448 | 73–94 |

After extraction the [driver](lab/profile.blood) measured 231–232 ms warm
with one worker and 69–91 ms with eight. A separate eight-worker profile
reported peak RSS 4172.4 MiB. Process RSS just after load was 2,032,332,800
bytes in one run. Neither is cumulative allocation or isolated model size.
All runs returned the preceding 15-buffer SHA-256. The pure [microbenchmark](lab/dense_bench.blood)
now measures four rows without task scheduling because Blood bench cannot
provide the scheduler. Its O3 result is excluded from the speed comparison.
Use this path for repeated inference. Startup costs more, workloads vary,
and the observed sub-100 ms warm times are not a latency guarantee.

The [model](lab/model_tests.blood) and [passage](lab/passage_tests.blood)
checks passed both frozen manifests at O1 with eight workers using their
probe bodies in a disposable executable. No threshold changed. Upstream
[mask inspection](DESIGN.md#validation-goals-and-remaining-work) supports
the full-attention choice. External numerical parity remains inconclusive.

## Observed · 9B feasibility

The [two CPU tests](lab/gpu_tests.blood) at blob
`a19cb5a223f47ad84bc5c458cf5f35fe2ae281ed` check the inferred parameter
budget against the published total and the 4096-to-128 projection against
7/√1192 followed by 127 copies of 3/√1192 within 1e−7. [Device support](DESIGN.md#bounded-9b-feasibility),
16-bit accuracy and measured GPU memory remain open.

## Observed · Unicode 9 NFC

On Linux x86-64 with Blood 0.0.26 (#9278c48e) native development, the
[production normalizer](embeddings/nfc.blood) (blob `3d7873c6`) and
[tables](embeddings/nfc_tables.blood) (`486cd11c`) passed all five columns of
all 18,722 rows of Unicode 9.0.0 NormalizationTest.txt. The
[conformance test](lab/nfc_tests.blood) (`434bf6b4`) checks the corpus
SHA-256 and counts 16,894 listed Part 1 scalars. All 1,095,170 other
scalars normalized to themselves. Regeneration from both pinned UCD files
reproduced the tables byte for byte. [Unit tests](embeddings/nfc_tests.blood)
include two inputs whose newer Unicode results differ. The pinned tokenizer
produced identical IDs and retained positions for both spellings of é!1 in
each role. With the same vocabulary, the [public tokenizer probe](lab/tokenizer_tests.blood)
(`5ecb06e1`) matched the Unicode 9 single-piece IDs and positions for
U+11935 U+11930 and q U+0301 U+08D3 in both roles. It distinguished the
newer composition and reordering by ID. This establishes conformance on
the corpus. Upstream tokenizer
execution and regex category parity remain open.

## Observed · Worker text and source ranges

On Linux with native Blood 0.0.27, the [pinned tokenizer test](lab/tokenizer_tests.blood)
over eb68aed (probe blob `fb2cfc5e`) checked both roles. U+11935 U+11930
and U+11938 kept eight and four content IDs respectively. Forcing their
newer composition in a disposable copy failed the ID assertion. In contrast,
`e` plus U+0301 and `é` took three and two UTF-8 bytes but each produced
ID 933 at position 1 after the marker. Token positions cannot recover
source byte ranges. Replay the [optional probe](DESIGN.md#late-tokenizer-milestone)
with `-k 'worker spellings'`.

[Fibril prepares the request](https://github.com/phren0logy/blood-fibril/blob/b0711d18028ffcc47743c676d14ef62c27dd2502/fibril/semantic.blood#L18-L34)
by removing the scope tag, trimming the query and flattening passage line
breaks. It keeps source locations separately. A disposable copy of its
[Blood worker](https://github.com/phren0logy/blood-fibril/blob/b0711d18028ffcc47743c676d14ef62c27dd2502/lab/worker/main.blood)
kept the stdin parser and document grouping and replaced model loading and
scoring with tokenizer assertions. With either Dives Akuru spelling as query,
p1 holding the pair and p2 the single character, only the corresponding
passage matched the query's content IDs. A separate five-passage check
sent the pair, single character, decomposed and composed é, then the pair
again. Only the exact repeat reused a slot (`0,1,2,3,0`). This checks the
worker boundary without inference or ranking.

## Observed · Direct scalar comparison

The [same driver](lab/profile.blood) (blob `1557ee6d`) ran against d066906
and 3f67b04 on the shared i7-13700K with Blood 0.0.26 (#9278c48e), Clang
23.1.5, O1 and BLOOD_THREADS=8. One direct process per build, prepared
first, three warm repeats. A separate Blood profile per build measured peak
process RSS. Filesystem cache state was uncontrolled.

| Measure | Scalar d066906 | Prepared 3f67b04 |
| --- | ---: | ---: |
| Read start through first result | 3628 ms | 3199 ms |
| Load after reads | 1066 ms | 1744 ms |
| First encode | 1033 ms | 89 ms |
| Warm encode | 969–1053 ms | 87–97 ms |
| Twelve documents | 10726 ms | 1545 ms |
| Process RSS just after load | 2434461696 bytes | 2032287744 bytes |
| Peak process RSS | 4117.5 MiB | 4172.2 MiB |

Both runs matched the frozen 15-buffer scalar digest above. Changing its
first hex digit in a disposable build failed the digest assertion at line
49 (exit 101). Keep prepared inference for repeated calls. Its extra load
time and slightly higher peak memory buy lower warm latency and lower
post-load RSS. A single startup comparison cannot establish a general
startup advantage. The current scalar branch covers shapes and budgets
that cannot use the packed kernel. The historical loader stays in Git.

## Observed · NFC consumer integration

[Avidity's joint lab](https://github.com/phren0logy/blood-avidity/tree/9503b033bee8bcba5453bbfba3ad034f15d3d3f3/lab/interop)
reported a fresh frozen build with Avidity library `425325b` and Affinity
`f964c39`. With the pinned CPU model, both roles returned identical rows
and positions for composed and decomposed café. Embedded markers failed.
Avidity rejected the old space even with a result limit of one. Synthetic
cases distinguished Unicode 9 and 13. The external caller required scheduler
grants on both its executable and its Affinity dependency. These checks
cover interoperability. They leave upstream numerical parity open.

## Observed · Maximum document projection

The [encode budget](embeddings/cpu.blood) (`27d81420`) must fit both the
largest output and [packed scratch](embeddings/layer.blood) (`6f9fe4c9`).
The [boundary and cancellation tests](embeddings/layer_tests.blood) check
exact fit, one byte less and left-to-right accumulation around 2^60.
Restoring the old limit failed the fit assertion. Reversing packed feature
order failed the cancellation assertion. Both controls ran natively.

The [synthetic probe](lab/capacity.blood) (`f06e0e54`) on the same shared
i7-13700K, Blood 0.0.26 (#9278c48e), O1 and eight workers measured one
1024-to-6144 projection per shape. At 4087 rows, changing only the budget
from 96 MiB to 96 MiB plus 224 KiB reduced elapsed time from 12,928 ms
to 647 ms. The new path took 645 ms at 4086 rows and 617 ms at 4096.
Every output equaled the F32 conversion of the exact integer product
of one-based row, one-based channel and 1024. Setup and validation are
excluded. These single observations cover one projection. Full document
latency, peak RSS and numerical parity at capacity remain unmeasured.

## Inconclusive · Full document at 974fb2c

One [bounded document probe](lab/full_document.blood) (blob `dad6bb88`)
used the private pinned CPU assets, Blood 0.0.26 (#9278c48e), O1, four
workers and nice 15 on the shared i7-13700K. The input has 4095 invented
digits plus the document prefix. The process reached the 360-second wall
limit (exit 124) without reporting a result. The interval included load,
desktop test overlap and approximately 32 seconds suspended to yield to
a keyboard burst test. It is not an encode latency measurement.

Linux reported VmHWM 4,273,164 KiB through 350 seconds, including load.
This is a lower bound on peak process RSS for the attempt. No complete
matrix was available to check shape, positions, finiteness or norms.
Full-length validity and timing remain open. Before another model run,
isolate [full attention](embeddings/attention.blood) on synthetic inputs to
measure its quadratic work independently of the QKV projection.

## Observed · Isolated full attention

The [synthetic timing entry](lab/attention_timing.blood) (blob `876e7357`)
uses eight query heads, two key/value heads and width 256. Equal groups
of alternating signs yield logits ±1, so the signed difference in softmax
mass is tanh(1). All channels matched their expected F32 values. The
[weighted controls](embeddings/weighted_attention_tests.blood) also cover
three distinct token weights and compare a five-channel result bitwise
with separate scalar reductions on seven irregular rows. Both passed
on VM and native. Swapping the first two lanes in a disposable build
failed the intended bitwise assertion.

On the shared i7-13700K with Blood 0.0.26 (#9278c48e), Clang 23.1.5 and
O1, compare cf6e259 with [four lanes](embeddings/attention.blood) (blob
`d224e83b`). Substitute the timing entry for [profile](lab/profile.blood)
in the [disposable build](DESIGN.md#cpu-profiling-and-dense-projections).
Run with `nice -n 15 timeout 10 ./candidate` in candidate, baseline,
baseline, candidate order. Each process runs all four sizes once.
Times in ms include one full attention call, excluding input construction
and output checks.

| Tokens | Scalar | Four lanes |
| --- | ---: | ---: |
| 64 | 12.4–14.3 | 10.3–10.9 |
| 128 | 41.9–44.6 | 28.0–28.2 |
| 256 | 170.1–170.3 | 110.8–123.1 |
| 512 | 683.0–686.7 | 449.7–458.2 |

The reduction uses the same output and score buffers. Doubling token
count still quadruples the number of query/key pairs. This experiment
does not attribute the full-document timeout to a specific call or
establish latency at 4096 tokens. No model was run for this change.

## Observed and projected · Attention at 4096 positions

One [capacity call](lab/attention_timing.blood) (blob `56761804`) on
2f8d961 used Blood 0.0.26, O1 and one thread on the shared i7-13700K.
Use the disposable build above with the profile entry's capabilities
(including Env for arguments), then `nice -n 19 timeout 100 ./candidate capacity`.
The host was quiet at launch. Desktop test builds overlapped part of the
call. The timer covers the attention kernel including its output allocation
and validation. It excludes synthetic input creation and the independent
output check. All 4096 × 2048 outputs matched the signed tanh(1) expectation.

**Measured** one call took 53.334237761 seconds. **Projected** six calls
at this rate take 320.005 seconds for a single full document. This uses
the [stack's alternating layers](embeddings/stack.blood). It excludes loading,
projections, recurrence, feed-forward work, other inputs and ranking.
It is a planning estimate from one sample, neither a lower bound nor
an end-to-end timing. No inference was run.

Fibril's 180-second total worker deadline leaves less than 30 seconds
per full-attention call after allowing for the rest of the request.
Avidity reported a tokenizer-only witness on Affinity f964c39 with two
4096-position documents and a 1005-position query inside 4096 wire bytes.
That pin predates the four-lane kernel. The wire cap alone cannot guarantee
a timely result. Keep timeout and lexical fallback in the caller.

## Observed · Parallel attention

At 512 tokens an instrumented disposable copy of 3fdf374 spent 242 ms
on scoring plus softmax and 196 ms combining values. These were separate
clock intervals per query head summed across one synthetic call.
The [updated kernel](embeddings/attention.blood) (blob `e50599fc`) distributes
both stages by query row. The output has disjoint whole-row slices. Each
chunk owns one reusable F64 score row. Rounding rows per chunk up means
the number of allocated score rows cannot exceed the planned count.
The budget covers logical buffer payloads, excluding task runtime overhead.

[Tests](embeddings/parallel_attention_tests.blood) check 63/64 rows, the cap
of eight, exact and one-byte-short thresholds, and all 1340 output values
on 67 irregular rows. A direct softmax reference matched to 1e-6.
Parallel results matched the one-buffer serial path bitwise. Forcing all
chunks to read starting at row zero failed the intended bit comparison
in a disposable native build. These are sampled checks. They do not
measure allocator behavior or how many workers actually ran.

The [timing entry](lab/attention_timing.blood) (blob `66a626f5`) used
the same O1 protocol as the isolated test, on the shared i7-13700K with
Blood 0.0.26. Run with `BLOOD_THREADS=4 nice -n 19 timeout 10 ./candidate`
using the 3fdf374 driver on the baseline and the new driver on the candidate.
Two runs each in candidate, baseline, baseline, candidate order. Each
checked every F32 output against the analytic expectation.

| Tokens | Serial ms | Parallel ms |
| --- | ---: | ---: |
| 64 | 7.7–9.2 | 3.6–3.7 |
| 128 | 27.6–27.7 | 12.3–12.5 |
| 256 | 108.7–109.3 | 31.6–32.1 |
| 512 | 439.1–439.3 | 119.4–120.6 |

No parallel 4096-position timing or full model run in this comparison.
The earlier 320-second projection applies to the serial revision only.

## Observed and projected · Parallel attention at capacity

One [synthetic capacity call](lab/attention_timing.blood) on 88f73a8
(Blood 0.0.26 #9278c48e, O1, shared i7-13700K) took **9.040001282 s**.
The driver checked all 4096 × 2048 F32 values against the signed tanh(1)
expectation. The clock covers the kernel, output allocation and internal
validation. Input generation and the independent check are outside it.
Use the disposable build above and run once with
`BLOOD_THREADS=4 nice -n 19 timeout 100 ./capacity capacity` after naming
the binary `capacity`. Timed desktop work had cleared. No Sway or wtype
was observed at launch, during the sample or at exit. Another Blood
process briefly overlapped. Linux CPU pressure (some, avg10) was 0.01%
before and 0.36% after, with memory pressure (some, avg10) at zero.

**Projection** at that rate, six sequential calls take 54.240 seconds
for one full document, or 108.480 seconds for two. The earlier serial
measurement was 53.334 seconds per call on a different revision under
different contention. These single samples cannot isolate the effect of
worker count. Neither timing includes projections, recurrent layers,
feed-forward work, loading, query encoding or ranking. No model ran.
Fibril's 180-second deadline covers the entire child process. The result
does not establish that a request will finish in time.

## Observed · Full document with parallel attention

One [full-document trial](lab/full_document.blood) (driver blob `ccda731d`)
ran the 3ba0faa library, unchanged from 88f73a8, on the shared i7-13700K.
Blood 0.0.26 (#9278c48e), O1, four workers, nice 19, 360-second process
limit. The pinned 0.6B assets were already local. Desktop seat work had
cleared. Another build overlapped startup, with brief memory pressure.
Filesystem cache state was uncontrolled.

| Measurement | Observed |
| --- | ---: |
| Read three files | 2.206 s |
| Verify and load model | 1.789 s |
| Encode one document | 92.024 s |
| First read through returned embedding | 96.019 s |
| Peak process RSS through encoding | 4,373,909,504 bytes |

The invented passage repeats `314159265` 455 times. With the document
marker, all 4096 positions were retained in order without truncation.
Every row contained 128 finite F32 values. The largest absolute deviation
of squared L2 norm from one was 2.651e-8, within the 1e-5 contract.
This checks validity on one input. It establishes neither upstream
numerical parity nor a deadline guarantee. No query, second passage,
ranking, worker IPC or desktop interaction was timed. Two sequential
encodes at this rate would exceed the 180-second request budget even
before those costs. That is a projection, not a two-document measurement.

## Observed · Native worker task budget

On beefmarchy (24 logical CPUs allowed, no local cgroup CPU quota),
the [standalone pool probe](lab/pool_width.blood) (blob `da86f8a5`) used
acf8e09, Blood 0.0.26 and O1. Substitute it for the profile entry in
the disposable build. From / run the absolute executable without arguments
under `env -i HOME="$HOME"`. Repeat adding only `BLOOD_THREADS=4` or
`BLOOD_THREADS=1` after HOME. The reported Tasks.width() before and after
synthetic dense and attention calls was respectively 24, 4 and 1.
All output checks passed. This reproduces the child environment in an
isolated executable. It measures available parallelism, not active thread
counts, worker latency or the defaults on another host.

At 4096 positions [attention](embeddings/attention.blood) caps score storage
at eight rows (262144 bytes combined). The 1024-to-6144 [dense
projection](embeddings/layer.blood) partitions 6144 sums into 48 chunks of
128. Its four-row packed input and sums together occupy 229376 bytes
per block, shared across those chunks. These operations run sequentially.
These are logical scratch payloads derived from the shapes and code,
excluding outputs, thread stacks, scheduler and allocator costs.
A HOME-only child can compete for all logical CPUs during dense work.
Concurrent children have separate pools. The launcher owns any explicit
width and concurrency limit. Affinity does not alter the environment.

## Observed · Signed normalized projection

On Linux x86-64, Blood 0.0.26 native, the [signed-v1 test](embeddings/signed_projection_tests.blood)
(blob `337836d1`) exercised [project](embeddings/projection.blood) at 6b80f25.
For the [specified fractions](DESIGN.md#signed-projection-fixture), the
common positive denominator cancels under row normalization. The separate
reference sums integer numerators exactly in F64 before normalization.
Each dot's absolute sum is bounded by 4093 × 50 × 51. Comparing all 381
coordinates against this ideal gave maximum absolute error 3.69e-8
(rounded), within the 1e-6 CPU screen. The CPU digest of little-endian
F32 rows is `d4a79ead5c014e8db091f43a8ba48f5eef06a0d26e058a2a6162cf58e46e5985`.
Device comparisons use the stated tolerances.

The comparison accepted a 1e-6 tail perturbation and rejected a sign flip,
NaN, missing element and accumulated norm drift. Removing the sign flip
or relaxing the norm bound to 1.0 in disposable builds failed the
respective intended assertions. This is synthetic CPU evidence only.

## Observed · Explicit input scope

On Blood 0.0.26 native and VM, the [excerpt test](embeddings/late_tests.blood)
(blob `758036aa`) passed a three-byte selection from an invented CRLF
draft to the public tokenizer. Only the selected bytes affected the IDs
and positions. Supplying the entire fixture failed on a reserved marker,
left the source byte-identical and allowed the same selection again.
This is a tokenizer refusal, not a Markdown permission check. The
[verification command](workflow/main.blood) rejected an invented path
with usage and exit 2. No vault, recipient or external document was used.

The [project rules](docs/weftbook.md) assign provenance, selection and
revision checking to callers. The library exposes no document operations,
CLI for encoding, first-party agent skill or MCP server. These tests cannot
establish the caller's permission checks or remote delivery.

## Observed · Sixteen adjacent value channels

Fibril reported that the 180-second worker deadline expired during the
second document, before ranking. Its query completed at 23.602 s and
document one at 138.479 s. The earlier serial breakdown at 512 positions
and parallel 4096-position sample identify full attention as a substantial
cost. Neither is a phase trace of the timed-out document.

[Value reduction](embeddings/attention.blood) blob `472a110c` visits each
token once per 16 channels using four independent F64 vectors. It preserves
token order, score storage and output allocation. The private model shape
has 256 channels per head. Shorter residual groups use the scalar loop.
[Width controls](embeddings/weighted_attention_tests.blood) compare each
channel bitwise against scalar attention at widths 5, 15, 16, 17 and 33.
[Parallel checks](embeddings/parallel_attention_tests.blood) exercise both
5 and 17 channels per head with nonuniform weights, uneven chunks and
tight budgets. A disposable candidate repeating channels 8–11 in place
of 12–15 failed the scalar comparison.

Blood 0.0.26, O1, four workers, nice 19 on the shared i7-13700K.
One [capacity call](lab/attention_timing.blood) per build, baseline 67ceaa1
first, 30-second cap each, no Blood builds or seat processes detected
at either launch. All 4096 × 2048 F32 values passed the analytic check.
Elapsed time was 8.869 s versus 7.835 s. Six identical calls would cost
53.214 s versus 47.010 s. This projection excludes all other model and
worker work. No full model or deadline trial was repeated.

Two default-size runs per build showed mixed results at 512 rows
(113.6–115.3 ms versus 114.5–118.1 ms). One separate Blood profile per
build over 64 through 512 rows counted 14.932 versus 11.946 billion
instructions, 60 allocations each and peak process RSS 11.6 versus
12.1 MiB. No cumulative bytes or retained model data were measured.
The capacity gain justified the extra accumulators. No general speedup
or successful two-document deadline is claimed.

## Observed · One full Unicode document by stage

A [disposable instrumented build](DESIGN.md#document-stage-measurement)
of 3f5a548 used [these timers](lab/stage_timers.blood) on the shared
i7-13700K with Blood 0.0.26, O1, four workers and nice 19. The host
showed no active seat or compiler processes at launch. One document of
455 copies of U+1D160 filled all 4096 positions, including the marker.
The result was untruncated, with every position in order and all 128
components per row finite. Maximum squared-norm error was 2.75e-8.

| Encode stage | Seconds |
| --- | ---: |
| Six full-attention kernels | 103.726 |
| Dense projections across all layers | 30.503 |
| 96 recurrent head updates | 7.654 |
| Six causal convolutions including activation | 1.996 |
| Other work and instrumentation | 2.830 |
| Total encode | 146.709 |

Within dense, 24 feed-forward gate/up and 12 down projections occupied
16.737 seconds combined. Six recurrent QKV projections took 4.732 seconds.
Reads took 1.993 seconds and verified loading 1.682 seconds. Read through
result took 150.385 seconds with peak process RSS of 4,374,622,208 bytes.

Every full-attention call took 17.25–17.33 seconds in this process. The
earlier synthetic timing cannot predict this workload. This is a single
instrumented observation with no matched earlier worker build. It cannot
establish a regression or identify why the kernel timings differ.
Fibril reported 23.602 seconds through query completion in a separate
worker run. Two equal documents would then have under 78.2 seconds each
before ranking and IPC under the 180-second deadline. That screen does
not justify changing the worker pin. Keep lexical fallback. No query,
second document or end-to-end timeout trial ran in this measurement.

## Observed · Attention call overhead depends on the build

On a8a2c94 (kernel unchanged from 3f5a548), the document and synthetic
paths use 4096 rows, eight query heads and two key/value heads of width
256. Both use eight disjoint chunks and four workers. The stage timer
surrounds the kernel and prints afterwards. Samples showed the main
thread and three pool threads active during the document run. Inspection
of the O1 binaries found four calls to `four_values` per 16-channel tile
and vector spills in the timed document loop. The plain document and
synthetic loops had no such calls. Adding `@inline(always)` removed them
from the timed build too. Neither document build was rerun for this check.

In the [isolated control](DESIGN.md#attention-inlining-control) on the
same i7-13700K, Blood 0.0.26 O1, CPUs 4, 6, 8 and 10, one capacity call
took 21.374 s with inlining disabled and 11.011 s with it required. Both
passed the exact analytic check on every F32 coordinate. Separate profiles
over 64 through 512 rows counted 14.832 versus 11.754 billion instructions,
60 allocations each and peak RSS of 12.6 versus 12.7 MiB. Cumulative bytes
and capacity RSS were not measured. The [scalar comparison](embeddings/weighted_attention_tests.blood)
also checks bit equality across tile boundaries and tails.

This reproduces a gap of comparable size on identical synthetic data.
It does not apportion the historical timing difference exactly or measure
a worker speedup. Fibril's acf8e09 predates the helper. Its pin, deadline
and fallback stay unchanged.

## Observed · Four query heads sharing a key head

The [native tests](embeddings/parallel_attention_tests.blood) compare every
output bit with scalar scoring on 67 irregular rows, eight query heads,
two key/value heads, width 128 and 17 value channels per head. They also
cover widths 127 and 129 on five rows, cancellation, exact minimum refusal
and the packing threshold ±1 byte. The scalar and packed cases use the
same F64 feature order. A separate hand-derived cancellation check gives
[1, 2, 3, 4] in both native and VM runs. Rotating the four computed lanes
by one in a disposable build failed the intended bit assertions in both.

The VM cannot host the task pool. The checked-in pure test compares the
last two query rows against all 67 keys. A single full VM test exhausted
its step budget. A disposable split of the same pure comparison into
34 tests, starting at every even row with at most two output rows each,
passed all 67 rows. These are fixture checks, not general numerical proof.

On the shared i7-13700K, [synthetic capacity](lab/attention_timing.blood)
used Blood 0.0.26 O1 with symbols, nice 19, four workers on CPUs 4, 6, 8
and 10. Both builds checked every coordinate against the analytic result.
The uninstrumented 5224001 baseline and packed candidate ran in alternating
pair order with a 35-second limit per process.

| Order | Baseline seconds | Packed seconds | Packed / baseline |
| --- | ---: | ---: | ---: |
| Baseline first | 7.325 | 4.131 | 0.564 |
| Packed first | 7.262 | 4.174 | 0.575 |

Combined elapsed time fell 43.1%. Logical scratch across eight chunks
grew from 256 to 1,088 KiB. One separate Blood profile per build over
64 through 512 rows counted 11.754 versus 6.878 billion instructions,
60 versus 92 allocations and peak process RSS of 12.7 versus 12.6 MiB.
Cumulative allocation bytes, capacity RSS and retained model data were
not measured. The O1 synthetic and plain document builds both inlined
the dot and value loads. The document build retained a call per group
to shared_scores. Only the synthetic entry ran. This evidence supports
the private optimization but leaves the distinct-document deadline open.

## Sampled · Where packed attention spends time

On shared beefmarchy (i7-13700K), the [capacity entry](lab/attention_timing.blood)
with the 7acff29 kernel took 6.052 s unmodified and 6.142 s with timers
in one consecutive pair. Both passed every analytic F32 coordinate check.
Both used Blood 0.0.26 O1 with symbols, four workers on CPUs 4, 6, 8 and
10, nice 19 and a 35-second cap. Both inlined the packed dot and value
loads. The observed 1.5% elapsed difference includes host variation.

In a disposable build, bracket each head in [attention_rows](embeddings/attention.blood)
with std.perf.now_ns(). Split immediately after the shared_scores branch
and just before value_start. Sum locally, then add each interval and the
whole chunk duration to separate relaxed atomic counters once per chunk.
Read them after the pool joins. The eight overlapping chunk durations
totaled 23.628 s. They include scheduling delays and cannot be added
to process wall time.

| Work | Summed chunk seconds | Share |
| --- | ---: | ---: |
| Pack queries and score keys | 6.724 | 28.5% |
| Find peaks and compute softmax weights | 0.446 | 1.9% |
| Reduce weighted values and write output | 16.455 | 69.6% |

Weighted value reduction is the largest measured part of this synthetic
kernel. The loop revisits each value head in 16-channel tiles. This sample
cannot distinguish memory stalls from arithmetic cost or identify the
largest stage of a real encode or picker request. No model ran.

## Inconclusive · Explicit value loads

In a disposable copy of 8dfd9e4 (kernel 7acff29), replace the four
indexed reads in `four_values` with `std.simd.f32x4.load_slice(x,c).to_array()`
and widen each lane to F64 before multiplication. Keep reduction order
and scratch unchanged. The [weighted scalar and tail checks](embeddings/weighted_attention_tests.blood)
and [shared-head checks](embeddings/parallel_attention_tests.blood) passed
natively, as did the scheduler-free VM comparison. O1 still emitted
individual F32 loads and scalar widening instructions.

On shared beefmarchy with the same compiler, cores and settings as the
[stage sample](#sampled--where-packed-attention-spends-time), both
uninstrumented builds passed every [capacity coordinate](lab/attention_timing.blood).
Original then candidate took 5.731 and 5.569 s. Candidate then original
took 5.277 and 5.236 s. The faster build changed with order.

One Blood profile per build over 64 through 512 rows counted 6.878
versus 5.931 billion instructions, 92 allocations each, zero buffer
copies and 12.6 versus 12.8 MiB peak RSS. Cumulative allocation bytes
and capacity RSS were unmeasured. Fewer instructions on the short
workload did not establish a repeatable capacity gain. Keep the original.

## Sampled · Contiguous attention value tiles

On shared beefmarchy (i7-13700K), a disposable ab7660f checkout used
[the capacity entry](lab/attention_timing.blood) with Blood 0.0.26 O1,
symbols, four workers on CPUs 4, 6, 8 and 10 and nice 19. Each timed call
includes any packing and checks every output coordinate after the clock
stops. The flat control indexed the existing values by row stride instead
of slicing each row. The tiled variant used the same loop but copied
16 adjacent channels per token into tile, token, channel order before
dispatch, changing the stride from 512 floats to 16. Packing required
a whole number of tiles per head and room after output and score scratch.

| 4096 tokens | Original | Flat | Tiled |
| --- | ---: | ---: | ---: |
| Forward order, seconds | 4.332 | 4.944 | 4.240 |
| Reverse order, seconds | 4.576 | 4.349 | 4.888 |
| Separate capacity profile, peak RSS MiB | 82.3 | 82.6 | 90.7 |
| Allocations | 26 | 26 | 27 |
| L1 data misses, millions | 127.23 | 162.95 | 85.30 |

The additional 8 MiB copy reduced observed L1 misses without a repeatable
time advantage. The host was shared with other builds. One profile per
binary cannot isolate stalls. Cumulative allocation bytes were unmeasured.
On 67 irregular rows, native tests compared every bit immediately below
and at the copy budget for 16, 17 and 32 channels per head. The 17-channel
case stayed on the fallback. Rotating tiles failed the intended assertion.
Keep the original kernel. No model or picker was timed.

## Sampled · WebGPU projection and readback

A disposable WebGPU build on the same host used Blood 0.0.26
O1 and the RTX 4090 via Vulkan. [The signed control](embeddings/signed_projection_tests.blood)
and synthetic 1024-to-128 projections at 32, 256 and 4096 rows passed.
The maximum coordinate error was below 2.21e-6 and squared-norm error
below 3.12e-7 against 1e-5 limits. Removing normalization failed the
parity check. The later zero-row check below used a separate build.

At 4096 rows, empty then populated driver caches gave 164.6 and 105.7 ms
of device setup plus 15.49 and 6.89 ms for first use through readback.
Over nine interleaved rounds, median resident dispatch through readback
took 3.285 and 3.120 ms. Including upload took 5.803 and 4.997 ms.
Repeating the same resident input into one output 64 times with one
readback took 171.8 and 170.0 ms. These are host intervals on a shared
desktop GPU, one process per condition. They do not measure independent
batch outputs, end-to-end speedup or upstream model parity.

### Observed · Zero projected row

On 2026-12-29 on beefmarchy, the [signed CPU test](embeddings/signed_projection_tests.blood)
over 631fddf (test blob `ad491a0d`) required `ZeroProjection` for the
whole request when the middle of three 4,093-component inputs was zero.
The original signed-v1 input still passed the pinned digest check.

One isolated Blood 0.0.26 (#9278c48e) O1 WebGPU run on the RTX 4090
(Vulkan, device 9860, wgpu-native 29.0.1.1) reused the signed-v1 buffers.
The device wrote 127 exact zeros for that middle row. Both neighboring
rows matched the CPU reference within 1e-5 for coordinates and squared
norm error. The host rejected the whole matrix as non-unit and rejected
the preceding valid readback as evidence for this case. Negating the
original inputs then passed on the same buffers. This covers one exact
zero input. The separate cancellation check follows.
The library remains CPU-only.

### Observed · Cancellation can pass the device length check

On 2026-12-29 the [signed-v1 CPU test](embeddings/signed_projection_tests.blood)
over 3508149 (test blob `f0e7f3c3`) used nonzero middle-row entries
1, 2⁻²⁶, −1 and −2⁻²⁶ at columns 0, 103, 206 and 309. All other entries
in that row were zero. The four weight columns are identical by construction.
The f64 accumulator can represent the intermediate sums exactly, so
the whole request must fail with `ZeroProjection`. It did. Omitting the
last term produced exactly the same normalized output as using column 0
alone. Rejecting all small magnitudes would lose this valid case.

In one bounded synthetic run on beefmarchy (Blood 0.0.26 #9278c48e O1,
RTX 4090 Vulkan 9860, wgpu-native 29.0.1.1), the f32 result passed the
1e-5 squared-norm screen. The middle row matched the normalized negative
of weight column 0 within 1e-5 per coordinate, consistent with losing
the small second term. Comparing against the CPU result rejected the
matrix. Both neighbors matched, the previous readback failed the control
and the next valid input passed. A unit-length check alone misses this
case.

The [native regression](embeddings/signed_projection_tests.blood) over
43aa5f2 (test blob `2a9298c7`, Blood 0.0.26 #9278c48e) also compares
two valid projections. Using −2⁻²⁶ alone in column 0 reverses the
three-term residual's direction in the middle row. Both outputs pass
[`Embedding.new`](embeddings/embedding.blood). The test helper `signed_match`
accepts the negative result against itself and rejects it against the
positive reference. Skipping the middle row in a disposable copy failed
that rejection assertion. This comparison runs only in tests. The CPU
path rejects exact cancellation before returning an embedding for scoring.
It has no second reference for checking the direction of supplied unit rows.

### Sampled · Reduction order and device checks

The [f32 reduction test](embeddings/signed_projection_tests.blood) over
9c324e7 (test blob `d0b2212e`) compares the same four products a, b, c
and d in each channel. On beefmarchy, Blood 0.0.26 native and VM both
gave −b for ((a+b)+c)+d, nonzero in 126 channels. (a+b)+(c+d) gave
zero in all 127. Channel 59 has a zero weight at each selected column.
These calculations illustrate the effect of rounding. They do not
identify the instructions executed by a GPU.

On 2026-12-29 the linked hosts used independent Blood 0.0.26 harnesses
from the same synthetic specification. The f64 CPU baseline matched the
signed-v1 digest. The CPU rejected all 127 cancelling dots as a zero
row and retained the positive direction when the last term was omitted.

On Strix, the Radeon 8060S (WebGPU over Vulkan, RADV Mesa 26.3.1,
O1 host build) returned a finite f32 unit row within 7.46e-9 per
coordinate of normalized negative column 0. Both neighbors passed
the 1e-5 checks. The preceding zero-row result failed the changed
first-row check. Reusing the buffers with negated inputs produced
the exact negative baseline. No model inputs or timing claims apply.

On the M2 Max (direct Metal, safe math, macOS 27.4, Blood #26b18274
O1), the finite f32 unit row also matched normalized negative column 0
within 7.46e-9 per coordinate. The stale result failed, and the baseline,
neighbors and negated recovery stayed below 7.46e-7 coordinate error and
8.59e-8 squared-norm error. All five native checks passed. The full Mac
VM cancellation check exhausted its step budget and remains inconclusive.

Each host ran one device sequence. Both rejected the full cancellation
result against the CPU reference. The remote checks reproduced the
fixture independently of Affinity's code. They establish neither general
GPU equivalence nor how often this occurs with model inputs.

## Historical · Independent runtime inventory

On 2026-12-29 at ab7660f, the authorized local Affinity fixtures on
beefmarchy contained the blind Blood comparison and its second passage
set. The causal variants and development replays share that implementation.
The cached upstream source excerpts and pinned assets contain no
independent output manifest. No compatible installed runtime was found
on PATH or in the standard system and user package locations checked.
This inventory does not exclude other installations. The
[upstream capture requirements](DESIGN.md#independent-reference-gap)
and [frozen tensor shapes](DESIGN.md#pinned-cpu-replay) were later checked
in the [upstream replay](#sampled--upstream-f32-replay).

## Observed · RTX 4090 projection with real 0.6B activations

A disposable ab7660f checkout used Blood 0.0.26 O1, four workers on
CPUs 4, 6, 8 and 10, nice 19 and the same WebGPU bindings on shared
beefmarchy. One invented document of 128 digits and 16 commas yielded
145 contextual positions including the marker. The probe used the
[stack](embeddings/stack.blood) through final RMS normalization, then
selected the 129 retained positions and used the pinned 1_Dense weights.
The [CPU projection](embeddings/projection.blood) matched LateCpu.encode
bit for bit. Against that CPU result, all 16,512 GPU coordinates were
finite. Maximum absolute error was below 3.43e-7 and maximum squared-norm
error below 1.98e-7, within the 1e-5 screens. Ignoring the mask and
negating a weight channel each failed the coordinate check as intended.

| Host wall time in ms | Empty driver cache | Populated driver cache |
| --- | ---: | ---: |
| Device setup, once | 138.6 | 106.7 |
| First projection including pipeline and weight upload, once | 6.62 | 0.83 |
| CPU project, median | 7.320 | 7.370 |
| GPU gather, upload, dispatch, readback and checked embedding, median | 0.337 | 0.387 |
| GPU resident dispatch and readback, median | 0.141 | 0.167 |

Each column used one process and 21 fixed-order rounds with weights
resident for medians. First CPU encodes took 1.990 and 1.783 seconds
excluding asset reads and loading. The warm projection difference of
about 7 ms leaves little room for a whole-encode gain on this example.
No GPU encode was measured. A disposable four-worker CPU projection
took 1.864 ms median in each process but differed from the scalar result
by less than 2.99e-8. Keep the current implementation. The device shader
lacks a zero-norm check. This experiment establishes neither upstream
parity nor general latency. Probe code and logs remain local.

## Sampled · 9B-shaped projection on NVIDIA Vulkan

The local WebGPU probe used ab7660f's [9B shape](lab/gpu_tests.blood)
and the same WebGPU bindings on beefmarchy with Blood 0.0.26 O1. The
inputs and weights were invented. No 9B weights were loaded. Each
4096-feature row projects to 128 channels. For zero-based row r, feature
j and channel c, use signed numerators (17j + 31r + 7jr + 11) mod 8191
minus 4095 and (29j + 13c + 3jc + 5) mod 4093 minus 2046. Scale by
1/4096 and 1/2048 respectively. Check normalized F32 outputs against
exact integer dots normalized in F64 and a separate scalar F64 reference.

At 4096 rows, sequential F32 accumulation exceeded the 1e-5 coordinate
limit (2.30e-5). Groups of 32 still failed (1.048e-5). Sum 16 products at
a time, then 16 partials per block, then the 16 blocks. This passed the
same screen, including squared norms, sign, swapped-row and stale-input
controls. Maximum coordinate errors were below 3.80e-7 and 6.20e-6 at
129 and 4096 rows. These timings predate NVIDIA adapter enumeration.
Only the RTX 4090 was tested here. The later selector replay has no
retained 9B log. The separate compensated run logged the same maximum
as groups of 32 for unknown reasons. Logs remain local. Retained Git
blob IDs are 878f147d for projection.blood, 10656251 for cost.blood
and aa85d6e6 for the later main.blood. The timed entry was overwritten.

| Host wall time, ms | 129 rows | 4096 rows |
| --- | ---: | ---: |
| Scalar CPU, one sample | 35.82 | 1138.22 |
| Device setup | 118.81 | 84.20 |
| First use after setup | 2.01 | 27.45 |
| Upload input through readback | 0.760 | 21.481 |
| Resident dispatch through readback | 0.513 | 15.216 |
| Copy and readback | 0.070 | 0.300 |
| 64 repeated dispatches, one readback | 27.988 | 945.898 |

One process per size after the parity run with the same shader cache.
Last four rows are medians of nine interleaved rounds, weights resident.
The batch overwrites one output. Host timings include synchronization.
No throughput or memory fit for a complete 9B encoder follows.

## Sampled · Hybrid 0.6B layer on RTX 4090

On 2026-12-29 a disposable Blood 0.0.26 O1 build of ab7660f on
beefmarchy ran [layer 2](embeddings/layer.blood) with pinned F32 weights.
This build used the earlier two-power-preference selector. Only the
separate WebGPU hardware check exercised adapter enumeration.
The [CPU stack](embeddings/stack.blood) supplied layer 1 outputs for two
invented documents, `a!1` and three repetitions of `1234567890`.
Every hybrid output and separate query/gate projection had to be finite
and within `1e-5 + 1e-4 * abs(cpu)` per coordinate. Replacing the first
input row with the second and reusing that stale query input both failed
the screen before timing. Peak layer errors were 5.73e-6 or less over
4,096 values and 7.63e-6 or less over 31,744 values respectively.

WebGPU over Vulkan ran seven dense products with F32 sums, 128 lanes
per dot, resident weights and an upload and readback per product.
Attention itself, RMS normalization, rotary transforms, gates, activation
and residuals ran on CPU. The CPU reference used four workers and F64
dot accumulation. Both paths used the same inputs, weights and host
cores 4, 6, 8 and 10. Host wall times below are in milliseconds.

| Stage | 4 rows | 31 rows |
| --- | ---: | ---: |
| Device setup | 130.967 | 117.162 |
| Compile, allocate and enqueue weights | 42.628 | 14.516 |
| First hybrid layer including pending work | 2.615 | 5.372 |
| Warm CPU layer | 2.597 | 18.301 |
| Warm hybrid layer | 0.653 | 3.913 |
| Query/gate alone, CPU | 0.497 | 3.700 |
| Query/gate alone, upload through readback | 0.092 | 0.361 |
| Query/gate alone, resident input through readback | 0.068 | 0.371 |

First three rows are single observations per process. Remaining rows are
medians of 11 rounds with alternating CPU/hybrid and upload/resident order.
Only the isolated 1024 to 4096 product reused its input on device. The
31-row transfer timings overlap. Peak process RSS was about 4.38 GB in
both runs. The shared desktop and shader cache were uncontrolled.
No whole-encoder speedup, independent runtime parity or GPU attention
result follows. Local logs and lab sources remain private. Git blob IDs
are edfa1e9d for kernel.blood, bad66a24 for main.blood and 0ca94a11
and 3d4a7735 for the short and longer trial entries.

## Sampled · Hybrid 0.6B encoder on RTX 4090

On 2026-12-29 a disposable ab7660f build on beefmarchy used Blood 0.0.26
O1, four workers on cores 4, 6, 8 and 10, nice 19 and a 60-second deadline
per process. Vulkan enumeration found one RTX 4090. Both invented inputs
from the layer experiment ran from tokenization through checked projection.
The [CPU encoder](embeddings/cpu.blood) provided final vectors and the
[CPU stack](embeddings/stack.blood) supplied all 12 hidden states. Each
finite coordinate had to satisfy the same absolute plus relative bound
as the layer trial. Check retained positions and reject clipping, a
replaced output row and stale query/gate input before warm measurements.

* **42 products.** Offload the seven dense operations in each of six
  full-attention layers. Both documents passed. For 4 and 31 input rows
  respectively, warm CPU/hybrid medians were 41.54/31.97 and
  337.25/278.22 ms. The longer sample ranges overlapped.
* **78 products.** Also offload QKV, Z, output and three feed-forward
  products in each recurrent layer. Four rows passed (49.96/19.54 ms).
  At 31 rows a layer 12 coordinate reached 1.366 times its allowed
  error. Final vectors still passed with maximum difference 1.87e-8
  or less. Exit 9, no warm measurement for that input.
* **60 products.** Keep the three recurrent attention projections on
  CPU. Offload all feed-forward products plus the full-attention
  projections. Both lengths passed for queries and documents, with
  maximum final error below 3e-8. The short document retained three
  positions and the short query four. Both longer cases retained 31.
  Only documents were timed. Attention, recurrence, the two small gate
  projections, nonlinear operations and final projection stayed on CPU.

| 60 products, host ms | 4 input rows | 31 input rows |
| --- | ---: | ---: |
| Prepare pipelines, buffers and enqueue weights | 136.28 | 129.68 |
| First hybrid encode including pending work | 37.46 | 218.21 |
| Warm CPU median (range) | 57.92 (50.60–78.99) | 429.59 (403.70–522.91) |
| Warm hybrid median (range) | 34.36 (28.03–38.21) | 271.21 (205.96–372.45) |

The document process also spent 2.99 s reading and loading the model
and 122 ms opening the GPU and checking transfer once. Peak process
RSS was 4.38 GB. Each shape had separate buffers. Seven alternating
pairs reused weights and transferred each product's input and output.
Compare within pairs. Host load and cache state varied between processes.
These observations support further worker trials. They establish neither
upstream parity nor a bound for additional inputs or longer sequences.

Local checksummed sources and logs are in the private stack-rtx lab.
Git blobs for the trial entries in order are 8f6801d7, ef4fa06e,
74011293 and 81af0ec5 (query). The recurrent variants use f3c98e6b
and 49b5e6d3 respectively. The entry with enumeration is 3ff29679.

## Sampled · Persistent GPU worker

One disposable process reused a device, pipelines, weights and 31-row
buffers. It dispatched only the active rows and read that prefix back.
Requests were sequential, with no service listener, concurrent clients,
ranking, storage or live inputs. The six lengths were 4, 31, 4, 17, 31
and 4, including role markers for the encoder. The last request repeated
the first. Equal lengths with different inputs had to produce distinguishable
results. Seven warm cycles followed the correctness checks.

### RTX encoder

On 2026-12-29 the 60-product split above used the same pinned F32 assets,
CPU core selection and compiler with a 120-second process deadline. The
four-row queries used invented digits 314, 271 and 314. Documents used
three repetitions of 1234567890, the 16 digits 2718281828459045 and
three repetitions of 9876543210. One trace per request passed all 12
hidden-state checks and the final-vector bound against the CPU reference.
The largest final coordinate difference was below 3e-8. An oversized
32-row document failed with InvalidShape. The first query still matched
exactly afterward. All 42 warm hybrid results matched the original hybrid
values exactly and all 42 CPU results passed comparison.

The RTX 4090 used WebGPU over Vulkan. Read and load took 3.061 s, device
and transfer check 141 ms and buffer and pipeline preparation 163 ms.
Peak process RSS was 4.38 GB, including loading. With execution order
alternating by cycle, six encodes took a median 1,178 ms on CPU
(range 1,028–1,962) and 815 ms hybrid (585–1,041). Timers include
tokenization through embedding, with result checks outside each interval.
For the three short query slots the CPU medians were 47, 48 and 52 ms
and hybrid medians were 49, 56 and 47 ms. The longer document requests
accounted for the observed gain. No general routing threshold follows.

Local worker-rtx evidence includes the private logs, hashes, replay notes
and Blood summary. Encoder entry blob 49c62288, trial bafc12bf, recurrent
helper 49b5e6d3 and kernel edfa1e9d. Blood 0.0.26 O1, Affinity ab7660f.
The disposable build passed 96 native tests. This short sequence leaves
long-run allocation, upstream parity and failure recovery beyond the
tested bound open.

### Synthetic projection on three machines

A separate experiment projected 1024 inputs to 128 normalized outputs
using the signed synthetic formula from the 9B-shaped trial. The six
starting row offsets were 0, 4, 35, 39, 56 and 0. All three machines
kept weights and buffers resident, rejected stale same-length outputs
and reproduced the first output exactly. Maximum coordinate and squared
norm errors stayed below 1e-5 against CPU references. Warm totals sum
the six host intervals including input transfer, dispatch and readback.
Checks ran between requests. These are short reuse trials with different
kernels, drivers and host loads.

| Host and path | Median ms per six | Maximum coordinate error, rounded up |
| --- | ---: | ---: |
| RTX 4090, WebGPU Vulkan | 0.780 | 1.20e-6 |
| Radeon 8060S, WebGPU Vulkan | 3.06–3.11 over three runs | 1.20e-6 |
| M2 Max, direct Metal | 4.36 | 1.20e-7 |

The RTX build used the sequential shader (entry 0f700248, synthetic
fixture dba3015f). Strix used a single-threaded scalar CPU comparison
on a busy host. The Mac used grouped sums and its single-threaded SIMD
CPU comparison was faster at each length. Mac setup took 200 ms.
These figures exclude the rest of the encoder and cannot predict its
performance. Each host retained private logs and source hashes.

The first Mac trial lacked the pinned model files. Four native checks used the
cached Affinity 7acff294 loader and a caller mirroring worker file
reads. Missing files failed before loading. Wrong dense contents failed
even at the expected length. WrongTokenizer and WrongBase remain
untested in that trial because dense validation comes first.

### Strix encoder

The Radeon 8060S ran the same six-request sequence twice with the same
ab7660f encoder tree, lock and byte-identical trial, recurrent helper and
kernel files. The AMD entry selected Vulkan via wgpu-native 29.0.1.1
and Mesa 26.3.1. Software rendering was rejected. Blood 0.0.26 O1 used
four CPU threads. Each process completed within 120 seconds. Both passed
72 layer checks, rejected the oversized request and stale results, and
reproduced all 42 warm hybrid outputs exactly. Peak final error was
below 3e-8. The host also passed 91 Affinity tests.

| Host seconds | Process 1 | Process 2 |
| --- | ---: | ---: |
| Model read and load | 5.60 | 4.52 |
| Device setup | 0.63 | 0.16 |
| Prepare 60 pipelines and enqueue weights | 10.90 | 0.44 |
| Median six requests on CPU | 5.949 | 4.153 |
| Median six requests hybrid | 2.619 | 2.113 |

Peak process memory reached 4.4 GB during loading. GPU memory was
unmeasured. Load was 55–67 on 32 threads and the lab ran at low priority.
The cause of the setup spread is unknown. Compare paired results within
each process. The runs support reuse on this workload and give no
cross-machine performance ranking.

### Mac encoder

After authorization to cache the three pinned files, the M2 Max ran
the same six invented requests against ab7660f with four Blood CPU
workers and direct Metal. All 72 layer checks passed. The largest
final error was below 3e-8. All 42 timed hybrid responses matched their
first outputs exactly. Stale input, oversize input, a changed dense
weight file, wrong tokenizer and wrong base were rejected.

Seven alternating cycles took a median 1,969 ms CPU (1,942–1,998)
and 1,172 ms hybrid (1,120–1,218). The hybrid ran 60 dense products.
The device took 43 ms, reading and loading 3.15 s and pipeline, buffer
and weight preparation 327 ms. Observed Metal allocation stayed at
765 MB. Process peak RSS was 6.3 GB. The private affinity-metal-real
lab retains sources and logs. This sample does not exercise Mac WebGPU.

## Sampled · Upstream F32 replay

On 2026-12-29 two isolated CPU runs of Sentence Transformers 6.3.0
MultiVectorEncoder (Transformers 5.27.1, PyTorch 2.10.0+cpu, SDPA,
tokenizers 0.23.3, four threads) produced an identical manifest at
model revision 7bba8e7cf2075dec747fa8557f41eb90e70361ed.
The independent generator used encode_query and encode_document on
the two [frozen inputs](DESIGN.md#pinned-cpu-replay), with no custom
model code or manual prompt. Hooks sampled decoder block outputs,
the IDs and attention mask before MultiVectorMask and scoring positions
after it. The public encoder supplied the normalized finals. The capture
ran offline using the upstream PyTorch recurrent fallback. The external
runtime was authorized solely for generating reference fixtures.

Before comparing, we froze manifest SHA-256
`5618cd4f3328f2e0b80c3e58818788ce3e510a42e85c3b03e77a3b574a53d1cf`.
The [Blood importer](lab/model_tests.blood) checked the entire capture
before numerical comparison. Blood 0.0.26 native dev over 8533539
passed all 29,440 coordinates under the predeclared absolute plus
relative screen. Peak absolute differences rounded up were

| Output | Query | Document |
| --- | ---: | ---: |
| Layer 1 | 9.54e-7 | 1.91e-6 |
| Layer 2 | 1.91e-6 | 7.63e-6 |
| Layer 6 | 3.82e-6 | 4.77e-6 |
| Layer 12 | 3.06e-5 | 3.06e-5 |
| Normalized final | 6.71e-8 | 8.95e-8 |

Replacing the retained document positions with [0,1,2] failed the
manifest check. Substituting the query final for the document final
failed the payload check. [Native controls](embeddings/capture_tests.blood)
also cover malformed lengths, altered bytes, nonfinite and non-unit rows.
Avidity independently checked the pinned finals and reported MaxSim
1.8445810323482053. No evaluation labels were used. These two inputs
do not establish arbitrary Unicode equivalence or ranking quality.

One additional native development run at 7dcfbbc on beefmarchy used
four threads and the same two invented inputs. A disposable copy of the
[probe](lab/model_tests.blood) captured the two final matrices locally
without repeating the intermediate layers. All 768 final coordinates
passed with the same rounded bounds above. Avidity checked the frozen
digests and reported an absolute MaxSim difference of 8.33e-8 or less
against the upstream pair, within its 6.2e-6 bound. A single candidate
cannot establish ordering across passages.

## Sampled · Ranged 9B loader

At model revision e6f9fd05b69356dec68b9b15443d3e963f3d2c09 the
[loader](lab/nine.blood) checked 759 F32 tensors, their exact names,
shapes and contiguous spans against the actual 89,672-byte prefix and
declared 33,570,869,768-byte file size. A [sparse fixture](lab/nine_tests.blood)
checked reading the last three bytes, rejected a range past EOF and
exercised layers 0 and 31 with zero weights and a nonzero residual.
Both returned the input unchanged. The maximum single matrix read
was 201,326,592 bytes. Total live memory also includes other weights,
input storage, decoded matrices and temporary allocations.

Blood 0.0.26 native over 7dcfbbc on beefmarchy passed these checks and
[tests of adjacent grouped value heads](embeddings/recurrent_tests.blood).
The original 0.6B upstream replay passed again with the shared code.
The [replay instructions](DESIGN.md#replaying-the-9b-loader-probe)
assume stable local files. This test checks the inventory and execution
paths with synthetic payloads. It cannot validate learned 9B outputs.

## Sampled · Unicode content IDs

The [vocabulary probe](lab/tokenizer_tests.blood) over bac83ad passed both
roles with Blood 0.0.26 native. An isolated tokenizers 0.23.3 runtime read
the pinned tokenizer.json and encoded each string without added tokens.
The twelve content ID sequences include canonical equivalents, two
version-sensitive normalization cases, separators, newer code points and
a joined emoji. Matching IDs do not establish identical regex segmentation
or general Unicode equivalence. The role marker and retained punctuation
checks are separate.

## Sampled · 9B document replay

The [optional probe](lab/nine_main.blood) over bac83ad used Blood 0.0.26
native O1, four threads and a 600 s external deadline. It read the pinned
33,570,869,768-byte base and 2,097,240-byte projection one layer at a time
after checking both digests. On beefmarchy the isolated MultiVectorEncoder
6.3.0 reference used Transformers 5.27.1, torch 2.10.0+cpu, SDPA and the
PyTorch recurrent fallback. It encoded the invented document `a!1` offline
at revision `e6f9fd05b69356dec68b9b15443d3e963f3d2c09`. The four input
IDs were 248078, 64, 0 and 16, all attended. Positions 0, 1 and 3 survived.
Blood starts from those fixed IDs. It does not tokenize text in this trial.

Before comparison we froze the private manifest at SHA-256
`d974810ac22114ed4c76e5e5b8a03f9852a97b710765a1177d8086d1d74ebe75`.
It binds the inputs and five little-endian row-major F32 tensors.
Every coordinate must be finite with absolute error at most
`1e-5 + 1e-4 * abs(reference)`. All 65,920 coordinates passed.

| Output | Shape | Peak absolute CPU error against upstream |
| --- | --- | ---: |
| Layer 1 | 4 × 4096 | 4.769e-6 |
| Layer 4 | 4 × 4096 | 9.537e-7 |
| Layer 16 | 4 × 4096 | 9.537e-6 |
| Layer 32 | 4 × 4096 | 6.104e-5 |
| Normalized vectors | 3 × 128 | 5.030e-8 |

Peaks are rounded up. The standalone probe rejected the 0.6B manifest
with exit 4. [MemFs controls](lab/nine_tests.blood) reject altered bytes,
dimensions, manifest and numerical drift. The standalone and hybrid lab
CPU paths produced the same final F32 byte digest on beefmarchy,
`5671d5016e1466849d8236488dc4f07fa377fac6d61048ab4314d651fb6b0f44`.

### Streamed 9B hybrid

A separate disposable Blood lab carried CPU and hybrid states through all
32 layers. Each feed-forward gate, up and down matrix was split by output
into two 96 MiB uploads. Only those products ran on GPU. Attention,
recurrence, activation, residuals, normalization and projection stayed on
CPU. Each layer reused its weights for a second identical feed-forward
call, then released them. We checked every layer and final coordinate with
the same tolerance using Blood CPU as reference.

On RTX 4090, WebGPU over Vulkan passed all 32 repeats, all layer checks and
all 384 final coordinates. The largest fraction of the allowed error was
0.559 rounded up. Peak final absolute error was below 1.491e-8. Cumulative
preparation took 3.688 s and the second feed-forward calls took 0.754 s.
These intervals omit other required work and may shift deferred uploads
between stages. This experiment measures a single short document. It
establishes neither end-to-end acceleration nor resident 9B capacity.

On Strix, the Radeon 8060S WebGPU/Vulkan lab passed all 32 layers and
repeats with intervening changed rows. It rejected a sign flip and a
software adapter. The worst layer used about 56% of the tolerance and
the peak final difference was about 1.49e-8. Both CPU paths matched
the beefmarchy final digest. Preparation and weight uploads took 8.86 s,
already longer than the 1.36 s for CPU layers in that run. The standalone
CPU layers took 3.66 s under variable load. These are single observations.
The Strix host used a shell wrapper for download and digest staging. Blood
independently verified the files before inference.

On M2 Max, direct Metal passed all 32 layers, exact repeats and a stale
input check under a 570 s hybrid deadline. Peak final difference was about
1.49e-8 and the worst layer used about 56% of the tolerance. Both Mac CPU
paths matched the beefmarchy digest. Mac and Strix hybrid outputs shared
SHA-256 `ffa682de9eae763c5102bb1c9e4561592eface3e886a80a5587b8aeb847325ae`.
The RTX lab logged only the CPU digest. Mac CPU layers took 1.75 s,
hybrid layers 0.93 s before 3.95 s of GPU preparation. The 40.7 s Mac
hybrid process also included CPU checks, repeated calls and file work.
It is not a serving benchmark. No Mac WebGPU run is implied.

Next measure reuse across supplied documents within a fixed memory budget.
Keep setup, transfer, compute, readback and peak memory separate. Longer
sequences still need their own checks. The [query trial](#sampled--9b-hybrid-query)
uses the same split and tolerance.

## Sampled · 9B query replay

The [CPU probe](lab/nine_main.blood) over ab6e0ce ran on beefmarchy with
Blood 0.0.26 native O1, four threads and a 600 s deadline. An isolated
offline reference using the same locked runtime and revision as the
[document replay](#sampled--9b-document-replay) called `encode_query` on
the same invented text `a!1`. Before comparison we froze the query manifest
at SHA-256 `682e03a4dbbe1540595dc19d4318979ad3b3e1897d5458507915be8ee4497e84`.

The [pinned vocabulary test](lab/tokenizer_tests.blood) and the
[fixed probe input](lab/nine_tests.blood) agree with the reference.
The query uses IDs 248077, 64, 0 and 16. It attends to and retains all
four positions. The document uses marker 248078 and omits position 2
from its final output. Each role rejected the other's manifest with
exit 4. An unknown argument returned 2.

All 66,048 coordinates passed the document replay's unchanged finite
absolute and relative error check. Peak absolute errors rounded up at
layers 1, 4, 16 and 32 were 2.862e-6, 9.537e-6, 4.769e-6 and 3.052e-5.
The peak over 512 normalized coordinates was below 7.451e-8. The CPU
final F32 digest was
`d3085272266ace6981c36d228bd05c8075c3f8399191dc9dda5c2f9686ba20ee`.
This checks one short query on CPU. Ranking quality, mixed-model
compatibility and arbitrary text remain open.

## Sampled · 9B hybrid query

The private [streamed hybrid](#streamed-9b-hybrid) labs used cached
weights, the bac83ad CPU core and the bffd46a [query replay](#sampled--9b-query-replay)
as a fixed target. Each ran one four-token query with Blood 0.0.26,
four CPU threads and an external deadline of at most 600 seconds.
The input was `a!1` with marker 248077 and retained positions 0, 1, 2, 3.
Only the three feed-forward matrix products per layer ran on GPU.
The CPU and hybrid streams propagated their own states across layers.
Every coordinate must be finite and within `1e-5 + 1e-4 * abs(cpu)`.
Each repeated feed-forward call on the same layer must match exactly.

The RTX 4090 WebGPU/Vulkan run also checked each stream directly against
the frozen upstream query at layers 1, 4, 16, 32 and the normalized output.
All 66,048 coordinates per stream passed. The largest hybrid error against
upstream used 52.44% of the allowance rounded up. Peak final error against
upstream was below 7.451e-8. The document manifest failed before inference.
The [query replay instructions](DESIGN.md#replaying-the-9b-loader-probe)
cover the CPU reference. The device harnesses are outside the public library.

The RTX 4090, Radeon 8060S on Strix (WebGPU/Vulkan) and M2 Max (direct
Metal) each passed all 32 layer comparisons, 32 repeats and 512 final
coordinates. The largest layer difference against CPU was below 3.052e-5
and used at most 21.44% of the allowance. Peak final difference against
CPU was below 2.981e-8. All three CPU outputs matched the pinned CPU
digest. All three hybrid F32 outputs shared SHA-256
`0c28da4b9df323789f5f4e54952a35a2f129bfd07f7c5b7c7880aa3150ba1fd0`.

The remote labs used the supplied IDs, positions and CPU digest. They
rejected a document role, document marker and malformed positions before
reading weights. The RTX lab tested role and position rejection separately.
These checks apply to the fixed probe. They do not change the public
embedding contract. The sample establishes no general cross-device
identity, performance gain, long-query accuracy or ranking quality.

## Sampled · 9B tile boundary

The [CPU lab](lab/nine_main.blood) over 1bd2e56 used Blood 0.0.26 native
O1, four threads and a 600 s external deadline on beefmarchy. The invented
query `a!123456` exercises two four-row SIMD blocks and one scalar tail in
[dense](embeddings/layer.blood). It stays below the 64-row attention split.
The [pinned tokenizer](lab/tokenizer_tests.blood) and the [fixed input](lab/nine_tests.blood)
agreed with the offline upstream query encoder on IDs 248077, 64, 0, 16,
17, 18, 19, 20, 21. All nine positions were attended and retained in order.

We used the same locked runtime and model as the four-row query and froze
manifest SHA-256
`2f410602bddc8340c53252bc405e27ba2224e0a2e58ce2f112a53c963892757b`
before comparison. Both four-row captures returned exit 4 in the new
mode. The CPU passed all 148,608 coordinates at layers 1, 4, 16, 32 and
the normalized 9 × 128 output using the unchanged finite error limit
`1e-5 + 1e-4 * abs(reference)`. Peak final error was below 8.941e-8.
The final CPU F32 digest was
`464ddad179b4231b204b27f08c80e6813dc2387a87f7aa291aa7e914fcbcf9d6`.

After the CPU pass, the private RTX 4090 WebGPU/Vulkan lab repeated the
[hybrid query checks](#sampled--9b-hybrid-query) with nine-row buffers.
It rejected the four-row query manifest before inference. All 32 layers
passed against CPU and all 32 repeated feed-forward calls matched exactly.
The CPU stream reproduced the standalone digest. The hybrid also passed
all five frozen upstream comparisons. Peak final errors were below
2.981e-8 against CPU and 9.686e-8 against upstream. The hybrid F32 digest
was `d807dc5cc2126d23d2065a38b635ef82bef19e4843401bdc66bfb33141f22589`.
This single local sample does not establish long-context accuracy,
performance, cross-host agreement or persistent weight reuse.

## Sampled · Joint pair scoring

The opt-in [pair-xy-v1 lab](lab/PAIR.md) over b76ebc3 uses invented
weights and one bidirectional attention head. Blood 0.0.26 native passed
[four tests](lab/pair_tests.blood) for analytical scores within 1e-7,
role-sensitive pooling, clipping and rejection including invalid bytes
past the cutoff. The VM refused native task effects. The [trained
scorer](#sampled--trained-minilm-pair-scores) has a separate replay.

## Sampled · Trained MiniLM pair scores

The [CPU classifier](embeddings/minilm.blood) over eb98663 uses
[cross-encoder/ms-marco-MiniLM-L6-v2](https://huggingface.co/cross-encoder/ms-marco-MiniLM-L6-v2/tree/233902d25c440f23af6f7d6e94d2946bac0bee0a).
It verifies SHA-256 for the base and vocabulary before parsing them.
The configuration and 106-entry inventory specify six layers. The I64
position buffer must enumerate 0 through 511. Floating weights remain F32.
The [WordPiece tests](embeddings/wordpiece_tests.blood) check the ASCII
subset, special-token refusal, clipping and segmentation. The [BERT
tests](embeddings/bert_tests.blood) exercise post-residual normalization,
full attention, bias and Gaussian GELU.

An isolated offline Transformers 5.27.1 AutoModelForSequenceClassification
with torch 2.10.0+cpu, SDPA, four threads and AutoTokenizer generated
raw F32 logits in evaluation mode. Each pair was encoded separately
with only the second side truncated. The private reference text digest
was `77fce6c09f47aa9cf223a01c3702e2d0c8feb1db9fcdaaf45c066b49ece8c97f`.
Blood 0.0.26 native passed the [six supplied pairs](lab/minilm_tests.blood)
within `1e-5 + 1e-4 * abs(reference)`. Maximum absolute difference was
below 1.908e-6. A separate workspace caller loaded the model and scored
the first pair via the public API. Exact and clipped 512-position cases
agreed on the logit and differed in the clipping flag.

These samples cover [pair scoring](lab/PAIR.md) only. No independent
search evaluation, score calibration, Unicode support or picker adoption
is implied.

## Observed · 9B attention boundary

The [CPU probe](lab/nine_main.blood) over b76ebc3 ran on beefmarchy with
Blood 0.0.26 native O1 and four threads. The invented query starts with
`a!` followed by 62 cycling digits beginning at 1. The [tokenizer](lab/tokenizer_tests.blood)
agreed with the offline reference on the query marker, all 65 IDs and
positions 0 through 64. We froze the same upstream runtime's manifest at
SHA-256 `0abb4dc3e815e6c51656346e9a86c7733f0c513ce1c27d513a8dd1225de2865d`.
The probe rejected all three shorter manifests.

Layers 1, 4 and 16 passed. **Layer 32 failed** at zero-based row 13,
channel 2924 with absolute error 1.33514404296875e-5 against the unchanged
limit `1e-5 + 1e-4 * abs(reference)`. The probe exited 4 before projection.
No hybrid comparison or final-vector conclusion follows for this input.
The [partition control](lab/nine_tests.blood) checked one and eight chunks
on invented 65-row inputs with 16 query heads, four key/value heads and
width 256. All output bits matched. This does not isolate the source of
the learned model discrepancy.

In a private diagnostic we replaced the input to layer 17 with the
digest-checked upstream layer-16 matrix. The original failing coordinate
then passed (error 3.815e-6 rounded up, allowance above 1.300e-5).
Layer 32 still failed at row 21, channel 1702 with error 1.1623e-5
rounded up. Differences through layer 16 alone cannot explain the failure.

A second upstream fixture captured every layer. The five shared tensors
matched the first capture byte for byte. The all-layer manifest SHA-256 was
`32226c0d44e6d57e89730a289a89da5f90a8f38fd671593705514d30d2dae215`.
For each layer from 2 through 32 the private probe separately supplied
the preceding upstream output and checked all 266,240 output coordinates.
All 31 isolated comparisons passed the original limit. Layer 1 already
passed from the pinned IDs. This is consistent with accumulated differences
and leaves the end-to-end failure open.

As a sensitivity check we kept the original SDPA reference fixed and
generated a second upstream capture with eager attention. The model,
IDs, attention mask and positions matched. The eager manifest digest
was `6daab66fe25b486b094ca1a0aadbdf2d02611809f5354b0993d6c40f9d9c6462`.
Blood compared both sets of F32 tensors with the same limit. One of
266,240 layer-32 coordinates exceeded it (row 37, channel 3400, absolute
error 1.3233e-5 rounded up). The other checkpoints and all 8,320 final
coordinates passed. This shows sensitivity to the upstream attention
implementation. The location differs from the Blood failure, so this
control does not establish its cause or clear the failed comparison.

## Observed · Persistent 9B GPU buffers

A private Blood 0.0.26 O1 WebGPU/Vulkan lab on RTX 4090 retained the first
four layers' feed-forward weights in 24 buffers across requests of nine,
four and nine rows. The inputs were the frozen [tile query](#sampled--9b-tile-boundary)
and [short query](#sampled--9b-query-replay). Requested GPU weight storage
was 2.25 GiB. All 12 layer comparisons against CPU passed, both streams
passed the independent layer 1 and 4 checks, and the repeated nine-row
hybrid output matched exactly at each layer. Omitting an input upload
reproduced the previous result. Uploading the negated input changed the
result as expected. The ten-row capacity control was rejected.

A separate attempt to retain all 32 layers failed after completing layer
28. WebGPU reported insufficient memory in buffer creation and the process
was killed (exit 137). The weight payload alone would have been 18 GiB.
Allocator overhead and other GPU use make payload size insufficient for
a capacity decision. The trial establishes no full-residency result.

The bounded follow-up retained the first 16 layers' feed-forward weights
(9 GiB) and streamed the remaining 16 one at a time. It used the same
nine, four and nine rows, with a 20 GiB host memory limit, no additional
swap and a guard that stopped work below 4 GiB of sampled free GPU memory.
The lowest observed free GPU memory was 8,477 MiB. Requested buffer sizes
exclude allocator overhead. The process reported 6,308,950,016 peak bytes.

All 15 upstream checks passed across the three requests. Each final digest
matched its earlier streamed hybrid result. All 32 layer digests repeated
exactly across the intervening four-row request. The server restarted
during this trial and the isolated comparisons above. Both original
processes finished and recorded the results, though their exit codes
were unavailable after restart. These observations cover correctness on
two short queries, with no speed or general memory-fit claim.
