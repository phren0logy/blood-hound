# Hound

Hound brings tagging, word search and search by meaning together for Blood applications.

For example, a notes app can use a tag to narrow a search to a trip, find
notes that mention “swim” and also surface “The pool opens at six.” The
app decides which passages the reader may see and links each result back
to its source. A tag alone never grants access.

[Search a tag and read a passage](tags/lab/README.md#search-a-tag-and-read-a-passage)
with its filename and byte range. Use `local-search words` without a model
or `local-search answers` to include matches by meaning with a cached model.

Hound brings together three earlier libraries. Affinity is now [Embeddings](embeddings/), Avidity is [Ranking](ranking/), and Fibril is [Tags](tags/). The earlier repositories preserve their history and pinned revisions. Start new work here.

## Choose what you need

- [Tags](tags/) groups references to files, drafts and web addresses without moving them.
- [Ranking](ranking/) puts passages that match more of the query words first. Word search needs no model.
- [Retrieval](retrieval/) combines word and vector ranks over permitted passages and returns whole passages within a byte budget.
- [Context](ranking/context/lib.blood) selects whole passages from ranked results within a text budget. Your app supplies the passages the reader may still access.
- [Embeddings](embeddings/) turns text into vectors on the local CPU so an app can compare meanings. Model files are optional for the rest of Hound.

## Build and try word search

One [workspace](workspace.blood) pins Blood 0.0.29 and one [lock](package.lock)
records external dependencies. From the repository root, with Blood and
Clang installed, run these commands. The first fetch needs a populated
package cache or access to the pinned sources. It downloads no model.

```sh
blood --version &&
blood pkg fetch &&
blood pkg fetch --frozen &&
blood check --offline &&
mkdir -p build &&
blood build cli.main --offline --opt 1 -o build/tags &&
printf 'kitchen\nquit\n' | ./build/tags
```

The invented kitchen example shows four tagged references and one
permitted passage about moving the sink. When access is revoked during
a search, the late result is discarded and its preview is unavailable.
The four references stay tagged. See the [caller test](tags/tags/search_tests.blood).

[Tags](tags/tags/package.blood) and the [online worker](tags/online/package.blood)
use the local ranking library. Ranking, retrieval and context have no host permissions.
Only the optional [CPU worker](tags/lab/worker/package.blood) and
[joint experiment](ranking/lab/interop/joint/package.blood) need both
ranking and embeddings. The online worker needs explicit configuration.

## Verify one component

Run each command from the repository root. The subshell keeps the workflow’s
relative paths inside its component. Each workflow checks its own directory.
Use `blood test .` from a component directory for just its tests. An unscoped
`blood test` selects the whole workspace.

```sh
export PATH="$HOME/.blood/toolchains/v0.0.29:$PATH"
blood test retrieval/lib_tests.blood --engine native
(cd ranking && blood run ranking_workflow.main -- verify)
(cd embeddings && blood run embeddings_workflow.main -- verify)
(cd tags && blood run tags_workflow.main -- verify)
```

Hound is available under the [MIT license](LICENSE). The components retain their original notices, including the [Unicode data license](embeddings/embeddings/unicode9.LICENSE.txt).
