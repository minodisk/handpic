# Results: Windows real-device checks (2026-11-28)

Pending Windows checks of `todo.md`, run by hand on Windows 11 with a debug
and a release build of `97760424`. Twenty checks: twelve passed, one more
passed by not reproducing, three passed in part, one failed, and three gave no
answer (one answered "no" and found a panic, one was inconclusive, one was not
run). Four bugs came out of the run, fixed in this plan: the tree losing a
renamed folder's row (fix 1), the group threshold's `-` / `+` applying
nothing (fix 2), a kept split folder's stale count (fix 3) and the release exe
panicking on a closed stdout (fix 4). The raw notes are `notes.md` in this
folder; `captures/` holds the tree comparison and the progress circle frames.

## Setup

- Machine: Windows 11 Home, one 5120x1440 display, the taskbar docked left,
  FancyZones placing windows; other sessions kept the CPU busy (16 to 54 %)
  throughout.
- Debug build of `97760424` with `--features screenshot` (`RUSTC_WRAPPER=`,
  `-j 2`, 15 min 43 s), copied to `D:\Photos\tests\20261128-gs\handpic-dbg.exe`;
  a release build of the same commit for the timing and PowerShell checks.
- Run `m1`: its own `--index`, `--settings` and `--log` under
  `D:\Photos\tests\20261128-gs\run\m1`, the store seeded with
  `{"mcpEnabled": true}`, the default MCP port 41917. The window's client area
  was 1684x1439.
- Input: `WM_` messages posted to the app's window, the terminal staying in
  the foreground; posted key messages carry no modifier state, so the
  modifier cases used real `keybd_event` input with the window in the
  foreground, under `D:\Photos\tests\.ui-lock`. Screenshots through the MCP
  `screenshot` tool at long edge 1684 (1:1), and desktop captures where a
  timing needed frames faster than that tool's 0.3 s.
- Test folders: hardlinks and `robocopy /J` cold copies under
  `D:\Photos\tests\20261128-gs\`: `menus` (53 ARW), `sidecars` (300 ARW with
  `.xmp`), `jpeg500` (500 JPEGs), `collide`, `split`, `tips` and the import
  destination `import-dst`.

## App: right-click menus drawn as PopupMenu, the keys box: PASS

- The strip menu on cell 4: Escape closed it with 4 / 53 kept; `p` closed it,
  picked cell 4 and auto-advanced to 5; Right and Left closed it and paged; a
  left press on the preview closed it and kept the file; a right-click on
  cell 2 replaced the menu there.
- After every close the keys were back on the view (Escape then Right paged).
- With the tree holding the keyboard, the tree menu's `Copy Folder Name`
  filled the clipboard, dropped the tree's ring, and Down then paged the strip.
- Side note: a single click on the already-open folder's name starts the
  inline rename (Escape cancels it). Out of scope here.

## App: the EXIF filter's Lens section: PASS

The filter menu on `menus` (7 lenses) drew `Lens` right after `Camera` with
its 7 items, before `Aperture`.

## App: gpui-component adoption, Step 4 (menus): PASS

- Surface `#171717`, border `#2f2f2f` (white 10 % over the surface), hover
  `#262626` rounded, 26 px rows, separators across the padding, muted
  headings, the check at the left of a checked item. No disabled item exists
  in Sort or Filter, so that clause does not apply.
