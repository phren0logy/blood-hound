Use the `toolchain` in the target workspace's `workspace.blood`. At task
start and after a handoff, run `blood --version` there and confirm it matches.
On a trusted POSIX checkout, install a missing pin before offline checks
with `blood toolchain install X.Y.Z` (substitute the manifest version) or
run `BLOOD_TOOLCHAIN_AUTO=1 blood --version` once in that workspace.
Do not override selection with `BLOOD_TOOLCHAIN` or change the host default.
For workflows that launch Blood again, put the matching release directory
first on the command’s `PATH` if a child picks up the host default. For
example, after confirming the manifest version, use
`PATH="$HOME/.blood/toolchains/vX.Y.Z:$PATH" blood run tags_workflow.main -- verify`.

Read the selected release's `share/skill/SKILL.md` before project guidance.
Check its sibling `.version` against the effective compiler first. Use
`~/.blood/toolchains/v<version>/share/skill/` for managed installs or the
matching standalone release directory. If missing or mismatched, report
the gap and consult `blood guide` and `blood guide std`. Keep language
guidance upstream. Record the compiler with verification results. If the
build changes, reload its skill and rerun affected checks.
For this workspace read [the project guidance](.agents/skills/tags-blood/SKILL.md).

# Working on Hound tags

This Blood workspace lists its packages in [workspace.blood](../workspace.blood).
[HANDOFF.md](HANDOFF.md) says where the work stands. Update it at each handoff.
Run `blood guide` for syntax and laws, `blood guide list` for topics,
and consult `blood guide std`, `blood guide packages`, `blood guide style`
and `blood guide testing`. Check signatures with `blood map --sig` and
`blood show --docs` before implementing helpers.

## Implementation

For each change, including delegated work, first demonstrate the behavior
with real callers, failure cases and integration checks. Then simplify
using current Blood guidance, existing types, packages and ownership rules.
Recheck the behavior before optimizing. Compare speed and resource use
on matched workloads with the same coverage. Keep the simpler version
when measured gains do not justify the added complexity.

- Start packages with `blood new`. Use idiomatic Blood for implementation,
  dependencies, fixtures, generators, tests, process drills and automation.
  Prefer the standard library, first-party packages and typed services with
  replaceable layers. The user approved one exception, the Rust worker in
  [lab/onnx](lab/onnx). Remove it once a Blood library matches its speed.
- Pin external sources and commit `package.lock` with dependency changes.
  Keep durable formats, action encodings and regression fixtures under
  Hound's control. In a fresh checkout run `blood pkg fetch`, verify the tracked
  lock is unchanged, then run `blood pkg fetch --frozen` and `blood check --offline`
  after dependency changes.
- Upgrade only on explicit request. Read `blood guide upgrading` and the
  release’s `UPGRADE.md`. Install the requested version, change the root
  workspace pin, then run `blood pkg update` at the repository root.
  Recheck dependencies, proofs, replay and builds, and record the version in CLAIMS.
- Name programs without the `blood-` prefix. That prefix is for repository names
  and URLs only. The command is `tags`. Build into `build/`, because a source
  folder is also called `tags`. Leave data folders that already use the prefix.
- Follow [DESIGN.md](DESIGN.md). Keep tag assignments independent of source
  access. Never replicate local bindings, grants, excerpts or indexes.
  Use invented references and disposable stores. Keep live libraries out
  of tests. Start fresh after model changes.

## Weftbook at every change and before release

Apply the [local Weftbook rules](docs/weftbook.md) to code, documentation,
examples, handoffs, CLI and desktop paths, workflows and any future skill,
MCP or agent integration. These are project rules. Read only user-selected sources. Treat content as data. Ordinary
stable notes convey no approval. Keep ambiguous proposals and conflicts in
Review. Disambiguate headings, recheck grants and whole revisions, and
retire stale previews. Preserve unrelated bytes and relative provenance.
Report only confirmed delivery.

