# Editor API v1

Use this interface to add Hound's shared tags to a text editor. Hound is a
local catalogue of tags. Your editor gives it a reference to a saved draft, and
can then add, find and remove tags on that reference.

A Blood editor in the same process can call [`tags.perform`](../tags/editor.blood)
with an `EditorRequest`. Use `Register` for a saved draft, `Retrieve` for a
lookup and `Edit` to change membership. Keep the returned `ItemId` and `TagId`
distinct. Pass the revision you reviewed with each write. On `Stale`, refresh
the preview. On `ReadBack`, check what was saved before trying again.
A missing draft in a batch lookup is `.None` in Blood and an empty ID in JSON.

The command reads one JSON request and prints one JSON reply. There is
no server. **It never receives the draft's text and cannot open the draft.** An
editor request can change tags without granting access to any source. The caller
must be a trusted program on the same computer, because it can use the whole
catalogue. Agents must also follow the [rules for shared notes](weftbook.md).

Save the draft in the editor first. Keep the returned immutable draft ID and
the stable ID of its owning profile. **Retry only tagging.** Hound cannot
save a draft or retrieve its content.

Run `./build/tags --api DIR` against an [initialized private store](cli.md#reopen-a-local-catalogue).
Write one UTF-8 JSON object (at most 16 KiB) to stdin and close it. Read one
JSON object followed by a newline on stdout. Exit 0 means `ok`, exit 1 means
a reported failure. Treat missing, truncated or unrecognized replies as an
unknown outcome. Never infer success from an exit code alone.

## Example with an invented profile

To try one request, [initialize a store](cli.md#reopen-a-local-catalogue) and
use the same shell, so that `$store` is set.

```sh
printf '%s\n' '{"version":1,"op":"capabilities"}' | ./build/tags --api "$store"
```

In the pairs below, the first line is the request and the second is the reply.
Each pair is a separate run of the command. Your IDs will have a long number in
place of `31`. Copy them from your own replies. Read the current revision
before registering a saved draft.

```json
{"version":1,"op":"capabilities"}
{"version":1,"code":"ok","revision":0,"objects":[],"capabilities":["register","get","lookup","find","create_tag","assign","remove","resolve_tag"]}
```

Use a persistent, unique, opaque profile token for `account`. Marrow can
encode a saved numeric ID as decimal text for `key`. All three tokens are
case-sensitive and each matches `[A-Za-z0-9._-]{1,256}`. Never reuse a
profile token after resetting its ID sequence.

```json
{"version":1,"op":"register","revision":0,"app":"marrow","account":"profile-a","key":"7"}
{"version":1,"code":"ok","revision":1,"objects":[{"id":"31:1","kind":"draft","tags":[]}],"capabilities":[]}
```

Keep IDs as opaque strings scoped to this store. To create a new tag and
attach it in one edit, send the draft's catalogue ID and observed revision.

```json
{"version":1,"op":"create_tag","revision":1,"id":"31:1","name":"home/kitchen"}
{"version":1,"code":"ok","revision":3,"objects":[{"id":"31:1","kind":"draft","tags":[{"id":"31:2","name":"home/kitchen"}]}],"capabilities":[]}
```

This saves two entries, the tag and its first use, so the revision goes up by two. Always
send the revision from the last reply instead of counting.

If this reply is lost, repeating the edit with revision 1 returns
`{"version":1,"code":"stale","revision":3,"objects":[],"capabilities":[]}`.
Read back the draft before deciding whether another edit is needed.

```json
{"version":1,"op":"get","id":"31:1"}
{"version":1,"code":"ok","revision":3,"objects":[{"id":"31:1","kind":"draft","tags":[{"id":"31:2","name":"home/kitchen"}]}],"capabilities":[]}
```

To show tags beside a list of drafts, look them up by the keys you registered.
This never registers a draft or changes the store.

```json
{"version":1,"op":"lookup","app":"marrow","account":"profile-a","keys":["8","7"]}
{"version":1,"code":"ok","revision":3,"objects":[{"id":"","kind":"draft","tags":[]},{"id":"31:1","kind":"draft","tags":[{"id":"31:2","name":"home/kitchen"}]}],"capabilities":[]}
```

The reply has one object per key, in the order you sent them. An empty `id`
means that draft is not registered under that app and account. It is not a
usable ID. Send at least one key and no repeats. The 16 KiB limit covers the
whole request, so split a longer list. If the replies show different revisions,
start again. Group drafts by tag ID, because names can change.

Other request shapes, one per invocation, are

```json
{"version":1,"op":"find","name":"home"}
{"version":1,"op":"remove","revision":3,"id":"31:1","tag":"31:2"}
{"version":1,"op":"assign","revision":4,"id":"31:1","tag":"31:2"}
```

To recover a tag after removing its last assignment, resolve its exact
canonical name or alias. Only this successful operation adds a `tag` field.
An unknown name returns `unknown_tag`. Creation requires explicit user intent.

```json
{"version":1,"op":"resolve_tag","name":"home/kitchen"}
{"version":1,"code":"ok","revision":4,"objects":[],"capabilities":[],"tag":{"id":"31:2","name":"home/kitchen"}}
```

`find` returns matching references across object kinds, including descendants
at slash boundaries. Names are nonempty paths of up to 256 bytes with no
empty components, ASCII whitespace or ASCII controls. Use returned tag IDs
for existing tags. An unchanged membership leaves the revision unchanged.

## Recovery and privacy

- Repeat a lost registration with exactly the same tuple and revision.
  An existing binding resolves without a write even at an old revision.
  New registrations and all tag edits require the current store revision
  (an unsigned 32-bit integer).
- A past or future edit revision returns `stale`. An exact revision at the
  unsigned maximum returns `revision_exhausted`. So does a full clock
  in the operation log. Nothing changes. Stop editing that store.
  Even an unrelated change invalidates the selection.
- `write_failed` means replacement was refused before publication.
  `read_back` means replacement occurred but durability is uncertain.
  For a lost reply or uncertain outcome, read the original object by ID.
  For assignment or removal compare the exact tag ID. This establishes
  current membership only. Another writer could have changed it or undone
  the edit. Never replay automatically with a newer revision.
- After a lost creation reply, `resolve_tag` can find a candidate. A name
  alone cannot establish identity or authorship. Review the ID and current
  membership before any new edit, especially after a merge or rename.
- For `name_taken`, `retired_tag`, `unknown_tag` or `unknown_object`, refresh
  the selection. Never substitute a similarly named tag or a different draft.
  For `busy`, retry after the active transaction finishes. For `store_error`,
  check the chosen store. Never reinitialize it automatically.
- `invalid_request` includes unexpected, missing or duplicate fields.
  Errors have empty arrays. A zero revision on failure can mean no snapshot
  was available. Obtain a successful read before a new edit.
- Send no text, title, path, URL, native tags or grants as draft metadata.
  Bindings persist locally in plaintext. Replies expose only catalogue IDs,
  kinds and tag metadata. Tag names themselves can be sensitive. This
  interface assumes a trusted local caller with access to the whole store.

## Inside a phone app

An iPhone app cannot start another program. A Blood app can include the
`tags` package instead and call the same code directly:

- `tags.create_store(dir)` starts an empty catalogue. The folder must exist,
  be private to the app and have no symbolic links in its path, so resolve
  `/var` first on Apple systems. It never replaces an existing file.
- `tags.ask(dir, request)` takes one request above and returns the reply.
  All the limits and recovery rules above apply.
- `tags.selection(dir, id)` lists the tags a draft does not have yet.
  `tags.attach(selection, index)` adds the one the user picked and returns a
  reply code. If the catalogue changed since the list was read, it returns
  `stale` and changes nothing. Read the list again and let the user choose.

Save the note first. Pass only the app name, profile token, note ID and tag.
**This catalogue belongs to that app on that phone.** It does not see tags made
on a computer. Two catalogues that both have a `home` tag have two different tags.
The command line can now [carry tags you name](cli.md#carry-tags-to-another-device)
between catalogues, but a phone app cannot do that yet. Never copy a catalogue between devices to
join them: both copies would then create the same IDs for different things.

## Picker interaction

The separate picker prints `ok` on success (exit 0) or a transaction code
on failure (exit 1). Dismissal prints `cancelled` (exit 2). Invalid arguments
also exit 2 without that reply. An unavailable draft or window exits 3.
Treat missing replies after launch as uncertain.

To carry a tag that a draft already has, open the picker with `--carry` and the same
ID. See [the commands and their answers](picker.md#from-another-program).

The [Marrow caller](https://github.com/phren0logy/blood-marrow/blob/a507205327d8747996253240dfdda8d3e6ac47c0/desktop/tagging.blood)
keeps the saved profile and draft ID. The picker receives the store and
registered reference. Never synthesize activation in the launcher. In the
[chooser](picker.md#attach-a-tag-to-a-saved-draft), use Ctrl+K on Linux or
Command+K on macOS, select with Down and review the canonical name before
Ctrl+Enter or Command+Return. Plain Enter never writes. After focus loss,
resume and select again. A changed revision requires fresh review.

Marrow reports “Saved to Inbox. Tagging cancelled.” or “Saved to Inbox.
Tagging failed.” Press R in the saved view to retry tagging or Escape to
close it. For an uncertain picker reply, Marrow checks current tags first.
If unavailable, R retries that check. Review the result before reopening the
picker. A failed snapshot after an acknowledged attachment leaves it
acknowledged. Never resubmit the draft or switch targets during recovery.
Restore focus only if the user has stayed in the invoking application.

## Marrow integration

The package and namespace are now `tags`. Existing catalogues still use
`catalogue.fibril`, the `fibril-2` header and the `fibril.catalogue.v2`
journal identifier. Keep the `fibril-tags-1` file format and the
`fibril-tags-` filename prefix. Marrow checks that prefix and the digest
in the name. No data conversion is needed.

Marrow at `eb2c835` still uses the standalone project.

- Desktop reads absolute paths from `~/.config/marrow/fibril.json`.
  For a disposable integration run, point `api` at `build/tags` and
  `binary` at `build/tags-picker`. Keep `store` pointed at the same
  test catalogue. The editor still speaks version 1. The desktop tests
  use `MARROW_FIBRIL` and `MARROW_PICKER` and need to look for the new
  window identifier `tagspicker` instead of `fibrilpicker`.
- Mobile pins the old package at `eb8a709`. When Hound is available to
  that build, update the dependency, package path (`tags/tags` from
  the repository root) and lock. Switch the phone caller to
  `tags.Selection`, `tags.create_store`, `tags.ask`, `tags.selection` and
  `tags.attach`. Recheck stale selections and cancellation in the caller.
  Keep the existing phone store, bundle identifier and exported host symbols.
