# Learnings

## Step 1

- `ReadSlots::acquire` honours a pause for `MAX_PAUSE` (1 s) per call, so a
  held pause slows a scan rather than stopping it. Over 3 files a paused scan
  still ends well within the UI tests' `WAIT` (10 s), so the new test
  `a_held_rename_cancels_the_scan_and_the_renamed_folder_scans_the_rest`
  uses 24 files (pass 2 takes at least two paused `acquire`s per file on
  `cores / 8` workers, over 10 s on any host CI runs). Run once with the
  `self.scan.cancel()` in `request_rename` commented out, it failed at the
  10 s wait ("resync ... deferred" while the scan crawled); with it, it
  passes in well under a second.
- While `Resync::busy()` is true, `Resync::changed()` only sets the pending
  mark and always returns false, so the held arm of `request_rename` calls it
  for the mark alone, with no `relist` branch (`request_run` keeps the branch
  because it also reaches there on an in-flight run with the resync idle).
- The task-list UI test keeps its "scan beside a held rename" assertions by
  reading the task list in the same `update` as the request: the canceled
  scan's task stays listed until its thread's `FacesDone` arrives, which no
  update processes in between. It now waits for a counted pass before the
  request, since the request no longer lets the scan run on.
- `idle::cancels_scan` keeps the literal `"Rename\u{2026}"` in its `matches!`
  (a `const` cannot be an alternative of a string pattern list as written),
  and its positive test passes `crate::rename::LABEL` to tie the two.

## Deferred issues (todo candidates)

- Pending manual check (Windows 11): a held folder `Rename…` cancels the
  running scan. Basis: plan Step 1's hands-on Done-when; this host is Linux
  (WSL2), so it was not run, and the step's checkbox was ticked on the
  automated criteria. Needs: a Windows 11 host, a build of the branch
  (`mise run app:dev` or a release build) with `mcpAllowDestructive` on, a
  fresh `--index`, `--settings` and `--log`, a copy of a few hundred RAW
  files under `D:\Photos\tests\`, driven by an agent through the MCP tools
  and `Handpic.log` (no key press). Steps: `open_folder`, then
  `rename_folder` and its confirm while `get_status` reports pass 2
  (`analyzing`). Expected: the log's `scan faces` line with `canceled=true`,
  `rename: … renamed to …` within seconds and no `Access denied (os error
  5)`, the folder reopened under the new name, and the scan resuming on the
  remaining files only. Record the result in `docs/agents/app.md` beside the
  "Since 2026-12-19 a held rename cancels the scan" entry. Related files:
  `crates/app/src/folderops.rs` (`request_rename`), `crates/app/src/idle.rs`.
- `CLAUDE.md`'s `src/idle.rs` description names only `Move to Trash` and
  `Delete Permanently` beside `cancels_scan`; it now also covers `Rename…`.
  Left unchanged under the plan's constraint (plan "Trade-offs and risks").
  Related file: `CLAUDE.md`.
