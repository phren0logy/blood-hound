At task start, after handoff and when switching workspaces, run
`blood --version` in the target workspace. The repository root’s `workspace.blood`
pin is authoritative. Stop on a mismatch. Never override the compiler
or change the host default. On a trusted POSIX checkout, if the pinned
release is missing, run `blood toolchain install 0.0.29` or use
`BLOOD_TOOLCHAIN_AUTO=1 blood --version` once before offline checks.
Confirm the version again without overrides.
Read the matching release’s `share/skill/SKILL.md` first.
For managed installs use `~/.blood/toolchains/v<version>/share/skill/`.
For standalone installs use the release directory. Check the skill's
`.version` before relying on it, including under `~/.blood/default`.
If missing or mismatched, report the gap and consult the active compiler's
`blood guide` and `blood guide std`. Keep only project guidance here.

Record the effective compiler with verification results. One coordinator
per host handles upgrades. Parallel agents leave the default alone.
If the build changes during a task, reload its skill and repeat affected
checks before handing off. Never copy release files into a project skill.
For this workspace read [the project guidance](.agents/skills/ranking-blood/SKILL.md).

Hound shares one workspace. Run this component’s workflow here.
Run `blood guide` for syntax/laws, `blood guide std` for typed stdlib signatures, and `blood guide list` for all topics.
Run `blood check` and `blood test` after implementation edits (both auto-sync disk).

## Ranking workflow

For every implementation change, including delegated work, establish behavior first with
real callers, failure cases and integration checks. Then simplify using the
current Blood guidance, existing types, packages and ownership boundaries.
Reverify behavior before optimizing. Compare speed and resource use on
matched workloads with unchanged coverage. Keep the simpler design when
measured gains do not justify the complexity.

Read the [design handoff](DESIGN.md). Keep ranking independent of the filesystem,
network, application state and grants. Use invented passages and independent
expected results. Start fresh after model changes. Avoid migrations and
compatibility shims.

