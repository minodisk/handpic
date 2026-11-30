# Learnings: task indicators

## Step 1

- `ProgressCircle` at gpui-component 0.9.1 has an indeterminate state,
  `.loading(true)` (a 1 s repeating arc animation, the value ignored), and
  takes children (`ParentElement`, centered in the ring). The indeterminate
  task draws with it, the icon and ring in `muted_foreground` for the dim.
- Icon placement: no screenshot was taken in this step. Building the app
  locally is off on this host (the user's standing rule: let the PR's GitHub
  checks build; parallel sessions have run the machine out of memory), so the
  `screenshot` build could not run. By measure instead: `.small()` is 12 px
  with a stroke of `min(width * 0.15, 5)` = 1.8 px, an inner hole of about
  8.4 px, too small for a legible Lucide icon. The icon is placed beside the
  circle (a 28 px slot: 12 px icon, `gap_1`, 12 px circle).
- The catalog names verified at `gpui-kit-assets` 0.9.1: `Trash`
  (`icons/trash.svg`) and `Download` (`icons/download.svg`) are not in the
  default `Assets` (`default-icons.txt`) and were added to `icon_assets!`.
  For Step 2: `triangle-alert` is already in the default `Assets` (only a
  path constant is needed), and the close `x` is the catalog's `X`
  (`icons/x.svg`), not in the default set, so it goes into `icon_assets!`.
  Neither constant was added here, as an unused constant fails clippy's
  `dead_code` under `-D warnings`.
- The idle gate exposed only the held operation's label; `IdleGate::held`
  gives the operation too, so the view can tell a held trash run, undo or
  redo (trash slot) from a sidecar run or rename (folder slot).
- `scan::Status::running` lost its last caller (the old `progress_circle`), so it was removed and its test now checks `pass()` with the pass names; kept, it would fail clippy's `dead_code` under `-D warnings`.
- `Task.label` is not drawn in Step 1 (Step 2's popover names tasks by it);
  it is passed as the circle's accessibility label so it is read.
- Local checks: only `mise run fmt` ran. `mise run ci:local` (clippy and the
  tests of `crates/app`) was not run locally per the user's standing rule;
  the PR's GitHub checks are the verification for compile, clippy, the unit
  tests in `progress.rs` / `icons.rs` and the new UI test
  `the_task_list_holds_the_scan_beside_a_held_rename_and_empties_at_the_end`.
- The UI test observes the scan's task with a `ReadSlots` pause held (taken
  from the view's `slots` before the folder opens, dropped after the
  assertions), so the scan's reads wait and its task is there to be seen
  however fast the machine is, not by catching it mid-pass.
- A folder rename and a `Rename by Capture Date...` split have no counter:
  once they run, `Sources::folder_uncounted` (fed from `running_op` being
  `rename::LABEL` or `datefolder::LABEL`) gives the folder slot an
  `Amount::Unknown` task with the tip `"{label}..."`, so the indicator does
  not vanish between the gate's "waiting" and the operation's end.

## Step 2

- gpui-component 0.9.1 has a linear `Progress` (`progress::Progress`) with
  `.small()`, `.color()`, `.value()` and `.loading(true)`; the popover's bars
  use it, so no plain `div` track was needed.
- The popover reuses `menu_surface` and the strip menus' anchoring, and its
  own small `progress::Popover` (open plus the press that closed it), since
  `menu::Which` is matched in several places and adding a variant would have
  touched them all for no gain.
- Failure lines carry a positional `Source` (`Note(i)`, `Outputs`, `Tree`,
  `Write(i)`) rebuilt on every render, but a dismiss matches by content
  (`progress::remove_note`, `trash::Failures::remove_matching`): GPUI
  dispatches a click to the last painted frame's listeners, so a list that
  shifted before the redraw would otherwise drop a neighbour (review round 1).
- The finished task's linger is a view field (`ended`) set in `record_op`,
  `record_finished` and `record_failed`; the redraw at its end is one timer
  per ended task, set from `render` only while the popover is open.
- The import's result line (`folderops.import_note()`'s `imported`) left the
  meta pane with the running note; until Step 3's toasts it shows only as the
  popover's lingering ended task and in `get_status`.
