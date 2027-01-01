# Hound

Hound helps Blood applications tag notes and search by words or meaning.
Your app decides which files a reader may open. A tag narrows the search
and grants no access. Use invented notes in a disposable folder.

## Find a passage and check its source

1. **Find the pool hours.** In the [word search example](tags/lab/README.md#search-a-tag-and-read-a-passage),
   both permitted notes mention “pool”. Only `visit.md` has the `trip` tag,
   so `#trip pool` finds “The pool opens at six.” No model is needed.
2. **Open a skipped paragraph.** The sentence needs 22 bytes. With 21
   available, Hound leaves it out. The example uses `--citations` to keep
   a reference to the exact paragraph. With fresh permission for `visit.md`,
   `local-search open` checks the whole file and shows just that paragraph.
3. **Withdraw access.** In a separate [library example](tags/tags/answers_tests.blood),
   the reader opens the skipped “bicycle shed” paragraph and can still
   preview “library desk”. After the app withdraws access, the same
   citation returns no text.
   [Check permission again](tags/docs/weftbook.md#reading-a-collection)
   before showing a saved result.

## Choose what you need

- [Tags](tags/README.md#collect-whole-passages) connects each match and omission to its source.
- [Ranking](ranking/README.md#try-lexical-search) puts passages that match more query words first.
- [Retrieval](retrieval/README.md#which-matches-were-left-out) combines word and vector ranks and reports which matches did not fit.
- [Context](ranking/README.md#collect-source-linked-passages) selects whole passages from ranked results within a text budget.
- [Embeddings](embeddings/README.md#how-callers-use-the-vectors) turns text into vectors on the local CPU so an app can compare meanings.

The [project overview](docs/blood-ecosystem.md) explains how Hound works
with Marrow and Circulation and where the earlier libraries now live.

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

For contributor guidance, see [Tags](tags/AGENTS.md),
[Ranking](ranking/AGENTS.md) or [Embeddings](embeddings/AGENTS.md).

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
