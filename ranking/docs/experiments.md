# Hound ranking experiments

Hound ranking is a library that puts passages in order of how well they match a
question. This guide is for people who want to repeat its published results.
To use the library, start with the [README example](../README.md#try-lexical-search).

Three terms appear throughout.

- **Lexical** search matches whole words.
- **MaxSim** compares lists of numbers, called vectors, that a language model
  produced. It adds up the best match for each part of the question.
- **Embeddings** is a local Blood library that runs the model. Most checks here
  use invented numbers and need no model.

Use a disposable checkout with the pinned Blood release and Clang 16+.
Record `blood --version` with the results.
Historical measurements identify the compiler used for that run. Start with
[workspace verification](../README.md#quick-start) for local code.
The [joint lab](../lab/interop/joint/package.blood) checks local ranking
and embeddings together. The [lexical replay](#replay-the-lexical-experiments)
reproduces the festival reports. Both use invented examples.

**These commands exercise development data only.** The public grading CLI
accepts three development questions. The [repair trial](../CLAIMS.md#first-model-trial)
uses a separate ranking process and an independent judgment custodian.
Its authorization covers one local CPU run. Do not repeat it or tune on it.
The [upstream scoring check](../CLAIMS.md#independent-final-row-scoring--observed)
covers one pair of final matrices. Affinity separately compared the CPU
layers and final rows for that pair. That check says nothing about relevance
or agreement on the other inputs.

## Check scoring and selection without a model

From the ranking directory, run the small signed grid and the longer lexical sample.
Both use invented inputs. The [bounds and mutation checks](../CLAIMS.md#ranking-grid-and-generated-selections--observed-and-sampled)
explain what each test can detect.

```sh
BLOOD_NO_VERDICT_CACHE=1 blood test --engine vm -k 'all ordered one and two row'
BLOOD_NO_VERDICT_CACHE=1 blood test --engine vm -k 'generated selections' --seeds 0:4096
```

On a failure, keep the compiler version, revision and reduced replay token.
Use `blood test --engine vm --replay 'TOKEN'` against the same code before
changing the scorer.

## Optional Affinity integration

Start in `ranking/`. The lab uses Hound’s local embeddings package, formerly
Affinity. Check the [shared lock](../../package.lock) before running it.

```sh
cd lab/interop
blood pkg fetch && git diff --exit-code HEAD -- ../../../package.lock && blood pkg fetch --frozen
blood check .
BLOOD_NO_VERDICT_CACHE=1 blood test .
BLOOD_NO_VERDICT_CACHE=1 blood test . --engine vm
blood lint .
mkdir -p .blood
BLOOD_THREADS=4 blood build joint.main --dev -o .blood/paraphrases
```

Stay in `lab/interop` for the following exercises. The tests, build,
synthetic grading, refusal drill and timing case require no model assets.
Always specify a mode for these exercises. Running the [binary](../lab/interop/joint/main.blood)
without arguments starts the CPU model.

### Archive and grade in separate runs

Write to a fresh file. The final argument below is the trusted SHA-256 of
this complete **synthetic** archive, including scores and ties.

```sh
.blood/paraphrases synthetic > .blood/synthetic.txt
.blood/paraphrases grade .blood/synthetic.txt development-judgments.txt \
  3e8330c3a1fbca18a1547c493c4492e91c0c6daf0af9a3d1234db744382ec6f3
```

Look for `up=1 down=0 unchanged=1 absent=1`. Q1 moves from second to first.
Q2 has no lexical candidates. Its third place among all 12 documents
counts only in the separate full search. Compare `lexical` and `restricted`
on the same first five positive matches or fewer. Ranks start at one.
Zero means absent. The [evaluator](../lab/interop/joint/trial.blood)
shows the first and last rank in the target's exact score group. Controls
have no target. Their leading score and leader count still appear, even
for negative scores. An empty order shows `-` and zero leaders.

The `all_lexical` row shows every positive hit before selection. The
`lexical` and `restricted` rows cover the same selected IDs. Read
`cutoff_tie` as a property of the order and `cutoff_by_id` as a property
of the target. If the target shares the score at ranks five and six,
ascending ID order puts it inside (`admitted`) or outside (`excluded`)
the top five. Otherwise the field is `-`, including for controls.
For `full`, this describes top-five placement among all twelve documents.
Summary counts for empty, singleton and competitive pools exclude controls.

The synthetic report includes `paired_five both=2 gained=1 lost=0 neither=0`.
Read each pair from lexical to full MaxSim over the same eligible notes.
Q2 contributes a gain despite having no lexical hits. It cannot contribute
a promotion within the lexical pool. The line
`target_tied_across_five lexical=0 full=2` counts only targets in a tie
spanning fifth and sixth, including those displayed outside the first five.
Controls contribute to neither line. These are positions, independent of
how many rows a caller displays.

Three checks protect different inputs.

- The [source header](../lab/interop/joint/archive.blood) binds ordered note
  IDs and bytes plus question IDs and text. It excludes judgments. Freeze
  that header independently before ranking. The grader checks it even
  when the submitted archive has a newly verified digest.
- The grader checks the entire archive against the supplied digest before
  reading the key. A custodian must record this digest independently of the
  submission. Never derive it from the file being graded.
- The [grader](../lab/interop/joint/freeze.blood) separately pins the exact
  [development key](../lab/interop/development-judgments.txt). For the repair
  trial the judgment custodian must freeze the key before ranking and keep
  both key and digest private until all label-free orders are frozen. Keep
  both pins under independent custody. Checksums alone establish neither
  authorship nor permission.

On refusal, retain the original files and discard the failed output.
Check the source revision, authorized scope, key and trusted digest.
Regenerate stale development orders in a fresh file. Never patch a header
onto older rankings or substitute a new digest to bypass a mismatch.

### Check grader refusals

The archive grader checks complete rankings only. The separate
[picker drill](#check-picker-delivery) also counts requests refused before ranking.

The [native drill](../lab/grade_tests.blood) requires nonzero exit, a
diagnostic on stderr, empty stdout and unchanged inputs for eight invalid
cases. It then grades a valid archive. See [frozen grading evidence](../CLAIMS.md#frozen-grading-inputs--observed-locally).

```sh
(
set -e
export AVIDITY_GRADER="$PWD/.blood/paraphrases"
tmp=$(mktemp -d)
blood new "$tmp/drill"
cp ../grade_tests.blood "$tmp/drill/main.blood"
cp development-judgments.txt "$tmp/drill/"
cd "$tmp/drill"
blood check
BLOOD_NO_VERDICT_CACHE=1 blood test
blood lint
)
```

### Time ranking without a model

```sh
BLOOD_THREADS=4 nice -n 19 .blood/paraphrases window
```

[`rerank_ns`](../CLAIMS.md#two-full-documents--sampled) measures one
validated rerank of two synthetic documents. It excludes encoding.

### Replay the Unicode worker check

Only use authorized local assets under
`$HOME/.cache/blood-affinity/7bba8e7cf2075dec747fa8557f41eb90e70361ed/`.
This mode reads only `tokenizer.json` to check the
[4096-byte request](../CLAIMS.md#scoped-unicode-worker-replay--observed)
and two shorter requests. In the [deciding word check](../lab/interop/joint/unicode.blood),
adding a final `1` to a long question or passage changes the first lexical
result even though the tokenizer retains identical IDs and positions.
The [root workflow](../workflow/main.blood) checks
the entire [recorded exchange](../lab/interop/nfc-readback.txt) separately,
without model assets. On a mismatch, inspect the source revision and the
[expected exchange](../workflow/readback.blood) before changing the fixture.

```sh
.blood/paraphrases unicode
```

### Optional real CPU exercise

This mode also needs `model.safetensors` and `1_Dense/model.safetensors`
under the same directory. It downloads nothing. Stop on asset or encoding
failure. Recompute disposable vectors after encoder changes.

```sh
BLOOD_THREADS=4 .blood/paraphrases
```

The [earlier eight-worker run](../CLAIMS.md#unicode-9-caller--observed) used
different build settings and an older Affinity revision. This command ranks three
questions over 12 explicitly supplied notes. A miss never widens access.
The default report includes timings and cannot be graded. Use the
`archive` argument for raw CPU orders, a fresh output file and a separately
recorded digest. The synthetic digest above applies only to synthetic data.

## Replay the lexical experiments

From the ranking directory, run the same command as the quick start.

```sh
mkdir -p .blood &&
blood build ranking_workflow.main -o .blood/verify-pin &&
.blood/verify-pin verify
```

After checking the workspace, the [workflow](../workflow/main.blood)
copies the current lexical scorer, selected invented fixtures and
[policy experiments](../lab/policies/report.blood) into a temporary Blood
package. The replay uses a separate store and excludes the repair reserve.
It checks, tests and lints the package, then compares all seven reports
with the [recorded results](../CLAIMS.md#policy-separation--observed).
Success ends with `All seven festival reports match.`

If a comparison fails, inspect the named file and the change to the scorer,
fixture or policy. The workflow leaves the recorded reports untouched.
Revert the unintended change or review the new behavior before updating
any expectations. A report match checks reproducibility on these examples
and says nothing about independent model quality.

## Check picker delivery

From the ranking directory with cached dependencies and a Fibril checkout
alongside Hound,
run the [native tests](../lab/avidity_delivery_tests.blood) in a disposable
export. Only invented notes and supplied worker replies enter this check.
The picker uses MemFs. The VM refuses the host effects in these tests.

```sh
set -eo pipefail
tmp=$(mktemp -d)
git -C ../../blood-fibril archive 79ececa115f8541aa242e6c4590ced30f4761279 \
  workspace.blood package.lock fibril workflow cli desktop online | tar -x -C "$tmp"
cp lab/avidity_delivery_tests.blood "$tmp/fibril/"
(
  cd "$tmp"
  export BLOOD_NO_VERDICT_CACHE=1
  blood pkg fetch --frozen --offline
  blood check
  blood test -k 'picker delivery'
  blood test -k 'refused requests'
  blood test -k 'absent denominators'
  blood lint
)
```

See the [observations](../CLAIMS.md#picker-delivery--observed) for how a
post-acceptance failure differs from a refusal.