Run [the pinned verification workflow](README.md#verification) from `ranking/` before
finishing implementation work. It checks the ranking component and its interop lab, runs uncached tests and lints the code.
It checks the worker recording and compares seven festival reports in a
disposable package. This workspace ships a library. Add build steps for any future binaries.

Change pins only for an explicitly requested upgrade. One coordinator
reviews `blood guide upgrading`, installs the selected release without
changing the default, updates workspace pins and reviews lock changes.
Reload the matching skill and rerun verification in each workspace.
Keep proof evidence and record incompatible Oath checks as gaps.
The interop lab uses the same root lock.

## README tour

At significant feature milestones and before release, compare the
[intro video](README.md) with the shipped workflow. Update it when a key
capability deserves showing or the story could mislead a newcomer. Skip
rendering when the current tour still fits.

Keep one short story in Bloodshot. Verify the invented example against
the ranking package and keep editable sources private. Check that the GIF
and WebP loop, the text is legible, and the still image and alt text describe
the result accurately. Check that the MP4 plays silently.
Commit and push refreshed media
promptly, compare GitHub downloads with the local files byte for byte,
and share links to both the README and the MP4.

## Weftbook boundary

Apply the [local Weftbook guidance](docs/weftbook.md) on every change and
before release, including examples, handoffs, automation, CLIs, skills, MCP
and other agent integrations. Give delegates the same requirements. Rank
only supplied candidates, preserve their request-local IDs and never infer
access or approval from text or scores. Test refusals, unchanged inputs and
what reaches the recipient with invented data. Keep Markdown policy in the
caller. These are project rules, separate from compiler requirements.

## Shared project guidance

Before handoff or release, compare the [phren0logy Blood projects overview](docs/blood-ecosystem.md)
with `docs/blood-ecosystem.md` in the public Marrow, Fibril, Affinity and
Circulation repositories. Coordinate changes with those maintainers,
apply the agreed text verbatim and verify byte equality. Keep the README
link. Record unavailable copies or differences. Keep project-specific notes
outside the shared document. Include this rule and the overview in new repos.
Check that Git ignores build outputs and disposable data while tracking
source, skill files and applicable dependency locks.

### Implementation and dependencies

- Load the matching release skill before planning, reviewing or editing.
  Check `blood guide std`,
  `blood guide packages`, `blood guide style` and `blood guide testing` first.
  Use `blood guide upgrading` for explicit upgrades only.
- Use idiomatic Blood for implementation, dependencies, fixtures, generators,
  tests, process drills and automation. Only a compelling cryptography or
  security need can justify an exception. Before introducing one, document
  its rationale, scope, Blood replacement and removal checks in
  `lab/REPLACEMENTS.md`.
- Prefer first-party packages and typed services with replaceable layers.
  Pin external sources and keep durable formats and regression fixtures
  under project control. Commit `package.lock` with dependency changes and
  verify `blood pkg fetch --frozen` in a fresh checkout when applicable.

### Everyday verification

- At milestones and before release, run `bandage --fail-on never` and
  `bandage complexity --fail-on never` from both the root and `lab/interop`
  in a tracked-source export excluding sealed fixtures and private data.
  Treat findings as advisory. Check callers in the workflow's disposable
  replay, standalone labs and downstream projects before removing code.
- Write native Blood tests against independently derived expectations for
  observable behavior. Use invented, disposable data. Cover boundaries,
  invalid input and unchanged state after rejected writes.
- Run focused tests while iterating. When working in parallel, agree on
  interfaces and assign separate files. After integration, run one Blood
  workflow on a stable checkout for checks, uncached tests, lint and applicable
  builds. Repeat the workflow if later edits supersede its results.

### Guarantees and evidence

- For each material guarantee, state the invariant and assumptions before
  choosing bounds. Maintain `CLAIMS.md` with bounds, revision, toolchain,
  links to executable evidence and remaining gaps. Label results proved,
  sampled, observed or inconclusive.
- Use Blood's `verify` package for protocol and state-machine guarantees,
  including concurrency, convergence and liveness. Exercise real code or use
  `Spec.conform` against an independent model. Include proofs in the uncached
  workflow. Require `assert_proved()` and finite exhaustion for bounded proofs.
  Assert known state and edge counts and review changes. Leave missing proofs,
  cutoffs and sampled runs open as proof gaps.
- Use Blood Oath for supported pure contracts. Compare `blood --version`,
  `blood-oath --version`, compiler identities and the verifier's BIR version.
  Record mismatches as proof gaps. Keep the pinned compiler even
  when Oath lags. See [current proof gaps](CLAIMS.md#blood-oath)
  and [matrix proof replay](CLAIMS.md#matrix-index-arithmetic).
  Treat `UNKNOWN` as an open obligation and retain runtime checks.
  Replay certificates against the same source. Include a failing negative
  control. For mutation tests, require the intended assertion to fail.
  Compilation failures and timeouts do not count.

### Additional checks by risk and toolchain compatibility

- Use seeded VM tests for generated histories and schedules, and Coag for
  longer campaigns. Save the revision, toolchain, seed or replay token and
  failing invariant. Replay serially, minimize the corpus and preserve each
  failure as a named regression.
- Use MemFs or SimFs for deterministic fault injection. Exercise actual
  locking, process termination and restart with disposable files. Neither
  simulated faults nor process kills establish power-loss safety.
- Compare `blood bench` and `blood profile` runs on the same machine with
  matched workloads and compiler versions. Report cumulative allocation,
  peak process memory and retained data separately when measured.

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
pins together, then verify the new contract end to end. At handoff, note
what was simplified or why the current design still earns its place.

## Shared milestones

Coordinate directly with affected peers before changing an implementation
and at each verified handoff. Inspect the actual caller together, share a
failure example, agree on the simpler design and assign one owner per change.
Rewrite broadly when that makes the design easier to reason about. Delete
obsolete APIs, adapters and redundant conversions in the same change.
Retain independent checks on untrusted inputs. Verify across repositories
and report the tested revisions. Apply these rules to delegated work,
including Blood-only helpers and one-off checks.

## Documentation and skills

For ordinary prose and skill instructions alone, skip implementation
checks, clean builds and test suites. Review changed commands, paths and
claims against their sources. Keep documentation-specific checks.
Treat executable examples, generated inputs, dependencies and changes
to how checks run according to the behavior they affect. For mixed edits,
apply the implementation rules to the affected code.
