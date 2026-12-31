# Hound ranking design

**Status** · Lexical retrieval, signed MaxSim and candidate reranking run independently
of Fibril and Affinity. See [evidence and open questions](CLAIMS.md).

## Inference and reranking

| Owner | Responsibility |
| --- | --- |
| Fibril | Authorize passages, retain source identities, recheck access and freshness, paginate and present results. |
| Ranking | Retrieve lexical matches, select candidates within the authorized set, compute similarity and MaxSim, rerank, break ties and evaluate relevance. |
| Affinity | Validate and load models, tokenize inputs, run inference, produce embeddings and validate numerical accuracy. Any hardware acceleration belongs here. |

For example, Fibril can supply 25 authorized passages and display five.
The library orders the candidates before applying the display limit. It can
score token vectors from Affinity or another compatible producer. Lexical
search works without a model or an Affinity dependency.

Affinity’s [MiniLM cross-encoder](https://github.com/phren0logy/blood-affinity/blob/940f96bb1fadf0c79fe906c9f10c094bc8b49812/lab/PAIR.md)
returns a raw score and a passage clipping flag for one supported ASCII
query–passage pair. Keep scoring failures distinct from zero scores.
The ranking package has no MiniLM ranking path. Compare it with MaxSim on the same
candidate pool before choosing a ranking policy. Fibril’s [combined
search](https://github.com/phren0logy/blood-fibril/blob/cc1ebce6c465bec93e65bf74725bf502f7d2117b/fibril/semantic.blood)
adds ranks from two complete lists in the picker. Equal scores share
a rank within each list. The ranking package does not
combine model scores.

## One call from the picker

A user asks Fibril who pays to move the sink. Fibril selects current passages
that the user may read, applies the chosen tag filter and assigns temporary
IDs. The library scores the supplied text. Fibril checks the results against the
current request and resolves each ID back to the original section.

The caller might supply only a passage about tile. In that case a query for
`sink` must return an empty list even if an earlier request contained the
answer. Each call starts with exactly the evidence it receives.

## Lexical v1 contract

Follow the [Fibril acceptance examples](https://github.com/phren0logy/blood-fibril/blob/4961d81/DESIGN.md#shared-acceptance-examples).
The exported call borrows its inputs and returns owned hits.

```blood
pub fn lexical(query: str, limit: u64, passages: [Passage]) -> Vec<Hit> fails { InputError }
```

The three errors are ZeroLimit, EmptyId and DuplicateId. The sole reason is Reason.Lexical.

| Value | Meaning |
| --- | --- |
| Passage | Nonempty opaque string ID unique within this call and borrowed text |
| Request | Query string, positive result limit and borrowed passages |
| Hit | Owned passage ID, positive score and typed match reason, initially lexical |
| Outcome | Ordered vector of hits or an explicit typed input error |

Validate the request before scoring. Reject zero limits and empty or duplicate
IDs, including duplicates beyond the requested result count. Never return a
partial answer for invalid input. Valid empty collections, queries with no
searchable terms and passages with no matches produce no hits. A limit larger
than the collection is safe. Allocate in proportion to actual data.

Return each matching ID at most once. Sort by descending score and break ties
by ascending bytewise ID order. Apply the limit last. IDs are opaque, so
`p10` precedes `p2` on a tie. Scores only compare passages in one request.
Return no text, paths, credentials or queries in hits, errors or logs.

### Responsibilities at the call site

- **Fibril before the call** resolves identities, selects authorized sources,
  checks lifecycle, intersects tag membership, splits text into passages and
  keeps a request-local mapping to source revisions and precise locations.
- **The ranking package** accepts only values. Keep the ranking path free of filesystem,
  network, process, clock and environment capabilities. Retain no references
  across calls. The workflow package alone runs compiler commands.
- **Fibril after the call** rejects stale or malformed responses and rechecks
  access before display and disclosure. It owns cancellation, previews,
  attribution and tag edits. Search failure leaves the tag catalogue usable.

If permissions change while scoring, the caller discards the old result.
The ranking package cannot infer revocation from an ID. Reusing an ID on the next call
must be safe.

## First lexical baseline

Start with a full scan. Apply the same word boundaries to query and passage
text and apply Unicode simple case folding to both. Compare
complete terms so that `sink` misses `sinking`. Score one point per **distinct**
query term present in a passage. Ignore repeated words on either side. Omit
zero scores. A lexical reason means at least one term matched.

For the query `move the sink`, “The contractor pays to move the sink.” scores
three and “Sink, sink!” scores one. This deliberately simple rule can overvalue
common words. Save counterexamples for evaluation before changing the scorer.

### Word boundaries

Fold a temporary copy before splitting. ASCII uses lowercase, and
`std.text.fold_char` maps each non-ASCII scalar to one scalar under
Unicode simple folding (C and S). For example Σ, σ and ς count as one
term. The rule is locale independent. İ and ı remain distinct from i,
and ß matches ẞ but does not expand to ss. No accents are removed.
Composed é and e followed by a combining acute accent remain distinct.
The folded text may have a different byte length. Scanner offsets stay
inside that copy. Callers keep the original text, byte ranges and IDs.

Split at bytes 9–13, space and printable ASCII punctuation. For non-ASCII
scalars, split at Unicode whitespace (`std.text.is_whitespace`), guillemets
(U+00AB and U+00BB), U+2010–U+2029 and U+202F–U+205E, inclusive.
Thus `gardener’s` and `gardener's` both contribute `gardener` and `s`.
The scanner consumes a whole separator before returning its byte cursor.
It leaves the original text and source offsets unchanged.

Keep all other scalars, including combining marks, emoji joiners and the
invisible direction controls U+202A–U+202E. A word containing such a
control can still miss its plain spelling. This limited rule does not
attempt general Unicode word segmentation.

## Acceptance tests

Keep literal fixtures in this repository so either project can advance
independently. The first three cases also appear in Fibril's design.

| Query and limit | Passages in input order | Expected hits in order |
| --- | --- | --- |
| `sink`, 2 | p1 “sink”, p2 “tile” | p1 with score 1 and lexical reason |
| `sink`, 1 | p3 “sink”, p1 “sink” | p1 with score 1 |
| `sink`, 2 | p2 “tile” alone after filtering | Empty |
| `SINK sink`, 3 | p1 “sink!”, p2 “sinking”, p3 “sink sink” | p1 then p3, both 1 |
| `move sink`, 2 | p1 “sink”, p3 “move sink”, p2 “move” | p3 with 2, then p1 with 1 |
| `sink`, 1 | p1 “sink”, p1 “tile” | Duplicate ID error |

Test an empty query, punctuation only, non-ASCII terms, zero limit, empty ID
and a second call with the same ID and different text. Use hand-written
expected results. Fibril tests invalid returned IDs and delayed revocation
with a scripted ranker. Those faults require caller state.

Explore small collections with Blood's verify package. Check that permutations
preserve results, smaller limits give prefixes, unrelated passages never
appear and every hit belongs to the input. Record the exact bounds. Use
Blood Oath for supported pure contracts with proof replay and a deliberately
broken control. Use Coag for longer input campaigns when compatible with the
pinned Blood release. Keep minimized regressions runnable with ordinary Blood tests.

## What the earlier designs teach us

The direct predecessor at the call boundary was Fibril's local scripted
ranker over `d6b0216` (uncommitted `fibril/ranker.blood`, SHA-256
`1da99918f9a92737ddcb3a385c4ff9ea2bf086bacf2fcdf24900765a1c59cef5`).
It recognized a few literal kitchen inputs, returning unavailable for other
nonempty collections. Its companion `search_tests.blood` (SHA-256
`cbfde3976fcee0efec930af6a2a358eba6682ab7d55e76146141db087eb590f4`)
injects out-of-scope and malformed replies. Keep that fault injection in
Fibril. Replace fixture dispatch with one typed Blood scan for arbitrary
eligible text. The six-order test checks every limit prefix against literal
answers, including a tie that crosses the cutoff. This costs a scan, a request-local
query map and sorting all matches even for limit one.

Heddly is a comparison for discovery. At
[cf0a182](https://github.com/phren0logy/heddly/tree/cf0a18234c72e40829770033c46b265235dfc3d3),
[Library.suggest](https://github.com/phren0logy/heddly/blob/cf0a18234c72e40829770033c46b265235dfc3d3/src/store.rs)
uses literal normalized prefixes, exactness and assignment counts.
[API tests](https://github.com/phren0logy/heddly/blob/cf0a18234c72e40829770033c46b265235dfc3d3/tests/api.rs)
exercise Unicode equivalence and wildcard literals. The
[picker](https://github.com/phren0logy/heddly/blob/cf0a18234c72e40829770033c46b265235dfc3d3/src/search.rs)
also considers fuzzy labels, aliases and recency. Keep model-free lookup
available. Leave tag completion to the catalogue. The ranking package can only score
passage text, so a tag-like ID cannot create a match. The tradeoff is no
typo tolerance, Unicode normalization or locale-specific casing.
See [word boundaries](#word-boundaries) for the separator set.

Fibril keeps requests, mappings, vectors and results out of replication.
A relevant catalogue, scope, text or grant change during replay invalidates
outstanding results and previews. Recompute from fresh authorized inputs.
An exact duplicate operation that leaves state unchanged needs no invalidation.

## Signed MaxSim v1

[ColBERT (2020), arXiv revision 2, equation 1](https://arxiv.org/pdf/2004.12832v2)
is the mathematical reference. Keep the asymmetric sum of best similarities.
Omit model execution, indexing and approximation. For each query row, scan
all document rows and add the largest dot product, even when negative.
Rows may win repeatedly. Widen f32 components before multiplying and sum
left to right in f64. The exhaustive scan costs query rows × document rows
× width and stores no similarity matrix. Scores remain separate from lexical hits.

`maxsim(query: TokenView, document: TokenView) -> f64 fails { VectorError }`
borrows two inputs. Affinity supplies checked matrices and metadata. The ranking package
validates its independent inputs before scoring.

- Require Query then Document, positive u64 rows and width, exactly rows ×
  width finite f32 components in row-major order. Each squared row norm
  must differ from one by at most 0.00001 using the same f64 accumulation.
  Never rescale accepted rows.
- Retain one strictly increasing u64 position per row. Count from zero in
  the role-formatted sequence before filtering, including prefixes and
  special tokens and excluding padding. Gaps and explicit truncation are valid.
- Each side supplies a nonempty model_revision for provenance. Equal nonempty
  space_id and equal width are required. The producer binds both revisions,
  tokenizer, preprocessing, projection and normalization into that ID.
  The ranking package cannot authenticate this assertion. Discard results on space changes.
  Fail with a typed error and no partial score or input logging.

For `axes-v1`, both revisions are `toy-1`, width 2 and truncated false.
Query positions [1,3] carry flat values [1,0,0,1].

| Document positions | Flat values | Per-query maxima | Sum |
| --- | --- | --- | --- |
| [2,5] | [1,0,0,1] | 1, 1 | 2 |
| [2] | [1,0] | 1, 0 | 1 |
| [2] | [-1,0] | -1, 0 | -1 |

## Next measurements

Pin a reachable tested revision in Fibril and repeat scoped retrieval and
revocation. Before tuning, freeze judged questions and source IDs. Measure
top-five source recall, cold and warm latency, peak memory and corpus size.
The proposed semantic adoption gate is a ten percentage point recall gain on
at least 50 held-out paraphrases with no additional disclosure or lifecycle
errors. Compare exact scans first. Keep model weights out of verification.

For a future comparison, freeze the eligible notes and questions before
ranking. Compare each answerable question's displayed top five under lexical
search and a full MaxSim scan of that same scope. Count both hits, gains,
losses and both misses. The recall change in percentage points is
`100 × (gains − losses) / answerable questions`. At 50 questions that
requires at least five more gains than losses. Report target ties across
fifth place on both sides. A rerank of five existing hits alone cannot
increase top-five recall. Keep that movement analysis separate.

For a picker study, record all requests and refusals before grading. Report
delivered recall over all answerable requests, counting refused requests
as undelivered, and paired recall on accepted scopes separately. Break out
unanswered controls and refusal reasons. A lab ranking cannot determine
eligibility, grant status or delivery. The [delivery report](CLAIMS.md#refused-and-accepted-requests--observed)
uses caller observations separately from the [eight-note ranking check](CLAIMS.md#paired-top-five-and-source-freeze--observed).

## Fresh eight-note comparison protocol

Freeze one eligible tag containing eight short, single-passage invented
notes in source order, 50 distinct answerable paraphrases with one target
each and 10 unanswered controls. Keep all material under independent custody.
Use Fibril 79ececa framing. Remove the tag and trim the query. Count its
UTF-8 bytes plus LF, then each of p1 through p8, a space, the single-line
body and LF. The limit is 4,096 bytes per complete request. Bind the exact
tag, grant map and revisions separately from the [source header](lab/interop/joint/archive.blood),
which binds ordered IDs and bodies and sorted question ID and text pairs.
Freeze the judgments independently before any ranking. The ranking process
receives no labels. Require separate user authorization before inference.

This protocol refers to the [original lab lock](https://github.com/phren0logy/blood-avidity/blob/6341a31cef4ffea112c9e2b3b828f7984a93da6f/lab/interop/package.lock)
with Avidity 425325b and Affinity 7dcfbbc. The
[current lab](lab/interop/joint/package.blood) uses local packages.
Use the same 0.6B CPU settings and role checks as the
[first trial](CLAIMS.md#first-model-trial), and fresh vectors. Reject
unsupported or truncated inputs, invalid scores, incomplete or changed
scopes and failed runs as a whole. No substitutions, retries or tuning.
Freeze the full label-free archive before independent verification and
grading. Do not inspect author records or publish individual results.

The primary measure is the paired change in displayed top-five recall
across the 50 answers, lexical versus full MaxSim on identical notes.
Require at least five more gains than losses for the numerical criterion.
Report both hits, both misses, target ties spanning fifth, unique and
displayed firsts, and lexical-shortlist movement separately. Break out
offers on the ten controls. Use ascending bytewise IDs for exact ties.
No threshold or abstention rule is inferred. Report caller delivery only
with separately observed outcomes. The numerical result alone cannot meet
the disclosure and lifecycle requirements for adoption.

## Borrowed producer inputs

The optional [joint adapter](lab/interop/joint/axes.blood) takes views of Affinity's
matrix values, retained positions and identity strings. It translates the
role enum and copies scalar metadata. Both embeddings stay live through
`maxsim`. Validation still runs on each pair because callers can
also build views independently. See [the budget experiment](CLAIMS.md).

### Pre-release review

The joint adapter is the only consumer of Affinity embeddings here. It can
lend all variable-length data. Only negative tests need to own and mutate
raw values, so that storage lives in a private test fixture. One public
`maxsim` accepts two TokenView values. This removes the redundant owned
input and second entry point. The laboratory caller changed with the scorer.
Ordinary Fibril search remains lexical. The
[optional worker](CLAIMS.md#scoped-consumer-exercise--consumer-reported)
scores all eligible passages under the selected tag. Its pool can include
passages with no lexical overlap.

## Judged pilot

[Ten garden questions](ranking/garden_tests.blood) each have one relevant
source and one passage per source. Their author did not see the results.
[The regression](ranking/recall_tests.blood) records the original ranks
before tuning. For example, a question about warming the glasshouse misses
the greenhouse heater passage at five. The only shared term is “the”.
The answer to the soil delivery question ranks fourth even though its only
match is also “the”. Bytewise ID order decides that tie. Treat this pilot
as development data. Reserve separate unseen judgments for the adoption gate.

## Frequency filter review

Keep lexical v1 unchanged. The [test-only comparison](lab/policies/comparison_tests.blood)
drops a term when at least half of the currently authorized passages contain
it. We chose the threshold before reading the independent [ferry judgments](ranking/ferry_tests.blood).
Repeated occurrences count once per passage. The experiment then calls the
same lexical function on the reduced query. There is no saved index, extra
input or use of the relevance labels during selection.

### What the garden ranks hide

| Question and relevant source | Shared whole terms | v1 result |
| --- | --- | --- |
| Q01 toolshed key P10 | is, the | Other passages win on overlap and ID |
| Q02 donation P06 | none | Extra vegetables misses surplus produce |
| Q04 heating P07 | the | Glasshouse misses greenhouse |
| Q05 delivery P04 | the | Fourth by ID alone among tied hits |
| Q08 borrowing P02 | the | Other passages match more words |
| Q09 seedlings P08 | none | Young plants misses seedlings |

These are the five misses plus the accidental fourth-place hit. Q03, Q06
and Q10 also reach the top five on function words alone. Only Q07 shares a
topic term, water. The filter removes “the” but retains rare function words
such as “should”. Every passage may be relevant in a narrow scope. A term
in one of two passages already reaches the threshold, so both one- and
two-passage requests lose every match. That includes the exact word beacon
while F03 is still authorized. When F03 is excluded, empty is correct.

### Decision on abstention

Neither method returned empty on any unanswered ferry control. A question
about passenger capacity even names the vessel, so word overlap can retrieve
a related source without evidence for the answer. Suppressing function-word
matches would remove misleading hits but also lose correctly labeled sources.
A hit warrants a passage preview after access checks. It cannot certify an
answer. Keep this comparison out of the public API and use independent
judgments to evaluate any future abstention rule.

## Soft weighting and abstention review

The [experiment](lab/policies/weight_tests.blood) fixes two decisions separately.
For N authorized passages, give each distinct matching query term weight
N − df + 1, where df counts authorized passages containing the term.
A ubiquitous match retains one point. Use the v1 bytewise ID tie order.
For each method independently, take its top candidate and optionally suppress
it if fewer than two distinct query terms matched. Never promote a runner-up.
The gate sees the original overlap count, never the weighted score.

We chose both rules before seeing the independent [museum questions](ranking/museum_tests.blood).
The tested v1 call supplies every matching candidate. Only the experiment
reranks them. The two frequency experiments share one request-local counting
helper. Production callers still use v1 and no new parameter, dependency or
store is needed. A hand-computed control makes the rare term win 5 to 4.
Restricting the same request to two passages reverses that decision to 2
versus 4. Nothing outside the current scope contributes to either score.

Keep both rules experimental. The frequency rule adds work without improving
first-hit relevance in these samples. The gate occasionally suppresses an
irrelevant source on an answerable question, but does not detect the missing
facts in the unanswered controls. For example, the helmet passage identifies
a diver without giving the museum's purchase price. A single distinct query
term can never satisfy the gate, even repeated or matched exactly. This loss
is independent of collection size. See [measured outcomes](CLAIMS.md#soft-weighting-and-abstention--observed).

## Optional integration review

The adapter shares the [root workspace](../workspace.blood). It calls
local embeddings for Unicode 9 NFC, tokenization, retained positions and
projection, then passes borrowed embeddings to the public scorer.
The optional executable provides `std.tasks.PoolTasks`. Its manifest
declares `.Scheduler` and grants that capability to embeddings.
Neither the lexical library nor the ranking API needs a scheduler.
Both roles use the same new space. Recompute old vectors without
retagging them.

## Lexical scaling review

The [profile](CLAIMS.md#lexical-scaling--observed) traced most allocated
bytes to growing hash tables. The old scan built a distinct set for every
passage. The ranker only needs membership for the words in this query.
Index the distinct folded query words once, then look up borrowed words
from one folded passage at a time. Each query slot starts at zero and
records the one-based passage number of its last match. It contributes one
point the first time it appears in this passage. Stop scanning a passage
when all query words have matched. The slot table dies with the request.
ID validation still precedes scoring, and sorting and truncation are unchanged.

The [scale fixture](lab/scaling.blood) checks an entire top five after an
authorized scope shift. The [library regressions](ranking/lexical_tests.blood)
exercise partial matches, an intervening miss, repeated words, non-ASCII
text and a 130-term query. No scoring policy or new public type is needed.
Fibril owns removing its local passage and hit copies. Its scope checks
and scripted invalid-response tests remain caller responsibilities.

## Kitchen retrieval review

The [five-note corpus](ranking/kitchen_tests.blood) asks which cabinet quote
was accepted. The cancelled K1 and accepted K2 both match “cabinet quote”.
The verb “accept” misses “accepted”. K1 sorts first even with reversed input.
A single K1 result at limit one looks identical with or without K2 in scope.
A caller that needs to detect a cutoff tie can request one extra authorized
candidate and compare adjacent scores before presentation. Fibril owns
scope, display limits and validation. The scorer has no lifecycle policy.

The [supplied status rows](ranking/maxsim_tests.blood) deliberately encode the
answer. They show what MaxSim does when evidence survives or is clipped.
They do not measure an encoder. The independently authored repair questions
remain outside development runs.

## Festival baseline and one query filter

The original 50 festival questions are now development data. [Frozen outputs](lab/festival.txt)
were captured before inspecting individual judgments. Each of the 25 source
IDs represents one passage. [Per-question grades](lab/festival.csv) record
the labeled source rank (zero for no overlap), the ID-ordered first result,
its score, the number sharing that score, whether ranks five and six tie,
and the total hit count.

The first experiment changes only the query. [A fixed English list](lab/policies/function_words_tests.blood)
removes common function words, with no fallback. The [result](lab/festival-filter.csv)
loses too much evidence to adopt. Q46 asks about a daily charge for secure
storage. Seven passages tie at score two. The lockers passage ranks sixth.
Filtering leaves zero hits. Q35 asks about limited mobility. The wheelchair
passage has no exact overlap. Filtering replaces the radio passage with the
campervan passage and still misses the answer. Q17 puts the correct cargo
passage second among three leaders before filtering and drops it afterwards.

Fibril owns disclosing ties and showing additional eligible results. A tie
notice cannot recover a passage with zero overlap. A unique first hit also
does not establish that a passage answers the question. No change to v1.
Keep the separate repair trial out of policy selection.

## Frequency weighting on the festival questions

The [test-only reranker](lab/policies/weight_tests.blood) now orders every v1
candidate so the same rule can be evaluated at one and five. It uses the
existing request-local frequency counter and v1 tie order. The earlier
two-match gate still uses the distinct match count. The festival experiment
applies no gate or word removal.

Keep v1 in production. On this development set weighting helps a reader
reviewing five results, but it also turns many ties into wrong outright
leaders. Q46 moves the lockers note from sixth to seventh. Q35 still has
no lexical overlap with the accessible transport note. A greater numerical
gap is insufficient evidence that a passage contains an answer. Fibril
reports that its cbeadd4 picker can expand the v1 tie through seventh place.

## Reorder only tied alternatives

Before running the [lab comparison](lab/festival-alternatives.csv) we fixed
the following rule. Rank every authorized match with v1 and keep the first
hit in place. Within each remaining equal-score group, sort by descending
sum of N − df + 1 over distinct matching terms, then ascending bytewise ID.
Keep the original lexical scores. Apply the display limit last, after
ordering the entire group, including candidates beyond the cutoff.

The two frequency experiments share the same [score calculation](lab/policies/weight_tests.blood).
Only their use of that score differs. The [checks](lab/policies/alternatives_tests.blood)
require an identical winner, the same ID-to-score mapping and the same
lexical score at every rank. This preserves every visible tie. It cannot
fix an incorrect first choice or make a false offer disappear.

Keep the experiment out of production. [Fibril's response validator](https://github.com/phren0logy/blood-fibril/blob/cbeadd4e3f215484e74b55b1a596ae0866210d2c/fibril/search.blood)
requires ascending IDs within lexical ties. A tied order such as a, c, d,
b, e would be rejected. Adopting a different order would require a joint
contract and validation review. The six newly retrieved sources were all
already reachable by expanding a cutoff tie in v1.

## What expansion can recover

The [expansion replay](lab/policies/expansion.blood) models Fibril c571cf3 with an
unchanged authorized scope. Each source supplies one passage in fixture
order. Fibril assigns p1 through p25, displays ten matches, hides the
eleventh for its notice and adds ten to the limit on each more request.
This revision redraws earlier results. The model stops when the labeled
source appears or no candidates remain. It measures the rows exposed,
not what someone actually reads. Fibril owns the display and revalidation.

The [ID sensitivity check](lab/rotations.csv) keeps all text, judgments and
source order fixed. It changes only which local ID denotes each passage.
Bytewise sorting makes p10 precede p2. This changes strict recall without
changing the evidence available. Compare strict results alongside coverage
after including the entire cutoff tie. Keep v1 and avoid inferring relevance
from order among equal scores.

## Supported opt-in reranking

Call `lexical` on the authorized scope with a pool limit wider than the
display limit, or supply a different bounded authorized pool. The caller
keeps the mapping from opaque IDs to checked embeddings alive. Pass a
borrowed query, a positive final limit and a slice of Candidate values to
[rerank](ranking/maxsim.blood). Each candidate borrows its ID and document
TokenView. The ranking package checks query validity even for an empty pool, rejects
empty or duplicate IDs and checks every document before computing any
scores. Failures use the existing InputError and VectorError types.

Validation runs once per input. Both public scoring paths share one private
MaxSim implementation. The pair API remains useful for a single comparison.
Reranking returns owned MaxSimHit values ordered by descending signed f64,
then ascending bytewise ID. Its result type identifies the method. Zero and
negative scores are eligible. Apply the final limit after ordering. No score
threshold, cross-request cache, lexical mixture or encoder is implied.

For C candidates with D total retained document rows, Q query rows and
width W, scoring evaluates Q × D × W component products, followed by sorting
C hits. The final limit alone cannot bound this work. Callers bound the pool
and dimensions before scoring. Fibril must validate signed results separately
from positive lexical scores, recheck access and invalidate stale pages.

## First independently judged model trial

Require an independent upstream comparison on the agreed input pair.
This limited check cannot establish parity across the evaluation inputs.
Before scoring, jointly freeze the two code revisions, compiler, runtime,
asset identities, role settings, supported text and truncation rules.
Require every input to be supported. Stop on unsupported text or invalid
vectors and report the gap without dropping cases.

Use the 12 independently labeled questions and six unanswered controls
from the [repair fixture](CLAIMS.md#first-model-trial). Preserve
IDs, source order and content. Affinity produces query and document rows.
The lab runs lexical v1 once per query and compares two fixed pools with
the same query and document vectors.

* Take up to five positive lexical hits, breaking ties by ascending ID.
  Record any tie crossing the cutoff. Compare lexical order to signed
  MaxSim order on exactly those IDs.
* Score all 12 eligible sources with MaxSim. This measures ordering with
  full coverage. Do not credit additions to the pool as ordering gains.

Reject any truncated query or document, unsupported input, missing row,
invalid ranking or execution failure. Abort the whole trial without
publishing partial metrics. Require all 12 documents, 12 answerable
questions with one eligible target ID each and six controls with no target.
Freeze complete rankings before joining judgments. Count questions once,
including repeated targets. Keep controls out of answerable denominators.

The [lab evaluator](lab/interop/joint/trial.blood) consumes trusted
complete results from both scorers. MaxSim scores each document independently
of its neighbors. Restricting the full order to the lexical pool therefore
gives the same order as a second scoring pass with those IDs. Compare
displayed ranks only between those identical pools. Moving to a smaller
rank is a promotion, a larger one a demotion. Count unchanged ranks and
absent targets separately. Full-pool results are descriptive only.

* Use exact score equality and ascending bytewise IDs within ties. Report
  the displayed one-based rank and the first and last rank in its score
  group. An absent target misses with no rank or movement. A tie spans the
  cutoff when scores at five and six match. Record whether the target was
  admitted or excluded by ID within that group before truncating.
* Report inclusion, displayed first, unique first, target sharing the
  lead and strict top five out of 12. Shared lead includes a tied target
  displayed first. Report displayed first among included targets as well.
  A zero denominator is undefined. In the small pool top five equals
  inclusion. Separate empty, singleton and competitive pools and identify
  automatic singleton wins.
* For controls report nonempty queries out of six regardless of sign,
  total offered rows before display limits, leading scores and leader
  counts. An empty pool has no leading score. No abstention threshold or
  quality claim follows from offers. Keep these observations separate from
  the festival experiments and do not tune on this run.

## Evaluation milestones and decision criteria

1. **Keep judgments out of ranking.** The [lab caller](lab/interop/joint/main.blood)
   passes only text, passages and embeddings to the ranker. It retains owned
   IDs and scores for all queries, renders the complete ungraded order, then
   joins targets by stable question ID. The [replay](lab/interop/joint/archive.blood)
   consumes each key once, regardless of block or judgment order. A missing
   judgment is an error. An explicit `.None` denotes a control.
   Changing judgments must leave the archive byte-identical. Failures return
   no partial grades. The development CLI loads a separate judgment file
   only after matching the full order digest. The ranker sees no labels.
   The repair trial requires separately held judgments and a frozen manifest.
   The [grader](lab/interop/joint/freeze.blood) binds the exact ranking bytes
   and the exact LF-terminated judgment lines (`ID target` or `ID -`) to
   separate trusted SHA-256 values. Freeze the key before ranking and the
   complete orders before disclosing the key. Keep both pins under independent
   custody. The custodian keeps the evaluation key and its digest private
   until orders are frozen. An early digest could confirm guesses about
   the labels. The public development key is separate.
   Bind the exact ordered notes, unique question IDs and text, answer count
   and control count independently of the orders. Require known targets.
   Development has twelve notes and three answers. The completed repair
   trial had twelve notes, twelve answers and six controls. Only development
   grading has a public CLI entry point. The custodian verifies
   the complete ranking archive independently before grading it.
   The development archive checks a required source digest before replay.
   It frames each ID and text as decimal UTF-8 byte length, colon and bytes.
   After `notes N` and LF come N pairs in source order, then `questions M`
   and LF followed by M pairs sorted by their framed bytes. SHA-256 covers
   that sequence. Each invented passage is a complete note. A real caller
   must additionally bind the whole source revision, selected range and
   authorization scope and recheck them before disclosing results.
2. **Check one upstream example.** Affinity owns the independent
   upstream runtime comparison for query `a!` and document `a!1`. Record
   runtime and backend provenance, token IDs, masks, retained positions,
   F32 checkpoints after layers 1, 2, 6 and 12, and final rows. Confirm
   tokenizer and model revisions together. The [one-pair check](CLAIMS.md#independent-final-row-scoring--observed)
   covers only those inputs and that backend. Freeze the pair of code revisions
   and archive label-free rankings before grading the repair reserve.
3. **Decide whether optional reranking helps.** Compare the same authorized
   pools under the protocol above. Fibril owns the request, cancellation,
   authorization rechecks and time to visible results. Measure cold load,
   document encoding and refresh, warm query encoding and ranking separately.
   Report peak process memory separately from retained vectors. Keep the
   lexical path independently usable when a model fails or takes too long.
4. **Defer mixed model sizes.** A 9B document encoder with a 0.6B query
   encoder would shift cost to document creation and refresh. Matching
   widths alone cannot establish a compatible space. Require independent
   evidence for the exact encoder pair before any comparison. Adoption
   would require repeatable improvement in paired ordering on independent
   judgments over the 0.6B pair with the same candidates, acceptable rebuild
   and memory costs, and no widening of access or interaction slowdown.
   No larger model is needed for the current trial.
