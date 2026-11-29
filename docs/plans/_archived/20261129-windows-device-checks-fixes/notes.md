# Notes

Setup: debug build of 97760424 with --features screenshot (RUSTC_WRAPPER=, -j 2, 15m43s), copied to D:\Photos\tests\20261128-gs\handpic-dbg.exe. Run m1: --index/--settings/--log under D:\Photos\tests\20261128-gs\run\m1, import {"mcpEnabled": true}, default MCP port 41917. Folder menus (53 ARW hardlinks: c5 step7 photos + c5 marks). Window client 1684x1439. Input: posted WM_ messages to the app's hwnd (foreground stayed the terminal), screenshot via MCP at long_edge 1684 (1:1).

## L909 context menu keys — PASS
- strip right-click cell 4 -> menu at pointer, current 4. Escape -> menu closed, still 4/53.
- reopen, `p` -> menu closed, cell 4 picked (dot), auto-advance to 5/53.
- menu on 5, Right -> closed, 6/53. menu on 6, Left -> closed, 5/53.
- menu on 5, left press on the preview -> closed, 5/53 kept.
- menu on 5 (seen), right-click cell 2 -> menu replaced at cell 2, current 2/53.
- Escape then Right -> 3/53 (keys back on the view after every close; also after p/Left/Right).
- tree holding keys (click on the row margin of `menus`; Down moved the tree cursor to `run`), right-click `sidecars` -> tree menu, ring still on `run`; click `Copy Folder Name` -> clipboard `sidecars`, ring gone, Down then moved the strip 3 -> 4 (tree no longer holds the keyboard).
- Side note: a single click on the open folder's name (already open) started the inline rename; Escape cancelled it.

## L559 Lens section — PASS
- Filter menu on menus (7 lenses): wheel-scrolled, `Lens` drawn right after `Camera` with its 7 items, before `Aperture`.

## L709 Step 4 menus — PASS (no disabled item exists in Sort/Filter; n/a)
- Filter: surface #171717, border #2f2f2f (white 10% over #171717), hover #262626 rounded, rows 26 px (877-902), separators span the padding (from x 1410), headings muted, check at the left of a checked item.
- Sort (right edge 1613) and Filter (1676) open above their buttons, right edges on the buttons'.
- Outside press closes: strip cell (closes + selects the cell, 8 -> 11), preview, own button (closes, does not reopen) for Sort and Filter.
- Item click (SONY ILCE-6400) applies (1 / 2 (53)), menu stays; unchecked again.
- With Filter open: Right x2 paged 4 -> 6, e and f on, Down (burstNext) 6 -> 8, z zoomed 1:1, z/e/f off, menu open throughout; Escape closed it.
- Overflowing Filter (window 1439 tall): wheel scrolls, scrollbar shown, press on the track scrolled and kept it open, thumb drag (posted, button held) scrolled, reopening starts at the top.
- No focus taken: keys reached the view throughout with the menu open.

## L709 Step 5 Root — PASS except the IME clause (not run)
- Posted WM_KEYDOWN carries no modifier state: real keybd_event under D:\Photos\tests\.ui-lock with the window foreground for modifier keys.
- ctrl+, opened the settings; in Sidecar, a click in Yellow, ctrl+a ctrl+c -> clipboard `Yellow`; Tab -> Green; shift+tab x2 -> Red.
- Keyboard Shortcuts: `+` on Show / hide the filmstrip then shift+tab -> `Shift+Tab` chip; `+` on toggleSides then tab -> captured, refused `"tab" is already bound to toggleSides` (tab captured as a key, not a focus move).
- Closed: shift+tab hid the strip, tab hid both side panes (get_view panes all false), restored the same way.
- Tree click, Down, Escape, Right -> 11 -> 12 (keys back on photos).
- Quit/relaunch: see later.

