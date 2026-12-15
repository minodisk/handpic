<p align="center"><img src="./crates/app/icons/128x128@2x.png" alt="Handpic" width="128"></p>

<p align="center">English | <a href="./README.ja.md">日本語</a></p>

# Handpic

A culling app for going through the RAW files you shot, fast, and deciding what
to keep and what to throw away.

- It reads Sony ARW, Canon CR3, Nikon NEF, Fujifilm RAF, OM System / Olympus
  ORF and DNG files; a folder that holds only JPEGs opens view-only.
- It judges the face nearest the AF point, else the largest face: whether
  its eyes are open, whether it faces the camera and, when the file holds a
  full-size JPEG, whether the eyes are sharp. A mark shows the likely keepers
  and the clear misses, and the frames of a burst are grouped together. The
  face and eye detection runs locally with no network access.
- Stars, picks / rejects and color labels are written to sidecar files that
  Lightroom, Lightroom Classic and DxO PhotoLab read. The RAW files
  themselves are never written.
- It reads only the JPEG previews embedded in the RAW files, so paging through a
  folder of thousands of shots never keeps you waiting.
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
sidecars, and the settings start from the defaults; see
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
  a folder to open it, or move through it from the keyboard. Right-click a
  folder to reveal it, give it a color label to tell shoots apart, rename it,
  name it after its photos' capture date, or rewrite or delete its sidecars
  ([details](./docs/humans/usage.md#features)).
- **Import from a card**: right-click a memory card in the folder tree and
  choose `Import…` to copy its photos into one folder per capture date. The
  card is never modified and nothing is overwritten, and the first date folder
  opens so culling starts while the copy runs ([details](./docs/humans/usage.md#features)).
- **Filmstrip**: thumbnails run along the bottom; select several and every
  judgment applies to all of them. Move the rejects to the Trash with their
  sidecars, one undo bringing them back, and hide or resize the panes to give
  the viewer more room ([details](./docs/humans/usage.md#features)).
- **1:1 focus check**: `z` shows the image at 1:1, centered on the focus point.
  Paging keeps the zoom.
- **Focus peaking**: `e` lights the image's strong edges in red over the
  preview and the 1:1 view, so the in-focus plane stands out at a glance.
- **Focus mask**: `m` tints the sharp areas of the image green over the
  preview and the 1:1 view, so the extent of the in-focus range reads as an
  area.
- **Focus mark**: `f` shows the AF point. The mark is bright green for a likely
  keeper (eyes sharp, open, facing the camera), gray when the eyes are clearly
  soft at full size, else white (anything in between, no face, a file with no full-size JPEG such as RAF or ORF, or not computed yet); the strip's
  face and closed-eyes icons and the filter follow it. The face and eye
  detection runs locally with no network access ([rules](./docs/humans/usage.md#features)).
- **Bursts**: frames shot within 1 s of each other share a band and a badge
  on the strip; keys jump between bursts, step through the frames of one and
  reject the rest of one ([details](./docs/humans/usage.md#features)).
- **Sequence JPEG Timestamps**: right-click a folder of exported JPEGs and
  choose `Sequence JPEG Timestamps…` to space a burst's capture times one
  second apart in a copy, `<folder>-sequenced/`, so Google Photos keeps the
  frames in shooting order ([details](./docs/humans/usage.md#features)).
- **JPEG-only folders**: a folder that holds only JPEGs, such as a
  `<folder>-sequenced/` output, opens view-only in capture-time order, so the
  order can be checked in Handpic ([details](./docs/humans/usage.md#features)).
- **Appearance**: the settings' `Appearance` page follows the system's light
  or dark mode or keeps one, with a theme of its own for each. The window
  reopens where it was, with the last folder open and the panes as they were.
- **MCP companion**: an MCP client, such as an AI assistant, can follow along
  while you cull and record judgments the way the keys do. It is off by
  default and listens on this computer only; a move to the Trash or a folder
  operation waits for your confirmation unless you allow it
  ([details](./docs/humans/usage.md#mcp-companion)).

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

The third-party material bundled in the repository or in the app follows its
own license:

- The YuNet face detection model: MIT, [crates/core/models/LICENSE](./crates/core/models/LICENSE)
- The MediaPipe Face Landmarker model, converted to ONNX from Google's TFLite, and the ported face geometry data: Apache-2.0, [crates/core/models/LICENSE-mediapipe](./crates/core/models/LICENSE-mediapipe)
- The resampling ported from Pillow: MIT-CMU, [crates/core/LICENSE-pillow](./crates/core/LICENSE-pillow)
- The Nikon AF point maps taken from the Focus Points plugin: Apache-2.0, [crates/core/LICENSE-focuspoints](./crates/core/LICENSE-focuspoints)
- The themes vendored from gpui-kit: Apache-2.0, except Harper and Fahrenheit, CC BY-SA 4.0, [crates/app/themes/LICENSE](./crates/app/themes/LICENSE)
- The GPUI crates: Apache-2.0, [crates/app/packaging/NOTICE-gpui](./crates/app/packaging/NOTICE-gpui)
- The Lucide icons and the three icons derived from them: ISC, [crates/app/LICENSE-lucide](./crates/app/LICENSE-lucide)
- The HEVC decoder of HDR PQ CR3 previews, [hpvcd](https://github.com/awxkee/hpvcd): BSD-3-Clause OR Apache-2.0
