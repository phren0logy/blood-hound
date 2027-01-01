---
name: embeddings-blood
description: Use when working on local embedding inference.
---

# Working on Hound embeddings

Start with the [model design](../../../DESIGN.md) and [scope](../../../docs/weftbook.md).
Keep model evaluation separate from ranking. Use invented inputs and
disposable fixtures. Keep weights and real data out of commits and logs.
If independent reference values are unavailable, report what ran and leave
numerical parity unverified.

Follow [project instructions](../../../AGENTS.md) for the installed Blood
skill and verification steps. This guide grants no access.

Use the target workspace's `workspace.blood` pin. Check `blood --version`
and read the matching installed release skill after verifying its `.version`.
Leave overrides and host defaults alone. Change pins only for an explicit
upgrade following [project instructions](../../../AGENTS.md).

## Choose checks by risk

For prose or skill instructions alone, follow the documentation rule in
[AGENTS.md](../../../AGENTS.md). For code, name the failure first.

Use the VM for pure shape and bounds checks. Verify numerical behavior
on the affected inference path against an independent reference. Record
the tolerance and leave model parity open when no reference is available.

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

Check what the caller can conclude from the vector. Keep a known
numerical comparison separate from shape and size checks. Before adding
a second fixture, name a failure that would pass the existing comparison.