## L709 Step 6 trash/delete dialog
- Move to Trash dialog: box 640 px (x 522-1161), title, line, red run button with ring, Cancel, no close button, window dimmed.
- Tab, shift+tab, tab -> ring on Cancel; Enter on Cancel closed with the file kept; reopened, Escape closed, file kept.
- Backdrop press, double-click, double-click at client y 40 (just under the bar), press and double-click on the box text: dialog stayed, window rect unchanged (3427,0,5127,1447), not zoomed; ctrl+, (real) and Right did nothing; wheel over the strip did not scroll it (8/53 kept).
- Enter, Space, click on run each moved the file (log runs 1-3, `Moved 1 file to the Trash`), Ctrl+Z restored each (`Restored 1 file from the Trash`).
- Delete Permanently opened on Cancel; Enter, Space, shift+enter on Cancel and on the run button (after Tab) deleted nothing, dialog stayed. ctrl+space: on this host Raycast's global hotkey takes ctrl+space (it opened Raycast's panel), so the clause is not testable here.
- Enter held from before the menu item's click (autorepeat sent): dialog opened on Cancel, nothing deleted.
- Double-click so the second click lands on the run button: not reproducible here, the menu item (strip bottom) and the run button (dialog top, y 252) never overlap; a second click 120 ms later at the run button 230 px away counts as a single click (click_count 1) and deleted the file (by design: `confirms_delete(1)`). A single click on the run button deletes.
- Long run: 300 files (sidecars, select all), Enter then Escape 150 ms later: dialog stayed, both buttons dimmed, `moving to Trash 0 / 300`, closed at the end, `Moved 300 files to the Trash`.
- Held during a scan: trash confirmed with Enter during pass 2 (pass 1 of 300 files took 0.6 s, over before the click): log `Move to Trash held for the scan's end`, `scan faces ... canceled=true`, then the run, then the rescan.
- Ctrl+Z after a move brings the file back (several times). Note: with the tree holding the keyboard Ctrl+Z is swallowed (TREE_PASSTHROUGH has no undo; by design); Escape then Ctrl+Z restored the 300 files (600 with .xmp).
- Tree holding the keyboard before the dialog: after the 300-file run's end, Down moved the tree cursor; after Escape on a dialog opened by MCP trash_photos, Down moved the tree cursor.

## L709 Step 7 folder-op dialogs
- Rewrite Sidecars (tree menu on sidecars): 640 px box, title, row `300 files with a judgment`, line, light `Rewrite` with ring, Cancel, dimmed, no close button.
- Tab, shift+tab, tab -> ring Cancel; f, Right, ctrl+, (real) did nothing; backdrop press, double-click at client y 40, double-click on the box text: dialog stayed, rect unchanged; Enter on Cancel closed.
- Space on Rewrite ran it; Escape right after: dialog stayed, both buttons dimmed, note `Writing the sidecars; this closes once every file is written.`, circle in the status row; closed at the end, `Rewrote the sidecars of 300 files in sidecars`.
- Delete Sidecars: red `Move to Trash`, row `300 XMP sidecars (86.1 KB)` (run = L1127 below).
- Disabled run: Rename by Capture Date on collide\one with collide\2026-08-22 existing: `Run` dimmed, ring on Cancel, note `2026-08-22 already exists next to one; nothing is merged.`; Tab x2 kept the ring on Cancel; Enter closed, nothing renamed.
- Long list: Sequence on jpeg500 (500 rows): list scrolls with a scrollbar in the box, `500 files will be written...`, `4 of them get a new capture time`, Run/Cancel in view. The tall box reaches into the title bar (y 17) and covers the folder name: documented as intended (docs/agents/app.md "Keep its priority under 10 ... so a dialog surface reaching the bar still paints over it").
- Sequence run: Run dimmed, ring to Cancel, note `Cancel stops before the next file...`, `sequencing 61 / 500` moving; Enter cancelled (`canceled, 162 of 500 written`). Second run, Escape 1 s in: cancelled, but `written=24 canceled=true in 93026ms` (24 in-flight files took 93 s: other sessions' python + my old build at ~100% CPU); a third uncancelled run wrote 500 in about 26 s. Not a bug. Completion revealed the output folder in Explorer (closed it).
- Import (sidecars -> import-dst, 600 files 4.85 GB, one folder 2018\2018-03-13): Run: dialog stepped aside, the date folder opened in tree and strip, `importing 2 / 600`; Right paged 1 -> 2; ctrl+, (real) opened nothing; `Import…` from the tree menu brought the dialog back with Run dimmed and the ring on Cancel (`Cancel stops at once...` note); Escape stepped it aside, the run went on (502/600). Cancel: the run ended (`Imported 600 files (4.85 GB)`) before the reopened dialog's Cancel; Cancel was seen on 2026-11-27.
- After each close the tree had NOT the keyboard: a press on the tree's PopupMenu item hands the keyboard back (native-context-menu, 2026-11-16, later than this box's 2026-11-14 expectation; context_layer `hand_back`), so the expectation is stale. The inline rename then works: `Rename…` on collide, typed `collidex` + Enter renamed it (log 1254 ms); `Rename…`, typed `zzz` + Escape: nothing renamed.
- BUG: after that rename the tree lost the `collidex` row (disk had it; `list_folders` listed it; `Refresh` brought it back). A second rename (3 ms) kept the row. Cause: the parent's watcher re-listing landed before `folder_renamed`, whose `tree.rename_folder` drops a child at new_path as stale (`stale` = not under old_path but at/under new_path) even when the list no longer holds the old child.
- Note: helper sent WM_KEYDOWN+WM_CHAR so typed text doubled (`rruunnxx`) on the first try at `run` (which holds the live index; refused Access denied, nothing renamed). Text typed with WM_CHAR only afterwards.
- Pending: an operation pressed during pass 1 opens its dialog when the scan ends (jpeg500 run).

