# Facts removed from the READMEs

Every fact the rewrite took out of `README.md` / `README.ja.md`, and where it
is still stated. "Features" means the bold entry of that name under
`## Features` of `docs/humans/usage.md` and under `## 機能` of
`docs/humans/usage.ja.md` (both languages hold it unless noted). No fact was
missing from the usage guides that belongs there; the two facts missing from
every document went into the License list of both READMEs.

## Lead

- [x] Lightroom as an example of "tools that read XMP sidecars": `## Working with other software` of both READMEs (unchanged); the lead now names Lightroom, Lightroom Classic and DxO PhotoLab, the verified software of `## Compatibility`.

## Folder tree

- [x] The tree's keys (`ArrowUp` / `ArrowDown`, `Home` / `End`, `Space`, `Enter`, typing a name), the culling keys off until `Escape`, `←` / `→` still paging the strip: Features, **Folders** / **フォルダー**.
- [x] Reveal in Finder / File Explorer / the file manager, copy path or name: Features, **Folders** / **フォルダー**.
- [x] `Rename…`, the slow second click, `Enter` / a click away / `Escape`, the index, ratings and remembered file following, the reopen under the new name: Features, **Folders** / **フォルダー**.
- [x] `Rename by Capture Date…`, one `YYYY-MM-DD` folder or one sibling per date: Features, **Rename by Capture Date…**.
- [x] `Rewrite Sidecars from Index…` patching only the judgments, `Delete Sidecars…` moving them to the Trash: Features, **Rewrite Sidecars from Index… and Delete Sidecars…** / **Rewrite Sidecars from Index… と Delete Sidecars…**.

## Import from a card

- [x] Any folder, not only a card; RAW files, JPEGs and sidecars copied; the root and pattern of the `Import` page, `%Y/%F` giving `2026/2026-10-24`; videos left behind; the preview; existing files skipped, a same-named file of another size listed and never overwritten, files without a capture date listed and skipped; the first date folder filling as files land: Features, **Import…** and its sub-entries (ja **設定**、**使えるパターン**、**コピーするもの**、**プレビュー**、**既存のフォルダー**、**インポート中のカリング**).

## Filmstrip

- [x] Click to show, `Cmd+click` / `Ctrl+click`, `Shift+click`, `Shift+←` / `Shift+→`, `Cmd+A` / `Ctrl+A`, judgments on the whole selection: Features, **Filmstrip** / **フィルムストリップ**.
- [x] `Move to Trash…` with the sidecars after a count-only confirmation, filtering to the rejects and selecting all, `Cmd+Z` / `Ctrl+Z` bringing the move back with the judgments, `Cmd+Shift+Z` / `Ctrl+Shift+Z` redoing it: Features, **Move to Trash…**, **Undo** and **Redo** (the same entries in ja).
- [x] `Delete Permanently…` with no undo and only a mouse click confirming: Features, **Delete Permanently…**.
- [x] The right-click menu's reveal, copy path / file name (one per line), flag / stars / label checked from the shown file: Features, **Filmstrip** / **フィルムストリップ**.
- [x] `Ctrl+Alt+Arrow…` / `Alt+Cmd+Arrow…` and `Tab` hiding the panes, dragging an edge to resize: Features, **Panels** / **パネル**.
- [x] The meta pane's `Maker note` group with the Sony AF, drive, stabilization and picture settings: Features, **Meta pane** / **メタペイン**, its **Maker note** part.

## Focus mark (and the removed Offline face detection item)

