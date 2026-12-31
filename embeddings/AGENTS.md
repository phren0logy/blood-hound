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
For this workspace read [the project guidance](.agents/skills/embeddings-blood/SKILL.md).

Hound shares one workspace. Run this component’s workflow here.
Run `blood guide` for syntax/laws, `blood guide std` for typed stdlib signatures, and `blood guide list` for all topics.
Run `blood check` and `blood test` after implementation edits (both auto-sync disk).

## Embeddings workflow

Apply [Weftbook scope](docs/weftbook.md) at every change and before release,
including documentation, examples, handoffs, CLI, skills, MCP and automation.
Encode only supplied inputs. Leave discovery, provenance, authorization,
frontmatter and promotion to callers. Test refusal without changing sources.

For each change and delegated task, first establish behavior with real callers,
failure cases and integration checks. Then simplify using current Blood
idioms, existing types, packages and ownership. Reverify behavior before
optimizing. Compare speed and resource use on matched workloads, preserve
coverage and keep the simpler implementation when gains are small.

Read the [design handoff](DESIGN.md). Keep the library in-process and CPU-first.
The ranking package orders results. Use invented data and disposable fixtures. Keep weights,
real inputs and large outputs out of Git, normal tests and diagnostics.
Require independent numerical evidence before claiming model parity.

Run [the pinned verification workflow](README.md#verification) from the
`embeddings/` directory before finishing implementation work. It performs a
frozen fetch, check, uncached tests, lint and a build of the local encoding
example. Add build steps for future binaries. Update [CLAIMS.md](CLAIMS.md)
when changing guarantees or their evidence.

At significant feature milestones and before release, compare the
[README tour](README.md#hound-embeddings) with the shipped workflow. Refresh it
when a key capability deserves showing or the story could mislead a newcomer.
Reuse the verified film when the workflow is unchanged.

Use Bloodshot to tell one short story with verified, invented examples.
Show which steps belong to the encoder and which belong to the caller. Keep
editable sources private. Check playback of the inline GIF for readability
without sound, the reduced-motion PNG and alt text for accuracy, and the
linked MP4 for silent playback. Commit and push verified updates
promptly, compare the files downloaded from GitHub byte for byte with the
local copies, and share both the README and direct MP4 links.

Change pins only for an explicitly requested upgrade. One coordinator
reviews `blood guide upgrading`, installs the selected release without
changing the default, updates workspace pins and reviews lock changes.
Reload the matching skill and rerun verification in each workspace.
Keep proof evidence and record incompatible Oath checks as gaps.

## Shared project guidance

Before handoff or release, compare the [phren0logy Blood projects overview](docs/blood-ecosystem.md)
with the copies in Marrow, Fibril, Avidity and Circulation. Coordinate changes
with the public project owners, copy the agreed text verbatim across all five
repositories, verify byte equality and keep the README link.
Record unavailable or differing copies at handoff. Keep project-specific notes
outside the shared document. Include this rule and the overview in new repos.
Check that Git ignores build outputs and disposable data while tracking
source, skill files and applicable dependency locks.

### Implementation and dependencies

- Load the release Blood skill before planning, reviewing or editing. Prefer
  the installed release guide when instructions differ. Check `blood guide std`,
  `blood guide packages`, `blood guide style` and `blood guide testing` first.
  Follow `blood guide upgrading` and recheck project commands.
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

At milestones and before release, run `bandage --fail-on never` and
`bandage complexity --fail-on never` on a source-only copy of each
workspace. Keep private inputs out. Review findings against library
callers and opt-in labs. These reports are advisory.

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
- To replay earlier proofs, use [Blood Oath 0.7.5](lab/oath/README.md) for supported pure contracts on Blood 0.0.27.
  Check the embedded compiler and BIR version. Keep claims scoped to that
  translation when the installed compiler differs.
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

Coordinate directly with affected peers at each shared milestone, before
implementation changes and at verified handoff. Share the actual caller
and a failure example, agree on the simplest contract and assign one owner
per change. Exercise shared behavior across repositories. Delete obsolete
adapters and avoid acknowledgement loops.

## Documentation and skills

For ordinary prose and skill instructions alone, skip implementation
checks, clean builds and test suites. Review changed commands, paths and
claims against their sources. Keep documentation-specific checks.
Treat executable examples, generated inputs, dependencies and changes
to how checks run according to the behavior they affect. For mixed edits,
apply the implementation rules to the affected code.
