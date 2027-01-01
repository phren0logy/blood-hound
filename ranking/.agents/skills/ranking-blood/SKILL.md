---
name: ranking-blood
description: Use when changing ranking or evaluating search results.
---

# Working on Hound ranking

Read the [ranking design](../../../DESIGN.md) and [scope](../../../docs/weftbook.md).
Rank only supplied candidates. Keep file access, permissions and model
loading outside this library. Compare results with independently worked
examples, including ties. If the candidate set is incomplete, report the
scope and avoid claiming complete coverage.

Follow [project instructions](../../../AGENTS.md) for the installed Blood
skill and verification steps. This guide grants no access.

Use the target workspace's `workspace.blood` pin. Check `blood --version`
and read the matching installed release skill after verifying its `.version`.
Leave overrides and host defaults alone. Change pins only for an explicit
upgrade following [project instructions](../../../AGENTS.md).
Check the interop lab as part of ranking.

## Choose checks by risk

For prose or skill instructions alone, follow the documentation rule in
[AGENTS.md](../../../AGENTS.md). For code, name the failure first.

Use the VM for pure ranking and tie cases. Include indirect consumers
when score ordering changes. Check the affected recording or report with
the pinned workflow before claiming equivalent results.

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

Use a worked example to show which candidate the reader gets.
A correct score can still select the wrong tied item. Preserve independent
identity checks when consolidating examples. Stop once the agreed ranking
decision is explained within the candidate set.
