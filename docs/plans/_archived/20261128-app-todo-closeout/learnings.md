# Learnings: app-todo-closeout

## Step 1

- The strip's `Copy Path` now joins the targets through
  `context::copied_paths`, which maps each through `context::shown_path`.
  The UI test `the_strip_menu_takes_the_arrows_and_enter_and_hands_other_keys_on`
  compares against `shown_path` of the listed path; only on Windows does the
  listed path carry the prefix, so the OS-independent check is the unit test
  `copied_paths_drop_the_verbatim_prefix_one_per_line` in `context.rs`.
- A bare `python -` in Git Bash hung waiting on stdin (CLAUDE.md's warning);
  edits are simpler through the Edit tool than a Python heredoc with raw
  Windows paths, whose `\U` broke a non-raw Python string.
- The UI test's `b` is also the `judgments` key (the listed path) of its
  last assert; replacing `b` with the shown path failed that assert on
  Windows (`None` for the pick), so the clipboard expectation is a separate
  `copied`.

## Step 2

- No bug: the test passes on the code as it was. The pane's lookup moved
  into `Handpic::shown_facts` (`meta_pane` calls it), so the test asserts
  the pane's own rule.
- The listing and the first preview both land inside one
  `run_until_parked`, so the in-between state is sampled from inside with
  `cx.observe_self` on the view. `opened` ends in `cx.notify()`, so at least
  one sample shows the second folder open with the first folder's file still
  shown; the test asserts that it saw one.
- Checked non-vacuous by one targeted run with `opened`'s `*at = None`
  removed: the test failed on "the pane looked up Facts for a1.dng in the
  second folder". The second folder is opened and scanned first, so its
  files have `Facts` from `set_entries` at the later open (the stale index
  then points at a file with `Facts`).
- `Ui::open_folder` now calls `Ui::open_folder_named`, which takes the
  folder's name, for tests that open more than one folder.

## Step 3

- What was read: `Writer::flush` sends `Message::Flush` and the writer
  thread writes everything pending at once and replies, so `DEBOUNCE`
  (300 ms) plays no part in the quit-drain judgment test; its assumption was
  that the XMP write plus `mark_written` finish inside the 2 s
  `sidecar::DRAIN_TIMEOUT`. `crates/engine/src/sidecar.rs`'s own test notes a
  write alone can take over 300 ms on CI, and
  `docs/agents/shared-crates.md` already asks sidecar tests for a 30 s
  budget. The two `folderops` tests' only explicit waits are `wait_until`'s
  10 s `WAIT`; what all three failing tests' UI siblings shared was the `Ui`
  drop's `quit < QUIT_MAX` (1 s) wall-clock assert, recorded failing at
  1.5 s to 4.0 s on a loaded host. The failing log is gone, so that is the
  likely cause, not a confirmed one.
- What changed: `judgment.rs`'s tests bound their eight asserted
  `flush` / `drain` calls by a test-only `FLUSH_MAX` (30 s). The quit
  handlers in `main.rs` add the name of each stop or drain that timed out
  (`scan stop` when `Stopped::held` is false or `retired` is `Some(false)`,
  `judgment stores`, `sidecar writer`, `settings writes`) to the view's
  `#[cfg(test)]` `quit_timeouts` through `note_timeouts`; `Ui` clones it at
  the open, next to `scan`, and its drop asserts it empty in place of
  `QUIT_MAX`, which is gone. The rename test's last assert prints the view's
  `step_note`, which `rename_ran` sets to the error on a failed rename.
- The test log (`TestLog`) was not usable for the quit check: the quit lines
  name no temporary folder and every test in the process shares the log.
- At the user's direction the `todo.md` item was removed whole, first
  checkbox included. The plan's Purpose section still says the first
  checkbox stays; it was left as written (only the Done-when, Decisions and
  Trade-offs lines were asked for).
- No test was run in a loop or under generated load.
