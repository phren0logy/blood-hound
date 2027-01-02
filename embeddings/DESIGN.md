# Hound embeddings design and implementation handoff

Can a Blood library encode a query and a passage locally with reproducible
token vectors? Start with Perplexity Late 0.6B on CPU. Keep the experiment
independent of a search index, application database and model service.

Run commands from the Hound `embeddings/` workspace. Its library is the
inner `embeddings/` package. Earlier measurements and linked revisions use
the names Affinity for embeddings and Avidity for ranking. To repeat an
experiment that adds a `main` function to the library, use a disposable
workspace and remove `"examples/encode_demo"` from its member list first.
That caller normally imports the library as a dependency.

## Inference and reranking

| Owner | Responsibility |
| --- | --- |
| Calling app | Authorize passages, retain source identities, recheck access and freshness, paginate and present results. |
| `ranking` | Retrieve lexical matches, select candidates within the authorized set, compute similarity and MaxSim, rerank, break ties and evaluate relevance. |
| `embeddings` | Validate and load models, tokenize inputs, run inference, produce embeddings and validate numerical accuracy. Any hardware acceleration belongs here. |

For example, an app can supply 25 authorized passages and display five.
The ranking package orders the candidates before applying the display limit.
It can score token vectors from this encoder or another compatible producer.
Word search works without a model or a dependency on `embeddings`.

### Outstanding work

- [x] Exercise [joint query and passage scoring](lab/PAIR.md) with invented
  weights, hand-derived scores, clipping and refusal tests.
- [x] Implement [trained MiniLM scoring](lab/PAIR.md) for supplied ASCII
  query–passage pairs. Verify token boundaries, clipping, refusal and
  agreement with independent logits on invented pairs.
- [ ] Compare relevance, latency and memory against the ranking package’s
  existing MaxSim reranker before enabling this path.
- [ ] Evaluate score fusion in the ranking package separately. Keep lexical search
  available without any model.

## Embedding contract v1

The embeddings and ranking packages test this interface independently. Lexical retrieval
requires neither an encoder nor a model. Encoding takes an explicitly
loaded model, a role and authorized text. The caller reads the files.
Reject empty effective input. Never fetch assets implicitly.

[Matrix](embeddings/lib.blood) owns a dense row-major buffer. Pass positive
u64 rows and width, exactly rows × width finite f32 values and a u64 byte
limit. `Matrix.new` checks the borrowed slice before copying it.
`Matrix.from_vec` takes ownership of an existing vector. Both check the
element product and its four-byte scaling before accepting storage. The limit
covers logical scalar bytes only. Callers budget their input, spare capacity,
metadata and temporary buffers separately. Read dimensions with `rows()`
and `width()`, borrow the flat slice with `values()` or one row with
`row(index)?`. Invalid indices and rejected construction return `MatrixError`.

[Embedding.new](embeddings/embedding.blood) consumes a Matrix and Metadata.
Read the validated pair through `matrix()` and `metadata()`. Invalid metadata
or normalization returns `EmbeddingError`. No partial result is exposed.
Call `as_tokens()` to borrow the matrix and metadata as a `ranking.TokenView`.
The encoder and scorer share one role type. Ranking still validates views
from every producer before scoring.

- `role` is `ranking.Role.Query` or `ranking.Role.Document`. Each retained row has one
  strictly increasing u64 entry in `positions`. Count from zero in the
  role-formatted sequence before filtering, including prefixes and special
  tokens and excluding padding. Gaps are valid. `truncated` reports clipping.
- Widen each component to f64 before squaring. Sum left to right per row
  and require absolute deviation from 1 of at most 0.00001. Preserve the
  original components. Neither side silently normalizes them.
- Supply nonempty strings for the side's `model_revision` and the pair's
  `space_id`. The latter identifies both encoder revisions, tokenizer,
  role preprocessing, projection and normalization. Ranking requires query
  then document, equal width and exact space ID equality before scoring.
  Reject incompatible pairs with typed errors and no partial scores.

The caller checks authorization and freshness before embedding and before use.
Keep text, positions, vectors and search state local, unlogged and outside
replication. Discard stale results after relevant replay, revocation, source
or space changes. Regenerate only from currently authorized inputs with
pinned assets. Replay never restores grants or vectors.

### Shared synthetic examples

All examples use space `axes-v1`, revision `toy-1`, width 2 and
`truncated = false`. [Producer tests](embeddings/embedding_tests.blood)
check the rows and metadata. The ranking package independently sums the best f64 dot
product for each query row, including negative maxima.

| Role and example | Positions | Flat values | Expected signed MaxSim |
| --- | --- | --- | --- |
| Query | [1,3] | [1,0,0,1] | — |
| Document both | [2,5] | [1,0,0,1] | 2 |
| Document x | [2] | [1,0] | 1 |
| Document minus-x | [2] | [-1,0] | −1 |

### Design references