- `companion.rs`'s `Coverage::OTHER` got three entries: the popover's Cancel
  (`cancel_operation`), opening the popover and a failure's dismiss
  (excluded, `get_status` reports both).
- Local checks: only `mise run fmt` ran; `mise run ci:local` and cargo builds
  were skipped per the user's standing rule (CI on GitHub Actions). Compile,
  clippy, the new unit tests in `progress.rs` / `trash.rs` / `icons.rs` and
  the UI tests
  `a_press_on_the_scans_indicator_opens_the_task_popover_and_escape_closes_it`
  and `a_dismissed_failure_leaves_the_popover_and_get_status` are verified by
  the PR's GitHub checks.

## Step 3

- gpui-component 0.9.1's `Notification` carries one action button through
  `.action(|note, window, cx| -> Button)`, which also turns the toast's
  autohide off, so the restart toast is sticky by having its `Restart Now`;
  the component's own close button (shown on hover) closes it. A plain
  toast autohides after a fixed 5 s.
- The component mounts the notification layer itself (`Root`'s window
  layers, after the dialog layer), top right with a top margin of
  `TITLE_BAR_HEIGHT` + 16 px, so no app code draws it. A push does not take
  focus (the list's focus handle is only a tab stop).
- `Updates::notice` points at the settings page ("... with Restart Now on
  the Updates page of the settings"), which reads oddly beside its own
  button, so the toast uses the shorter `status_text` through
  `Updates::restart_toast`; `notice` stays `get_status`'s note.
- Two `step_note` sites had no `cx`: `gate_request` (called from three
  places) and `cancel_pending_rename`. Both now take one.
- The import's result (`folderops.imported`) is not a `step_note` (it is
  already in `pane_notes` through `import_note`), so `import_ran` pushes it
  through the same `toast` directly, beside the system-only notification.
- Nothing was measured on screen: where the toast sits against the title
  bar, the settings layer and an open dialog is read from the component's
  source, not a screenshot (no local build on this host). Recorded below as
  a pending manual check.
- `usage.md` calls the step note's messages "the status line" in many
  places (a Tauri-era wording; the status row's text never held them).
  Rather than reword each, one sentence in the Filmstrip entry says those
  one-off messages appear as notifications.
- Local checks: only `mise run fmt` ran; `mise run ci:local` and cargo
  builds were skipped per the user's standing rule (CI on GitHub Actions).
  Compile, clippy, the `update.rs` unit tests and the UI tests
  `a_jpeg_folder_shows_the_view_only_badge_and_reports_its_note` and the
  extended `a_refused_folder_rename_fills_the_ring_again` /
  `opening_a_folder_lists_its_files` are verified by the PR's GitHub checks.

## Deferred issues (todo candidates)

- Pending manual check (Step 1 of `docs/plans/20261128-task-indicators`,
  status row task indicators, `crates/app/src/main.rs` `task_indicators`):
  on Windows 11 (any desktop platform), open a folder of RAW files and
  watch the status row's right end during the scan, then hold a Move to
  Trash over a scan and run one. Expected: four fixed slots right of the
  strip position, the scan's `scan-face` icon beside a filling circle, the
  trash slot's `trash` icon dim with a loading arc while the run waits and a
  filling circle while it runs, empty slots keeping their width so the
  position does not move, and hovering a slot shows its one line (for
  example `scanning 3/10`, `Move to Trash: waiting for the scan to
  finish`). Also judge from a screenshot whether the icon would read inside
  the 12 px circle (it is drawn beside it). Needs a debug or release build
  of `crates/app`, a folder of a few hundred RAW files, the MCP
  `screenshot` tool or the user's eye, and a pointer hover. The step's
  checkbox was ticked on the automated criteria.
- Pending manual check (Step 2 of `docs/plans/20261128-task-indicators`,
  the task popover and the failure slot, `crates/app/src/main.rs`
  `task_indicators` / `task_list`): on Windows 11 (any desktop platform),
  open a folder of RAW files and, during the scan, click the scan's
  indicator. Expected: a 320 px popover opens upward from the status row's
  right end listing `Scan` with a filling bar and `done/total`; Escape and a
  click elsewhere close it, and a click on an indicator while it is open
  closes it without reopening. Start a `Sequence JPEG Timestamps…` run and
  press the popover's `Cancel` (an `x` icon and the label): the run stops as
  the dialog's Cancel does. After a run ends its row stays about 5 s with
  its message, then leaves without input. Make a failure (for example a
  judgment on a read-only card, or a folder whose `Output` cannot be read):
  a red `triangle-alert` appears in the fifth slot with `1 failure` on hover,
  the popover lists the line with an `x` dismiss and `Clear All`, a dismiss
  removes it from the popover and from MCP `get_status`'s `errors`, and the
  meta pane shows no progress, waiting or error lines. Needs a debug or
  release build of `crates/app`, a folder of RAW files and one of JPEGs, a
  read-only medium or another way to cause a write failure, the MCP
  `screenshot` / `get_status` tools or the user's eye, and pointer clicks
  and hovers. The step's checkbox was ticked on the automated criteria.
- Pending manual check (Step 3 of `docs/plans/20261128-task-indicators`,
  the toasts and the view-only badge, `crates/app/src/main.rs`
  `set_step_note` / `toast` / `toast_restart` / `strip_header`): on
  Windows 11 (any desktop platform), move a file to the Trash, undo it and
  rename a folder to a taken name. Expected: each result shows as a toast at
  the window's top right, below the title bar (not over it), and leaves
  after about 5 s, a newer one replacing an older; the meta pane shows no
  note at all. Open the settings and a Move to Trash dialog while a toast is
  up: judge whether the toast over them is acceptable. Open a JPEG-only
  folder: a `JPEG folder: view only` tag sits at the left end of the strip's
  header, the Sort / Filter buttons still at the right. For the restart
  toast, run a test-feed build (`HANDPIC_UPDATE_TEST_REPO`) that installs
  an update: one sticky toast with `Restart Now` appears once, its button
  restarts as the Updates page's does, and its close (hover) removes it.
  Needs a debug or release build of `crates/app`, a folder of RAW files and
  one of JPEGs, a test release in a scratch repository for the restart
  toast, the MCP `screenshot` tool or the user's eye, and pointer clicks and
  hovers. The step's checkbox was ticked on the automated criteria.
- Stale doc comments that still say "the pane's notes" for lines the meta
  pane no longer draws (Steps 2 and 3 of `docs/plans/20261128-task-indicators`):
  `crates/app/src/folderops.rs` (the two "pane's notes keyed by the
  folder" comments), `crates/app/src/import.rs` (`/// The pane's notes word
  a run's failure`), `crates/app/src/main.rs` (`outputs_failure`'s "in the
  pane's notes"), `crates/app/src/scan.rs` ("for the pane's notes") and
  `crates/app/src/trash.rs` ("What the pane's notes say"); they now go to
  the task popover's failures and `get_status`.
- `docs/humans/usage.md` / `usage.ja.md` say "the status line shows" for
  the one-off messages that are now toasts (Move to Trash, undo, folder
  operations, refusals), a Tauri-era wording; Step 3 added one sentence
  explaining it instead of rewording each passage.

### Linux UI test hung in the quit drain on PR #1397

- Background: on PR #1397 (Step 3), `app (ubuntu-latest)` run 46423252420
  aborted from the UI test watchdog: the `quitting` phase of
  `uitest::the_meta_pane_shows_no_index_rows_of_the_previous_file_across_a_folder_open`
  ran over `PHASE_MAX` (60 s). That test pushes no toast and the diff did
  not touch it; Windows and macOS passed, and a rerun of the failed job
  passed. Not reproduced or diagnosed.
- Suspects: what `Ui::drop` (`cx.quit()`) waits on in
  `crates/app/src/uitest.rs`; Step 3's in-window toasts (`toast`,
  `toast_restart`, `set_step_note` in `crates/app/src/main.rs`), whose
  gpui-component notification runs a 50 ms timer while shown, in case a
  toast from an earlier test on the same thread keeps the executor busy.
- Done when: the hang recurs and its cause is found and fixed, or a stretch
  of Linux CI runs shows no recurrence and the item is closed.
