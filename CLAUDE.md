# Handpic

A culling app for Sony ARW, Canon CR3, Nikon NEF, Fujifilm RAF, OM System / Olympus ORF and DNG files. See [README.md](./README.md)
for what it is and the current status.

## Layout

A Cargo workspace: `crates/core` (ARW, DNG, NEF, CR3, RAF and ORF parsing and JPEG decoding, `handpic-core`,
whose `src/xmp.rs` parses and patches XMP sidecar bytes (`xmp:Rating`, the
tri-state pick / reject flag as `xmpDM:good`, and the color label as
`photoshop:LabelColor` and `xmp:Label`) and `src/dop.rs` DxO PhotoLab `.dop`
sidecar bytes (rating, the tri-state pick / reject flag as `ShouldProcess`,
and `ColorLabel`), both sharing the `Flag` enum in `src/lib.rs`, `src/i18n.rs`
the per-language values, one JSON file per language in `crates/core/i18n/`
(so far the Lightroom color label presets) that `build.rs` embeds at build
time, `src/faces.rs` the YuNet face detector (each face's box, score and five
landmarks: the eyes, the nose tip and the mouth corners), whose ONNX model and license
live in `crates/core/models/`, `src/eyes.rs` the closed-eyes judgment of one
face (the eye aspect ratio of the MediaPipe Face Landmarker v2 face mesh,
its ONNX and `LICENSE-mediapipe` next to YuNet's; the scan runs only its
mesh, `mesh_of`, for the face cue; the model's face presence logit leaves a
side face's mesh untrusted, `mesh_trusted`, and a face under
`EYES_MIN_PRESENCE` unjudged, `presence_judges_eyes`), `src/pose.rs` the head pose (yaw / pitch / roll) of a face from its face mesh points, a port of MediaPipe's face geometry pipeline whose 33-point Procrustes basis is in `LICENSE-mediapipe`, `src/candidate.rs` the face cue
(the face nearest the AF point, else the largest confident face of the
whole preview, its face mesh and what the mesh gives: the EAR, the head
pose, the eye offset, the edge gap and the eye centers `fullsharp.rs`
measures around, YuNet's eye landmarks without a mesh, none of them from an
untrusted mesh, no EAR or pose under the presence floor), `src/allfaces.rs` the
all-faces check of group photos (`gate_count`, the gate count pass 2 stores in
`scan::Analysis::gate_count`: the judged face and the whole-preview faces
whose box long side is within `GATE_MIN_SIZE` to `GATE_MAX_SIZE` of its,
counted from `GATE_LOW_RES_CONFIDENCE` on both searches, at
`faces::GATE_INPUT` on an AF frame and over the cue's own whole-image
search without one; `candidates`: the other whole-image faces from
`candidate_floor` (`sharpness::FACE_CONFIDENCE` on a frame with a trusted AF
point, `GATE_LOW_RES_CONFIDENCE` without one) and at `EYES_MIN_FACE` or
more, not the judged face found
again (`same_face`: an IoU above `NMS_THRESHOLD` or an overlap over the
smaller box above `SAME_FACE_OVERLAP`; the gate count drops it the same
way), the largest first, `MAX_FACES` with the judged one; `measured`, a mesh
counted only within `MAX_EYE_OFFSET` and, as the cue's EAR, never an
untrusted one or one under the presence floor; `counts`, the `FaceCounts` of faces
judged, closed by `EYES_CLOSED_EAR` and soft under `LOW_BELOW`, the soft
count unknown without the full JPEG), which `scan::extract_face_counts`
measures on one file outside pass 2 (the cue recomputed, the whole preview
searched at `WHOLE_INPUT` on an AF frame too, the full JPEG read and decoded
once) and `scan::extract_face_counts_all` runs over a list of paths like
pass 2, the caller picking the files by their gate count, `src/jpeg.rs` the Exif reader of a plain
JPEG file (orientation and the standard shooting tags into the same `Shot`
the RAW parsers fill), which `reader` and `scan` dispatch to for a `.jpg` /
`.jpeg`, `src/exif.rs` the crate-private IFD0 + Exif IFD reader `jpeg.rs`,
`nef.rs` and `cr3.rs` share, `src/nef.rs` the Nikon NEF parser (the full-size and
preview JPEGs from the SubIFDs, and the AF point from the MakerNote's
`AFInfo2`: the Z bodies' and the live view AF's position, or the viewfinder
points `AFPointsUsed` names, placed by `src/nikonaf.rs`, the D850, D500,
D7500 and D5600 point maps of the Focus Points plugin, Apache-2.0, in
`crates/core/LICENSE-focuspoints`), which `reader` dispatches to for a `.nef`,
`src/cr3.rs` the Canon CR3 parser (the ISOBMFF boxes: Exif from `CMT1` /
`CMT2`, the preview from `PRVW`, the full-size JPEG from its track), which
`reader` dispatches to for a `.cr3`, `src/hevc.rs` the decoder of the HEVC
`PRVW` / `THMB` of a CR3 shot with HDR PQ on (the pure-Rust `hpvcd` crate, then
a PQ-to-sRGB tone map and a JPEG encode), which `reader` hands those images to
so every consumer still gets a JPEG, `src/raf.rs` the Fujifilm RAF parser (the
fixed header's offset of the one embedded JPEG, whose Exif is the file's,
and the AF point from its Fujifilm MakerNote's `FocusPixel`), which `reader` dispatches to for a `.raf`, `src/orf.rs` the OM System /
Olympus ORF parser (IFD0 and the Exif IFD of its `IIRO` TIFF, the preview from
the MakerNote's CameraSettings, with note-relative offsets, and the AF point
from the same IFD: the center of `AFTargetInfo`'s focus area on the OM
bodies, else `AFPointSelected`), which `reader`
dispatches to for a `.orf`, `src/pentax.rs` the lens name of a Pentax, Samsung or
Ricoh DNG out of the Pentax MakerNote it writes as IFD0's `DNGPrivateData`
(`LensRec` looked up in ExifTool's `%pentaxLensTypes`, embedded whole), which
`arw.rs` reads when the Exif IFD holds no `LensModel`, `src/sequence.rs` the JPEG timestamp sequencer ported
from lapse (orders a folder's JPEGs by capture time and writes copies with
unique `DateTimeOriginal` seconds into `<folder>-sequenced/`), `src/copy.rs`
the import's file copy (one sequential reader thread feeding one writer
thread through a bounded channel of buffers, each file written under
`TEMP_SUFFIX`, renamed into place and never overwriting), `src/resample.rs`
PIL's bilinear and bicubic resampling, which `fullsharp.rs` resizes its eye
crops through, `src/scan.rs` the folder scan's worker pool and passes,
whose `ReadSlots` caps how many workers are inside a file read at once and
holds new reads back, and pass 2 and the all-faces check at their stage boundaries (`yield_to_pause`), while a `Paused` is held, `src/fullsharp.rs` the eye
sharpness of the judged face on the full-size embedded JPEG (a crop around each
eye resized to 154 px, the gradient's 99th percentile over the contrast, the
sharper eye counting, a frame under `SOFT_BELOW` being soft;
`full_eye_sharpnesses`, every face's eyes of a frame cut in one pass over
the JPEG by `partial::decode_crops`), and
`src/sharpness.rs` the
sharpness score of the embedded preview, taken on the Sony eye-AF frame
when the camera tracked a face, else around the AF point, else between
the eyes of a detected face, else from the sharpest tile), `crates/cli` (the
benchmark CLI, including the `scan` folder-extraction benchmark, the
`copybench` timing of the import's copy pipeline, the
`facechoice` per-face dump of the face choice, with YuNet's nose, the face mesh's eye
centers and nose tip, their eye and nose offsets, the mesh's edge gap and the full-size eye sharpness, and the
`allfaces` counts and per-file time of `scan::extract_face_counts`),
`crates/engine` (`handpic-engine`, the GUI-free engine the app depends on, which holds the
stateful machinery the app drives (the index, the scan passes, the sidecar writer,
the watchers, the trash runs, the MCP server) against `handpic-core`'s
stateless parsing and analysis,
a root-workspace member that `crates/app` uses by path and so compiled twice
like `handpic-core`, whose `src/exif.rs` is the shooting-settings display
formatting shared by the meta pane (`Metadata`, `metadata`, `read_metadata`) and the filter menu, `src/photolab.rs` the
PhotoLab database lookup that gives a fresh `.dop` the registered image's Source
and master Item Uuids so PhotoLab does not import it as a virtual copy (see
`docs/agents/photolab.md`), `src/shortcuts.rs` the keymap: the default keys
and the user's overrides, persisted in the `shortcuts` key, `src/store.rs` the app's settings store (one key / JSON-value SQLite file, seeded once when new, never deleted or recreated), `src/library.rs` the library store (`Library`, one SQLite file of what the user said about their folders: each folder's color label in `folder_labels`, one of `COLORS`, keyed by the tree's spelling of the path and compared by `folders::fold`, `labels_of` several at once; never deleted or recreated and untouched by Clear Cache and the eviction; `rename_folder` and `split_folder` carry the labels along a folder rename and a date split), `src/index.rs` the SQLite folder index,
which also keeps each folder's last viewed file in `folders.last_viewed`
and the files shown in the preview in the separate `views` table (kept by
eviction, dropped by Clear Cache), which spares a folder holding a viewed file or
a reject from the 30-day eviction, not from the size cap or Clear Cache,
and in the separate `folder_counts` table each folder's file count as the
app's tree last listed it, keyed by the tree's spelling of the path
(`set_folder_counts`, `folder_counts`, `rename_folder_counts`,
`prune_folder_counts`, which drops the rows under a listed folder outside
the child folders it keeps; kept by the eviction, emptied by Clear Cache),
re-extracting rows written by an older `EXTRACTOR_VERSION` and filled in two
passes on the one scan task: `run_scan` (thumbnail, metadata), then
`run_faces_scan`, which runs the face cue (YuNet, then the face mesh on the face nearest the AF point) and fills the `sharpness` /
`faces_extractor` columns with the sharpness score, the `eyes_ear` / `pose_yaw` / `pose_pitch` /
`pose_roll` columns with the EAR of the more closed eye and the head pose
from that same mesh, and, on every frame whose cue judged a face, the
`full_eye_sharp` column with the sharpness of its eyes on the full JPEG (a
second read; none when the file holds no JPEG larger than the preview) and
`faces_group` with the gate count (the confident faces of the judged face's
size, `allfaces::gate_count`), clearing the row's all-faces counts, and streams them as `faces-progress` /
`faces-done` events, and the third pass, which the app runs after it:
`allfaces_todo` (the rows past pass 2 whose `faces_group` is at least the
given threshold and whose `allfaces_extractor` is not `ALLFACES_VERSION`)
and `run_allfaces_scan`, which runs core's `extract_face_counts` over them
and fills the `faces_judged` / `faces_closed` / `faces_soft` columns
(`AllFacesReady`), all four values carried in `StoredEyes`; the passes run on worker threads below normal OS
priority (the second lower still) and take the on-screen files first
through the shared `ScanFocus` handle; it also holds the good-photo rule,
`StoredEyes::photo_tier`, computed on call from those stored values against
the cuts defined there (`GOOD_EYE_EAR`, `GOOD_MAX_YAW`, `GOOD_MAX_PITCH`,
`MAX_EYE_OFFSET`, `MIN_EDGE_GAP`, `GOOD_FULL_EYE_SHARP`, which is
`fullsharp::SOFT_BELOW`), `src/sidecar.rs` the coalescing sidecar writer thread and `SidecarFormat`, the
XMP, `.dop` or both setting chosen in the settings modal and persisted in the
`sidecarFormat` key of the settings store, a switch's drain, persist and index reset (`switch_to`), next to the configurable
`xmp:Label` names per color persisted in the `labelNames` key
(`label_names_setting`), and the folder-open sidecar pass (`reconcile_of`),
`src/listing.rs`
the one `read_dir` of a folder (its RAW files, or its JPEGs when it holds no
RAW, and the sidecars next to them) and `canonicalize`, `src/folders.rs` the
folder tree's listing (`roots`, the home directory given by the caller and the
volumes; `list`, one folder's RAW count and visible subfolders, each
`FolderNode` with its `is_link`; `REVEAL_LABEL`, `is_hidden`; `normalize`
and `fold`, the path key the app's tree and the library compare by),
`src/treewatch.rs` the folder tree's watchers (`TreeWatch`, one
non-recursive watch per expanded folder, `set` making the watched set equal to
the given folders, each folder's burst debounced into one call of the `spawn`
callback, and `with_released`, which a folder rename runs under), `src/ondemand.rs`
the faces and the eye judgment of the shown file, read on demand rather than
at scan time and touching neither the index nor `ReadSlots` (`read_preview`, `read_faces`,
`read_eyes`, whose `current` check stops a superseded judgment, run only
for the shown RAW file while the `f` overlay is on, as its mesh source and
`get_view`'s fallback, and the `raw_only` guard), behind the app's `overlay::detect` and `overlay::judge`, `src/trash.rs` the
move behind the strip's `Move to Trash…` (it groups the given files of one
folder, each RAW with the `.xmp` and `.dop` sidecars that exist for it and a
JPEG alone, and moves them to the OS trash, RAW first, in chunks on Windows
(`run_chunked`), reporting through a callback the app's `trash-progress`
events come from, recording every run that moved something in `Runs`, the
newest 100, which `trash_rejected_undo` takes one from to restore its files,
RAW before its sidecars, never overwriting, in chunks on Windows
(`restore_chunked`), deleting the Recycle Bin's `$I` file of each file
that came back on Windows, keeping what came back for
`trash_rejected_redo` to move to the Trash again), `src/output.rs` which of a
folder's files have an export in its `Output` or `Output-sequenced` subfolder,
by file stem, with PhotoLab's copy and DeepPRIME suffixes (no answer without
such a folder, an error when one cannot be read whole), `src/watch.rs` the open
folder's watcher, which reports a settled burst, or one that goes on every
`MAX_WAIT`, through a callback and names no event, `src/perf.rs` the performance overlay's CPU and disk sampler (`Sampler`,
whose `start` runs one thread that hands a `Sample` every 500 ms to a callback:
Handpic's process CPU and the system's, each 0–100 %, Handpic's read
throughput in bytes per second and the system's disk busy time, 0–100 %, PDH
on Windows, `/sys/block` on Linux, `None` on macOS; `stop` only signals it),
`src/update.rs` the app's updater on
`self_update` (`detect`, the `InstallKind` from the executable's path:
portable ZIP, Inno Setup by the `unins000.exe` beside it, `.app` (`app_bundle`), tarball
under `~/.local/bin`, deb under `/usr/lib/handpic`, else unknown; `source`,
the build's feed and trusted zipsign key, `minodisk/handpic` with
`crates/app/packaging/update.pub`, or with `HANDPIC_UPDATE_TEST_REPO` set
at build time that repository and the test key; `check`, the release
`offered` to the running version, newer by SemVer and with a prerelease
part only for a prerelease install, each request bounded by `CHECK_TIMEOUT`;
`install`, a portable or tarball update, its executable looked up in the
archive by the shipped name (`Handpic/Handpic.exe`, `Handpic/bin/handpic`),
never the running exe's, or a `.app` install's whole bundle
swapped from the macOS tarball (`self_update`'s bundle mode, the staged
bundle passing `codesign --verify --strict` first, a translocated copy or an
unwritable folder refused with the move to `/Applications`),
pinned to that release's tag, checked against its `SHA256SUMS` and
signature, its download reported to a `progress` callback, each request
bounded by `INSTALL_TIMEOUT`, blocking, the caller's worker; `stage_setup`,
an Inno Setup install's setup ZIP of that release downloaded into a staging
folder, checked the same way and extracted, and `run_setup`, which starts it
detached with `setup_args`, silent, `/WAITPID` of the quitting app and
`/RELAUNCH` on `Restart Now`, the switches `handpic.iss` reads), `src/mcp.rs` the MCP companion's server (`Mcp`: the
loopback Streamable HTTP endpoint on `MCP_PORT` with every tool, plus
`screenshot` after `with_screenshot` (its reply built by `screenshot_reply`), started,
stopped and switched on the caller's tokio runtime, each switch returning its
`McpState`; `Bridge`, which hands each tool's `Request` to the app's send
callback and waits for its `reply`, `wait_for_idle`'s call waiting up to
`IDLE_WAIT_MAX`; the `get_photo` / `get_preview` reads and `list_folders`,
over `folders` from the home directory `with_home` gives, each folder's
color label from the library store `with_library` gives;
`mcp_enabled_setting`, the stored `mcpEnabled` rule), `src/rename.rs` the
folder and RAW file rename (`check_name`, `folder_target`, `file_plan` /
`file_run`, and `rename_folder`, which releases the watcher and the tree
watches around the rename and carries the index rows, the folder count rows,
the library's label rows and the recorded trash runs along, given them in a
`Context`),
`src/datefolder.rs` the `Rename by
Capture Date…` plan (`plan_of` from the index's capture times, else the file
head; `preview`) and the split (`split_folder`, over the same `Context`,
writing each date folder's count row and dropping the original's, and
giving each date folder the original's label, dropped with a removed
original),
`src/foldersidecars.rs` the counting, the rewrite and the delete of a
folder's sidecars (`preview`, `rewrite`, `doomed`, `delete_preview` and
`delete_run`, which records the run and clears the judgments), none of the
three checking for a scan, which is the caller's, `src/import.rs` the
import's settings rules (`format_date`, `validate_pattern`, `root_setting`,
`pattern_setting`, `example`, `today_example`) and its plan and run (`walk`, `plan`,
`plan_dir`, `summarize`, `refusal`, `prepare`, which creates the destination
folders, `run_plan`, with a cancel flag and a progress callback, and
`log_line`), `src/sequence.rs` the `Sequence JPEG Timestamps…` preview and
run over `handpic_core::sequence` (`preview`, `run`, with a cancel flag and a
`(done, total)` callback), neither touching the index, `src/text.rs` the
`SCAN_RUNNING` message and `format_bytes` / `SIZE_BASE`, and `src/diagnostics.rs` the panic hook and the `invariant!` helper, which put
those failures in `Handpic.log` under greppable prefixes (see
`docs/agents/app-log.md`)), `crates/app` (`handpic-app`)
is the desktop app, built on GPUI, a separate Cargo workspace with its own
`Cargo.lock` and Rust toolchain that uses `handpic-core` and `handpic-engine`, takes GPUI and
gpui-component through the one `gpui-kit` umbrella crate (`gpui_kit::*` is GPUI,
`gpui_kit::component` gpui-component, started by `gpui_kit::init` and
`gpui_kit::open_window`, see `docs/agents/app.md`); its `build.rs`
embeds `icons/icon.ico` as the exe's icon resource ID 1 on Windows
(`winresource`), it sets the app identity (`IDENTIFIER`, "Handpic") at
startup so its OS notifications can be delivered, its window opens with
`app_id` `IDENTIFIER` under
gpui-component's `TitleBar` (the app icon at 18 px and "Handpic" at 13 px, the
open folder's name at the same size centered across the whole bar by a
listener-free overlay and truncated before the sides, and at its right end
a gear `Button`, the thin `settings` derivative in a square-cornered box the
bar's height wide and high like a window control's, whose click opens the settings as `ctrl+,` does, its press
kept from the bar's window drag; the bar a `deferred` draw above the dialog layer, so its
window controls and drag work under a dialog) in place of the OS title bar, and
`packaging/` holds the macOS `Info.plist` and the Linux
`dev.minodisk.handpic.desktop` the `app:bundle:macos` (`Handpic.app` under
`target/<profile>/`, its `Info.plist` given the version and
`Contents/Resources/licenses/` the notices) and `app:install:linux` (the release binary, the
`.desktop` file and the icon under `~/.local`) mise tasks use, and
`NOTICE-gpui`, the GPUI crates' Apache-2.0 notice, `update.pub`, the
updater's 32-byte zipsign verifying key that `mise run app:keygen` writes
(its private key kept by the user outside the repository), and `test/`, a
checked-in test key pair no released build trusts; `vendor/gpui-pre-windows/`
holds the crates.io `gpui-pre-windows` 0.3.12 package with zed#66635's
drag-out applied to `src/events.rs` and `src/window.rs` (the Windows window
implements `can_start_external_drag` / `start_external_drag`), which
`[patch.crates-io]` builds in its place (see `docs/agents/app.md`);
`.github/workflows/package.yml` (`Package`, dispatched by hand or called by
`release.yml` through `workflow_call`) builds the
release binary per platform and packages it with the scripts of
`tools/package/` (`version.sh`, the crate's `[package].version`; `notices.sh`,
the license notices every package ships into one `licenses/` folder, the
root `LICENSE-MIT` and `LICENSE-APACHE` among them;
`macos.sh`, the ad hoc signed `Handpic-<version>-macos-<arch>.dmg` and the
updater's `Handpic-<version>-macos-<arch>.tar.gz` holding `Handpic.app`, also
`mise run app:package:macos`; `windows.sh`, the per-user Inno Setup
`Handpic-<version>-windows-x64-setup.exe` from `packaging/windows/handpic.iss`
(`AppId` `dev.minodisk.handpic`, for good) and the portable
`Handpic-<version>-windows-x64.zip`, and the updater's
`Handpic-<version>-windows-x64-setup.exe.zip` holding the setup, also
`mise run app:package:windows`; both ship the `handpic` Cargo bin as
`Handpic.exe` / `Contents/MacOS/Handpic`;
`linux.sh`, the `Handpic-<version>-linux-x64.tar.gz`, beside it
`packaging/linux/install.sh` (the per-user install of that tarball under
`~/.local` after a SHA-256 check, adapted from gpui-kit's guide) and
`handpic_<version>_amd64.deb` from the `packaging/linux/control` template
(`Depends` from `dpkg-shlibdeps` plus `libvulkan1`, `libegl1` and `libwayland-client0`), also
`mise run app:package:linux`; `sign.sh`, the zipsign 0.2.2 signature of
those four updater archives in place, also `mise run app:sign`, run with the
test key under a dispatch's `update_test_repo` input (`owner/name`), which
also gives the build `HANDPIC_UPDATE_TEST_REPO`, or, under a caller's
`sign_production` input, through `sign-production.sh` with the production
key from the `release` environment's `UPDATE_SIGNING_KEY` secret (base64,
the environment allowing only `main`) against `update.pub`;
`assets.sh`, the eleven asset names of a release), uploading each package
and one `SHA256SUMS`, computed after signing, as workflow artifacts
(`test-release.sh` publishes such a test run's artifacts as a release of the
scratch repository it names, never `minodisk/handpic`);
`.github/workflows/release.yml` (`Release`) runs release-please on every push
to `main` and publishes a release of `minodisk/handpic` with those eleven
assets: a release candidate dispatched with a prerelease `version` input
(published as a GitHub prerelease, never latest, only from `main`; a dispatch
on another ref is rejected at `guard` by the environment, a branch packaged
through `package.yml`'s `update_test_repo` instead), or the final release when a merged release
PR makes release-please's draft, published once every asset is attached,
both behind a `guard` job that checks the version and the secret before the
build; `crates/app`'s `src/datadir.rs` places
its index at `<cache dir>/<IDENTIFIER>/index.sqlite` (or
`--index <path>`), its settings store at `<config dir>/<IDENTIFIER>/settings.sqlite`
(or `--settings <path>`), its library store at
`<data dir>/<IDENTIFIER>/library.sqlite` (or `--library <path>`, a store
that cannot be opened logged and the app run without it) and an Inno Setup install's update staging at
`<cache dir>/<IDENTIFIER>/update` (`update_staging`) and holds the product's identifier (`IDENTIFIER`, the
Handpic one), `src/logger.rs` writes the `log` lines to stderr
and to a `Handpic.log` in the line format `docs/agents/app-log.md` describes under the `<IDENTIFIER>` folder (or
`--log <path>`), starting it anew past 1 MB (this crate's `debug` lines too
under `RUST_LOG=debug`), `src/theme.rs` sets gpui-component's
global `Theme`, which `gpui_kit::init` installs at startup, to the mode
the stored `theme` setting resolves to (`Setting`, `{"mode": "system" |
"light" | "dark", "light": <name>, "dark": <name>}` read field by field, a
missing or invalid mode Dark, a name that is not a shipped theme of its
mode `NEUTRAL`; `resolve`, System following the OS appearance) and that
mode's chosen theme: Neutral, mapped to the app's shadcn/ui Neutral dark or
light tokens, its own `DARK` / `LIGHT` palettes, `title_bar` and
`title_bar_border` included, or one of gpui-kit's theme files at the 0.9.1
release, vendored unchanged under `crates/app/themes/` with their
`LICENSE`, embedded and parsed into `ThemeConfig`s (`names`, each mode's
list) and installed unmapped through `Theme`'s `light_theme` / `dark_theme`
slots and `Theme::change` (`apply`, at startup, on a choice
in the Appearance page and, in System mode, on a change of the window's
appearance, which also sets the theme's scrollbar mode to always shown),
and sets beside it the `Roles` global, the colors the app paints that equal
no token (the window's surface and text, the strip's names, failures, burst
band and reject dim, and the preview's surround, the theme's darkest opaque
surface; today's values for Neutral dark, else derived from the
tokens by `Roles::of`), which the panes, the strip, the status row, the
menus and the dialogs read with the theme (`cx.theme()`, `roles`), the
judgment, label band and over-the-photo colors staying fixed, and
`SCROLLBAR_TRACK`, the scrollbar track's 16 px the tree's rows and the meta
pane's body keep clear, `src/settings.rs`
reads the engine's settings store, a new one seeded once from the JSON
file `--import-settings <path>` names, only read, else left empty, into the sidecar format, the label names, the keymap, auto-advance, the
wrap at the ends (`wrapAtEnds`, `wrap::Mode::from_setting`), the
group threshold (`groupMinFaces`, `group::from_setting`), the
sort key, the remembered filter, `mcpEnabled`, `mcpAllowDestructive`, the import root and pattern, the shown panes, their widths (`panelWidths`), the strip's height (`stripHeight`), the theme (`theme`), `lastFolder`, `windowBounds` and the last automatic update check (`updateCheckedAt`), and writes them back in order on one thread
(`Writes`, drained on quit), `src/session.rs` what a launch restores
(`startup_folder`: the command line's folder, else the remembered
`lastFolder` while still a directory; `Geometry`, the window's restore
bounds, maximized state and display UUID under `windowBounds`; `place`, the
saved display, else one the bounds intersect, else the default,
with the bounds clamped into its visible area; all off under `--auto`;
`default_bounds`, that default, 1600x1000 centered in the primary display's
visible area, in Windows' workspace coordinates on Windows), the
folder written on every open, the geometry on quit, `src/sort.rs` the strip's order (`SortKey`: name by `natord`,
capture time then subsec, rating with a reject after the unrated;
`order_files`, a port of `sort.ts`, which the window's one `refilter` applies
to the listing `all` to give the `files` everything else indexes into),
`src/burst.rs` the bursts (a port of `burst.ts`: `group_bursts` over `all`
in capture order through `order_files`, frames no more than `BURST_GAP_MS`
apart, regrouped whenever the entries are set; `burst_marks` and
`burst_badge`, each strip cell's band and `position/size` badge; `burst_step`
and `burst_frame_step`, the `burstPrevious` / `burstNext` and
`burstFramePrevious` / `burstFrameNext` moves over the shown files' ids;
`reject_rest`, the `rejectRest` changes: the current file's other burst
members over `all` not rejected yet, stars and label kept; `burst_ranks`,
each frame's 1-based rank in capture order: the frames with a
`full_eye_sharp` by it, then the others by `sharpness`, each higher first,
ties in capture order, none with neither score),
`src/group.rs` the group threshold (the gate count a frame needs for pass
3, `DEFAULT` 2 within `MIN` 2 and `MAX` 20; `from_setting`, the
`groupMinFaces` value; `parse` and `valid`, the modal's and
`set_settings`' rule, `FIELD_REFUSAL` and `RANGE_REFUSAL`) and `shown`, a frame's all-faces
`Counts` as the app shows them: the stored counts when the stored gate
count is at or above the threshold, else unknown, which the meta pane's
count rows, the strip's closed-eyes mark and the filter's `Anyone closed` /
`Anyone soft` read them through; the window's
`set_group_min_faces` writes it, refilters and, on a lowering, re-lists the
open folder as a watcher change does, so pass 3 picks up the rows that now
meet it, a raise starting nothing,
`src/filter.rs` the strip's filter (`FilterState` and `passes`, a port of
`filter.ts`: flags, stars, labels,
orientation, `Face focus`, `Eyes`, `Output` and the per-folder EXIF groups
`src/exif.rs` builds (a port of `exif.ts`); the `Eyes` section's
`EyesItem`s match an `EyesFacts`, the judged face's stored eye state
(`Open`, `Closed`, `Unknown`) and the `group::shown` counts
(`AnyoneClosed`, `AnyoneSoft`, a count of at least 1), a file passing
when any checked item matches; `Stored`, the
`filter_setting` rule over the stored `filter`, and back (`stored`,
`setting`); `anchor_after_filter`, the
file a refilter or a re-listing lands on; the listed files' `Facts` and
`FILTERED_TEXT`), which the same `refilter` applies after the sort,
`src/menu.rs` the strip header's `Sort ▾` and `Filter ▾` menus (`sort_rows` and
`filter_rows`, after `index.html`'s `#sort-menu` and `#filter-menu`
without the `Face focus` help, the filter menu heading every section, its
rating rows from 5 stars down, its `Eyes` section ending in `Anyone closed`
and `Anyone soft`, and each kind its own lead; `apply`, what a
click on an item does, the window writing the changed sort or filter;
`Menus`, which one is open), which the window draws as
`deferred` / `anchored` popovers above their gpui-component `Button`s at
the right end of the header row on the strip's top edge, the
color label rows gpui-component `Tag`s, the other leads Lucide icons
from `src/icons.rs` (served by `Icons`, the application's one
`AssetSource`, to `svg().path(..)`: the three own derivatives, the filled
star, the frowning `scan-face` and the title bar's thin `settings` gear,
under their license header,
then the `gpui-kit-assets` catalog icons selected with `icon_assets!`
(the orientation rectangles, `scan-face`, the closed-eyes mark's
`eye-off`, the task indicators' `trash` and `download` and the task
popover's `x`), then
`gpui_kit::assets::Assets`, which serves `star`, the failure slot's
`triangle-alert` and the icons
gpui-component's controls draw, with the title bar's
`icons/64x64.png` for `img(..)`),
`src/settingsmodal.rs` the settings modal's model (open state, the pages' order and titles, the key
rules of `modal.ts` less Tab, which `Root` takes, the keymap edits refusing `APP_KEYS`, the Keyboard Shortcuts page's groups: `ShortcutGroup`, `SHORTCUT_GROUPS` and `shortcut_group`, an unknown action under `General`, and `shortcut_rows`, each group's rows in the keymap's order but the Judgment group's in the strip menu's, the actions it does not hold after them) and `src/settingsview.rs`
its entity, opened on `ctrl+,` (`meta+,` on macOS) as an opaque, occluding layer the window draws beside its own root `div` under the title bar, over the rest of the still-painted main layout, its box under a focus trap (closed by Escape or its `×`; `tab` / `shift+tab` captured as a shortcut through a `NoAction` key context),
its body gpui-component's `Settings` (a searchable sidebar of pages, a text field letting its keys through by the `Input` key context, a pointer press cancelling a capture) over its controls (`Button`,
`Switch`, `Radio`, `Select`, `Kbd`, `Input`, `InputGroup`),
holding the Sidecar page's format radios and label names (`Input` fields, the Lightroom language a `Select` showing the preset in force, whose choice applies that preset's names), the Culling page's auto-advance switch, its `Wrap at the ends` radios (`wrap::MODES`, `wrap::mode_change`) and, under them, the group threshold (`Faces in a group photo`, a `NumberInput` over the view's own state, committed on Enter, blur or a step, `group_change` / `group_stepped`, a value outside 2 to 20 refused in the settings view's own line, `SettingsView::status`, drawn in red under the settings body), the Keyboard Shortcuts page (its rows grouped under `Filmstrip`, `Judgment`, `Preview`, `Panes` and `General`, each key a `Kbd`), which replaces the keymap and `Bindings` live, the Cache page's index size and `Clear Cache`, the Import page's root (a read-only `Input` with `Choose…` in one `InputGroup`, `prompt_for_paths`) and validated pattern, the MCP page's `mcpEnabled` switch (`Let MCP clients connect`), which starts and stops the server live, the server's URL in a read-only `Input` and its state (`mcp_status`), and its `mcpAllowDestructive` switch, both switches only the user flips, the Appearance page's System / Light / Dark radios (`MODES`) and its light and dark theme `Select`s (`theme_change`), applied live and written to `theme`, and the Updates page's running version and install kind, its phase, `Check for Updates`, `Restart Now` and `Open Release Page`,
`src/update.rs` that Updates page's pure parts and the update flow (`Updates`: the phases `Idle`, `Checking`, `Available`, `Downloading`, `Verifying`, `ReadyToRestart` and `Failed` set around the engine's `update::check` and `update::install`, which the window runs on threads of their own, their answers arriving as `scan::Event::Update`; a portable or tarball install downloaded, verified and installed without asking, an Inno Setup install's setup staged by `update::stage_setup` and kept in `Staged`, any other kind given the release page; the version this process installed never checked or installed again; `auto_checks`, a release build's automatic check, at launch and on every `CHECK_TICK` (a minute) while the window lives, not under `--auto`, only while the flow rests (`Updates::rests`: `Idle` or `Failed`, nothing installed) and at most once an hour by the store's `updateCheckedAt`, one rule and one value for both; the texts, the restart notice `get_status` reports and the restart toast's text (`restart_toast`) and the `update` state `get_status` reports), whose `Restart Now` (the Updates page's or the restart toast's) the window runs as GPUI's `cx.restart()` on the executable the launch found, after the quit handlers' drains, or, on an Inno Setup install, as `cx.quit()` with `relaunch` set, a last quit handler starting the staged setup on every quit (`update::run_setup`), the staging folder cleared at launch,
`src/cache.rs` that Cache page's pure parts (its texts and confirmation, `on_disk_bytes`, the index file with its `-wal` and `-shm`, and `ClearFlow`, a press held for the view's idle point, asked, re-checked and run, dropped when the settings close, or an MCP confirm run or held without asking, `confirmed`), whose clear the window runs as `Index::clear` off the UI thread under the gate's in-flight count, then re-lists the open folder and re-reads the tree's cached counts,
`src/wrap.rs` whether `previous` / `next` wrap at the strip's ends (`Mode`: `Hold`, the default, `Always`, `Never`, stored as `wrapAtEnds`; `MODES`, the radios; `Wrap::moves`, asked by the window's `page` before the pager's wrapping `go`: away from the ends always, at one `Always` yes and `Never` no, `Hold` on a fresh press or once a held key's repeats have found that end for `HOLD`, 0.6 s, the count cleared by a move, a key-up, the window's deactivation and the view's blur; MCP `navigate` a fresh press),
`src/keys.rs` names a GPUI keystroke the keymap's way (`key_name`, a port of
`keys.ts`'s `keyName`), gives a key name's keystroke back for `Kbd` to draw
(`keystroke_of`) and resolves it to its action (`Bindings`),
`src/judgment.rs` one file's judgment (`State`: stars, flag, label, from an
`IndexedFile`) and what a judgment key makes of it (`Command`, `apply`,
`label_known`, `advances_after`, `should_advance`, a port of the Tauri `judge` and `advance.ts`;
`State::judged` and `after_last_judged`, the file `lastJudged` moves to)
and `store`, the `ratings` row then the engine's sidecar `Writer`, which the
window spawns at startup and drains in `App::on_app_quit`, `src/history.rs`
the undo and redo of the judgments and the moves to the Trash (`History`, a
port of `undo.ts`'s bounded stack, its `Entry` a judgment `Batch` or a
`TrashEntry`, `step`, the Tauri `step` rule, `undone_trash`, and `Undo`, the
two histories, whose judgment batches go when another folder opens and whose
trash runs stay), `src/selection.rs` the strip's
multi-selection (`Selection`, a port of `selection.ts`: `click`, `press`,
a left press in the strip, which keeps a multi-selection a plain press lands
inside for a drag and collapses it on a release with no drag, `extend`,
`all`, `prune`, `settle`, `restore`, `targets` and `judgments`, a command's
changes over the targets, its value decided from the current file),
`src/dragout.rs` a strip cell dragged out of the window (`FileDrag`, the
drag value of each on-screen cell's box, drawn as nothing; `entries`, the
selection's targets in strip order without the verbatim prefix, which the
drag offers the platform through GPUI's `external_drag_payload` as it leaves
the window, a native file drag on macOS and Wayland, none on Windows and
X11), `src/scan.rs` lists a folder with its sidecars and reads which of its files have an export (`outputs`, for the filter's `Output` section), reconciles the
index with the whole listing once the launch's eviction is over (`Eviction`,
which every listing waits on), reads back the changed sidecars
(`sidecar::reconcile_of`, skipped in a view-only folder, its dirty rows handed
to the writer with no debounce) and
runs pass 1 (`index::run_scan`), then pass 2 (`index::run_faces_scan`) and
then, on the rows `allfaces_todo` gives at the group threshold
`Scan::start` is given (the `groupMinFaces` setting in force when the scan
starts; a later lowering's re-listing picks up the rest), pass 3
(`index::run_allfaces_scan`, at pass 2's `Priority::Lowest`, none started
when no row is at the gate, `FacesDone` then ending the scan, else
`AllFacesDone`) on
a thread of its own, their progress reaching
the view through one channel (pass 3's rows patched into the `Facts` by
`filter::apply_face_counts`) and the status line's `Status`
(`scanning`, `analyzing`, then `checking faces`, cleared whenever
a re-listing stops the scan), the scan held in the `Running` the app's quit
handler shares, which stops it, and one a re-listing is still stopping,
within `STOP_TIMEOUT` on every quit,
`src/strip.rs` is the thumbnail strip's pure
model (the cells' `Geometry`, the image box, cell and pitch `Geometry::of`
derives from the strip's height, the scroll offset, the range kept with `RANGE_MARGIN`,
hit testing and which cell to ask for next, with `strip.ts`'s `missing` /
`ready` / `failed` bookkeeping, and each cell's judgment `Marks`: the stars,
the flag dot, the dimmed reject and the label's `Tint`, and its hover texts'
`tip_regions`: the label's name over the name band, the scan's error over the
rest of the cell), which the window draws along its bottom edge on
a `canvas` with each cell's face focus icon (`MarkState::icon`) at the
image box's bottom-left and, in a fixed slot right of it, the closed-eyes
mark (`mark::closed_eyes_mark` at the group threshold in force, Lucide's
`eye-off`), under
transparent region `div`s that show those texts as gpui-component `Tooltip`s
and under gpui-component's horizontal scrollbar, whose handle is
`src/stripbar.rs`'s `StripBar` (a `ScrollbarHandle` over the strip's offset
and content width, synced on every render, the offset a drag or a track click
sets taken once at the top of `render`), and `src/thumbs.rs` the thumbnails of the strip's range, read
`MAX_IN_FLIGHT` at a time through the index's read-only connection, decoded
and turned upright, released into the view's `retired` list when their cell
leaves the range, `src/focus.rs` the scan's hot list (`scan_focus_paths`, a
port of `scanfocus.ts`: the current file, then the strip's range nearest
first), handed to `ScanFocus` before the scan starts and `SCAN_FOCUS_DELAY`
after the current file or the range last changed, `src/hold.rs` the scan pause a preview holds from its read until its image is painted (`PaintHold`), `src/prefetch.rs` the ring of
decoded neighbour previews (`Ring`, a port of `prefetch.ts`: the current
file's two neighbours, the paging direction's first, under
`PREFETCH_PIXEL_CAP`, each image either in the ring or on screen, cleared on
an open or a re-listing and narrowed by `retain` on a `refilter`, the
entries the canvas outgrew given up by `release`; off under
`--no-prefetch`, which also turns the 1:1 crop's read ahead off), `src/fitscale.rs` the `n/8` DCT scale the fit view's
preview is decoded at (`scale_for`, the smallest whose decoded size is not
below the source's fit in the preview canvas, 8 for an unknown canvas;
`serves`, whether a decoded image still covers a canvas, which a settled
canvas change checks the image on screen and the ring against, re-reading
what falls short; `scaled`, mozjpeg's `ceil(native * n / 8)`), `src/mcp.rs` the MCP
companion's server (the engine's `Mcp` with all its tools, the tree's home directory and the library store on a tokio runtime of its own on one
`mcp` thread, `Control`, which spawns them on the first switch on of `mcpEnabled` and keeps them for the session, running each switch in order and sending its `McpState` as `scan::Event::McpState`, on `--mcp-port` for a test
run, each tool call reaching the view as `scan::Event::Mcp`, stopped on quit;
`with_screenshot` only in a build with the `screenshot` cargo feature, which
turns on GPUI's `test-support` through a direct `gpui-pre-platform` dependency,
`mise run app:dev:screenshot`), `src/screenshot.rs` that feature's capture
(`capture`, the window's last drawn frame through `Window::render_to_image`,
which the view's `screenshot` takes after the next drawn frame or as it is
after `SCREENSHOT_FRAME_WAIT`, ahead of `companion::answer` and so whatever the
view is doing; `encode`, scaled to the asked long edge, never up, and a PNG,
off the UI thread; its pure parts also built for the tests),
`src/companion.rs` the answers to its tool calls (a port of `companion.ts`
over a snapshot of the view: the strip's selection, its targets as
`selected`, the current photo's `photo_tier` (`good` or null, the engine's
`StoredEyes::photo_tier` over its `Facts`' focus), its burst
(`burstOf`, each frame's sharpness and `eye_sharpness`, the stored
`full_eye_sharp`, from the `Facts`, and its `rank` by `burst::burst_ranks`), the coverage table
(`Coverage`: every keymap action, right-click item, menu item, folder
operation and settings page mapped to its tool, to a tool refused with
`not_in_app` until the feature lands (`rename_file`) or to the
reason it has none, tested against the keymap's actions),
`set_judgment`'s changes, one undo
entry through the judgment keys' view, row and writer path, the `Key` a
keymap action and its tool both run through the view's `perform` (the moves,
`select_all`, `reject_rest`, `undo` and `redo`, a trash run on top stepped
as `StepTrash`, its redo refused unless `mcpAllowDestructive`), `set_sort` and `set_filter` as the menu clicks the view's
`apply_menu` applies (a view-only folder
refusing the sort), `set_panes` through `change_panels` and `set_overlays`
flipping only the `f`, `e`, `m` and `d` overlays and the grayscale latch that differ, each reported back
by `get_view` (`filter`, `filter_offers`, `panes`, `overlays`), `open_folder`
through `open_from_tree` (the open folder not reopened), `tree_folder` through
`tree_toggle` and the tree menu's `folder_action` on the drawn row of the
path, `set_folder_label` through the menu's own `set_folder_label` on that row,
answered once the label is stored (refused without a library), `reveal` through `folder_action` / `files_action`, `Status`, the
`get_status` answer of the status line, the scan pass (pass 3's
`checking faces` too), a listing or run under
way, the notes and the failures (`pane_notes`, `pane_errors`) and the `Operation` under
way or last ended (asking, held, running with done / total, finished,
failed), `trash_photos`, the strip menu's Move to Trash / Delete Permanently
on the given photos or the targets, a move previewed as an `Op` the view keeps
as the `Pending` its id names and run on a confirming call while
`mcpAllowDestructive` is on (through `request_run`, no dialog), else, like
every delete, the app's dialog opened through `confirm_trash`,
`rewrite_sidecars`, `delete_sidecars`, `sequence_timestamps`,
`import_folder` and `rename_by_capture_date`, the tree menu's flows started
through `folder_op` (`FolderOp`), their dialog opened while
`mcpAllowDestructive` is off, else their preview's dialog content kept as the
`Pending` (`mcp_folder` marking the flow, `get_status`'s `pending`; an
import's naming the plan its run copies) and run on a confirming call through
`run_confirmed`, `rename_folder`, the tree's `Rename…` previewed as a
`Pending` and run through `request_rename` while `mcpAllowDestructive` is on,
else the tree's inline rename opened with the name filled in (`ask_rename`)
for the user's Enter, `clear_cache`, the Cache page's `Clear Cache` previewed
and run through `ClearFlow::confirmed` while `mcpAllowDestructive` is on,
else its confirmation opened through `press_clear`, `cancel_operation`, the dialog's Cancel, a sequencing
or import run's cancel or the `Pending` forgotten,
answered while the view drops keys, and `wait_for_idle`,
answered by the view's `observe_self` once `Status::idle`, else at its
timeout, `get_settings`, what the settings modal shows (`group_min_faces`
and `wrap_at_ends` with its choices
among them), `set_settings`, the
modal's own `settingsview::Change`s by its rules, which the view's
`apply_setting` applies as it does the modal's (never `mcpAllowDestructive`,
a `group_min_faces` outside 2 to 20 or not an integer refused, an unknown
`wrap_at_ends` refused,
refused while a folder operation runs), and `Busy`, which refuses every request but the reads (`READS`) while
`key_down` drops keys), and `src/viewed.rs` the
pure parts of remembering the folder: the coalescing `set_last_viewed` writer
(`Latest`, one pending file per folder, which the next open resumes at), the per-folder `mark_viewed`
batches (`Batches`) and the `VIEW_DWELL_MS` dwell of a decoded preview
(`Dwell`), and `src/resync.rs` when a change the engine's folder watcher
(`watch::Watch`, its callback sending into the same channel) reports
re-lists the open folder (`Resync`: at once when idle, else once the listing
or scan under way ends, a burst collapsing into one), the current file
landing where `filter::anchor_after_filter` puts it, the strip keeping the same files in view (`strip.rs`'s
`carried_offset`) and the loaded thumbnails of files still listed
(`carried_indices`), `src/mark.rs` the port of `focus.ts`'s mark states
(`af_eye_state`: Good / Neutral / Low, Good being the engine's
`StoredEyes::photo_tier`, which holds the rule and its cuts, Low being
`full_eye_sharp` under `LOW_FULL_EYE_SHARP`; `MarkState`'s `color`, the palette's, and the strip cell's `icon`), `closed_eyes_mark`, the strip cell's closed-eyes mark rule (the judged face's stored eye state closed, or a closed count of at least 1 as `group::shown` gives it at the threshold, so none from the counts under the gate), `focus_mark`, `upright_point` and the face boxes' `face_marks`,
`face_label` and `face_label_at`, `src/palette.rs` the one place a mark
color or a label color is defined, each a step of a gpui-component
`ColorName` scale (`label`, a color label's background at step 600 and its
`#fafafa` name, the strip's band and the menus' Tag alike; `mark`, a
chromatic `Mark`, the stars, pick, reject, Good and the closed eyes, at
step 400 over the photo and on a dark surface, at 700 on a light one;
`face`, the face focus states; `badge`; `shadow`, the one black copy at
`MARK_SHADOW` under every strip mark over the photo), `src/faces.rs` the port of `faces.ts`'s
`FaceCache` (each path detected once, kept by path, a clear dropping the
answers issued before it), `src/eyes.rs` the port of `eyes.ts`'s `EyesCache`
(one judgment in flight, unknown eyes cached, a clear dropping the answers
issued before it, and the latest ticket's id in a shared atomic the
engine's `current` check reads, so while a judgment runs only a clear
supersedes it, a newer request's id following only a settle or a clear), `src/facemesh.rs` the port of `facemesh.ts` (MediaPipe's
face parts outline and iris edges, `mesh_edges`, `mesh_points`), and
`src/overlay.rs` the
`f` overlay: the toggle, the current file's `Focus` read through the index's
read-only connection (again when a pass 1 or pass 2 message names the file),
the current RAW file's faces detected and its eyes judged once its image is
shown through the engine's `ondemand::read_faces` / `read_eyes` (one `eyes`
timing line per judgment, the file current by then asked for once one
settles; both cleared on every listing), drawn only on the current file's own
image, and the painting of the AF mark, the face boxes with their landmark
dots, the judged face's mesh and the upright labels over the upright image's
bounds, `src/meta.rs` the right-hand meta pane's rows (`groups`,
a port of `meta.ts`'s `metaGroups` over the engine's `exif::Metadata`, which
`load` builds next to the preview: the `EXIF` and `Maker note` groups, the
latter also carrying the index's AF point and frame (`af_rows`) after
`AF tracking`, and an `Analysis` group (`analysis`) of every value passes 1
to 3 stored for the shown file: `metaGroups`' rows with its labels and
strings, the full-size eye score named `Eye focus`, the closed probability, the EAR, the mesh's eye
offset, the edge gap, the preview's sharpness, the gate count as `Similar
faces` on every frame, and pass 3's `Faces judged`, `Faces with closed eyes`
and `Faces with soft eyes` through `group::shown` at the group threshold,
none under the gate; both from the window's
`Facts` of the file, never the on-demand eyes judgment; `name_segments`, the
file name heading cut after each `_`, `-` and space), `src/viewonly.rs`
whether a folder is JPEG-only and so view-only (`is_view_only`, a port of
`viewonly.ts`), whose `VIEW_ONLY_NOTE` the strip header's badge shows (a
gpui-component `Tag`, `view_only_badge`), and
which keeps such a folder in capture order (`sort_for`), `src/empty.rs` why
the preview area shows no photo (a port of `empty.ts`: `state`, no folder, no
listed file, no shown file, then a failed preview of the current file, then
a failed 1:1 read of it; `text`, `NO_FILES_TEXT`, `filter::FILTERED_TEXT`,
`PREVIEW_FAILED_TEXT` and `ZOOM_FAILED_TEXT`; and
`open_hint`, the no-folder message with the `open` action's keys, still
without the Tauri drop clause), which the window centers over the preview
canvas, the no-folder message opening the folder picker on a click, and `src/zoom.rs` the 1:1 view on `z` (`CROP_MAX`,
`crop_size` and the crop read, a port of the Tauri `focus_crop`, turned
upright on the CPU; the `Zoom` state machine of `toggleZoom` / `requestCrop`,
one read in flight, an earlier page's crop held on screen until the current
one arrives, a resize re-cut after `CROP_RESIZE_DEBOUNCE`,
`read_failed`, the current page's read failed with no crop of it held, and
the read ahead (`prefetch`) under the prefetch ring's gate: the current
page's crop once its preview is shown, so a `z` paints one held (`Toggled::Held`)
or waits for the read in flight, its `zoom` line printed either way, and
while zoomed the next neighbour's (`ahead_arrived`), which a page onto it
shows without a read, each dropped by a page elsewhere, a re-listing
(`relisted`) or another viewport (`fit`), a failed one silent until `z`; and where
the crop and the scaled-preview placeholder are painted, one JPEG pixel per
device pixel with the focus point at the canvas center), `src/tree.rs` the
left pane's folder tree (a port of the state half of `tree.ts`: the roots,
each folder's listed children, expansion, RAW count and failed listing, the
cached counts of the index's `folder_counts` table (`set_cached_counts`,
keyed by the tree's own spelling, which an unlisted row shows until a listing
or an open's `set_listed_count` gives its own; `CountWrites`, the coalescing
of the counts the tree learns, and of the prunes of the child folders a
listing no longer holds (`prune_keep`), on their way to that table in push
order), the folders' color labels (`set_labels`, `set_label`, carried along
by `rename_folder`), the
drawn `rows`, each with its label, and the path spelling `ancestors_within`, `respell` and
`relation` compare by, case ignored on Windows and macOS), which the window
draws as a `uniform_list`, fills from the engine's `folders`, expands
down to the open folder on every open, keeps following the disk through the
engine's `treewatch` on its expanded, drawn folders (`watched_folders`) and
re-reads the roots when the window becomes active, and its keyboard (the
cursor's `step`, `tree_key`'s Space / Enter, the type-ahead's
`append_typed` / `type_ahead`, and `collapse_all`), which the tree takes on a
click in its pane and hands back on `escape` or a press elsewhere,
`src/labels.rs` the folder color labels' writes to the library store and
reads of it on one thread in the order given (`Queue`, drained before a
folder rename or a date split and on quit),
`src/treekeys.rs` the keymap actions that still run while the tree has the
keyboard (`TREE_PASSTHROUGH`, `tree_gate`, after `treekeys.ts` but also
letting the strip's `previous` / `next` through, so Left / Right page the
strip, unlike the Tauri app; the settings key, no keymap action, passes
ahead of it in the window's handler),
`src/context.rs` the
right-click menus (a port of `context.ts`: the items with their action, label,
shortcut (the keymap's key name, which the window draws as `Kbd` text), checked and disabled state, `folder_groups`, the tree's reveal,
`Copy Path`, `Copy Folder Name`, `Refresh`, the color label group (the seven
colors and `No label` as Tags, the folder's checked, disabled without a
library) and, off a root, `Expand All` /
`Collapse All`, `strip_groups`, the strip's `Select All`, reveal, `Copy Path`
/ `Copy File Name`, the judgment groups checked from the focused file (left
out in a view-only folder; in the filter menu's order, the rating rows its
stars) and `Move to Trash…` / `Delete Permanently…`,
`shown_path`, a path without the Windows verbatim prefix the shell refuses,
and `Target`, what an open menu acts on), which the window shows as
gpui-component's `PopupMenu` in a `deferred` / `anchored` layer at the
pointer, `src/trash.rs` the strip's `Move to Trash…` /
`Delete Permanently…` (a port of `trash.ts`: `dialog_text`, the delete
dialog's `swallowed_by_delete` and `confirms_delete`, `progress_status`,
`trashed_status` and `TrashFlow`, idle / asking / running with the button
the dialog opens on and what a key does in it; for the undo,
`restored_status`, `restored_into`, `still_held` and `opens_target`; `Failures`,
the failure lines of the failed writes and runs, a trash run's lines
dropped when the next one starts, one dropped by the task popover's
dismiss, `remove_matching`), which
the window opens as a gpui-component `Dialog` in `Root`'s layer through
`src/modal.rs` (`Modal`, the open and close that follow a flow after the
current update, the shell with the component's own closing, backdrop and
animations off, and `backdrop`, the dimmed window the view draws under it
below the title bar, leaving the bar out,
that keeps a press from moving the focus) and runs through the engine's `trash::trash_listed` /
`trash::delete_listed` on a background task, undoing a run with
`trash::undo_run` and redoing it with `trash::redo_run`, `src/idle.rs` the gate holding
a confirmed run, or a run's undo or redo, for the end of the listing or scan under way (`IdleGate`, one
held operation, a later request replacing it, and the in-flight count no
listing starts under; `cancels_scan`, a port of `idle.ts`), `src/dialog.rs` the
confirmation dialog model the folder operations share (the content, which
buttons are enabled, the one the focus goes to, and what Escape, Enter and
Space do), `src/folderops.rs` the
folder menu's operations (the flow under way, one at a time, their dialog
opened as a gpui-component `Dialog` through `modal.rs` like the trash
dialog's), `src/sidecars.rs` the port of `sidecars.ts`
(`Rewrite Sidecars from Index…` / `Delete Sidecars…`), `src/sequence.rs` the
port of `sequence.ts` (`Sequence JPEG Timestamps…`), `src/import.rs` the port
of `import.ts` (`Import…`, and `done_notification`, the OS notification of a
run's end posted only while the window is not active: `Import finished` or
`Import canceled` over the status line's `done_status`), `src/datefolder.rs` the port of `datefolder.ts`
(`Rename by Capture Date…`), `src/rename.rs` the port of `rename.ts`'s folder
parts (the tree's inline `Rename…`), and `src/peaking.rs`
the focus peaking overlay on `e` (`PEAKING_THRESHOLD`, `PEAKING_COLOR` and the
Sobel of `peaking.ts`; one layer per view, the fit view and the 1:1 crop,
keyed by the source image and its drawn device size, one job in flight on the
background executor, the fit view's image resized to its drawn size first;
its `luma`, `sobel` and `overlay_of` shared with the mask),
`src/focusmask.rs` the focus mask overlay on `m` (the sharp regions as a
semi-transparent `MASK_COLOR` area: peaking's Sobel smoothed by two
border-normalized box blurs, alpha ramping from `MASK_THRESHOLD` over
`MASK_RAMP` to `MASK_OPACITY`, straight alpha; `radius`, the drawn long edge
over `FIT_RADIUS_DIVISOR`, at least `FIT_RADIUS_MIN`, in the fit view and
`CROP_RADIUS` on the 1:1 crop; its layers a second `peaking::Peaking`, drawn
under peaking's),
`src/grayscale.rs` the momentary grayscale preview on a held `g` (`Hold`:
`press`, `key_up` of the held key, `modifiers_changed`, a modifier going up
ending it, and `release`, on the window's deactivation and the view's blur;
`set`, the MCP `set_overlays` latch, which only `set` or the key's own
release ends;
only the photo, the fit view and the 1:1 placeholder and crop, is drawn with
the image sprite's grayscale flag, the overlays keeping their colors),
`src/perf.rs` the performance overlay's data (`Perf`, a port of `perf.ts`:
the engine's `perf::Sample`s stamped on arrival and the per-switch
`timing::Stages` of the last `WINDOW`, recording only while on, the latency
axis maximum never below `LATENCY_FLOOR` and the read axis maximum never
below `READ_FLOOR_BPS`; `latency_start`, the key else the selection change),
`src/perfgraph.rs` the overlay on `d` (`Overlay`: the engine's
`perf::Sampler`, whose samples reach the view as `Event::Perf`, and a 500 ms
redraw, both only while shown; the pure layout, `x_of`, `y_of`, `stack` over
the `page` line's stages and `shown`; `paint`, a port of `drawPerf`
as a 120 px band along the bottom of the preview canvas over the fit view
and the 1:1 crop alike), `src/progress.rs` the status row's task indicators (`tasks`,
every running task from the view's `Sources`, each a `Task` of its `Kind`,
its label, its `Amount`, counted or unknown, its tooltip's one line, whether
the popover offers its Cancel (a sequencing or import run) and whether the
gate holds it (`count`, `done/total` or `waiting`), in
the fixed kind order scan, trash (a Move to Trash / Delete Permanently run,
its redo or undo), folder (a folder operation's run), update (its download or
verify), a kind's running task before the operation the idle gate holds,
which is unknown; `slots`, each kind's slot with its first task; `fraction`,
a port of `progress.ts`'s `progressWidth`; `Ended`, the operation that last
came back, listed until `LINGER` after its end, a cache clear left out;
`failures`, the `get_status` error lines, each `Failure` with the `Source`
its dismiss clears, the sidecar notes, the export listing's failure, the
tree's note or a write line, and `failure_tip`; `Popover`, the task
popover's open state, a press that closed it not reopening it), which the window draws in the
status row's `StatusBar`, right of the position, one fixed-width slot per
kind (`task_indicators`), each the kind's Lucide icon (`scan-face`,
`trash`, `folder`, `download`) beside a small gpui-component
`ProgressCircle`, an unknown one dim and loading, with its line as a
`Tooltip`, an empty slot keeping its width, then the failure slot,
`triangle-alert` in the theme's danger color while a failure is kept, a
press on any slot opening the task popover (`task_list`, `deferred` /
`anchored` above them as the strip's menus, closed by a press outside or
Escape): each task with its label, a gpui-component `Progress` bar, its
`count` and, on a sequencing or import run, a `Cancel` running
`dismiss_folder_dialog` as `cancel_operation` does, the lingering `Ended`,
then the failures, each with an `x` dismiss that clears its source
(`dismiss_failure`), and `Clear All`; the meta pane draws no note and no
error: the step note (`set_step_note`) and an import's result are
transient in-app gpui-component notifications (`toast`, under one id, the
next replacing it) and the update's restart notice a sticky one with
`Restart Now` (`toast_restart`, pushed once),
and `src/panels.rs` the panes shown (`Panels`, a
port of `panels.ts` and the Tauri `panels_setting`: `toggle`, `toggle_sides`,
`from_setting` and `setting`, the `panels` value of the settings store, a
missing or non-boolean entry meaning shown), which the window's
`change_panels` sets on `toggleLeft`, `toggleRight`, `toggleStrip` and
`toggleSides`, the left pane giving up the keyboard when hidden, a 1:1 crop
re-cut and `panels` written (neither read nor written under `--auto`), and
`src/panewidths.rs` the side panes' widths (`PaneWidths`, `DEFAULT` 220 px
within `MIN` and `MAX`, the preview kept `PREVIEW_MIN`; `from_setting` and
`setting`, the `panelWidths` value; `wanted`, the width a drag wants, the
pane's drawn width at the press moved by the pointer's travel from it;
`dragged`, the widths that wanted width gives; `drawn`, the panes narrowed while the window cannot hold
them), which the window sets from gpui-component's standalone
`resize_handle` on the preview's edges and writes at the drag's end (neither
read nor written under `--auto`), and `src/stripheight.rs` the strip's
height, its cells' (`DEFAULT` 128 px within `MIN` and `MAX`, the preview kept
`PREVIEW_MIN`; `HEADER`, the header row over the cells, and `GUTTER`, the
9 px band under them holding the horizontal scrollbar's track, which the
drawn pane adds; `from_setting` and `setting`, the `stripHeight` value;
`wanted`, the pane height a drag of its top edge wants, the height at the
press moved by the pointer's travel from it; `dragged`, the cells' height
that gives, the header and the gutter counted; `drawn`, the cells drawn
shorter while the window cannot hold them and `PREVIEW_MIN`, the user's
height kept), which the window sets from a vertical `resize_handle` on the
header's top edge, the cells
resized around those in view (`Strip::set_geometry`), draws at `drawn` of
the window's room on every window resize, and writes at the
drag's end (neither read nor written under `--auto`), next to
`open`, the OS folder picker whose folder opens as a click in the tree does
unless another open came first, and `src/dropped.rs` the rules of a drop onto
the window (a port of the Tauri `dropped_dir`: `single`, the one path a drop
names, `dropped_dir`, a directory as is and a file by its parent, and
`DROP_TEXT`, the status line's refusal), which the window's root `div` takes
through `on_drop::<ExternalPaths>`, resolving off the UI thread, a later drop
winning, and opening the folder as a click in the tree does, while
`drop_outline` draws the Tauri drag outline over the main area; `main.rs`'s
`open_main` starts the UI layers and opens the window, which `main` and the
test-only `src/uitest.rs` both call (`Ui`, the view opened on GPUI's
`TestAppContext` over a temporary index, library and settings store, GPUI's
`test-support` coming from a `gpui-pre-platform` dev-dependency;
`wait_until`, a bounded real-time wait for the app's own threads; its drop
quitting the app and removing the folder; its watchdog thread, which writes
the harness phase that ran past `PHASE_MAX` with its log lines to stderr and
aborts, and the UI tests).

At the repository root, `install.sh` (POSIX sh, shellchecked by
`mise run lint`) and `install.ps1` are the one-line installers the docs lead
with (`curl -fsSL …/main/install.sh | sh`, `irm …/main/install.ps1 | iex`):
they resolve the latest release, check the download against its
`SHA256SUMS` and install it where the updater expects it,
`/Applications/Handpic.app` on macOS, `~/.local/bin/handpic` on Linux
through the release's `install.sh` asset (`packaging/linux/install.sh`, a
different script), and the silent per-user setup on Windows.

The `.ts` files a `crates/app` module is called a port of (`sort.ts`,
`filter.ts`, `focus.ts` and the rest), and the Tauri commands some are ported
from, were the removed Tauri app's frontend and commands; they are in git
history.

## Language

**Write everything in the repository in English.** This covers documentation
(`README.md`, `CLAUDE.md`, `docs/**`, skill and agent definitions), code
comments, commit messages, PR titles and bodies, and any other text that lands
in the repository. The exceptions are `README.ja.md` and `docs/humans/*.ja.md`,
the Japanese translations of `README.md` and `docs/humans/<name>.md`; their
bodies are Japanese. Keep each pair in sync: a PR that changes `README.md` or
`docs/humans/<name>.md` updates `README.ja.md` or `docs/humans/<name>.ja.md` in
the same PR, and vice versa.

Conversation with the user stays in Japanese; only what gets committed is
English.

## Commits

Conventional Commits, in English. Example:
`feat(cli): add a partial decode benchmark`

## Development

Do all development through the `develop` skill (`/develop`), however small the
change. Do not edit code and open a PR by hand or through `/pr` alone.

On the Windows host, run `python` and `node` through `mise x --` (for example
`mise x -- python script.py`); a bare invocation can hang or be missing from
`PATH` in Git Bash. Git Bash also rewrites any argument of a native executable
that starts with `/` as a Windows path (`/exit` becomes
`C:/Program Files/Git/exit`), so prefix such a command with
`MSYS_NO_PATHCONV=1`.

Do not run load tests locally: no generated CPU load (spinning threads or
processes) and no test loops repeated under it. Many other sessions share the
host, and a saturating run starves them. Leave such verification to CI, or ask
the user before running anything of the kind.