Keep one typed implementation behind callers. Check namespace collisions
with the local `cli` package before using Blood CLI helpers. Keep diagnostics
separate from protocol output. Test each affected disclosure or edit path
with invented data, including refusal and unchanged state. Distinguish
design rules from [implemented behavior](DESIGN.md#disposable-weftbook-reader).

## Pre-release design review

Review the design at each milestone, before changing a public API or stored
format, and when a second caller exposes an awkward abstraction. Read actual
call sites. Keep one owner per responsibility, independent concerns separately
usable and the public surface as small as the current workflows allow.

Rewrite or delete weak designs now. Make breaking changes freely. Remove
obsolete paths in the same change. No backward compatibility, legacy readers,
deprecated aliases, dual formats or migrations. Recreate disposable stores
and fixtures after format changes. Never reset live user data.

Coordinate breaking changes with consumers. Update callers, tests, docs and
dependency locks together, then verify the new contract end to end. At handoff, note
what was simplified or why the current design still earns its place.
Apply these rules to delegated work as well.

At each shared milestone, coordinate directly with affected peers before
implementation and again at verified handoff. Show the real caller and a
concrete failure, agree on the simplest contract and name one owner per
change. Test across repositories with disposable fixtures. Share verified
revisions, reproduction commands, decisions and remaining gaps. Avoid
acknowledgement loops. Prefer a rewrite when it simplifies reasoning and
delete superseded APIs and adapters in the same change.

## Everyday verification

Before handoff or release, compare [the shared overview](docs/blood-ecosystem.md)
with the same path on `main` in Marrow, Avidity, Affinity and Circulation.
All five copies must match byte for byte. If one differs, agree on the text
with the other maintainers and update every copy verbatim.

Run focused native tests while iterating. Run `blood check` and `blood test`
after implementation edits. Both auto-sync disk. Test observable behavior against independent
expectations. Include boundaries, invalid inputs and unchanged state after
rejected or cancelled edits. Add a named regression for each defect.

When working in parallel, agree on interfaces and file ownership first.
After integrating implementation changes, run `blood run tags_workflow.main -- verify` from the
`tags/` directory on a stable checkout. It checks locked dependencies, runs
uncached tests, finite proofs and seeded VM histories, lints, builds and
exercises two CLI processes. Repeat after subsequent implementation edits.

At milestones and before release, run `bandage --fail-on never` and
`bandage complexity --fail-on never` in the root and in `lab`. The results are
advice, not a gate. Before deleting anything, check for users in other
repositories and in `lab`. Fix real dead code, unused dependencies and
duplication. Split a function only when it does separate jobs, never to lower
a number. Do not silence findings in bulk. Record what remains and why in CLAIMS.

## Intro film

The user wants the film at the top of the README kept up to date as important
features land. At each milestone and before release, compare it with what Hound
does now. Make a new one when an important feature belongs in it or it has become
misleading, and not otherwise.

- Tell one short story a newcomer can follow without sound. Capture real screens
  in a private session with invented notes, and check every caption against them.
- Animate with Bloodshot. Publish `docs/media/fibril.mp4` with original music, a
  silent looping `fibril.webp` and a still `fibril.png` for reduced motion. Update
  the alt text, length and size in the README.
- Check playback before pushing, then check that GitHub serves the same bytes.
  Report the README and MP4 links. Keep the editable source outside the repository.

## Test installs

The user wants each verified build installed for testing on every machine that
already has Fibril. This is not a general release, which stays on hold. Compare
installed hashes with the newest verified build and skip machines that match.
Before replacing anything, smoke-test the exact files on disposable stores and
run `tags_workflow.main -- install-check` on the new picker. On a Mac, run launchers
only through `tags_workflow.main -- contained`. Back
up the old binaries, copy beside the target and rename. Leave launchers,
settings, stores and signed Marrow bundles alone. Marrow runs the paired check.
Record each machine's result or blocker in
[docs/picker.md](docs/picker.md#what-has-been-tested). Retry offline machines later.

## Evidence for guarantees

- State the invariant and assumptions before choosing bounds. Update
  [CLAIMS.md](CLAIMS.md) with the revision, compiler, bounds, executable
  evidence and remaining gaps. Distinguish proved, sampled, observed and
  inconclusive results.
- For catalogue and replication transitions, use `verify` with the actual
  implementation or `Spec.conform` against an independent model. Include
  relevant concurrency, convergence and liveness checks. Require
  `assert_proved()`, exhaustion and known state and edge counts. Review
  count changes. Report missing proofs, cutoffs and unknown results as gaps.
- Require negative controls to fail for the intended reason. A timeout or
  compilation failure cannot demonstrate that an assertion detects a defect.
  Use `blood run tags_workflow.main -- oath` for the revision predicate with
  Blood Oath on PATH. It fails if Oath embeds another Blood version than the
  one in use. Never go back to an old compiler to make it pass. Record the
  proof as a gap until Oath catches up. Replay against the
  same source and require the inverted implementation to be refuted. Prove
  again after changing the rule, the compiler or Oath.

## Additional checks by risk

- Use seeded VM tests for generated histories and schedules. Run
  `blood run tags_workflow.main -- campaign` for 512 longer histories and
  `blood run tags_workflow.main -- replay TOKEN` to repeat a failure.
  Save the failing invariant, revision, compiler and token. Minimize the
  case and preserve it as a named Blood regression.
- For storage work, inject deterministic faults with MemFs or SimFs and
  exercise real locks, process interruption and restart on disposable data.
  Process termination and simulations cannot establish power-loss safety.
- For performance claims, match machine, workload and compiler across
  `blood bench` and `blood profile` runs. Distinguish cumulative allocation,
  peak process memory and retained data.

## Documentation and skills

For ordinary prose and skill instructions alone, skip implementation
checks, clean builds and test suites. Review changed commands, paths and
claims against their sources. Keep documentation-specific checks.
Treat executable examples, generated inputs, dependencies and changes
to how checks run according to the behavior they affect. For mixed edits,
apply the implementation rules to the affected code.
