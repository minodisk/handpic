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