The earlier Heddly application’s
[Context provider](https://github.com/phren0logy/heddly/blob/cf0a18234c72e40829770033c46b265235dfc3d3/src/embed.rs)
checks batch shape and normalizes one 1,024-component vector per input.
Its [semantic tests](https://github.com/phren0logy/heddly/blob/cf0a18234c72e40829770033c46b265235dfc3d3/tests/semantic.rs)
exercise invalid, zero and wrong-width responses. Keep explicit shape and
numeric checks. Leave provider fallback, cache management and ranking
outside the encoder. A Context index cannot supply Late token vectors.

Perplexity Late 0.6B is the target format. Its
[module sequence](https://huggingface.co/perplexity-ai/pplx-embed-v2-late-0.6b/blob/7bba8e7cf2075dec747fa8557f41eb90e70361ed/modules.json)
applies a [1,024 to 128 projection](https://huggingface.co/perplexity-ai/pplx-embed-v2-late-0.6b/blob/7bba8e7cf2075dec747fa8557f41eb90e70361ed/1_Dense/config.json),
a [document punctuation mask](https://huggingface.co/perplexity-ai/pplx-embed-v2-late-0.6b/blob/7bba8e7cf2075dec747fa8557f41eb90e70361ed/2_MultiVectorMask/config.json)
and normalization. Retain position gaps and check each row independently.
A retained row costs 512 scalar bytes at this width. Moving the flat Blood
buffer into the embedding avoids another payload copy as token counts grow.
The generic matrix accepts other widths for independent experiments.
LateCpu fixes the configuration in code and checks three file identities.

The optional Fibril Blood worker needs all passages intact. Checking
`metadata().truncated` after `encode` pays for the retained prefix and
any earlier inputs. The caller can instead prepare the whole request
with `prepare_complete` after loading. Only a complete token sequence
becomes an opaque `CompleteInput`. It carries the role, IDs and positions
so the caller cannot substitute a different role or supply unchecked IDs.
`encode_prepared` consumes that input through the same stack as `encode`.
Fibril owns deduplication, ordering and the decision to abandon the request.

## Performance and later experiments

Keep a scalar CPU reference. Compare SIMD and parallel implementations on
identical inputs after numerical checks pass. Record model revision, compiler,
hardware, precision, token counts, cold and warm latency, throughput and
memory. Separate model load from encoding and account for temporary buffers.

Explore GPU acceleration only after CPU parity and a viable Blood backend.
Keep native CPU available. First measure a batched dense projection with
resident weights against the scalar reference, including upload and readback.
WebGPU is a candidate if a Blood compute path becomes available. Treat
Wasm32 as a separate portable CPU target. Blood 0.0.26 runs it on one
thread and the complete F32 files alone exceed 2 GiB. Test memory limits
and loading separately before promising browser support.
Evaluate Late 9B document encoding
with 0.6B queries only after testing compatibility and measuring the added
cost. Defer image encoding, persistent caches and general model support.

## Verification

Use [AGENTS.md](AGENTS.md) and update [CLAIMS.md](CLAIMS.md) with each
material change. Keep normal verification tiny and independent of weights.
Use separate opt-in Blood workflows for real-model comparisons and profiling.
A passing shape test says nothing about a model's numerical accuracy.

## Asset boundary and ownership review

At producer revision `434e31a`, [Avidity's joint caller](https://github.com/phren0logy/blood-avidity/blob/3c39df1fd4d5140281b142b34d2f908e7376b740/lab/axes_tests.blood)
moves values through Matrix.from_vec and borrows the checked Embedding for
scoring. Keep Matrix.new for borrowed subranges whose owner may reuse the
input. Both paths share validation. Only Embedding checks row norms and
positions. No consumer conversion or ranking logic belongs in the loader.

[Tensors.open](embeddings/tensors.blood) takes ownership of supplied bytes,
an exact trusted TensorSpec inventory and a header byte limit. File access
and total file budgeting belong to the caller. Blood's GGUF package handles
another format. The standard little-endian reader and strict JSON cursor
suffice for this [SafeTensors subset](https://github.com/huggingface/safetensors#format).
Read dimensions and offsets directly from cursors, validate complete coverage
in offset order and return borrowed raw byte slices by name. Require positive
rank and axes, F32, F16, BF16 or I64 and unique names. MiniLM checks
the 512 I64 position indices separately from its F32 weights. Reject extra fields except
the optional string metadata map. The parser checks structure only. Numeric
decoding and finite checks belong to the stack and token lookup.

Pin Late 0.6B at `7bba8e7cf2075dec747fa8557f41eb90e70361ed`.
The [text configuration](https://huggingface.co/perplexity-ai/pplx-embed-v2-late-0.6b/blob/7bba8e7cf2075dec747fa8557f41eb90e70361ed/config.json)
lists 12 alternating linear/full attention layers with hidden size 1,024.
Use the explicit layer list when resolving the interval field of 4.
The repository separates model.safetensors and 1_Dense/model.safetensors.
The header-only inventory below checks their keys and stored dtypes.

## Late tokenizer milestone

[Late.load](embeddings/late.blood) takes trusted, caller-supplied
[tokenizer.json](https://huggingface.co/perplexity-ai/pplx-embed-v2-late-0.6b/resolve/7bba8e7cf2075dec747fa8557f41eb90e70361ed/tokenizer.json)
bytes for the pinned revision. It checks the ByteLevel alphabet and builds
a ranked pair table. The parser drops the string vocabulary after loading.
It does not authenticate the asset or interpret arbitrary tokenizer settings.
The [synthetic caller](embeddings/late_tests.blood) and
[pinned probe](lab/tokenizer_tests.blood) both use encode_pieces. Supply
one NFC-normalized regex match per piece, preserving spaces. Use Late.encode
for raw text. It normalizes and checks embedded special tokens.
The scalar merge loop rescans each piece and may take quadratic time.
Use bounded experimental inputs.

The [role prompts](https://huggingface.co/perplexity-ai/pplx-embed-v2-late-0.6b/blob/7bba8e7cf2075dec747fa8557f41eb90e70361ed/config_sentence_transformers.json)
are atomic `[Q] ` and `[D] ` tokens with trailing spaces. Their IDs are
248077 and 248078. The [length settings](https://huggingface.co/perplexity-ai/pplx-embed-v2-late-0.6b/blob/7bba8e7cf2075dec747fa8557f41eb90e70361ed/sentence_bert_config.json)
give 1024 and 4096 respectively. Keep full IDs separate from retained
positions so document punctuation still participates in contextualization.
Pending independent runtime evidence, count and retain the prefix, truncate
on the right, omit padding, mask only single ASCII punctuation IDs for
documents and reject a prefix with no remaining content. No automatic EOS.

To replay the optional native probe in a disposable checkout, place only
the pinned tokenizer JSON at `.affinity-lab/tokenizer.json`, copy
`lab/tokenizer_tests.blood` into `embeddings/` and run
`blood test -k 'pinned vocabulary' --engine native`. Keep this probe and
asset out of ordinary verification.

## Scalar projection review

[project](embeddings/projection.blood) borrows checked hidden states and
bias-free weights in output-by-input order. The caller transfers the retained
positions directly from tokenization into Metadata. A row-local projection
can skip masked positions after contextualization because one output row
never depends on another. The [joint fixture](embeddings/projection_tests.blood)
exercises this boundary. Reuse the embedding metadata checks before indexing
and the public Embedding constructor at output. Keep one f64 scratch row
and move the f32 result into Matrix. The budget covers these two payloads,
excluding input storage, metadata, spare capacity and allocator overhead.
This is a scalar reference for supplied matrices. It assumes no weight
encoding and performs no model loading.

## Unicode input

[Late.encode](embeddings/late.blood) rejects embedded added tokens before
clipping. It checks non-ASCII input both before and after normalization so
canonical substitutions cannot hide a marker. ASCII needs only one check.
The scanner uses the pinned Blood regex package with Unicode 16 categories.
The [normalizer](embeddings/nfc.blood) uses Unicode 9 canonical mappings,
stable ordering, full composition exclusions and algorithmic Hangul.
Compatibility ligatures remain distinct. Both roles use the same space
`pplx-embed-v2-late-0.6b:7bba8e7cf2075dec747fa8557f41eb90e70361ed:affinity-bidir-nfc9-v2`.
The `affinity` portion is part of the stored identifier. Keep it unchanged
when renaming code. The ranking package must reject mixed spaces.

The [Blood generator](lab/nfc_generate.blood) pins UnicodeData.txt and
DerivedNormalizationProps.txt from the [Unicode 9 UCD](https://www.unicode.org/Public/9.0.0/ucd/).
Keep the [Unicode license](embeddings/unicode9.LICENSE.txt) with the generated
tables. Follow the generator and [conformance probe](lab/nfc_tests.blood)
headers to replay. The caller needs no Unicode files or network access.

## Attention review

The [Qwen3.5 implementation in Transformers 5.4.0](https://github.com/huggingface/transformers/blob/v5.4.0/src/transformers/models/qwen3_5/modeling_qwen3_5.py)
provides comparison equations for scaled attention and recurrent gated delta
updates. The [attention kernels](embeddings/attention.blood) stay private until a
model caller defines the layer boundary. They share widened dot products
and logical payload checks with projection. One head takes unpadded rows.
Full attention includes every key and reuses one softmax row per chunk.
Sixteen adjacent channels share each token lookup in four F64 vectors.
Each lane sums in token order. Remaining channels use the scalar loop.
The causal kernel starts at zero, decays state, predicts the current value,
writes a gated residual along the key and reads with the scaled query.
It takes prepared queries, keys and post-activation gate fractions.
This isolates the recurrence from convolution, rotary encoding, head
grouping, normalization and learned projections. The private stack combines them.

## Header-only inventory and comparison plan

For [Late 0.6B revision 7bba8e7](https://huggingface.co/perplexity-ai/pplx-embed-v2-late-0.6b/tree/7bba8e7cf2075dec747fa8557f41eb90e70361ed)
the following file lengths and SHA-256 identifiers come from Git LFS
pointers. The opt-in CPU test matched both complete files against these records.

| Asset | File bytes | Header bytes | F32 tensors | LFS SHA-256 |
| --- | ---: | ---: | ---: | --- |
| model.safetensors | 2377321184 | 34776 | 305 | 107eaae48d026ea20458b30dd755a0f1475b34fcf5a1895123ad67a2385b9d6b |
| 1_Dense/model.safetensors | 524376 | 80 | 1 | ea18dae8901decaf9533aaeda9123a52770c8b65680f17e37d15ff6fce085172 |

Read bytes 0–7 only, enforce a 1 MiB header ceiling and require HTTP 206.
Read exactly bytes 8–34783 and 8–87 respectively with matching hard byte
limits. Save those JSON slices as base.json and dense.json under
`.affinity-lab/`. Copy [the probe](lab/header_tests.blood) into embeddings/
in a disposable checkout and run `blood test -k 'pinned header'`.
Its schema covers the entire file, including visual tensors that text
inference will omit. Text weights span 1,974,914,816 payload bytes.
The token table alone occupies 1,017,118,720 bytes. For a future GPU trial
check adapter storage limits, split large bindings, reuse resident weights
and time transfers, including cold startup. Keep a CPU fallback.

### Pinned CPU replay

In a disposable checkout copy [model_tests.blood](lab/model_tests.blood)
into `embeddings/` and run
`BLOOD_NO_VERDICT_CACHE=1 blood test -k 'pinned CPU' --dev --engine native --timeout 300`.
Supply the ten named assets under `$HOME/.cache/blood-affinity/<full revision>/`
with their original relative paths. The test reads local files only. It
checks lengths and SHA-256 against LFS records for weights and tokenizer
and against the seven inspected configuration files for the pinned revision.
Allow memory for both files, hashing and concurrent buffers in addition to
the 100,892,672-byte per-operation limit for encode. The largest QKV
projection needs 96 MiB for 4096 × 6144 F32 outputs and 224 KiB for
four F64 lanes across 1024 inputs and 6144 sums. The separate weight
loader retains its 96 MiB per-matrix limit.
The short residual probe uses 32 MiB per operation. Neither limit bounds
process memory. LateCpu decodes text layers once, keeps the token table
and drops both complete files before returning. Preparation temporarily
needs memory for both representations. The caller supplies std.tasks.Tasks.

The untruncated query `a!` uses IDs [248077,64,0] and retains [0,1,2].
Document `a!1` uses [248078,64,0,16] and retains [0,1,3]. The independent
Blood calculation confirmed these assumptions. Compare F32
residuals after layers 1, 2, 6 and 12 for all seven positions at width 1024
(114,688 bytes), then six normalized rows at width 128 (3,072 bytes).
That is 117,760 bytes before metadata. Keep Avidity's repair holdout sealed
pending external parity and a joint trial freeze.

To replay the [independent comparison](CLAIMS.md#observed--blind-blood-comparison)
set `AFFINITY_REFERENCE` to the absolute private directory containing the
frozen REFERENCE.md and ten little-endian row-major files. The filenames
use q or d followed by 1, 2, 6, 12 or final and the .bin extension. The
test checks the manifest digest and each file digest. Without the variable
the opt-in test runs only the original smoke check. The reference code and
outputs stay outside Git. The lab calls run_layer for residuals and run_stack
for the final result, keeping instrumentation out of the library.

### Independent reference gap

The [upstream replay](CLAIMS.md#sampled--upstream-f32-replay) now covers both
frozen inputs. To replay it use the same disposable checkout and command
as above, unset AFFINITY_REFERENCE and set AFFINITY_UPSTREAM to the
private capture directory. Its 1,640-byte manifest.txt and ten .bin
files are bound by the [test pin](lab/model_tests.blood). The
manifest fixes model, runtime, layout, inputs, IDs, masks, positions,
file order, shapes and SHA-256 digests. Both modes reject simultaneous
selection. Keep the directory immutable during verification.

The pinned [runtime requirements](https://huggingface.co/perplexity-ai/pplx-embed-v2-late-0.6b/blob/7bba8e7cf2075dec747fa8557f41eb90e70361ed/requirements.txt)
specify Sentence Transformers 6.x and Transformers 5.4 or later within
5.x. The 5.3.0 version recorded in the model config falls below this
minimum. A capture must identify the actual MultiVectorEncoder runtime,
tensor backend, tokenizer and attention implementation. Use the query
and document prompts exactly once. Both attention masks contain only
ones. Drop position 2 only when selecting document rows for scoring.

Freeze the upstream manifest and its digest independently before comparing
any values. The [existing reader](lab/model_tests.blood) pins the blind
Blood manifest. Its successful replay cannot authenticate an upstream
capture. The second passage fixture reuses the same reference kernels.

The [LiteRT conversion](https://huggingface.co/litert-community/pplx-embed-v2-late-0.6b)
reports rounded scores. [Semantero](https://github.com/standard-model-lagrangian/Semantero/blob/e95cd0ded224cfc93dc2a09d0849d3f0b3384d0b/pplx/README.md)
describes generating a reference locally. Neither supplied matching F32
token vectors for these inputs in the independent search.

No independently published output vectors were identified in the
[model card](https://huggingface.co/perplexity-ai/pplx-embed-v2-late-0.6b/blob/7bba8e7cf2075dec747fa8557f41eb90e70361ed/README.md)
or [technical report](https://arxiv.org/abs/2610.29523). Require independent
invented query and document cases with asset hashes, tokenizer and Unicode
versions, runtime revision, precision, exact IDs, masks, positions and
layer outputs. Before comparison, require finite values and exact shapes.
For F32 reference activations use a screening threshold of absolute error
≤ 1e−5 + 1e−4 × absolute reference value per component. The floor covers
near-zero roundoff and the relative term scales with activation magnitude.
This provisional diagnostic threshold establishes no accuracy bound.
Leave lower precision unassessed until separate tolerances are declared.

Avidity's [joint caller](https://github.com/phren0logy/blood-avidity/blob/f2e34189dbdcc09ce2d46f22f14930329921a17e/lab/interop/joint/axes_tests.blood)
uses the retained positions for x!y. Restoring the masked row changes the
score from −1 to +1. Avidity owns moving those positions into Metadata
after assertions. Keep a single borrowed TokenView and independent consumer
validation because callers can construct views outside Affinity.

## Miniature layer

The private [grouped layer](embeddings/layer.blood) consumes checked
matrices. It applies offset RMSNorm, packed query and output gate projection,
key and value projection, query and key normalization, full attention,
sigmoid gating, output projection and a residual. A second offset RMSNorm
feeds SwiGLU and the second residual. The existing project function handles
final row selection and normalization. Keep all input rows until mixing ends.
The byte limit applies per matrix operation, including attention scratch,
and excludes other live matrices. The original two-row oracle uses zero rotary dimensions.
The loaded stack alternates causal delta and bidirectional full layers.

## Token lookup review

The private [lookup](embeddings/lookup.blood) feeds the miniature layer from
a validated tensor table. Retain checked shape and dtype in each index entry
so equal byte lengths cannot reinterpret an F16 table as F32. Borrow the
payload and decode requested little-endian rows directly into one output
matrix. Repeated IDs remain repeated. Look up every contextual token before
applying the document mask. Only the token table retains raw bytes.

## Text rotary encoding

The miniature now rotates normalized queries and keys before attention.
The pinned text configuration gives a 256-wide head, partial factor 0.25
and base 10,000,000. Pair the first 32 channels with the next 32. For
contiguous unpadded text all axes share the same position, so their
interleaving does not change the angle. Reuse local query and key storage.
A failure discards these temporary matrices and leaves caller inputs intact.
No image, cache-offset or mixed-position handling is assumed.

## Grouped attention

The miniature and grouped fixtures now share one full-attention kernel.
Infer head width from query normalization weights and require matching
key normalization. Each query head has adjacent query and gate blocks.
Normalize and rotate each head separately. Query head h reads key and
value head floor(h / group size). Keep K and V compact, reuse one score
row per chunk and write results in query order before the output projection.
The one-head case uses the same indexing. No changes to Avidity.

## Learned recurrent layer

[DeltaLayer](embeddings/recurrent.blood) shares the residual SwiGLU block
with full attention. It assumes equal counts and widths of query, key and
value heads as in the pinned text configuration. Project normalized tokens
into contiguous Q, K and V blocks. Traverse rows backwards for in-place
causal depthwise convolution so earlier taps remain readable. Apply SiLU
and L2-normalize only Q and K with epsilon inside the square root.

Project the update and decay controls separately. Combine the learned
log rate and log softplus before exponentiation to handle opposing extreme
values. For arguments outside ±36 the softplus tails use their limiting
forms. Each head starts from zero and runs the existing delta recurrence.
The output norm applies direct gain and a SiLU gate before output projection.
The residual stream uses offset gains. Keep both layer types private because
the caller consumes only complete embeddings.

## Synthetic depth check

The same serialized fixture builder now supplies one or six pairs.
The stack validates selected positions before lookup and keeps every row
through the final layer. Standalone projection shares the selection check.

For the six-pair fixture let a be the first component of each RMS-normalized
row. Use epsilon 1e−6 inside every normalization root except final L2.
Set k = SiLU(2a) / √(SiLU(2a)² + ε) and v = SiLU(a). Reset state to zero
per delta layer. For each row halve state, then add k(v − k·state)/2.
With r = k·state add v·r/√(r² + ε) to the original first component.
Average the RMS-normalized updated rows and add half this mean with
components swapped to each row. Repeat six times. Final projection
normalizes (2x, −y). Check intermediate residuals separately because
final normalization can hide scale errors.

## Passage comparison

The [optional lab](lab/passage_tests.blood) uses the same CPU model and
comparator. All three cases use the public encoder. Both accent spellings
are checked against the same independently computed reference.

| Input | Role | IDs | Retained positions |
| --- | --- | --- | --- |
| red fox? | Query | 248077, 1114, 37550, 30 | 0, 1, 2, 3 |
| red fox! | Document | 248078, 1114, 37550, 0 | 0, 1, 2 |
| café 2. | Document | 248078, 895, 56868, 220, 17, 13 | 0, 1, 2, 3, 4 |

To replay, prepare the [model cache](#pinned-cpu-replay) in a disposable
checkout. Copy `lab/{model,passage}_tests.blood` into `embeddings/`. Set
`AFFINITY_PASSAGES` to the private directory containing the second frozen
REFERENCE.md, q.bin, a.bin and b.bin. Run
`BLOOD_NO_VERDICT_CACHE=1 blood test -k 'independent CPU passage' --engine native --dev --timeout 300`.

The [Python Tokenizers 0.23.3 lock](https://github.com/huggingface/tokenizers/blob/v0.23.3/bindings/python/Cargo.lock#L1181-L1184)
pins unicode-normalization-alignments 0.1.12. Its [tables](https://docs.rs/unicode-normalization-alignments/0.1.12/src/unicode_normalization_alignments/tables.rs.html#18)
declare Unicode 9.0.0. The encoder uses that normalization version. The checkpoint alone
does not identify an exact runtime build. [Added token extraction](https://github.com/huggingface/tokenizers/blob/v0.23.3/tokenizers/src/tokenizer/added_vocabulary.rs#L494-L515)
handles unnormalized markers before normalizing remaining spans. The encoder
rejects embedded markers. The [Sentence Transformers 6.0 mask](https://github.com/huggingface/sentence-transformers/blob/v6.0.0/sentence_transformers/multi_vector_encoder/modules/multi_vector_mask.py#L92-L152)
compares token IDs after contextualization. Only exact skiplist IDs are
removed for documents. The prefix and composite punctuation tokens remain.

## CPU profiling and dense projections

[The timing entry](lab/profile.blood) mirrors the invented inputs from
[Avidity ba49a06](https://github.com/phren0logy/blood-avidity/blob/ba49a0683927d5c9e6aa9f878628477019a38299/lab/interop/joint/paraphrase_tests.blood).
Use a disposable checkout with the private model cache. Copy the entry and
[benchmark](lab/dense_bench.blood) into embeddings/. Temporarily set
`entry: "embeddings.main"` and `caps: [.Env,.Fs,.Clock,.Stdio,.Scheduler]` in the embeddings
package. Build with `blood build embeddings.main --opt 1 --symbols -o candidate`.
For the scalar comparison copy the same entry and package capabilities
to d066906. Omit the kernel benchmark on that revision. Use c40f436 to
isolate preparation and parallelism from four-row packing. Set
BLOOD_THREADS=8. The timing entry checks the scalar SHA-256 over all 15
final row buffers before writing it to stdout. Timings go to stderr.
The read-to-first-query interval begins immediately before the first
file read and ends when the first embedding returns. It excludes process
launch. No worker count, weights or normalization policy enter ranking.
Run `blood profile --bin ./candidate --runs 1 --warmup 0` for each binary
and `blood bench -k dense --samples 5 --warmup-ms 150 --min-ms 120` for
each source. The benchmark uses the compiler's release settings.

The first query follows file reads, hash checks, tokenizer setup and model
loading. Repeat it three times, then retain all twelve document embeddings
and encode B, C and E. These are process starts with uncontrolled filesystem
cache state. They do not measure a cold disk or ranking.

For widths of at least 128, four tokens share a traversal of each dense
weight row. Pack input features as four f64 lanes and broadcast each weight.
Duplicate the last active row for unused lanes and write only active results.
Each lane accumulates in original feature order. Split output rows into disjoint chunks of 128 via par_for_chunks_mut.
Scratch costs 32 bytes per
feature and 32 bytes per output channel. Use the scalar loop for one row, smaller widths or insufficient
scratch space. The caller's output budget and the embedding space stay fixed.

To check the packing boundary, use [the capacity probe](lab/capacity.blood)
in place of the timing entry with the same build settings. It exercises
one projection at 4086, 4087 and 4096 rows without loading any model.

For a single end-to-end capacity check, substitute the [full document
entry](lab/full_document.blood) for the timing entry. On a quiet Linux
host with the pinned private cache and adequate memory, run once with
`BLOOD_THREADS=4 nice -n 19 timeout 360 ./candidate`. It measures file reads,
model loading and encoding separately and reports peak process RSS through
the end of encoding. Read-to-result time includes input construction and
excludes process launch and the independent result checks.
The 4095 digits plus document marker fill the input without clipping.

## Validation goals and remaining work

- **Unicode.** Require the Unicode 9 conformance corpus, version-sensitive
  cases and identical checked rows for both accent spellings. The scanner
  still uses Blood's Unicode 16 categories. The [pinned vocabulary
  probe](lab/tokenizer_tests.blood) checks twelve upstream examples.
  Test more category boundaries before claiming arbitrary-text equivalence.
- **CPU.** Target warm C inference under 100 ms on the measured desktop
  with the same 15 embedding buffers and frozen numerical checks. The
  caller owns the scheduler. Keep the eight-worker setting in the lab.
  Retain eager preparation for reused models and measure the added startup
  and temporary memory separately for short-lived callers.
- **External parity.** Keep the held-out evaluation sealed. Retain independently
  generated F32 rows, intermediate states and exact masks for the two
  [pinned cases](#pinned-cpu-replay), with runtime versions, backend,
  asset hashes and precision recorded before comparison. The earlier
  runtime inventory preceded the [upstream replay](CLAIMS.md#sampled--upstream-f32-replay). The [Transformers 5.4 configuration decorator](https://github.com/huggingface/transformers/blob/v5.4.0/src/transformers/utils/generic.py#L838-L845)
  passes the configured false causal flag, and [SDPA](https://github.com/huggingface/transformers/blob/v5.4.0/src/transformers/integrations/sdpa_attention.py#L59-L71)
  honors it ahead of the module default. This supports bidirectional full
  attention despite the earlier concern in the blind manifest. The
  [ONNX comparison](https://huggingface.co/nicolasembleton/pplx-embed-v2-late-0.6b-ONNX)
  and [MLX implementation](https://github.com/Obscyra-app/pplx-embed-mlx)
  yielded no reusable F32 reference rows in this search. The cached
  [pinned upstream inventory](https://huggingface.co/perplexity-ai/pplx-embed-v2-late-0.6b/tree/7bba8e7cf2075dec747fa8557f41eb90e70361ed)
  contains model and tokenizer assets but no reference outputs for
  `a!` and `a!1`. The independent Blood fixtures cannot establish what
  the upstream runtime actually emitted.

## Bounded 9B feasibility

Blood 0.0.26 on the RTX 4090 host rejected NVPTX, SPIR-V and AMDGPU
targets. Its gpu package has a simulator and no NVIDIA adapter. The
installed driver (620.85.02) alone supplies neither a Blood compute kernel
compiler nor a Blood device layer. Revisit when both are available.
That initial study used no SDK changes, 9B downloads, device execution or mixed-space trial.
A separate probe tested native WebGPU execution. Affinity supplies
CPU evidence without linking a device library or changing the encoder API.

The [pinned 9B configuration](https://huggingface.co/perplexity-ai/pplx-embed-v2-late-9b/tree/e6f9fd05b69356dec68b9b15443d3e963f3d2c09)
and the 0.6B layout imply 7,937,208,832 text and projection parameters.
F32 at 29.6 GiB exceeds 24,564 MiB. Sixteen-bit storage at 14.8 GiB
could fit before buffers. It needs separate accuracy thresholds and
measurements. The [ranged CPU lab](lab/nine.blood) handles 16 query/key
heads and 32 value heads. The public LateCpu loader stays pinned to 0.6B.

### Replaying the 9B loader probe

Use a fresh disposable checkout with the pinned Blood release and a filesystem with
sparse file support. Copy the three lab/nine*.blood files into embeddings/.
Supply the first 89,672 bytes of the pinned base file as nine.header in
the root. Run `blood test -k "pinned nine" --engine native --timeout 120`
once. The test creates sparse.fixture exclusively. Keep the fixture out of
backups and remove it after the test. Allow memory for one raw layer and
its decoded weights. Confirm free space and these checks before fetching
the pinned model. Never substitute weights or modify a live cache entry.

For the real run supply model.safetensors and 1_Dense/model.safetensors
in the private cache under ~/.cache/blood-affinity/ followed by the full
9B revision. Keep both files immutable throughout the run. Build with
`blood build embeddings.main --opt 1 -o nine` and run `BLOOD_THREADS=4 ./nine`
with an external deadline. The [entry](lab/nine_main.blood) selects the
four-token document with no arguments, the four-token query with
`./nine query`, a nine-token query with `./nine tile-query` and a 65-token
diagnostic with `./nine boundary-query`. The [65-token comparison](CLAIMS.md#observed--9b-attention-boundary)
currently fails at layer 32. Keep the original tolerance.
Each run checks both SHA-256 digests before inference. Exit 2 rejects
usage, 3 rejects projection bytes and 4 rejects a failed base or encoder
check. Treat any failure or timeout as inconclusive. The probe uses
fixed IDs and supports neither arbitrary text nor mixed-model scoring.

For the [independent replay](CLAIMS.md#sampled--9b-document-replay), set
`AFFINITY_NINE_REFERENCE` to the private directory containing the frozen
manifest and five F32 tensors. The probe checks the manifest digest before
reading the base weights, then checks each file's size, shape, digest and
coordinates. Require exit zero and all five comparison records. Leaving the
variable unset runs the CPU probe alone. Use the [query capture](CLAIMS.md#sampled--9b-query-replay)
for `query`, the [nine-row capture](CLAIMS.md#sampled--9b-tile-boundary)
for `tile-query`, the 65-row capture for `boundary-query` and the document
capture for the default. A mismatched capture must
return 4 before running any layer. No reference data ships with the
library. The [refusal test](lab/nine_tests.blood) uses in-memory files.

### Full-document CPU decision

The serial [4096-position probe](CLAIMS.md#observed-and-projected--attention-at-4096-positions)
puts full attention alone over the optional worker's time budget at the
observed serial rate. Each of eight heads
scores every token pair across 256 features and then reduces the same
pairs across 256 value channels. The value loop revisits rows at a
512-float stride for each 16-channel group. Both scoring and value
reduction took substantial time at 512 rows, so split independent query
rows across the caller's existing task pool. Below 64 rows, stay serial.
Otherwise divide rows into at most eight contiguous chunks, limited by
the remaining scratch budget after reserving output. A single score row
still suffices for serial execution. At 4096 positions eight scalar F64
score rows need 256 KiB alongside 32 MiB of output.

After fixing that partition, score four consecutive query heads together
only when they share a key head, the group is exactly four and width is
at least 128. Each lane of the dense kernel's `packed_dot` processes one
head in ascending feature order. Each chunk reuses four F64 query heads
and four score rows, or 32 × (width + positions) bytes. If the remaining
budget cannot cover every chunk, keep scalar scoring. At width 256 and
4096 positions the eight packed chunks require 1,088 KiB in total.
Both paths use the same softmax and value reductions. The cap bounds
temporary storage independently of the caller's worker count.

[Modest timings](CLAIMS.md#observed--parallel-attention) support this change.
The [four-worker capacity sample](CLAIMS.md#observed-and-projected--parallel-attention-at-capacity)
projects about 54 seconds of full attention per full document. The
[real document trial](CLAIMS.md#observed--full-document-with-parallel-attention)
measured 92 seconds for one complete encode and 96 seconds from first
read to result. The synthetic sample cannot partition that real run.
Two full documents can fit the wire cap and share one deadline. At the
observed rate their encodes alone would exceed it. Keep request deadlines
and lexical fallback in the caller.

### Signed projection fixture

The [signed-v1 CPU control](embeddings/signed_projection_tests.blood) exercises
the final partial workgroup and a nonaligned output stride. Use zero-based
row r, feature j and channel c. Generate row-major X[3,4093] and W[127,4093].
Take the integer remainder first, convert to F32, then subtract and divide
in F32.

```text
X[r,j] = (((17*j + 31*r + 7*j*r + 11) % 101) - 50) / 53
W[c,j] = (((29*j + 13*c + 3*j*c + 5) % 103) - 51) / 59
```

Project all rows without bias as X times transpose(W). The encoder accumulates
each dot in ascending feature order in F64, normalizes each row in F64
and rounds to F32. Compare all 381 normalized values in row order.
Reject nonfinite values, absolute coordinate errors above 1e-5 or absolute
squared-norm errors above 1e-5 evaluated in F64. Negating output [2,126]
must fail even though it preserves the norm. These are fixture acceptance
criteria. No shared GPU API or general numerical guarantee follows.

### Document stage measurement

For the isolated Unicode check, use a disposable checkout of 3f5a548
with [the full-document entry](lab/full_document.blood) and
[stage timers](lab/stage_timers.blood) copied into embeddings/. Use the
same package capabilities as the profile entry. Replace the nine-digit
literal in the 455-repeat loop with a single `\u{1D160}`. Run on invented
inputs only. Keep the model pin, role, numerical checks and token cap.

Rename just the definitions of `dense`, `causal_silu`, `delta_attention`
and `full_attention` to `inner_dense`, `inner_conv`, `inner_delta` and
`inner_full`. Leave their call sites intact. In this disposable build add
`std.sys.Stdio` beside `std.tasks.Tasks` in the needs clauses in cpu,
layer, recurrent and stack. Build the entry directly with O1 and symbols.
Use four workers, nice 19 and a 180-second process cap. This measures a
single document outside the worker. No query or second document is run.

Each timer surrounds only its kernel. The operations are sequential at
these boundaries, so elapsed nanoseconds can be summed by label. Dense
labels give input and output width. Only the feed-forward projections
use width 3584. The unassigned remainder includes instrumentation,
tokenization, lookup, normalization, rotations, residuals, gate work,
head extraction and assembly, final projection and validation.

### Attention inlining control

The timer can change code generation even when both builds use O1.
Inspect the generated `attention_rows` in the document and timed entries
before interpreting a stage measurement. The four loads in a 16-channel
tile should have no calls to `four_values`. The helper is private and
explicitly inlined. The dot product, softmax and per-lane reduction order
stay unchanged.

To isolate call overhead without weights, build [the synthetic entry](lab/attention_timing.blood)
twice in a disposable checkout with the profile capabilities. Change only
the annotation on `four_values` between `@inline(never)` and
`@inline(always)`. Use O1 with symbols, BLOOD_THREADS=4, nice 19 and the
same four separate physical cores. Pass `capacity` for one 4096-row call
per binary. Run the short sizes without arguments under `blood profile`
with one run and zero warmups. This control compares two generated loops.
It cannot predict automatic inlining in a particular downstream binary.

### Hybrid layer experiment

The [RTX layer measurements](CLAIMS.md#sampled--hybrid-06b-layer-on-rtx-4090)
cover seven dense operations in the first full-attention layer. CPU attention
and seven host round trips remain in the measured path. Keep device setup
out of the library. The [12-layer trial](CLAIMS.md#sampled--hybrid-06b-encoder-on-rtx-4090)
supports testing repeated requests with the 60-product split. Keep the
78-product case as a negative control. Checking only final vectors missed
a layer 12 failure. Before proposing a worker, test changing lengths and
unseen inputs with the same layer checks and account for setup and memory.

### Persistent worker trial

The [worker trial](CLAIMS.md#sampled--persistent-gpu-worker) keeps one
31-row allocation per dense product. Check token count before dispatch,
use the active length for input transfer, dispatch and readback, and
return only checked embeddings. A short request can leave previous data
outside its active range. This experiment assumes one trusted caller
and does not establish isolation between users. The trial's row cap is
local to the lab. Keep the public CPU encoder independent of GPU setup.
