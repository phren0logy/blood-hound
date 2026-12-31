# Wayland keyboard removal can leave focus set

[Blood #11641](https://github.com/anomalyco/blood/issues/11641) reproduced
the loss of both blur and re-entry focus on Linux with Blood 0.0.26 and
[UI `5e39bf1`](https://github.com/anomalyco/blood/blob/5e39bf1df33b6f948a10ad29dc8060682bf0233d/pkg/ui/linux/wayland_linux.c#L917-L945).
A synthetic Wayland server drove the unmodified Blood client. Removing a
focused keyboard without sending leave, then restoring it on the same
surface, produced only the initial focus. With leave first, the client
reported focus, blur, focus. All four controls passed.

The fixture sent no typed input or keymap and required no attached buffer.
It establishes a gap in host callbacks. It cannot show that a character
was dropped or how often a compositor uses this sequence. A separate
private Sway trial delivered leave and cancelled safely. This issue applies
to the Linux Wayland host. It provides no evidence about macOS. Blood 0.0.27
ships the same `wayland_linux.c`, and 0.0.28 changes only its scrolling. The finding still
applies to both and was not run again.

## Host sequence to check

1. Focus an attachment chooser and activate its field with Ctrl+K.
2. Remove the keyboard capability without a preceding keyboard leave.
3. Restore the capability and enter the same surface with a new keyboard.

In `pkg/ui/linux/wayland_linux.c`, `seat_caps` (935–945) calls
`release_wl_keyboard` (917–923). It resets repeat, composition and modifiers
but omits the focus reset used by `kbd_leave` (768–773). On re-entry
`kbd_enter` (755–761) calls `set_focus(true)`. In
`pkg/ui/linux/shell_linux.c` (396–400), an unchanged focus value suppresses
the event. No separate keyboard loss event reaches the Blood caller.

Expected behavior is a single blur when a focused seat loses keyboard
capability, even without leave. Re-entry should emit focus. A normal leave
followed by capability loss should not duplicate blur.

## Caller impact

Run `blood test -k 'no keyboard leave signal'` in the `tags` workspace. The [headless test](../desktop/focus_tests.blood)
delivers only the suffix `afé/Δ` of `café/Δ`, Down and Ctrl+Enter after
activation. Without a gap signal this selects the shorter ID just as an
intentional query would. Routing alone leaves the catalogue unchanged.
The test then calls the same attachment function as the picker. It saves
the wrong tag `afé/Δ` at revision 5, confirmed by API readback of its exact
ID and name.

Current safeguards cannot catch this. Down makes a fresh selection,
Ctrl+Enter can confirm it before the next paint, and the catalogue
revision is current. The test uses an in-memory store. It cannot simulate
the compositor or establish whether a real host drops a character. On
observed blur the picker suspends attachment until Ctrl+K and a fresh
selection.

## Checked fix

Adding `set_focus(s, false)` at the end of `release_wl_keyboard` produced the
expected events in both removal orders. With a synthetic Wayland server, the
real picker saved the wrong tag on Blood 0.0.26 and left the draft untagged
with this change. See the [results and limits](../CLAIMS.md#keyboard-loss-with-a-patched-blood-host--observed-synthetic-server).
The change is private. It is not in any Blood release.

## Before general release

Keep the [desktop pair](picker.md) in testing. After a host fix, verify
both removal orders, including no duplicate blur after leave, no blur
while unfocused and one focus on re-entry. Check the real picker with
Marrow. After loss, the draft must stay untagged until the user resumes
and selects again. With uninterrupted focus, verify the complete name
and exact tag ID. Review the results with both maintainers.
