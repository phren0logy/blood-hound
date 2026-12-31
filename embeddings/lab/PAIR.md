# Joint query and passage scoring

This scorer reads one question and one passage together and returns a number.
A higher number means the model prefers that match. Hound’s `embeddings`
package runs the model on your processor. This model is separate from the
one that [turns text into vectors](../README.md#opt-in-cpu-inference). It accepts
plain ASCII text only and does not rank results.

The [second half](#analytical-fixture) describes a small example with invented
weights, used to check the arithmetic. It needs no model files.

## Trained CPU scorer

The scorer downloads nothing. Get two files yourself from the
[pinned MS MARCO MiniLM-L6-v2 checkpoint](https://huggingface.co/cross-encoder/ms-marco-MiniLM-L6-v2/tree/233902d25c440f23af6f7d6e94d2946bac0bee0a).
Supply `model.safetensors` (90,870,598 bytes) and `vocab.txt` (231,508
bytes) from that revision. The caller owns file access. The library checks
both SHA-256 pins and the complete tensor inventory. Keep the loaded model
for repeated calls. Use the [same local dependency](../README.md#use-the-library-on-its-own)
as the encoding example. Both models use the `embeddings` namespace.

Let `dir` be the folder containing both files. With `.Scheduler` granted,
read the files and score the pair inside a `provide { std.tasks.PoolTasks }`
block.

```blood
let weights = std.sys.Fs.read("$dir/model.safetensors")?
let vocab = std.sys.Fs.read("$dir/vocab.txt")?
let scorer = embeddings.MiniLm.load(move weights, vocab)?
let result = scorer.score("Where is the blue key?", "The blue key is in the oak desk.")?
```

`result.logit` is a raw signed F32 score. A higher value indicates stronger
model preference. It is neither a probability nor a calibrated abstention
threshold. Hound’s ranking package handles ordering. Its
integration with this scorer is still open. Keep failed pairs distinct from
zero scores.

The uncased WordPiece tokenizer accepts printable ASCII, tab, CR and LF.
It rejects empty sides, unsupported bytes and the five reserved bracketed
tokens even beyond the cutoff. Unknown words and words over 100 bytes use
the unknown token. The input is CLS, query, SEP, passage, SEP. Segment 1
starts with the passage. Queries over 508 pieces fail. The passage keeps
as many pieces as fit in 512 positions, reserving the last separator.
`result.clipped` reports discarded passage pieces.

To replay the [six frozen scores](minilm_tests.blood), copy that file to
`embeddings/logits_tests.blood` in a disposable checkout. Keep the original
`embeddings/minilm_tests.blood`. Point `MINILM_DIR` at the private directory
containing both assets and run
`BLOOD_THREADS=4 blood test --engine native -k "MiniLM matches" --timeout 240 --show-output`.
The [numerical checks](../CLAIMS.md#sampled--trained-minilm-pair-scores)
do not evaluate retrieval quality.

## Analytical fixture

The opt-in [pair-xy-v1 scorer](pair.blood) demonstrates the cross-encoder
operation on one supplied pair. It has a fixed two-symbol vocabulary and
invented weights. It reads no files, retrieves no candidates and makes no
ordering decisions. This lab provides no trained
relevance scores or public API.

### Fixture replay

Use a disposable workspace copy with the pinned Blood release. Copy `lab/pair.blood`
and [its tests](pair_tests.blood) into `embeddings/`, then run
`blood test -k 'pair ' --engine native` followed by
[the pinned verification workflow](../README.md#verification). The tests require native execution
for the task pool.

## Independent score calculation

The model accepts nonempty strings of `x` and `y`. Three zero rows mark
the start, query boundary and passage end. The eight-row budget leaves
five content slots. Keep all query tokens, rejecting queries longer
than four bytes. Keep the passage prefix that fits and report clipping.
Validate every passage byte, including the discarded suffix.

Each query row carries a sign in channel one. Passage rows carry a sign
in channel two and one in channel three. The signs of `x` and `y` are
+1 and −1. Three dense projections select those channels respectively
for queries, keys and values in a single unmasked attention head.
The scalar head doubles the mean over query outputs and subtracts one.

For a query of length *n*, a query row with *m* matching and *d*
different retained passage tokens has total passage weight
`W = m × e + d / e`. The query and special rows have total weight
`n + 3` and contribute zero value. The row output is
`W / (n + 3 + W)`. The tests evaluate this expression independently
for both signs and a swapped pair with unequal input lengths.

The fixture is independent of the trained model. It exercises joint
attention and clipping without downloading any assets.