## L709 Step 5 quit / relaunch
- No `q` quit key in the GPUI app (stale expectation from Tauri); `q` did nothing. Quit by the window's close (WM_CLOSE): relaunch without a folder reopened `import-dst\2018\2018-03-13` and the window at 3427,-3,5127,1444 (saved 3427,0,5127,1447, a FancyZones-placed window); two more close/relaunch cycles kept 3427,-3 (no drift).

## L1127 chunked Delete Sidecars — PASS
- Enter on `Move to Trash` (300 .xmp), circle region captured every ~60 ms: empty at 43 ms, partial arcs 295-700 ms, full ring 830-996 ms, gone at 1247 ms (sheet circle1/sheet.png). Ctrl+Z (real) restored 300 .xmp, Ctrl+Shift+Z moved them again, Ctrl+Z restored them.

## L650 Import strip fill — PASS
- Import of 600 files (cold-ish, about 0.7 file/s at first): the opened date folder's strip had 1 cell at `importing 2/600`, 4 at 8/600, 40 at 96/600, 136 at ~318/600: it fills while the pane counts.

## L579
- Step 5 PASS: in import-dst\2018\2018-03-13, click S001, ctrl+click S002, S003, S004 (real Ctrl held, posted clicks): `1 / 300 · 4 selected`; ctrl+click S003: selected S001, S002, S004, current S001.
- Step 6 PASS: strip menu open, left click on another cell closed it and paged to 8; press on the preview and Escape closed it (L909 run).

## L682 tooltip — PASS
- tips folder, g-locked.ARW held open with share none: error `プロセスはファイルにアクセスできません。別のプロセスが使用中です。 (os error 32)`. Posted hover from the preview onto the cell, region captured every ~20-30 ms: tooltip first in the frame at 544, 570, 552 ms (3 runs); two lines, box 377 px wide (x 509-886 in the capture), inside the window.

## L1137 group threshold field
- Typing 3 + Enter applied (`group threshold: 5 -> 3`); 25 + Enter and 1 + Enter: status `Faces in a group photo must be a whole number from 2 to 20.`, field back to 3; 4 + Escape committed (`3 -> 4`) and closed the settings; typed digits rated nothing (no .xmp written).
- BUG: `+` / `-` change only the field's text (3 -> 4 -> 5 -> 4 shown) and apply nothing (no log line; a later refusal showed 3, the value in force). gpui-base 0.9.1 `InputState::new` sets `number_step: Some(NumberStep::Fixed(1.))`, so `apply_number_step` steps the text silently and never emits `NumberInputEvent::Step`, which `settingsview.rs` relies on (its comment says the state has no step).

