<p align="center"><img src="./crates/app/icons/128x128@2x.png" alt="Handpic" width="128"></p>

<p align="center">English | <a href="./README.ja.md">日本語</a></p>

# Handpic

A culling app for going through the RAW files you shot, fast, and deciding what
to keep and what to throw away.

- It reads only the JPEG previews embedded in the RAW files, so paging through a
  folder of thousands of shots never keeps you waiting.
- Stars, picks / rejects and color labels are written to sidecar files that
  tools that read XMP sidecars, such as Lightroom, and DxO PhotoLab can read.
  The RAW files themselves are never written.
- There is no developing and no editing. It does one thing: choosing.

For the supported formats, see [Compatibility](#compatibility); for the
verified cameras, see [docs/humans/cameras.md](./docs/humans/cameras.md).

## Getting started

### Install

Run one line in a terminal. It installs the latest release where Handpic
updates itself, with no first-launch permission step:

- **macOS** (Apple Silicon or Intel; installs `/Applications/Handpic.app`)
  and **Linux** (x86_64; installs `~/.local/bin/handpic`, needs Python 3):

  ```sh
  curl -fsSL https://raw.githubusercontent.com/minodisk/handpic/main/install.sh | sh
  ```

- **Windows** (in PowerShell; installs into `%LOCALAPPDATA%\Programs\Handpic`):

  ```powershell
  irm https://raw.githubusercontent.com/minodisk/handpic/main/install.ps1 | iex
  ```

Or download the file for your OS from the latest release (2.0.0 or later) on
the [Releases page](https://github.com/minodisk/handpic/releases):

| OS                   | File                                                                                    |
| -------------------- | --------------------------------------------------------------------------------------- |
| macOS, Apple Silicon | `Handpic-<version>-macos-arm64.dmg`                                                     |
| macOS, Intel         | `Handpic-<version>-macos-x86_64.dmg`                                                    |
| Windows              | `Handpic-<version>-windows-x64-setup.exe` (or the portable `…-windows-x64.zip`)         |
| Linux                | `Handpic-<version>-linux-x64.tar.gz` with `install.sh` (or `handpic_<version>_amd64.deb`) |

Handpic is not signed by Apple or Microsoft, so the first launch of a
downloaded file needs your permission once:

- **macOS**: on macOS 15 and later, after the first launch is blocked, open
  System Settings → Privacy & Security → Open Anyway. On macOS 14 and earlier,
  right-click `Handpic.app` → Open. Or run
  `xattr -d com.apple.quarantine /Applications/Handpic.app` once.
- **Windows**: in the SmartScreen warning, More info → Run anyway.

Either way, Handpic then updates itself. How to install each file, and how updates
work, is in [docs/humans/usage.md](./docs/humans/usage.md#installing). To
build from source instead, see [CONTRIBUTING.md](./CONTRIBUTING.md).

**If you used the earlier app** (up to 1.10.0, then called Riffle): it does
not update to this one. Install Handpic as above. Your judgments are in the
sidecars and your settings are taken over once; see
[docs/humans/usage.md](./docs/humans/usage.md#from-the-earlier-app) for what
a new install picks up.

### First steps

1. Open the settings (`Cmd+,` / `Ctrl+,`, or the gear at the right end of the
   title bar) and choose your developing software on the `Sidecar` page:
   Lightroom (XMP, the default), DxO PhotoLab, or both, and for Lightroom
   also the language its menus are in, so the color labels match its names.
2. Drop a folder onto the window (or open one with `Cmd+O` / `Ctrl+O`). To
   start from a memory card, set the destination on the settings' `Import`
   page, right-click the card in the folder tree and choose `Import…`; the
   first date folder opens while the copy runs.
3. Page through the shots with `←` `→`, give stars with `1`-`5` and reject with
   `x`.
4. When the focus is in doubt, press `z` for the 1:1 view and check the focus
   point.

Judgments are saved to the sidecars as you go, so there is nothing to save.
When you are done, they are picked up by tools that read XMP sidecars and by
DxO PhotoLab.

### Example workflow

1. Open the camera's RAW folder and cull it: stars for the keepers, `x` for
   the rest ([Key features](#key-features)).
2. Open the folder in Lightroom or DxO PhotoLab, which read the judgments from
   the sidecars ([Working with other software](#working-with-other-software));
   develop the keepers and export them as JPEGs.
3. Right-click the export folder in the folder tree and choose
   `Sequence JPEG Timestamps…` to make `<folder>-sequenced/`
   ([Key features](#key-features)).
4. Open `<folder>-sequenced/` in Handpic; it opens view-only, so you can check
   the order ([Key features](#key-features)).
5. Upload `<folder>-sequenced/` to Google Photos.

## Key features

- **Folder tree**: the left pane browses home and the mounted volumes; click
  a folder to open it. The click also gives the tree the keyboard:
  `ArrowUp` / `ArrowDown`, `Home` / `End`, `Space`, `Enter` and typing a
  name move through, expand and open folders, with the culling keys off
  until `Escape` (`←` / `→` still page the strip). Right-click a folder
  to reveal it in Finder / File Explorer / the file manager, copy its
  path or name, rename it with `Rename…` or after its photos' capture date
  with `Rename by Capture Date…` (one `YYYY-MM-DD` folder, or one sibling
  folder per date when they span several), rewrite its sidecars from
  Handpic's index with `Rewrite Sidecars from Index…` (patching only the
  judgments, so Lightroom's and PhotoLab's edits stay) or move them to the
  Trash with `Delete Sidecars…`; a slow second click on the
  open folder's name renames it too. The name is edited in place: `Enter`
  or a click away renames, `Escape` cancels, and the index, the ratings
  and the remembered position follow the folder, which reopens under its
  new name when it was the open one.
- **Import from a card**: right-click a memory card, or any folder, in the
  folder tree and choose `Import…` to copy its RAW files, its JPEGs and the
  sidecars next to the RAW files into one folder per capture date, under the
  root and the pattern set on the settings' `Import` page (`%Y/%F` by default,
  so `2026/2026-10-24`). Videos stay behind and the card is never modified.
  A preview lists what will be copied; what is already there is skipped,
  a same-named file of another size is listed and never overwritten, and
  files without a capture date are listed and skipped. The first date folder
  opens as the run starts and fills as files land, so culling starts while
  the copy runs ([details](./docs/humans/usage.md#features)).
- **Filmstrip**: thumbnails run along the bottom; click one to show it.
  `Cmd+click` / `Ctrl+click` adds or removes one, `Shift+click` and
  `Shift+←` / `Shift+→` select a range, `Cmd+A` / `Ctrl+A` selects every
  file the filter shows, and every judgment applies to the whole selection.
  Right-click and choose `Move to Trash…` to move the
  file, or the whole selection, to the Trash with its sidecars after a
  count-only confirmation (filter to the rejects and select all to clear
  them out). Nothing is deleted: one `Cmd+Z` / `Ctrl+Z` brings the whole move
  back with the judgments, and `Cmd+Shift+Z` / `Ctrl+Shift+Z` moves it to the
  Trash again.
  When the disk is full, `Delete Permanently…` removes them with their sidecars
  instead of moving them: there is no Undo, and only a mouse click on its
  confirmation goes ahead.
  The right-click menu also reveals the file in Finder / File Explorer,
  copies its path or file name (every selected file's, one per line) and
  sets the flag, the stars or the color label, checked from the shown file.
  `Ctrl+Alt+ArrowDown` (`Alt+Cmd+ArrowDown` on macOS) hides the filmstrip,
  `…ArrowLeft` the folder tree, `…ArrowRight` the meta pane and `Tab` both
  side panes, to give the viewer more room; dragging a pane's edge resizes
  it. The meta
  pane's `Maker note` group shows the Sony AF, drive, stabilization and
  picture settings.
- **1:1 focus check**: `z` shows the image at 1:1, centered on the focus point.
  Paging keeps the zoom.
- **Focus peaking**: `e` lights the image's strong edges in red over the
  preview and the 1:1 view, so the in-focus plane stands out at a glance.
- **Focus mark**: `f` draws the AF frame the camera used around a crosshair on
  its focus point when the camera records the frame, the crosshair alone when
  it records only a point, and nothing without an AF point or on manual-focus
  shots (see [What the camera records](./docs/humans/cameras.md)). The mark's
  color judges the face nearest the AF point, or, without an AF point or on
  manual focus, the largest face Handpic finds anywhere on the preview, so
  such a frame can be bright green or gray although it shows no crosshair. The mark is
  bright green for a good photo, one likely not a miss: the eyes sharp on the
  file's full-size embedded JPEG, which shows softness the smaller preview
  hides (a sharpness of 0.162 or more), the eyes open (an openness of 41 or
  more) and the face toward the camera (turned no more than 35° and tilted no
  more than 45°), with a face mesh that sits on the face and a face the
  frame's edge does not cut. The mark is gray when a face was judged and its
  eyes are clearly soft at full size (a sharpness under 0.110); and white for
  everything else (a judged face between the two or one that misses a good
  cut, a file with no JPEG larger than the preview to measure on (RAF, ORF,
  an HDR PQ CR3, and the Sony bodies whose largest embedded JPEG is the
  preview, such as the α7R IV and the α6400), no face found near the AF
  point, or anywhere without one, or not computed yet). Both thresholds come
  from one body (ILCE-7M5). The good one was checked on three folders and on
  a separate hand-labeled set, where the author judged 5 of the 145 good
  frames sharp under it (a few sharp frames can leave good), and it misses
  soft frames at high ISO. The gray one was set on 281 frames the author
  rated for whether the focus plane is on the eyes: 3 of the 154 in-focus
  frames and 13 of the 88 clearly missed ones fall under it, so gray means
  clearly soft, not every miss. On those frames the full-size sharpness told
  the in-focus frames from the rest better than the preview-based in-focus
  probability it replaced (AUC 0.69 against 0.62). Bright green is selective
  by design (29 of those 154 in-focus frames are under its sharpness cut
  alone) and means good only. A frame with no face stays white, since on the author's folders the
  sharpness score barely told picks from the rest on such frames.
  The camera's face tracking no longer colors the mark. The cue is computed
  in a second pass right after the thumbnails, so the marks turn from white
  as it runs, the files on screen first (the passes run below normal
  priority, so the viewer comes first when they compete for the CPU; a third
  pass, `checking faces` on the status line, then checks the eyes of every
  face of the frames where the second counted at least two confident faces
  of about the judged face's size, the judged face and one more, a number
  the settings' `Culling` page sets from 2 to 20, lowering it checking the
  open folder's frames that now qualify); the strip marks each bright green or gray file
  with an icon at the cell's bottom-left in the mark's color (a smiling face
  on a good photo, a frowning face on gray, none on white), the meta pane
  shows the full-size sharpness of those eyes as `Eye focus`, whether that
  face's eyes are open and how open (0 to 100) as `Eyes` and the face's
  yaw, pitch and roll as `Yaw`, `Pitch` and `Roll`, all stored by the same second pass
  for the judged face, and the filter menu's `Face focus` section (`Good` / `Neutral` /
  `Low`) narrows the strip by the state, its `Eyes` section (`Open` / `Closed` / `Unknown`) by the stored eye
  state (a file without one, such as a shot with no face found, is
  `Unknown`), and by its `Anyone closed` / `Anyone soft` items, the frames
  where the third pass found at least one face with closed or soft eyes
  (never a frame under the group number). A frame whose judged face (the one nearest the AF point, else
  the largest confident face) the same pass stored as `Closed` gets an
  amber eye-off icon at the cell's bottom-left, right of the face icon's
  place, filling in as the pass runs; on a frame that reached the group
  number, the same icon also marks a blink the third pass found on any
  face, and the meta pane shows `Faces judged`, `Faces with closed eyes`
  and `Faces with soft eyes` (faces of 60 px or more and a detection score
  of 0.6 or more, 0.8 on a frame with an AF point, at most eight, so a frame without the mark can still hold
  an unjudged blink), next to `Similar faces`, the second pass's count of
  same-size faces, shown on every frame to help choose the number; on a
  frame under the number (by default one with no second face of that size)
  the icon judges the one face only, and a face under 60 px is not judged. The mark also draws the faces
  Handpic detects near the AF point as a cyan box with a cyan dot on each eye,
  the nose tip and the mouth corners and a label beside it (the detection
  score, the box size and the distance between the eyes, in preview pixels),
  a moment after `f`, since the detection runs when the frame is shown, and
  the face the `Eyes` row judged also gets the outline of its face parts (face
  oval, eyes, brows, nose, lips) and, when the eyes are judged open, the
  irises, in magenta, a moment after that row.
- **Offline face detection**: faces and eyes are found by the bundled
  [YuNet](https://github.com/opencv/opencv_zoo/tree/main/models/face_detection_yunet)
  model (MIT license); whether the eyes of the shown file's subject are
  closed is judged by the bundled
  [MediaPipe Face Landmarker](https://ai.google.dev/edge/mediapipe/solutions/vision/face_landmarker)
  face mesh (Apache-2.0, converted to ONNX from Google's TFLite). Both run
  locally with no network access. The strip's
  focus mark icons, also on the filter menu's `Good` and `Low` items, are
  [Lucide](https://lucide.dev)'s `scan-face` and the same with its mouth
  turned down, and its closed-eyes mark Lucide's `eye-off` (ISC license).
- **HDR PQ (HEIF) CR3 previews**: the HEVC previews of Canon CR3 files shot
  with HDR PQ on are decoded by the bundled
  [hpvcd](https://github.com/awxkee/hpvcd) (BSD-3-Clause OR Apache-2.0).
- **Bursts**: frames shot within 1 s of each other share a band and a
  count badge on the strip; `ArrowUp` / `ArrowDown` jump between bursts,
  `Alt+ArrowLeft` / `Alt+ArrowRight` step through the frames of one and stop at
  its ends, and `Shift+x` rejects the rest of one. Cameras that record no
  sub-second capture time are grouped by whole seconds (see
  [What the camera records](./docs/humans/cameras.md)).
- **Sequence JPEG Timestamps**: after culling in Handpic and exporting the keepers
  as JPEGs from your RAW developer, right-click the export folder in the
  folder tree and choose `Sequence JPEG Timestamps…` to space the capture
  times of a burst one second apart, so Google
  Photos, which ignores sub-second times, keeps the frames in shooting order.
  Files are ordered by capture time, then sub-second time, then file name, so a
  folder exported from two bodies interleaves correctly. A preview shows the
  new times first. The result is a complete copy in `<folder>-sequenced/` next
  to the export folder, which is shown in your file manager when the run ends;
  the originals are never touched, and running it again rebuilds the copy from
  the original times.
- **JPEG-only folders**: a folder that holds only JPEGs, such as a
  `<folder>-sequenced/` output, opens view-only, so its order and capture
  times can be checked in Handpic: thumbnails, the preview and the EXIF rows,
  in capture-time order. Stars, flags, color labels, sidecars and the focus
  cue do not apply there.
- **Appearance**: the settings' `Appearance` page follows the system's light
  or dark mode or keeps one, with a theme of its own for each. The window
  reopens where it was, with the last folder open and the panes as they were.
- **MCP companion**: an MCP client, such as an AI assistant, can follow along
  while you cull: read what Handpic shows, look at a preview, move the view,
  record stars, picks / rejects and labels the way the keys do, and start the
  menus' operations. It is off by default and listens on this computer only;
  a move to the Trash or a folder operation it asks for opens Handpic's
  dialog for you to confirm, unless you allow it on the settings' `MCP` page,
  and a permanent delete always asks you (see [MCP companion](#mcp-companion)).

Every feature, and the full key reference, is described in
[docs/humans/usage.md](./docs/humans/usage.md) ([Keys](./docs/humans/usage.md#keys)).

## Working with other software

Judgments are saved in a sidecar file next to the RAW. The format is chosen on
the settings' `Sidecar` page (Lightroom (XMP) until you choose):

- **Lightroom (XMP)**: `FOO.ARW` gets `FOO.xmp`, the format Lightroom
  and others read. Picks and rejects are written as `xmpDM:good` and color
  labels as both `photoshop:LabelColor` and `xmp:Label`, the way Lightroom
  writes them. The name written to `xmp:Label` can be set per color in the
  settings.
- **PhotoLab (.dop)**: `FOO.ARW` gets `FOO.ARW.dop`, which holds picks and rejects too.
- **Both**: every judgment goes to `FOO.xmp` and `FOO.ARW.dop` alike, for
  developing in Lightroom and PhotoLab from one culling pass. When a folder
  opens, whichever of the two was modified last is read back, so a later
  edit in either tool is picked up. Switching to Both rewrites nothing: a
  file's two sidecars can disagree until it is judged again.

A sidecar created by other software is edited in place: everything except the
stars, the flag and the label (develop settings, keywords, ...) is left
untouched.

Two RAWs of the same stem with different extensions in one folder (`FOO.ARW`
and `FOO.DNG`) share `FOO.xmp` and are not supported: they share one
judgment. Moving one of them to the Trash or deleting it permanently keeps
the shared `FOO.xmp` for the other, and the undo of that move brings back
only the RAW and its `FOO.ARW.dop`; the `FOO.xmp` goes only when every RAW
sharing it goes in the same run. Use the PhotoLab (.dop) format alone from the start, which writes one
`FOO.ARW.dop` per RAW, with no `FOO.xmp` in the folder (**Both** writes the
shared `FOO.xmp` too, and Handpic moves an existing `FOO.xmp` to the Trash with the last of those RAWs whichever
format is chosen), or keep such RAWs in separate folders.

### Lightroom

- Lightroom (not Classic) reads the XMP Handpic wrote when the photos are
  imported.
- A rating, flag or color label changed in Lightroom is written back to the
  `.xmp` next to the RAW by Lightroom itself; unlike Lightroom Classic, no
  `Ctrl+S` or auto-write setting is needed. Handpic picks the change up when
  the folder is opened.
- Verified with Lightroom 9.5.1 on Windows.

### Lightroom Classic

- Lightroom Classic reads the XMP Handpic wrote when the photos are first
  imported.
- After import it does not re-read a sidecar Handpic changed, not even on
  restart. For the selected photos, right-click them in the Library grid and
  choose `Metadata > Read Metadata from File`. For a whole folder, right-click
  the folder, choose `Synchronize Folder...`, check
  `Scan for metadata updates` and click `Synchronize`.
- Lightroom Classic does not write XMP by default. `Ctrl+S`
  (`Metadata > Save Metadata to File`) writes it for the selected photos, or
  turn on `Catalog Settings > Metadata > Automatically write changes into XMP`.
- Color labels are matched by name against Lightroom Classic's color label
  set (`Metadata > Color Label Set > Edit...`). Either rename that set's labels
  to `Red`, `Yellow`, `Green`, `Blue` and `Purple`, or set Handpic's label names
  in the settings to the names in the set. Presets for Lightroom's localized
  default sets are provided (every UI language Lightroom Classic ships);
  adding a language is [one JSON file](./crates/core/i18n/README.md).

### DxO PhotoLab

- PhotoLab recognizes an image by the identifiers in its `.dop`. Once
  PhotoLab has seen an image (opening its folder is enough, even if no `.dop`
  was written), a new `.dop` with identifiers it does not know is imported as
  a virtual copy that carries Handpic's judgment, while the master keeps its
  own.
- So when Handpic creates a `.dop`, it reads the image's identifiers from
  PhotoLab's database (on Windows the newest
  `%APPDATA%\DxO\DxO PhotoLab N\Database\PhotoLab.db`, on macOS the newest
  `~/Library/DxO PhotoLab vN/DOPDatabaseVN.dopdata`) and writes them into it,
  and PhotoLab applies the judgment to the master. On macOS, folders under
  `/Volumes` are not looked up yet and so still get random identifiers.
- When the database is not found (without PhotoLab installed) the new `.dop` still works: PhotoLab imports it as the master, unless it
  had already seen the image, in which case the judgment lands on a virtual
  copy.
- A `.dop` that already exists is edited in place as before.
- Verified with PhotoLab 10.0.1 on Windows.

### MCP companion

Handpic can serve an [MCP](https://modelcontextprotocol.io/) endpoint for an
MCP client (an AI assistant, say) to sit beside you while you cull. It is off
by default: turn on `Let MCP clients connect` on the settings' `MCP` page,
which starts the server at once and at every later launch, and shows its
address and whether it is running (see
[docs/humans/usage.md](./docs/humans/usage.md#mcp-companion)). The server
listens on this computer only, at:

```text
http://127.0.0.1:41917/mcp
```

That URL is all a client that speaks MCP over Streamable HTTP needs. Two
examples:

- **Claude Code**:
  `claude mcp add --transport http handpic http://127.0.0.1:41917/mcp`
- **Claude Desktop**: add this to `claude_desktop_config.json`. It relays
  through `npx -y mcp-remote`, so it needs Node.js; a direct `url` entry has
  not been verified.

  ```json
  {
    "mcpServers": {
      "handpic": {
        "command": "npx",
        "args": ["-y", "mcp-remote", "http://127.0.0.1:41917/mcp"]
      }
    }
  }
  ```

What the tools do is described in
[docs/humans/usage.md](./docs/humans/usage.md#mcp-companion).

## Compatibility

Anything unchecked has not been verified yet. Reports of how it went for you
are very welcome.

### OS

- macOS (Apple Silicon)
  - [x] 26
- Windows
  - [x] 11
- Linux
  - [x] Ubuntu

If it works, post in the
[OS works report thread](https://github.com/minodisk/handpic/discussions/286) in
Discussions. If it does not, open an issue from the
[OS issue template](https://github.com/minodisk/handpic/issues/new?template=os.yml).

### RAW formats

- ARW
- CR3
- DNG
- NEF
- ORF
- RAF

A folder that holds only JPEGs (`.jpg` / `.jpeg`) and no RAW file opens
view-only: thumbnails, the preview and the EXIF rows, in capture-time order,
with no stars, flags, color labels, sidecars or focus cue.

The cameras verified on a real file, what each records, and which features
that affects are listed in [docs/humans/cameras.md](./docs/humans/cameras.md). Why support is
listed per camera rather than per format is explained in
[docs/humans/raw-formats.md](./docs/humans/raw-formats.md).

If a camera not listed in [docs/humans/cameras.md](./docs/humans/cameras.md) works, post in
the
[camera works report thread](https://github.com/minodisk/handpic/discussions/287)
in Discussions. If it does not, open an issue from the
[camera issue template](https://github.com/minodisk/handpic/issues/new?template=camera.yml).
A sample file is needed to look into it, so please attach one (or link to it).
One file is enough; a landscape and a portrait shot, if possible, also let the
rotation and the focus mark be checked.

### Sidecar formats and software

- XMP
  - [x] Adobe Lightroom
  - [x] Adobe Lightroom Classic
- DOP
  - [x] DxO PhotoLab

If the stars, flags and color labels given in Handpic show up correctly in the
software, post in the
[software works report thread](https://github.com/minodisk/handpic/discussions/288)
in Discussions. If they do not, open an issue from the
[software issue template](https://github.com/minodisk/handpic/issues/new?template=software.yml).

## For developers

- Building from source: [CONTRIBUTING.md](./CONTRIBUTING.md)
- Performance measurements: [docs/humans/performance.md](./docs/humans/performance.md)

## License

Handpic is licensed under either of

- MIT license ([LICENSE-MIT](./LICENSE-MIT))
- Apache License, Version 2.0 ([LICENSE-APACHE](./LICENSE-APACHE))

at your option.

The third-party material bundled in the repository follows its own license:

- The YuNet face detection model: MIT, [crates/core/models/LICENSE](./crates/core/models/LICENSE)
- The MediaPipe Face Landmarker model and the ported face geometry data: Apache-2.0, [crates/core/models/LICENSE-mediapipe](./crates/core/models/LICENSE-mediapipe)
- The resampling ported from Pillow: MIT-CMU, [crates/core/LICENSE-pillow](./crates/core/LICENSE-pillow)
- The Nikon AF point maps taken from the Focus Points plugin: Apache-2.0, [crates/core/LICENSE-focuspoints](./crates/core/LICENSE-focuspoints)
- The themes vendored from gpui-kit: Apache-2.0, except Harper and Fahrenheit, CC BY-SA 4.0, [crates/app/themes/LICENSE](./crates/app/themes/LICENSE)
- The GPUI crates: Apache-2.0, [crates/app/packaging/NOTICE-gpui](./crates/app/packaging/NOTICE-gpui)
- The Lucide icons and the two icons derived from them: ISC, [crates/app/LICENSE-lucide](./crates/app/LICENSE-lucide)
