<plan-guide>
When you start executing this plan, record the in-flight plan path in auto memory (`MEMORY.md`).
After every step's PR is merged, the `develop` skill's wrap-up phase (normally a chore PR, or the same PR as the implementation in single-PR mode) does the archive move and removes the auto memory entry.

Update this file as you go if problems or design changes come up.
Record additional important information (investigation results, design details) in separate files in this folder.
Record what you learn during implementation, and notable events (CI failures, review feedback, plan changes, user intervention), in `learnings.md` as they happen.
After finishing a step, continue to the next without asking the user.
lychee (`mise run lint`) resolves a relative link in `docs/plans/**` from the linking file's own directory, so write links relative to the plan folder (e.g. `../../humans/usage.md`) and put an example path that is not a real link target in backticks.
A plan folder moves under `_archived/` when it completes, so link another plan only at its archived path (`../_archived/<folder>/...`) or link a stable non-plan path, and name a plan still in flight as a backticked path. After rebasing onto a main where plan folders moved, re-run the link check (`mise run ci:local` runs lychee when the branch changed Markdown; `mise run lint` always does).

<pr-rules>
- Include the plan.md update (marking the step done + the Progress entry) in the implementation PR
- Include `Plan: [path]` and `Step: [number]` in the PR description
</pr-rules>
</plan-guide>

# A folder rename stops the running scan

## Purpose

A folder `Rename…` (the tree's inline rename, and MCP `rename_folder`, which
runs the same `request_rename`) confirmed while the open folder is scanned is
held by the idle gate until pass 1, pass 2 and pass 3 have all ended. On a
folder of about 2000 files that is a long wait, the tree row showing the
pending name (italic, clock icon, "Renames when the scan finishes") the whole
time. `Move to Trash` and `Delete Permanently` already cancel the scan when
the gate holds them. After this work a held `Rename…` does the same: the scan
stops, the rename runs as soon as the scan's thread has ended, and the reopen
(or re-listing) rescans what the canceled scan left.

## Steps

