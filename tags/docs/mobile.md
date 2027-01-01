# Phone screens

Hound is a local catalogue of tags. This page is for developers testing its
screens on a phone.

**For testing only.** There is no app to install. The [phone package](../mobile/touch.blood)
builds a library with the same tag chooser and browser as the
[desktop and terminal pickers](picker.md), drawn for touch. It has been run
with synthetic touches on Linux and in the iPhone simulator, never on a real
phone. See the [ledger](../CLAIMS.md#one-picker-on-three-kinds-of-screen-on-17cc838-plus-this-change)
for what has and has not been checked on Apple systems. Android is untested.

## What each touch does

| Touch | Result |
| --- | --- |
| A row | Selects it. Nothing is attached or opened. |
| **Next results** at the bottom or **Previous 60 results** at the top | Moves through the same search results. Tap a row to select it, then **Open** to read it. |
| The list, while it is still gliding | Only stops the list. Nothing is selected any more, and the action buttons are hidden until you tap a row. |
| The space between two rows | Selects nothing and drops the earlier selection, in the same way |
| **Attach** | Attaches the selected tag. It appears only after you select one. |
| **Open** or **Search** | Opens the selected tag or passage, or runs the word search |
| **Back**, **Close** or **Cancel** | Goes back one step, or leaves without attaching |
| **Close notes** | Ends note access for this screen |
| The layout name, such as **Relay** | Moves this task to its next [layout](picker.md#layouts) |
| **Use for all** | Uses this layout for choosing, browsing and reading |

Every button is at least 48 points high and means the same in all three
layouts. Return on the keyboard searches when browsing. It never attaches.
While an input method is composing, the action buttons are hidden.

The browser shows up to 60 rows at a time. Moving between groups keeps the
query and tag scope without running another search. You can still type to
narrow the results. When two passages have the same words, check their byte
ranges. Changing layouts keeps the selected occurrence. **Back** from a
passage returns to its row. A changed note or closed grant removes stale
results. A tag alone never gives access to a note.

On a sideways phone with the keyboard open, the main actions move beside the
search field. The heading, layout buttons and tag links hide until there is
room. In the shortest views the status line scrolls with the results to leave
room for a full button. The [paging tests](../mobile/touch_tests.blood) use
synthetic touches on Linux, including 874 × 175 and 568 × 120 points above
the keyboard. Paging has not been tested on a device or in a simulator.

If the catalogue changed, nothing is attached and the screen says so.
**Reload** keeps what you typed, reads the catalogue again and asks for a new
choice. If a save cannot be confirmed, Reload shows whether the tag is already
there: an attached tag is no longer offered.

Model and online search are left out. A phone cannot start the separate
worker programs they need.

## Build

On Linux, check the interface with a shared library:

```sh
blood build mobile --dev --emit cdylib --emit-header /tmp/Fibril.h -o /tmp/libFibril.so
```

On a Mac with Xcode, [the trial app](../mobile/ios/main.m) wraps Blood's own
controller. Work in a disposable checkout. `UI` is the directory of the
fetched `ui` package. iOS 27 needs the scene setup in the trial app.
`DEVELOPER_DIR` is needed when the Mac uses only the Command Line Tools.

```sh
export DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer
OUT=$(mktemp -d); APP="$OUT/FibrilTrial.app"; mkdir -p "$APP"
SDK=$(xcrun --sdk iphonesimulator --show-sdk-path)
SDKROOT="$SDK" blood build mobile --target ios-sim-arm64 --emit staticlib --emit-header "$OUT/BloodApp.h" -o "$OUT/libFibril.a"
xcrun --sdk iphonesimulator clang -fobjc-arc -target arm64-apple-ios17.4-simulator \
  -I"$OUT" -I"$UI/ios" mobile/ios/main.m "$UI/ios/BloodViewController.m" "$UI/mac/metal_mac.m" "$OUT/libFibril.a" \
  -framework UIKit -framework Metal -framework QuartzCore -framework CoreText -framework CoreGraphics -framework Foundation \
  -framework ImageIO -framework CoreVideo -framework IOSurface -framework UniformTypeIdentifiers \
  -o "$APP/FibrilTrial"
cp mobile/ios/Info.plist "$APP/"
cp -R "$INVENTED_CATALOGUE" "$APP/FibrilLab"
xcrun simctl install booted "$APP" && xcrun simctl launch booted dev.fibril.trial
```

`INVENTED_CATALOGUE` is a directory made with `tags --init`. Never
copy a live catalogue into the app. Hound refuses paths that pass through a
symbolic link, and `/var` is one on Apple systems. Create the directory with
`INVENTED_CATALOGUE=$(cd "$(mktemp -d)" && pwd -P)`.

## Using the library in a host app

[Six C functions](../mobile/host.blood) make up the interface. Call them on
one thread and check Blood's trap indicator after each call.

- `fibril_open` takes a JSON array of strings: the catalogue directory, then
  either a draft ID or `--notes` with a root and pairs of handle and file. It
  returns zero if anything is refused, including `--worker` and `--online`.
  Paths must come from the host, never from a note, a link or saved screen
  state. It also takes the three remembered layout bytes, or none.
- `blood_ios_event` sends one touch, key or committed line and returns what
  the screen needs next. `blood_ios_snapshot` returns the three layout bytes.
  The host stores them. The library writes no layout file.
- `fibril_result` returns 1 while open, 2 attached, 3 cancelled, 4 closed and
  0 for an unknown handle.
- `blood_ios_close` ends the session.
- `blood_ios_open` serves Blood's stock controller. It opens only
  the directory in `FIBRIL_TRIAL_DIR`, which must end in
  `/Library/Application Support/FibrilLab` and contain no symbolic links.