- Sort and Filter open above their buttons with the right edges aligned.
- An outside press closes either (a strip cell, which also selects it; the
  preview; the menu's own button, which does not reopen it). An item click
  applies and keeps the menu open.
- With Filter open, Right, `e`, `f`, Down (`burstNext`) and `z` acted and the
  menu stayed open; Escape closed it.
- The overflowing Filter menu scrolled by wheel, track press (staying open)
  and thumb drag, and reopened at the top. Nothing took the focus.

## App: gpui-component adoption, Step 5 (`Root`): PARTIAL

- `ctrl+,` opened the settings; in a label name field `ctrl+a`, `ctrl+c`
  copied `Yellow`; Tab and Shift+Tab walked the fields.
- On the Keyboard Shortcuts page `+` then Shift+Tab captured `Shift+Tab`; `+`
  then Tab captured `tab` and refused it as bound to `toggleSides`.
- Closed, Shift+Tab hid the strip and Tab both side panes, and back.
- A click in the tree, Down, Escape, then Right paged the photos.
- Quit and relaunch: there is no `q` quit key in the GPUI app (the box's
  expectation came from Tauri); the window's close and a relaunch without a
  folder reopened the last folder and the window's place, with no drift over
  three cycles.
- Not run: the IME.

## App: gpui-component adoption, Step 6 (trash / delete dialog): PARTIAL

- `Move to Trash…`: a 640 px box with the title, the line, the red run button
  ringed, Cancel, no close button, the window dimmed.
- Tab, Shift+Tab, Tab put the ring on Cancel; Enter there and Escape closed
  with the file kept.
- Backdrop presses and double-clicks (also just under the bar) and presses
  on the box text left the dialog and the window as they were; `ctrl+,` and
  Right did nothing; the wheel over the strip did not scroll it.
- Enter, Space and a click on the run button each moved the file; Ctrl+Z
  restored each.
- `Delete Permanently…` opened on Cancel; Enter, Space and Shift+Enter, on
  Cancel and on the run button after Tab, deleted nothing. Enter held from
  before the menu item's click deleted nothing. A single click on the run
  button deletes.
- A 300-file run: Escape 150 ms in did nothing, both buttons dimmed, the
  dialog closed at the end with `Moved 300 files to the Trash`.
- Confirmed during pass 2: the run was held for the scan's end, the scan
  canceled, then the run and the rescan.
- With the tree holding the keyboard before the dialog, it still held it
  after the run's end and after an Escape.
- Not runnable here: `ctrl+space` (Raycast's global hotkey on this host
  takes it), and a double-click whose second click lands on the run button
  (the menu item and the run button never overlap; a second click 120 ms
  later 230 px away counts as a single click, which deletes by design).

## App: gpui-component adoption, Step 7 (folder operations' dialog): PASS

- Rewrite Sidecars: the 640 px box, its row, the light run button ringed,
  Cancel, dimmed, no close button; Tab order, other keys ignored, backdrop
  and box-text presses ignored, Enter on Cancel closed; Space ran it and an
  Escape during the run did nothing, both buttons dimmed, the note shown, the
  circle in the status row, closed at the end.
- Delete Sidecars: the red `Move to Trash` and its row.
- A disabled run (a colliding Rename by Capture Date): `Run` dimmed, the ring
  on Cancel and kept there by Tab, Enter closed.
- A 500-row Sequence list scrolled in the box with the buttons in view. A
  Sequence run dimmed `Run`, ringed Cancel and showed its note; Enter
  cancelled it, and Escape cancelled a second run (slow to end on the busy
  host).
- Import of 600 files: the dialog stepped aside, the date folder opened, the
  keys worked, `ctrl+,` opened nothing, `Import…` brought the dialog back
  with Cancel ringed, and Escape stepped it aside again.
- An operation pressed during pass 1: Delete Sidecars waited
  (`Delete Sidecars: waiting for the scan to finish`) and opened its dialog
  when the scan ended; Sequence opened at once, as it neither waits for nor
  touches the scan.
- The box's "after each close the tree still has the keyboard" is stale: a
  press on the tree's `PopupMenu` item hands the keyboard back
  (`native-context-menu`, later than the box). The inline rename then worked
  (Enter renamed, Escape cancelled).
- Bug (fix 1): after a 1254 ms inline rename of `collide` to `collidex` the
  tree lost the `collidex` row (on disk and in `list_folders`; `Refresh`
  brought it back); a second, 3 ms rename kept the row. The parent's watcher
  re-listing landed before `folder_renamed`, and `Tree::rename_folder`
  dropped the child at the new path as stale though the list no longer held
  the old one.

## Engine: chunked Delete Sidecars on Windows: PASS

300 `.xmp` moved with Enter on `Move to Trash`; the circle, captured about
every 60 ms, was empty at 43 ms, a growing arc from 295 to 700 ms, full from
830 to 996 ms and gone at 1247 ms (`captures/delete-sidecars-circle.png`).
Ctrl+Z restored the 300, Ctrl+Shift+Z moved them again, Ctrl+Z restored them.

## App: Import's strip fill: PASS

During a 600-file import the opened date folder's strip had 1 cell at
`importing 2 / 600`, 4 at 8, 40 at 96 and 136 at about 318: it fills while
the pane counts.

## App: folder tree and Move to Trash, Steps 5 and 6: PASS

- Step 5: a click and three Ctrl+clicks gave `1 / 300 · 4 selected`; a
  Ctrl+click on a middle one dropped it with the current file kept.
- Step 6: a left click on another cell closed the strip menu and paged; a
  press on the preview and Escape closed it.

## App: the strip cell tooltip's delay and wrap: PASS

On a file held open with no sharing (`os error 32`), a posted hover onto the
cell showed the tooltip first at 544, 570 and 552 ms (three runs, frames
every 20 to 30 ms), two lines in a 377 px box inside the window.

## App: the group threshold field: PARTIAL

- `3` and Enter applied (`group threshold: 5 -> 3`); `25` and `1` with Enter
  showed `Faces in a group photo must be a whole number from 2 to 20.` with
  the field back to 3; `4` and Escape committed and closed the settings;
  typed digits rated nothing.
- Bug (fix 2): `+` / `-` changed only the field's text (3, 4, 5, 4 shown) and
  applied nothing (no log line; a later refusal showed 3 in force). gpui-base
  0.9.1's `InputState::new` sets a step of 1, so `apply_number_step` steps the
  text silently and never emits `NumberInputEvent::Step`.

## App: the settings under the title bar, Windows: PASS

With the settings open, real clicks on minimize and maximize and a drag of
the bar (and back) worked; the settings stayed open.

## App: the title bar over the cache confirmation (second box): PASS

With `Clear the index cache?` over the settings and the bar undimmed:
minimize, maximize, a drag and back, a double-click on the bar (zoom and
restore); the dialog still waited; Escape closed it; reopened, Tab and Enter
on Cancel closed it with the cache kept.

## App: a split that keeps undated files, its count: FAIL

`split` (6 dated files and `undated.ARW`, listed once as 7, collapsed), split
through MCP and the dialog: `Split split into 2026-08-22 (3), 2026-09-19 (3);
split kept (1 left)`. The date folders showed 3 each while collapsed, but
`split` still showed 7 while holding 1. Expected none until listed. Bug (fix
3): `date_folder_ran` re-lists the parent and re-reads the cached counts, but
the original's count listed in the session wins.

## App: an operation pressed during pass 1: PASS

On cold copies with fresh indexes: Delete Sidecars pressed at
`scanning 242/300` waited and opened its dialog once the scan ended (log
`sidecars: Delete Sidecars held for the scan's end`); Sequence pressed at
`scanning 160/500` opened during the scan, by design.

## App: a JPEG folder's gray strip cells: PASS (not reproduced)

`jpeg500` warm: every cell in view had its thumbnail at `scanning 490/500`.
A cold `robocopy /J` copy: all 11 cells in view had thumbnails at
`scanning 152/500` (8 s into a 32.1 s pass 1), and no `thumbnail read failed`
or `thumbnail not scanned` line in `Handpic.log`.

## App: always-visible scrollbars, the gutter compare: PASS

A `subst` drive of the test folder, a debug build of the commit before
`d8fc4a39` and the current one, each on a fresh index, the same folders
expanded and collapsed through MCP `tree_folder`: desktop captures of the
tree pane differ only in the three count pills, each exactly 4 px further left
(for example 52: x 191-201 to 187-197); rows, text and icons are identical
(`captures/tree-old.png`, `captures/tree-new.png`).

## App: the GUI-subsystem release build under PowerShell 7: no, and a panic

PowerShell 7.7.0 (the Store package from winget), `& handpic-rel.exe ...
--auto 5 <ARW> > out.txt`: the prompt returned at once and `out.txt` stayed
empty. The app then panicked at its first `page` line: `failed printing to
stdout: ... (os error 232)` from `std::io::stdio`, pwsh having closed the pipe
it gave. Windows PowerShell 5.1, the same command: the prompt returned at
once, the file stayed empty, and the app ran to its normal quit. Bug (fix 4):
`println!` panics on a closed stdout, which `logger.rs` already avoided for
stderr.

Re-run after fix 4 (2026-11-29, release build of `33647c8f`, the same
command in pwsh 7.7.0 on a fresh `--index`): the prompt returned at once,
`out.txt` stayed empty (0 bytes), and the app ran to its normal quit
(`quit: settings writes drained=true`) with no `panic:` line in
`Handpic.log`: PASS.

## App: `present` p95 with the strip: inconclusive

Release build, `--auto 60` on the 20-file ARW compare folder, warm index,
window 1600x1000, stdout to a pipe. `present` p50 / p95 / max: 0.60 / 1.18 /
1.55, 0.70 / 2.03 / 2.36 and 0.77 / 1.60 / 2.06 ms, with the CPU 21, 39 and
54 % busy before each run (other sessions). Over 1 ms, but not the quiet-host
same-session A/B the box asks for.

## App: the scan pause on the SATA SSD: not run

`D:` was idle, but the CPU stayed 16 to 54 % busy from other sessions, and
the method needs a settled host (the 2026-11-23 runs gated on 15 % or less).