## L1164 settings open (Windows) — PASS
- Settings open: real clicks on minimize (IsIconic true), maximize (IsZoomed true, 54,-8,5128,1448), drag on the bar (-148,+61) and back; settings stayed open.

## L838 box 2 — PASS
- Cache page `Clear Cache` -> `Clear the index cache?` over the settings, bar undimmed: minimize, maximize, drag and back, double-click on the bar (zoomed, then restored); dialog still awaiting; Escape closed it; reopened, double-click twice, Tab + Enter on Cancel closed it, cache 12.3 MB kept.

## L824 split leaving undated files — FAIL (bug)
- split (6 dated + undated.ARW, listed once by an expand -> pill 7, collapsed). Rename by Capture Date (MCP, dialog, Enter): `Split split into 2026-08-22 (3), 2026-09-19 (3); split kept (1 left)`; the date folders show 3 each while collapsed; `split` still shows 7 (holds 1). Expected none until listed. `date_folder_ran` re-lists the parent and re-reads the cached counts, but the original's in-session listed count stays.

## L709 Step 7 pass-1 hold — PASS
- jpeg500cold2 (cold robocopy /J copy, fresh index j2): Sequence pressed at `scanning 160/500` opened its dialog during the scan (238/500): by design, Sequence neither waits for nor touches the scan (folderops.rs:629).
- sidecars-cold (cold copy, 300 ARW + .xmp): Delete Sidecars pressed at `scanning 242/300`: `Delete Sidecars: waiting for the scan to finish`, log `sidecars: Delete Sidecars held for the scan's end`; the dialog (`300 XMP sidecars (86.1 KB)`) opened once the scan ended; Cancel.

## L508 — not reproduced (PASS)
- jpeg500 hardlinks (warm, after the Sequence runs read them): pass 1 13.5 s, every cell in view had its thumbnail at `scanning 490/500`.
- jpeg500cold (robocopy /J copy, cold): pass 1 32.1 s; at `scanning 152/500` (8 s) all 11 cells in view had thumbnails; no `thumbnail read failed` / `thumbnail not scanned` line in Handpic.log.

## L953 box 1 — PASS
- subst Q: D:\Photos\tests\20261128-gs; old build (riffle-native at d8fc4a39^, debug, scratchpad worktree) and current debug, each fresh index, Q:\menus opened, D:\ and the home root collapsed, Q:\ expanded, Q:\sidecars, Q:\tips, Q:\menus expanded then collapsed (MCP tree_folder). Desktop captures of the tree pane: the only differing pixels are the three count pills (52, 300, 7), each exactly 4 px further left (e.g. 52: x 191-201 -> 187-197); rows, text, icons identical. Q: removed afterwards.

## L1054 pwsh 7 — no (and a crash)
- winget installed PowerShell 7.7.0 (Store package). `& handpic-rel.exe ... --auto 5 <ARW> > out.txt` in pwsh 7.7.0: the prompt returned at once, out.txt stayed empty, and the app panicked at its first `page` line: `panic: ... library\std\src\io\stdio.rs:1166:9 payload=failed printing to stdout: パイプを閉じています。 (os error 232)` (pwsh closed the pipe it had given). Windows PowerShell 5.1 the same command: prompt returns at once, file empty, the app runs to its normal quit (no panic).
- BUG: `println!` of the timing lines panics on a closed stdout; logger.rs already avoids `eprintln!` for the same reason.

## L528 present p95 — over 1 ms on a busy host (inconclusive)
- Release build of 97760424, `--auto 60` on D:\Photos\tests\20261108-gpui-compare\ARW (20 files), warm index (one --auto 20 run first), window 1600x1000, stdout to a pipe. present p50 / p95 / max (ms): 0.60 / 1.18 / 1.55, 0.70 / 2.03 / 2.36, 0.77 / 1.60 / 2.06; CPU load sampled before each run 21, 39, 54 % (other sessions' python at ~100 % of a core each). Not the quiet-host same-session A/B the box asks for.

## L520 SATA pause A/B — not run
- D: was idle (0 B/s, 100 % idle at 22:45), but the CPU was 16-54 % busy from other sessions throughout, and the method needs a settled host (the 2026-11-23 runs gated on <= 15 %). Not run.