- [x] The AF frame around a crosshair, the crosshair alone, nothing on manual focus: Features, **Focus mark** / **フォーカスマーク**; per body in `docs/humans/cameras.md` / `cameras.ja.md`.
- [x] The judged face, nearest the AF point, else the largest face of the whole preview: Features, **Focus mark** / **フォーカスマーク** (also in the READMEs' new lead).
- [x] The cuts: full-size eye sharpness 0.162 / 0.110, openness 41, yaw 35° / pitch 45°, a mesh that sits on the face, a face the frame's edge does not cut: Features, **Focus mark** / **フォーカスマーク**.
- [x] The files with no JPEG larger than the preview (RAF, ORF, HDR PQ CR3, the α7R IV and the α6400): Features, **Focus mark** / **フォーカスマーク**.
- [x] The evaluation on the ILCE-7M5: 5 of 145, high ISO, 281 frames, 3 of 154 and 13 of 88, AUC 0.69 against 0.62, 29 of 154, a frame with no face staying white: Features, **Focus mark** / **フォーカスマーク**.
- [x] The camera's face tracking no longer coloring the mark: Features, **Focus mark** / **フォーカスマーク**.
- [x] Pass 2 right after the thumbnails, on-screen files first, below normal priority; pass 3 (`checking faces`), the group number 2 to 20 on the `Culling` page, a lowering re-checking: Features, **Focus mark**, **Group photos** and **Sharpness score** / **フォーカスマーク**、**集合写真**、**シャープネスのスコア**.
- [x] The strip's smiling / frowning icons at the bottom-left and the amber `eye-off` mark: Features, **Focus mark** and **Filmstrip** / **フォーカスマーク**、**フィルムストリップ**.
- [x] The meta pane's `Eye focus`, `Eyes`, `Yaw` / `Pitch` / `Roll`, `Faces judged`, `Faces with closed eyes`, `Faces with soft eyes`, `Similar faces`: Features, **Meta pane** / **メタペイン**, its **Analysis** part.
- [x] The filter's `Face focus` (`Good` / `Neutral` / `Low`) and `Eyes` (`Open` / `Closed` / `Unknown`, `Anyone closed`, `Anyone soft`, never under the group number): Features, **Filter menu** / **フィルターメニュー**.
- [x] Faces of 60 px or more, a score of 0.6 (0.8 with an AF point), at most eight faces, a face under 60 px not judged: Features, **Group photos** / **集合写真**.
- [x] The cyan boxes, eye / nose / mouth dots and labels a moment after `f`, the magenta face-part outline and irises: Features, **Focus mark** / **フォーカスマーク**.
- [x] YuNet (MIT) finding the faces and eyes, the MediaPipe Face Landmarker mesh (Apache-2.0), both run locally with no network access: Features, **Focus mark** and **Sharpness score** / **フォーカスマーク**、**シャープネスのスコア**; the README's Focus mark item and lead keep "runs locally with no network access"; the License list of both READMEs names both models.
- [x] Converted to ONNX from Google's TFLite: missing from the usage guides; added to the MediaPipe entry of the License list of both READMEs (also in `crates/core/models/LICENSE-mediapipe`).
- [x] Lucide's `scan-face`, the same with its mouth turned down, and `eye-off` (ISC): Features, **Focus mark** / **フォーカスマーク**; the License list's Lucide entry, now "the three icons derived from them".

## HDR PQ (HEIF) CR3 previews (removed item)

- [x] The HEVC previews of HDR PQ CR3 files are decoded: `docs/humans/cameras.md` / `cameras.ja.md`, the HDR PQ paragraph.
- [x] By the bundled hpvcd (BSD-3-Clause OR Apache-2.0): missing from every document; added to the License list of both READMEs with its upstream link, the list's intro reworded to cover material bundled in the app.

## Bursts

- [x] Within 1 s, a band and a count badge, `ArrowUp` / `ArrowDown`, `Alt+ArrowLeft` / `Alt+ArrowRight` stopping at the ends, `Shift+x`, whole seconds without sub-second times: Features, **Bursts** / **連写**; `docs/humans/cameras.md` / `cameras.ja.md`.

## Sequence JPEG Timestamps

- [x] The order by capture time, sub-second time, then file name, two bodies interleaving; the preview of the new times; the copy shown in the file manager; the originals untouched; a rerun rebuilding from the original times: Features, **Sequence JPEG Timestamps…** and its parts (ja **並び順**、**新しい時刻**、**プレビュー**、**出力**).

## JPEG-only folders

- [x] Thumbnails, preview and EXIF rows; no stars, flags, labels, sidecars or focus cue: Features, **JPEG-only folders** / **JPEG だけのフォルダー**; also `## Compatibility` of both READMEs (unchanged).

## MCP companion

- [x] Reading what Handpic shows, looking at a preview, moving the view, starting the menus' operations, the `MCP` page's allowance, a permanent delete always asking: `## MCP companion` / `## MCP コンパニオン` of the usage guides, and the READMEs' own MCP companion section (unchanged).
