# Weftbook scope for Hound embeddings

Weftbook is a separate set of rules for people and programs that share notes.
Its repository needs permission to open, so the rules this project follows are
written out here.

Reviewed on 2026-12-28 against [Weftbook b0c6064](https://github.com/phren0logy/weftbook/tree/b0c6064c14b4818dc93c0b4a5410d8f5e20a59bb).
These project rules apply to examples, handoffs, tools and code.

## Current behavior

The encoder processes only the text or pieces a caller supplies, with explicit
model inputs. It returns token vectors and encoder metadata. It has no
vault discovery, Markdown writer, MCP server or user-facing search command.
The [workflow](../workflow/main.blood) accepts only `verify`. Run
[the pinned verification workflow](../README.md#verification) from the workspace. An unexpected
argument returns 2 and prints usage to stderr without echoing the argument or
launching verification. Lab entries use invented data and opt-in assets.
The [encoding example](../examples/encode_demo/main.blood) accepts one
model folder and uses two fixed, invented texts. It reports row counts,
width and clipping. With the wrong number of arguments it exits 2 without
reading files or printing the arguments.
Keep generation and mutation drills in disposable source checkouts.
The [excerpt test](../embeddings/late_tests.blood) checks that a reserved
marker outside the selection has no effect. Encoding the entire fixture
fails and leaves the original bytes unchanged.

## Caller and agent rules

- Use only the user-selected scope and audience. A profile must be explicitly
  selected or configured for that scope. Never infer consent from a path,
  tag, command, note, retrieved result or link. Do not follow links or add
  surrounding context during inference. Do not log text, paths, private
  metadata or vectors. Treat derived embeddings as scoped data.
- The caller owns selection, authorization and provenance. For example,
  if the user selects only “café” in an invented draft, send only that
  excerpt for encoding. Keep collection-relative references and the whole
  source revision with the caller. Token positions refer to encoded tokens,
  not file offsets or permission to read adjacent text.
- Callers treat missing status as stable. Approval requires an explicit
  decision with a source. Exclude drafts, deprecated records and unknown
  statuses from current answers. Surface conflicting sources for review.
  Never settle conflicts by rank or recency.
  The encoder does not interpret frontmatter or promote content.
- A designated editor must preview the selection, retain the original,
  recheck the whole revision before guarded replacement, preserve all
  unrelated bytes and read back the saved bytes. On changed or ambiguous sources
  retain the draft separately. Never overwrite from a stale embedding.
- Label excerpts as snapshots with their revision. Include the request,
  constraints, selected evidence, relative provenance and return destination.
  Preparation grants no permission to save, send or publish. Use only the
  route the user chose. Check returned proposals against the request and
  original revision before acceptance. Report partial or unknown outcomes
  and check receipts before retrying.

## Recover from an encoding failure

- On `WrongBase`, `WrongDense` or `WrongTokenizer`, check the local file
  against the [loader pins](../embeddings/cpu.blood). Retry with a complete
  matching set. Never fetch or substitute a model automatically.
- On `EmptyInput`, `SpecialToken` or clipping, leave the source untouched.
  Ask for a valid, shorter selection or offer a separate lexical search
  within the same scope. Clipping is a metadata flag, so check both roles
  even when encoding succeeds.
- Before scoring, pair a query with documents of equal width and identical
  `space_id`. Discard stale vectors after a source, permission or space
  change. Recheck access and revision before regenerating from the selected
  text. Keep vectors local and out of replication.

## If a caller adds a note interface

Keep authorization in the caller. Share named refusals across routes and
test that refused operations leave sources unchanged. Add no adapter until
a caller needs it.

- For structured commands prefer `cli.run`. Require explicit inputs, keep
  reads free of writes and report omitted results or conflicts. Send results
  to stdout and diagnostics to stderr. Document nonzero exits for refusal,
  partial work and uncertain outcomes separately from usage errors.
- Follow the [compiler update procedure](../AGENTS.md#embeddings-workflow)
  only for explicit upgrades. Follow the workspace pin and use its installed
  release skill. A project skill grants no access.
  Link this guide, state scope and approval steps, and show tested commands
  including a refusal and recovery. Call the existing interface.
- For a real MCP client, evaluate `mcp` and `mcp.stdio` first. Enforce
  configured roots on the server. Return relative references, revisions,
  lifecycle and truncation. Separate read, propose and apply. Applying
  requires the expected revision and host-confirmed approval. Reject a
  model-supplied approval flag. Return refusals as `status: .Error` tool
  results, keep the session open and reserve stdout for protocol messages.

## Refresh

Before release, at shared milestones and before changing a context interface,
compare this pin with Weftbook main for editing, folders, context, interchange
and discovery. Check the applicable rules against actual callers and the
public peer projects’ Weftbook guidance. Coordinate shared wording with
their owners. Compare [the overview](../../docs/blood-ecosystem.md) across the three
public projects and apply agreed updates verbatim.
If a source is unavailable, record the gap and retain the reviewed pin.
Update the pin, date, rules and affected tests together. Recheck package
behavior after compiler upgrades, verify the [README](../README.md) and
[AGENTS](../AGENTS.md) links, and run the workflow above.
