# Desktop and terminal pickers

The picker is Hound's screen for choosing a tag or browsing the catalogue.
Hound is a local catalogue of tags. Choose the task you need.

| Task | Start here | What can change |
| --- | --- | --- |
| Tag a saved draft | [Attach a tag](#attach-a-tag-to-a-saved-draft) | One tag on that draft, after you confirm it |
| Look through tags and allowed notes | [Browse](#browse-without-writing) | Nothing in the catalogue |
| Take a tag to another device | [Carry a tag](#carry-a-tag-to-another-device) | One new file, after you confirm it |
| Do either without a window | [In a terminal](#in-a-terminal) | The same as above |
| Search with a model or an online service | [Choose a search method](#choose-a-search-method) | Nothing in the catalogue. Text may leave the picker. |

Many examples use [Marrow](https://github.com/phren0logy/blood-marrow), a
separate local scratchpad that can open this picker after saving a draft. You
do not need Marrow to browse or search.

**For testing only.** Use a [private disposable catalogue](cli.md#reopen-a-local-catalogue)
and invented files. See [what has been tested](#what-has-been-tested) on Linux and
macOS. If you are new to Hound, start with the [command line](../README.md#quick-start).

## Build and use the window

For Linux, build from the `tags/` directory with the pinned Blood release, Blood UI's native
headers, wgpu-native and a Wayland renderer. Set `DIR` to the absolute
catalogue directory. Choose one mode per launch.

```sh
blood build desktop.main --opt 1 -o build/tags-picker
```

On Linux, run `ldd build/tags-picker` in an ordinary shell, with `LD_LIBRARY_PATH`
unset. If `libwgpu_native.so` is missing from the list, the headers were not found
and the picker cannot open a window, although the build reported success. If it
says `not found`, the picker will not start. To use a copy in a `lib` folder
beside the picker, run `patchelf --set-rpath '$ORIGIN/lib' build/tags-picker`.

To type with an input method, such as one for Japanese, the build also needs the
`text-input-v3` files. Blood UI leaves the feature out without a warning if they are
missing. Make them once, in a folder on the C include path. `/usr/local/include` is the
usual one and needs administrator rights:

```sh
P=/usr/share/wayland-protocols/unstable/text-input/text-input-unstable-v3.xml
D=/usr/local/include/third_party
mkdir -p "$D"
wayland-scanner client-header "$P" "$D/text-input-unstable-v3-client-protocol.h"
wayland-scanner private-code "$P" "$D/text-input-unstable-v3-protocol.c"
```

Build again, then run `grep -c zwp_text_input_manager_v3 build/tags-picker`. It must
not print 0. `install-check` refuses a picker without it.

| Action | Linux | macOS |
| --- | --- | --- |
| Start or resume in the picker | Ctrl+K | Command+K |
| Attach a selected tag in a draft window | Ctrl+Enter | Command+Return |
| Search by words or preview a passage in a browse window | Enter | Return |
| Remove the chosen tag filter and keep the words | Ctrl+F | Command+F |
| Close all notes in a browse window | Ctrl+R | Command+R |
| Run the chosen model or online search in a configured browse window | Ctrl+Enter | Command+Return |
| Change between local, online and both, when both are set up | Ctrl+T | Command+T |
| Review the highlighted tag for [another device](#carry-a-tag-to-another-device), then write its file | Ctrl+S, then Ctrl+Enter | Command+S, then Command+Return |
| List tag files from another device. Enter reviews one, and the second key accepts it | Ctrl+O, then Ctrl+Enter | Command+O, then Command+Return |
| Move this task to its next [layout](#layouts) | Ctrl+L | Command+L |
| Use this layout for every task | Ctrl+Shift+L | Command+Shift+L |
| Open a numbered tag link | Ctrl+1 to Ctrl+6 | Command+1 to Command+6 |

The [terminal picker](#in-a-terminal) and [phone screens](mobile.md) keep
the tag in the search field. The separate filter is for the desktop window.

You can also click a row, button, tag link or footer item. The search field
keeps the keyboard. Clicking an empty part of a draft window suspends it.

## Layouts

There are three ways to show the same thing. Each task remembers its own.

| Layout | Starts as the choice for | What it changes |
| --- | --- | --- |
| Relay | Choosing a tag | A console: fixed-width text, the list on the left and the selected item in a frame |
| Sonar | Browsing results | A map: the selected item in the middle, with the tags it leads to around it. Rows show how far they are from the selection. |
| Press | Reading a passage | A printed page: large titles, a count down the side and the selected row in reverse |

A layout changes only how things look. The query, selection and any running
search stay as they were, and every key except the numbered links means the
same in each. The links work wherever they are shown: in every layout of a wide
window, and only in Sonar in a terminal. Windows under 800 by 420 points show
one column without links. Layouts cannot change while an input method is composing.

Following a link opens that tag. Escape goes back to the row you left.
After a model search, Back searches by words without asking the model or
sending anything online. A passage can disappear from that list even when
another passage from the same note matches. If the passage is missing, the
picker says so and leaves the list unselected. Press Down to select the
first row or choose a row directly. To read a selected passage, press
Enter or tap **Open**.

The choice is saved in `layouts.json` beside the catalogue, with an empty
`.layouts.json.lock`. Apart from a [tag file](#carry-a-tag-to-another-device) you confirm or accept, these are
the only changes browse mode makes to your files. They hold
three layout names and never replicate. If the file cannot be read or saved,
the new layout still shows, the window says **LAYOUT NOT SAVED**, and the file
is left alone. Press Ctrl+L to try again.

On Omarchy the colors follow the desktop theme within half a second. A theme
file that is incomplete or half written is ignored and the last good colors
stay. Elsewhere the built-in colors apply.

## Attach a tag to a saved draft

In [Marrow Quick Capture](https://github.com/phren0logy/blood-marrow/blob/a507205327d8747996253240dfdda8d3e6ac47c0/desktop/document.blood),
Ctrl+Enter on Linux or Command+Return on macOS saves to the Inbox.
With tagging enabled, Marrow then passes Hound a stable reference.
To open the same chooser directly, use
`./build/tags-picker "$DIR" "$DRAFT_ID"`. Use the opaque ID from
[registration](editor-api.md#example-with-an-invented-profile), including
the colon. A Marrow draft number or a CLI file handle will not work.

1. Activate the picker with Ctrl+K or Command+K. Wait for the field. If the
   start prompt remains, repeat the shortcut. Never type ahead.
2. Type the start of an unassigned tag or alias. Capitals count. If nothing
   starts that way, names that contain the text appear, in any case. Check the
   canonical name beside ○. Press Down or click a row to select it (›). Further arrows
   move the selection. Page Up and Page Down move six rows. Add Ctrl or
   Command to jump to the first or last match. Home and End edit the query.
3. **Wait for the selected name to appear above the ATTACH button.** A name
   over 90 bytes appears only in its highlighted row.
   Keystrokes can arrive before the next repaint. A shorter name can be a
   different tag. If unsure, press Escape to cancel. Plain Enter never
   attaches. Confirm the displayed name with Ctrl+Enter or Command+Return
   (shown as Cmd+Enter).

After any edit or input composition, select again. If the window or
query field loses focus, activate again and review the retained query.
If a keyboard disconnects or text looks wrong, cancel and reopen.
A changed catalogue requires a fresh selection.

Exact names and aliases take priority until you navigate. An edit can keep
the highlight while clearing selection. The picker escapes some invisible
characters such as zero-width space (`\u{200b}`) and literal backslashes
(`\\`). Search with the original text. [Lookalikes remain possible](../CLAIMS.md#lookalike-attachment-names--sampled-headless).

Cancellation leaves the draft saved. After a lost reply, [check membership
on the same draft](editor-api.md#picker-interaction) before retrying tagging.

## Browse without writing

Run `./build/tags-picker "$DIR"` and activate the field. Opening a catalogue
grants no note access. To include two files in this window, set `NOTES` to
the absolute collection directory. Substitute the chosen catalogue file
handles and their collection-relative paths.

```sh
./build/tags-picker "$DIR" --notes "$NOTES" 0 first.md 1 second.md
```

With no filter selected, the field accepts these searches.

| Input | Results |
| --- | --- |
| Empty | All tag names |
| `#home` | Tagged references including descendants such as `home/kitchen` |
| `#vio` | Matching tag suggestions when nothing is named `vio` or filed under `vio/`, from tag names or aliases that start that way |
| `#home sink` | Those references plus matches in allowed notes in that scope |
| `sink` | Matches across all notes explicitly allowed for this window |

**Search within a tag.** Open a tag from the list, a suggestion or a
numbered link. Its catalogue name appears beside **Remove filter**. Type
words in the field and press Enter. Editing the words keeps the filter.
An empty field lists the tagged items, including those under child tags.
For example, open `sea pier` and type `lantern` to find that word in notes
tagged `sea pier` or one of its child tags.
Typing `#sea pier` without a filter searches for `pier` under `sea`.

**Remove filter** (Ctrl+F or Command+F) keeps your words and clears the
results and preview. Press Enter to search those words across the notes
you allowed. To return to the tag list, clear the field and press Enter.
The filter uses word search only. To request a model search, remove it
and type `#tag words` before using the [model shortcut](#choose-a-search-method).

If a pasted search says **Check the tag marker**, enter only words while
a filter is shown. Without a filter, clear the field and type
`#` followed by the exact tag name, then a space and your words. A fullwidth
`＃` or an ideographic space before `#` stops the search.

Use arrows to navigate and Enter to browse a tag, search or preview a
passage. Escape goes back one step, so a tag opened from the list returns to
the list, then closes the window. A partial `#prefix` that does not match an
exact tag, alias or parent path offers canonical tag suggestions instead of
items; press Enter (or tap **Open**) to browse one, and Escape (**Back**) to
return to the suggestions. Adding words after an incomplete `#prefix` never
searches across those suggestions.

Word search keeps matches from the same item together. The best match
for each item sets its place in the list. Within an item, each passage
has its own row in rank order. Tagged items without a matching passage
come last. A result shows the heading, or the file name
without one, then the start of the passage. If notes share a heading, the file name
comes first. Passages under one heading that start with the same words are shown from
where they differ, after an ellipsis. Rows that still look the same end with the
byte range. The selected row also shows how many of your words match.

While passages are listed or open, the picker checks for changes even
when you’re idle. If a note changes, the picker closes that note and clears
the list and preview. Press Enter to search the remaining notes
again. With the same words and filter, the picker selects the passage you
left if it’s still available. Press Enter again to read it. If it’s gone,
the picker says so and leaves the other rows unselected. Press Down or
choose a row to continue. Reopen the picker to allow the changed note again.

If the catalogue changes, the picker clears the list and preview and closes
all notes. Press Enter to browse the new tags.

Revoke all note access with Ctrl+R or Command+R, even during composition.
Reopen and choose files again to renew access. Browse mode prints nothing on
standard output. It writes a [tag file](#carry-a-tag-to-another-device), or adds the
tags from one to the catalogue, only when you confirm a review.

When nothing is listed, every picker says why and what to do next: no tags yet,
no match, a tag nothing has, no notes open, changed tags or notes, or a failed
search. The draft picker also says that the draft stays saved. If a picker cannot
open the catalogue, draft or a note, it exits with code 3 and says so on standard error.

## Carry a tag to another device

Each device has its own catalogue. The picker can put one tag in a file for your
other device. You move the file yourself: nothing is sent.

1. Browse with an empty search field, so the tags are listed. Highlight one.
2. Press Ctrl+S or Command+S. The picker shows what the file would hold, including
   earlier names and aliases, and its full path. **Nothing is written yet.** Escape
   goes back.
3. Press Ctrl+Enter or Command+Return, or click **WRITE FILE**.

The file goes in your home folder with a name such as `fibril-tags-83697ffb25e8.txt`.
Only you can read it. It holds that tag and nothing else: no files, drafts, notes, other
tags or list of what you tagged. A tag under it, such as `home/kitchen` under `home`, is a
separate tag and does not go along. The catalogue does not change.

Versions before `eb8a709` saved a new tag together with the first item it was put on. Those tags
still work, but the picker will not carry them, because the file would name that item. Make a
new tag instead. Use the same version on both devices, because older versions refuse the new
files. They also cannot open a catalogue once a newer version has made a tag in it, so copy the
catalogue first if you may want to go back.

An existing file is never replaced. If your tags change while you are looking, the
review closes and you start again. The same happens if you leave the window.

On the other device:

1. Move the file into your home folder. Keep its `fibril-tags-` name and `.txt` ending.
2. If a tag filter is showing, go back or click **Remove filter** first.
   Press Ctrl+O or Command+O, or click **Open tag file**. The picker lists
   the tag files there. It opens none until you choose one with Enter.
3. Read what would change in this device's tags. **Nothing is saved yet.** Escape goes
   back to the list.
4. Press Ctrl+Enter or Command+Return, or click **ACCEPT TAGS**.

If the file or your tags change while you are looking, nothing is saved and you review
again. Accepting closes any open notes, because the tags they were opened for have
changed. It never opens a note. The tag file is left where it is. Delete it when you are done.

If the picker says the file names items, or is marked as another version, it is probably from a
different version of Hound. Put the same version on both devices and make the file again.

If you already know which file it is, open it directly. It can have any name and be in
any folder, and the picker starts on its review:

```sh
./build/tags-picker "$DIR" --receive /absolute/path/to/file
```

The file is not signed and there is no undo, so accept only files you moved yourself. The
[command line](cli.md#carry-tags-to-another-device) reads the same files, and can carry
several tags at once. The phone cannot do either yet.

The two ways do not mix. Ctrl+O lists only files named `fibril-tags-….txt` in your home
folder. A file another program released under its own name, such as `radio-01.tags`, is not in
that list. **Closing a review saves nothing**, even if you approved releasing the file. The
file stays where it is, and you open it again from the program that released it, or with
`--receive`.

### From another program

A program that keeps a [draft](editor-api.md) here can open the picker for one job.
The window has no search field and closes when the job is done.

| Command | Job |
| --- | --- |
| `tags-picker DIR --carry DRAFT_ID` | Carry one tag of that draft. With one tag it starts on the review. With several it lists only those. |
| `tags-picker DIR --receive ABSOLUTE_FILE [BLAKE3]` | Review one tag file and accept it. With a digest, only that exact file is shown. |

| Exit | Standard output | Meaning |
| --- | --- | --- |
| 0 | The new file's absolute path, or `ok` after `--receive` | Written, or accepted. `ok` also covers a file with nothing new. |
| 2 | `cancelled` | Closed without writing or saving |
| 2 | Nothing | The command was wrong, for example a digest of the wrong length. No window opened |
| 1 | `unknown` | A save may not have finished. Review the file again. |
| 3 | Nothing | The catalogue, draft or window could not be opened |

If someone already approved the file, for example when Circulation released it, pass the
BLAKE3 digest they approved, as 64 lowercase hex digits. The picker checks it on the bytes it
is about to review, every time it reads the file. A different file is never shown or accepted, and
closing answers `cancelled`. Do not work out the digest from the file just before opening the
picker, because that would accept a swapped file. The digest does not accept the tags. You still do that.

Treat any other answer as unknown too. The draft ID only finds the tags. No item's ID
goes in the file. If you leave the window the review closes, and Enter opens it again. A path
says where the file is, not that anyone received it.

[Circulation](https://github.com/phren0logy/blood-circulation/blob/main/docs/paired-link.md#release-directly-to-a-picker)
can check the exact bytes on the way. Its approval and Hound's review are separate, and
you need both.

## In a terminal

`tags-tui` takes the same arguments, returns the same exit codes and prints
the same one-line result as the window. It needs no graphics libraries.

```sh
blood build console.main --opt 1 -o build/tags-tui
./build/tags-tui "$DIR" --notes "$NOTES" 0 first.md
```

| Action | Key |
| --- | --- |
| Attach the selected tag | Ctrl+S |
| Search by words, open a tag or preview a passage | Enter |
| Run the chosen model or online search | Ctrl+G |
| Change between local, online and both | Ctrl+T |
| Review the highlighted tag for another device, then write its file | Ctrl+S, then Ctrl+G |
| List tag files from another device. Enter reviews one, and the second key accepts it | Ctrl+O, then Ctrl+G |
| Close all notes | Ctrl+R |
| Next layout, or use this one for every task | Ctrl+L, F2 |
| Open a numbered tag link in Sonar | Alt+1 to Alt+6 |
| Back, or cancel at once | Escape, Ctrl+C |

Many terminals cannot tell Ctrl+Enter from Enter, so attaching and sending have
keys of their own. A terminal that sends Ctrl+J or Alt+Enter instead does nothing here. Ctrl+Enter and Ctrl+Shift+L also work where the terminal
reports them. There is no Ctrl+K step: a terminal has no new window to lose the
first key to. Otherwise the rules are the same. A suggested tag (○) must be
selected (●) with Down before Ctrl+S attaches it, and the full name shows beside
the key even when its row is shortened. Pasted text only fills the field. Leaving
the terminal, where it reports that, clears the selection and the results.

Some terminals send a held key as separate presses. After Ctrl+G, wait 0.7
seconds without that key before it can send again.

The picture goes to the terminal and only the result goes to standard output,
so `result=$(./build/tags-tui "$DIR" "$DRAFT_ID")` works. Without a terminal it
exits with code 3. It asks for at least 40 columns by 18 rows, and the tag
links need 100 by 20. Long rows are shortened in the middle. If that makes two passages
look the same, each starts at the words that differ and ends with its range.

## Choose a search method

| Method | Set up with | Run with | Where note text goes |
| --- | --- | --- | --- |
| Words | Nothing | Enter | Stays in the picker |
| Local model | `--worker` | Ctrl+Enter | A program on this computer |
| Online | `--online` | Ctrl+Enter | The service you name |
| Local + online | Both options | Ctrl+Enter | Both |

With both set up, the picker starts on Local. Ctrl+T changes the method while
no search is running. Every method checks grants and sources again before
showing results. If a model or service fails, press Enter to search by words.

## Online search

**Use invented notes only for now.** Blood describes its own encryption code as
early, unaudited and not for production. The service can also keep what it
receives. Tags, file names, handles and passage numbers are not sent, but the
words you type after the tag and the full text of the passages are.

Hound has no default service and no code for any one company, except that
Gemini has a format of its own. Pick the format the service documents. Set
`FORMAT`, `URL` and `MODEL`, and put the key in `FIBRIL_ONLINE_KEY`.

| `FORMAT` | What is sent | How results are ordered |
| --- | --- | --- |
| [`rerank`](../online/rerank.blood) | Query and passages together | The service scores each passage against the query |
| [`embeddings`](../online/embed.blood) | One list, query first, in OpenAI's format | Hound compares the returned vectors |
| `embeddings-roles` | The same, plus `input_type`. The query goes first, then the passages | Hound compares the returned vectors |
| `gemini` | One batch, with Google's search prefixes | Hound compares the returned vectors |

| Service | `FORMAT` | `URL` | Example `MODEL` | Checked with the real service |
| --- | --- | --- | --- | --- |
| [Cohere](https://docs.cohere.com/reference/rerank) | `rerank` | `https://api.cohere.com/v2/rerank` | `rerank-v5.0-pro` | Yes |
| [Cohere, OpenAI format](https://docs.cohere.com/docs/compatibility-api) | `embeddings` | `https://api.cohere.com/compatibility/v1/embeddings` | `embed-v5.0-fast` | Yes, one request |
| [OpenAI](https://developers.openai.com/api/docs/guides/embeddings) | `embeddings` | `https://api.openai.com/v1/embeddings` | `text-embedding-3-small` | No |
| [Ollama](https://docs.ollama.com/openai) on this computer | `embeddings` | `http://127.0.0.1:11434/v1/embeddings` | One you installed | No |
| [Perplexity](https://docs.perplexity.ai/docs/embeddings/quickstart) | `embeddings-roles` | `https://api.perplexity.ai/v1/embeddings` | `pplx-embed-v2-context-0.6b` | No |
| [Voyage](https://docs.voyageai.com/reference/embeddings-api) | `embeddings-roles` | `https://api.voyageai.com/v1/embeddings` | `voyage-4` | No |
| [Gemini](https://aistudio.google.com/docs/embeddings) | `gemini` | `https://generativelanguage.googleapis.com/v1beta/models/gemini-embedding-2:batchEmbedContents` | `models/gemini-embedding-2` | No |

Other services that follow one of these formats need no change to Hound.
Prefer `rerank` where a service offers it: it reads the question and passage
together. Embeddings are recomputed for every search and never saved.

```sh
blood build online.main --opt 1 -o build/online-search
./build/tags-picker "$DIR" --online "$PWD/build/online-search" "$FORMAT" "$URL" "$MODEL" --notes "$NOTES" 0 first.md
```

Add `--worker` before `--notes` to have all four methods. The picker shows
the host before you search. The address must be `https://` with a lowercase
host, a path and no user name, query or fragment. Plain `http://127.0.0.1` is
allowed for a server on this computer. An `https://` server on a private
network address is refused. The key goes only to the online worker
and never on a command line.

Each request sends one to eight granted passages from the tag, up to 4096
bytes, exactly as for the local model. Each new key press sends each text once.
Holding the keys sends nothing more, and a new method must appear on screen
before it can run. The worker follows no redirect and never retries. A reply
that omits, repeats or invents a passage is refused whole. Run alone, the
worker says why it failed: `Connection` when no reply arrived, or `Status` with
the service's own code, such as 401 for a bad key. The picker shows only that
the search failed. It waits up to 60 seconds. Escape stops the wait
but cannot take back text that was already sent.

**Local + online** runs the local model first. If it fails, or the notes or
access change meanwhile, nothing is sent. Each result shows its place in both
lists, such as `local 1 · online 3`. The lowest total comes first. Neither
method counts for more, and scores from different models are never compared.
If either search fails there is no combined result. In one [trial of 20
questions](../CLAIMS.md#harder-search-comparison-on-c95d6fb--sampled) it found
nothing that either model method alone did not.

## Optional local search

The picker calls this “Local model” and labels its results “Local MaxSim”.
This experiment ranks the complete eligible pool in a chosen tag scope,
not just the lexical matches.
A [separate worker](../lab/README.md#onnx-worker) encodes the query and
passages and ranks them with MaxSim. Download its model files first. It runs
with your user permissions and receives the query, passage IDs and text
over stdin. Use only a trusted executable and approved inputs.

```sh
(cd lab/onnx && cargo build --release --locked)
./build/tags-picker "$DIR" --worker "$PWD/lab/onnx/target/release/onnx-search" --notes "$NOTES" 0 first.md 1 second.md
```

Activate the field, type `#home where can I borrow a novel?` and press
Ctrl+Enter or Command+Return.
This searches one to eight granted current passages, with a 4096-byte
UTF-8 input limit including IDs and delimiters. A lone carriage return in a
passage is refused. Nothing is shortened to fit. Rebuild the worker and
picker together.

Within a request the worker encodes byte-identical document inputs once.
Each passage keeps its ID and source range. Query encoding stays separate.
No embedding is reused across requests.
The picker passes only `HOME` and `BLOOD_THREADS=4` to the
worker. The ONNX worker always uses four threads. It receives your question without
the tag, and each passage as one line. Hound keeps the original Markdown and byte
ranges for the results. Oversize requests and
truncated encodings fail as a whole. Use Enter to search by words, including
while the worker is busy or after a failed model request. The picker stops
the worker after 180 seconds and discards partial results. A valid request
can exceed that deadline. Escape stops the worker. Editing, composing,
leaving the window and Ctrl+R also cancel it. Enter on a result previews it.
A lexical miss never starts the worker. See the [request checks](../tags/semantic.blood)
and [cancellation tests](../desktop/polling_tests.blood).

## What has been tested

The `c086200` builds were installed on 2026-12-29 and `35f9276` on 2026-12-30. The command `fibril` and the picker come
from the same commit on each machine.

| Machine | Commit | Installed | Checked | Not checked |
| --- | --- | --- | --- | --- |
| beefmarchy, Linux | `35f9276` | CLI and picker | CLI. The picker passed the private desktop trial. | Your live desktop, a real GPU |
| Mac | `35f9276` | Two CLI copies and two picker copies | CLI, launchers in a sandbox, linked libraries, the terminal picker with a [swapped file](#from-another-program) | Any window |
| Strix, Linux | `c086200` | Two CLI copies and the picker | CLI, the private desktop trial and, in a terminal picker built for the check, a [swapped file](#from-another-program) | Your live desktop, a real GPU, opening it from Marrow |

Marrow reports that its paired check on beefmarchy passed with the earlier `c086200` files and
its own `aa09650`, in a private window. That includes opening a released tag file with its digest. It also includes [typing with an input method](../CLAIMS.md#blood-0027),
which failed with `eb8a709`.
It also reports that shared tag browsing
in Marrow `82ffb0f` passed in isolation with the `5cc4d22` command. Strix last passed with the picker from `1b91b8e`. One run there failed for an
unknown reason and a second [passed](../CLAIMS.md#combined-search-across-a-tag-change--tested).
On the Mac only the command was checked with Marrow. The picker window was not opened.
There is no phone app to install. The Linux tests did not
exercise [keyboard loss without leave](wayland-keyboard-loss.md). For the earlier
pair, Marrow `a507205` and Fibril picker `0d8de63`, Marrow reported
one offscreen Mac pair test on 2026-12-29, using test builds of the same
revisions. Cancel, stale refusal and retry passed. It did not use the installed
apps, a visible window, physical keys or an input method. General release is on hold.

## Linux process checks

If your default Blood is not the pinned version, set [`PATH`](../README.md#verification) first.
After the normal verification workflow builds the CLI, run
`blood run tags_workflow.main -- desktop "$PWD/build/tags-picker"` on Linux with
Sway, wtype, Foot and the renderer available. The trial creates a private
headless compositor, keyboard and catalogue. It uses no global shortcuts.
Before replacing an installed picker, build `build/tags` as in the
[Quick start](../README.md#quick-start), then run
`blood run tags_workflow.main -- install-check "$PWD/build/tags-picker" "$INSTALLED"`
outside any build sandbox. `INSTALLED` is the absolute path of the file it would replace.
The check copies the new picker to a disposable folder laid out like the installed one.
It fails if the picker cannot find its library there. On Linux it also refuses a picker
built without input method support, and runs the `desktop` trial. The installed file is not touched. On a Mac no window is
opened, so it checks only that the picker starts.

On a Mac, check launchers with
`blood run tags_workflow.main -- contained "$TEST_HOME" "$PROGRAM"`. Copy the launcher and
a new store into `TEST_HOME` first, outside your home folder. The program cannot
read or change your home folder or run `open`, so it cannot start Terminal that way.
You can pipe commands to it. It is stopped after five seconds.

Run `blood run tags_workflow.main -- hotplug "$PWD/build/tags-picker"` to test ten
pairs of new keyboards with and without the activation shortcut.
Without activation, the draft must stay untagged at revision 8. Immediate
activation must attach exactly café/Δ at revision 9. Cancellation in this
second case fails the trial even if no incorrect tag was written.

Run `blood run tags_workflow.main -- desktop-pointer "$PWD/build/tags-picker"` to test
clicks. It adds a virtual mouse to the private compositor and clicks through 36
cases across the three layouts. Add `Relay`, `Sonar` or `Press` to run one
layout, so the three can run at the same time.

Earlier pickers, including `90baa57`, attached with plain Enter. After rolling
back to one, use the guide saved with it.

Run `blood run tags_workflow.main -- desktop-online "$PICKER" "$ONLINE" "$PROBE"`
with absolute paths to the picker, the online worker and `probe.main` built in
`lab`. It counts the requests that reach a server on this computer after Enter,
Ctrl+Enter, Ctrl+T then Ctrl+Enter, and Ctrl+Enter held for 1.5 seconds.

Run `blood run tags_workflow.main -- terminal "$PWD/build/tags-tui"` with tmux to check
the terminal picker in a private session: cancel, browse and attach, each with
its exit code, captured output and catalogue bytes. It also searches a note
in several scripts, opens the second of two equal matches and checks that editing
the note removes it from the screen.

See [the process checks](../workflow/seat.blood) and [historical results](../CLAIMS.md#desktop-and-retrieval-evidence).
Initial keyboard arrival and loss of an already focused keyboard are separate cases.