- [x] Step 1: A held `Rename…` cancels the running scan
  - Done when:
    - `idle::cancels_scan(Some(rename::LABEL))` is true, and the `idle.rs`
      tests say so (`Rename…` moves out of
      `cancels_scan_not_for_the_operations_that_wait_out_the_scan_nor_for_none`
      into a positive assertion; the undo / redo and sidecar labels stay
      negative).
    - A rename confirmed while a listing or scan of the open folder is under
      way cancels that scan and runs once it has ended, through both the
      inline edit and MCP `rename_folder`.
    - A UI test in `crates/app/src/uitest.rs` shows the rename running without
      the scan being let through: with a `ReadSlots` pause held from before
      the open until after the rename's reopen, the folder is renamed and
      reopened; then, with the pause dropped, the renamed folder's scan runs
      to idle and the files have their pass 2 values (evidence that the rest
      of the scan resumes under the new path).
    - `the_task_list_holds_the_scan_beside_a_held_rename_and_empties_at_the_end`
      is reworked so it no longer depends on a scan staying alive beside a
      held rename, and
      `a_rename_held_over_the_scan_runs_at_its_end_and_the_ring_fills_again`
      still passes under a name that fits the new behaviour.
    - The code comments and `docs/agents/app.md`, `docs/humans/usage.md` and
      `docs/humans/usage.ja.md` describe the new behaviour (the two usage
      files changed together). `CLAUDE.md` is not changed.
    - `mise run ci:local` passes locally and the PR's GitHub checks pass.
    - Hands-on check, Windows 11, driven by an agent through the MCP tools and
      `Handpic.log` (no key press needed): a build of the branch
      (`mise run app:dev` or a release build) with `mcpAllowDestructive` on, a
      fresh `--index`, `--settings` and `--log`, and a copy of a few hundred
      RAW files under `D:\Photos\tests\`. `open_folder`, then `rename_folder`
      and its confirm while `get_status` reports pass 2 (`analyzing`). Expect
      the log's `scan faces` line with `canceled=true`, `rename: … renamed to
      …` within seconds and no `Access denied`, the folder reopened under the
      new name, and the scan resuming on the remaining files only. If no
      Windows host is available to the agent, record it as an item in
      `todo.md` with that reason instead of ticking it.
  - Implementation approach (as far as it is known; omit if unknown):
    - `crates/app/src/idle.rs`: add `Rename…` to `cancels_scan`. The module
      cannot name `rename::LABEL` in a `matches!` string pattern alternative
      list as it stands (the others are literals); either compare against the
      constant or keep the literal, and keep a test that ties the literal to
      `rename::LABEL`. Rewrite the function's doc comment: the reason "its
      files are about to go" does not fit a rename (its reason is that the
      rename should not wait for a scan that the reopen restarts anyway).
    - `crates/app/src/folderops.rs`, `request_rename`: in the held arm
      (`None`), do what `request_run` in `main.rs` does after holding: cancel
      the scan (`self.scan.cancel()`) and mark the re-listing
      (`self.resync.changed()`, re-listing if it returns true). The
      `resync.changed()` mark is what rescans the open folder when the rename
      does not reopen it: a rename of a folder that is neither the open one
      nor an ancestor, a failed rename, a held rename dropped (the real name
      typed back, a later request) or refused at the drain by an import.
      When the rename does reopen, `Resync::open` drops the mark.
    - Guard that mark: `request_rename` is also held when only
      `gate.in_flight()` is true (another run or rename out), possibly with no
      folder open and `resync` not busy. `resync.changed()` there would set
      `busy` with no listing to clear it, since `relist` returns early under
      `in_flight` or with no `dir`. Cancel and mark only while
      `self.resync.busy()`, and confirm in the code that a hold on
      `in_flight` alone behaves as it does today.
    - The listing-in-progress case needs no new code: `opened` already cancels
      the scan it starts when `cancels_scan(self.gate.waiting())`.
    - No engine change. `rename_folder` (`crates/engine/src/rename.rs`) still
      runs only after the scan ended: the scan thread sends `FacesDone` /
      `AllFacesDone` after `run_scan`, `run_faces_scan` and
      `run_allfaces_scan` returned, each with its trailing flush done, and
      after a cancel `run_faces_pass` and `allfaces_todo` return without
      touching the index, so `finished` drains the rename with no worker
      left to write a row under the old path. The rescan after the reopen
      comes from `Index::reconcile` (files with no row), `faces_todo`
      (`faces_extractor != FACES_VERSION`) and `allfaces_todo`
      (`allfaces_extractor != ALLFACES_VERSION`) over the rows `rename_dir`
      carried.
    - Keep the pending machinery (`PendingRename`, `Held::mark`,
      `cancel_pending_rename`, `dropped_status`, `RENAME_REFUSED`): a rename
      is still held for the short time the canceled scan takes to stop, for a
      listing under way and for another run in flight.
    - Tests in `crates/app/src/uitest.rs`:
      - New test: hold `view.slots.pause()` across open plus
        `request_rename`, wait for the reopen under the new name with the
        pause still held, then drop it and wait for idle. Check what
        `MAX_PAUSE` is in the test build first: the test only proves the
        cancel if the pause would otherwise outlast the wait.
      - The task-list test: `ReadSlots::acquire` returns `None` once
        canceled, so the scan no longer stays listed beside a held rename.
        Decide between holding an operation that still waits the scan out
        (a sidecar request or a trash undo) for the "scan beside a held
        operation" assertions, and narrowing the test to the held rename's
        own `waiting` task right after the request.
      - Use bounded waits only; no load loops.
    - Comments to bring in line: the module doc and `Pending` / `Held` docs
      in `crates/app/src/rename.rs` ("held until the scan ends"),
      `request_rename`'s doc ("without canceling the scan"), the
      `request_prefetch` comment in `main.rs` only if it reads wrong
      afterwards.
    - Docs to bring in line:
      - `docs/agents/app.md`: the inline rename section's rule "until it
        runs, without canceling the scan"; the "operations' rules during a
        scan, in one place" bullet (move `Rename…` to the canceling group);
        the trash gate section where it lists what cancels; the MCP
        `rename_folder` paragraph ("held for the scan's end"). Leave the
        dated "Seen on Windows 11" entries as history and add the new
        behaviour beside them, with the device check's result if it ran.
      - `docs/humans/usage.md` and `docs/humans/usage.ja.md`: the `Rename…`
        passage ("waits for the scan … happens when it ends") becomes: the
        scan is stopped, the rename happens as soon as it has stopped, and
        the scan picks up the remaining files afterwards. The pending row,
        re-edit and cancel sentences stay, as a brief state.
      - `todo.md`: only if the device check could not be run.

## Trade-offs and risks

- A rename of a folder unrelated to the open one. The plan cancels the scan
  for every held `Rename…`, by label, as the trash does: simple, and the
  rename is immediate everywhere, at the cost of restarting the open folder's
  scan (in-flight files are abandoned and redone) for a rename that did not
  touch it. The alternative is to cancel only when the renamed folder is the
  open one or an ancestor (`tree::relation`); then an unrelated rename still
  waits out the whole scan, which is the complaint this plan answers, unless
  the gate is also changed to let it run beside the scan, a larger change.
  Decided: cancel for every held `Rename…`.
- `PENDING_TITLE` ("Renames when the scan finishes"). The plan keeps it: the
  text stays true, the scan just finishes early, and the state is now brief.
  Rewording it (for example to say the scan is being stopped) is more
  accurate but changes the tooltip, both usage docs and the tests that quote
  it; it would also still be wrong for a hold on another run in flight, as it
  is today. Decided: keep it.
- `CLAUDE.md` names only `Move to Trash` and `Delete Permanently` beside
  `cancels_scan` (in the `src/idle.rs` description). It becomes incomplete
  and is left as it is under this plan's constraint; decide whether a later
  docs change picks it up.
- Windows file handles. The rename now runs right after a cancel instead of
  at a quiet scan end. The scan's workers have returned by then, and no
  prefetch starts while a rename is in flight, but a thumbnail or preview
  read of the open folder can be out at that moment, as with a rename made
  when idle. An earlier held rename failed once with `Access denied (os error
  5)` for a read of that kind; the hands-on check is there to see whether the
  new timing brings it back.
- A canceled pass leaves the files it was on unscanned until the rescan
  reaches them, so the strip's marks and the filter's face sections fill in
  later than they would have. Nothing stored is lost.

## Progress

(2026-12-19) Step 1 complete
