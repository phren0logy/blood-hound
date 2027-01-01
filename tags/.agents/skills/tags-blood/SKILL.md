---
name: tags-blood
description: Use when working on tag assignments and guarded edits.
---

# Working on Hound tags

Read the [handoff](../../../HANDOFF.md), [design](../../../DESIGN.md) and
[scope](../../../docs/weftbook.md). Keep tag assignments independent of
source files. If a revision changes after preview, leave the source alone,
show the conflict and prepare a fresh preview. Never widen the selected
directory to work around a refusal.

Use the shared repository workspace pin and its matching installed release skill.
Follow [project instructions](../../../AGENTS.md) for setup and verification.
Upgrade only on explicit request. Leave overrides unset and the host default
unchanged. This guide grants no access.

## Choose checks by risk

For prose or skill instructions alone, follow the documentation rule in
[AGENTS.md](../../../AGENTS.md). For code, name the failure first.

Use the VM for tag conflicts and revision checks. Use disposable files
to check that a stale preview cannot overwrite a newer edit. Keep real
process and filesystem checks for guarantees outside the model.

Use the pinned release skill and `blood guide testing` for current syntax.
Inspect callers and preview selection with `blood test TARGET --list`
when scope is unclear. Widen to `--all-reaching` for indirect callers.
Check how many tests executed. Replay a failing seed or token before
expanding the run. Record proof bounds and whether the case was reached.
A sample or inconclusive result cannot establish a proof.

When a required run is slow, use `--slowest` or phase profiling on that
run. Reuse evidence only for matching inputs, compiler, dependencies and
assumptions. Give the required combined checks one owner.

## Choose a useful example

Follow the selected item through preview and the attempted edit.
Reuse an existing example to check both the displayed conflict and the
unchanged source. Seeing a warning alone cannot establish that the
original survived. Keep a device check for claims about keyboard access.
