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

# Windows device checks of 2026-11-28: four fixes and the records

## Purpose

Windows real-device checks of many `todo.md` items were run by hand on
2026-11-28 (debug and release builds of `97760424`). Most passed, and they
found four bugs:

1. The tree loses a renamed folder's row when the parent's watcher re-listing
   lands before `folder_renamed` (seen on a 1254 ms inline rename).
2. The group threshold field's `-` / `+` buttons change only the text and
   apply nothing.
3. After a Rename by Capture Date split that keeps the original folder, its
   tree row keeps the count listed before the split (7 shown, 1 held).
4. The release exe panics at its first `page` line when stdout is a pipe whose
   reader is gone (`handpic.exe ... > file` from PowerShell 7.7.0, os error
   232).

This plan fixes the four with a test each, writes the run down as
`results.md`, corrects `docs/agents/app.md`, and curates `todo.md` so it holds
only what is still unchecked.

The raw notes of the run are `notes.md` in this folder (the source for
`results.md`); `captures/` holds the tree comparison and the progress circle
frames it cites.

## Steps

- [x] Step 1: Fix the four bugs, record the 2026-11-28 results, update app.md and curate todo.md
  - Done when:
    - `tree.rs` has a unit test of a rename whose parent listing already holds
      the new path and no longer the old one; the renamed row stays drawn with
      the old node's state (expansion, listing, count). It fails on
      `97760424`'s `rename_folder`.
    - `uitest.rs` has a UI test that a step up on `Faces in a group photo`
      applies the threshold (the view's `group_min_faces` and the emitted
      `Change::GroupMinFaces`, not just the field's text). It fails without
      the `set_step(None, ..)` call.
    - A test shows that after a split that keeps the original folder, the
      original's row shows no count until it is listed again. It fails on
      `97760424`.
    - No `println!` is left at the nine sites named below; they write through
      one helper that ignores a write error, and a unit test runs that helper
      against a writer that fails. Output on a working stdout is byte for
      byte what `println!` wrote.
    - `results.md` exists in this plan folder, in English: `## Setup`, then
      one section per check with PASS / PARTIAL / FAIL / not run.
    - `docs/agents/app.md` has the PowerShell 7 rows and the stdout rule, and
      its sentences that name these checks as pending or Inferred say what
      was seen on 2026-11-28.
    - `todo.md` is edited as listed under "todo.md edits" below.
    - Per this host's rule no local cargo build or test is run (`mise run fmt`
      is fine); the PR's GitHub checks pass on all three platforms.
  - Implementation approach:
    - **Fix 1, `crates/app/src/tree.rs` `rename_folder`.**
      - Today `stale(path)` is "not under `old_path` but at or under
        `new_path`". The `list` closure drops every stale child, and the node
        map drops every stale node.
      - When the parent was re-listed first, its children hold the new child
        and not the old one. `list` drops the new child and has no old child
        to move there, so the row vanishes.
      - Rule: in `list`, drop a stale child only when that same list holds the
        old child (the `any(.. == renamed)` test the sort already uses). In
        the node map, drop a stale node only when a node at `old_path` exists
        to be moved there.
      - Keep the existing tests green, in particular
        `rename_folder_drops_a_stale_node_already_at_the_new_path`, its
        ignore-case twin and
        `rename_folder_ignoring_case_keeps_the_state_of_a_case_only_rename`.
      - New test next to them, built on `renamed_tree()`: `set_children` the
        parent with `a1`, `b`, `c` (no `a`), then
        `rename_folder("/home/me/a", "/home/me/a1", "a1", false)`; expect
        `["0:me", "1:a1", "2:x", "1:b", "1:c"]` and `raw_count` 2 on
        `/home/me/a1`.
      - Update the doc comment's "A stale node already under `new_path` is
        dropped" sentence to the new rule.
    - **Fix 2, `crates/app/src/settingsview.rs` `group_field`.**
      - gpui-base 0.9.1 `InputState::new` sets
        `number_step: Some(NumberStep::Fixed(1.))`. `apply_number_step` then
        replaces the text silently and returns before
        `cx.emit(NumberInputEvent::Step(..))`, so the subscription that calls
        `settingsmodal::group_stepped` never runs.
      - Call `set_step(None, window, cx)` on the state where it is created
        (its doc: `None` falls back to emitting the event when `min` and `max`
        are unset, which they are).
      - Rewrite the comment above it (about line 174) to say the default step
        is cleared and why.
      - UI test in `crates/app/src/uitest.rs`. Existing settings tests open
        the modal with `ui.cx.simulate_keystrokes("ctrl-,")` (`cmd-,` on
        macOS), take `view.settings_view.clone()` and read it with
        `read_with`. The field must be drawn for the step to reach it:
        `NumberInput`'s `up` / `down` actions and its buttons' clicks go
        through the same `on_step`. Use whichever is reachable (the Culling
        page shown and the field focused, then `up`; or a click on the
        increment button), preferring the button.
      - Assert the applied value (5 -> 6 in the settings view and the window's
        setting).
    - **Fix 3, `crates/app/src/folderops.rs` `date_folder_ran`.**
      - On a split with `split.removed == false`, the original folder's node
        keeps `raw_count: Some(n)` from its earlier listing, and `count_of`
        prefers it over the cached counts. The engine's split already drops
        the original's `folder_counts` row, and `read_folder_counts` re-reads
        the table.
      - Add a small `Tree` method that clears the listed count of the nodes at
        a path (the mirror of `set_listed_count`, same relation match and
        `ignore_case`), and call it for `dir` on a kept split, before any
        re-list of the open folder is requested.
      - Tests: a `tree.rs` unit test of the new method (a listed row shows no
        count afterwards, and a later `set_listed_count` shows again); if
        cheap, a `folderops.rs` test on the existing split helpers with
        `removed: false`.
      - Add the rule to app.md's folder-count section.
    - **Fix 4, the stdout lines.**
      - Sites: `crates/app/src/main.rs` about lines 4976 (`error {message}`),
        5233 (overlay line), 6385 (quit summary table), 6576 and 7388
        (`error paint`), 6606 (`page` line), 6614 (zoom line);
        `crates/app/src/peaking.rs` 238; `crates/app/src/zoom.rs` 771.
        Re-grep `println!` in `crates/app/src`; none may remain outside tests.
      - One helper taking `&mut impl io::Write` and the line, doing
        `let _ = writeln!(..)`, plus a thin wrapper over `io::stdout()`
        (`logger.rs` or a tiny module of its own).
      - Unit test: a writer whose `write` returns `BrokenPipe`; the helper
        returns without a panic; a `Vec<u8>` gets the line plus `\n`.
      - app.md's "only the `println!` timing output" wording changes.
    - **`results.md`.**
      - Model: `../_archived/20261126-macos-device-checks-mcp/results.md`
        (a short lead with the tally, `## Setup`, then one section per check).
      - Outcomes: context-menu keys PASS; Lens section PASS; adoption Step 4
        PASS (no disabled item exists in Sort / Filter); Step 5 PARTIAL (IME
        not run; no `q` key exists, the window's close was used and the
        restore passed); Step 6 PARTIAL (`ctrl+space` taken by Raycast's
        global hotkey on this host; the double-click clause cannot be staged);
        Step 7 PASS with the rename bug (fix 1) and the stale "tree still has
        the keyboard" expectation explained; chunked Delete Sidecars PASS;
        import strip fill PASS; tree-trash Steps 5 and 6 PASS; 500 ms tooltip
        PASS (544 / 570 / 552 ms); group threshold PARTIAL with the `-` / `+`
        bug (fix 2); settings under the title bar, Windows PASS; title bar
        second box PASS; split leaving undated files FAIL (fix 3); pass-1 hold
        PASS; JPEG gray cells not reproduced on a cold copy; scrollbar gutter
        compare PASS (pills 4 px further left, nothing else differs);
        PowerShell 7 answered "no" with the panic (fix 4); `present` p95
        inconclusive (busy host); SATA pause A/B not run.
    - **`docs/agents/app.md`.**
      - In "A Windows release build is a GUI-subsystem binary", add the
        PowerShell 7.7.0 rows after the PowerShell 5.1 rows (`> file`: no; the
        prompt returns at once and the file is empty), with the note that
        before this fix the app panicked at its first `page` line.
      - Next to the `let _ = writeln!(io::stderr(), ..)` paragraph, add the
        stdout rule.
      - Update sentences these results settle (pending / Inferred / not yet
        seen) only where the notes saw them, citing
        `docs/plans/_archived/20261129-windows-device-checks-fixes/results.md`.
      - Add the rename rule (fix 1) to the rename section; fix the group
        field's description if it says the state has no step.
    - **todo.md edits** (line numbers as of `97760424`; match by title).
      - Delete whole boxes: the context-menu keys box (L909); adoption Step 4
        and Step 7 boxes (L709); title bar second box (L838); chunked Delete
        Sidecars (L1127); EXIF filter Lens box (L559); Import strip fill box
        (L650); tree-trash Step 5 and Step 6 boxes (L579); 500 ms tooltip box
        (L682); always-visible scrollbars first box (L953); JPEG gray cells
        box (L508); GUI-subsystem PowerShell 7 box (L1054).
      - Trim: adoption Step 6 to its `ctrl+space` and double-click-onto-run
        clauses, each ending `Not runnable here:` with its reason; adoption
        Step 5 to its IME clause (drop the stale `q` clause); settings under
        the title bar (L1164) to its Linux half; group threshold (L1137)
        Windows box to a re-check of `-` / `+` after fix 2.
      - Keep with the reason appended: split count box (L834, re-check after
        fix 3); `present` p95 (L528, 1.18 / 2.03 / 1.60 ms on a 21-54 % busy
        host); SATA A/B (L520, not run, CPU 16-54 % busy).
      - Where boxes remain, add a "Seen on Windows 11 on 2026-11-28 (results
        in `docs/plans/_archived/20261129-windows-device-checks-fixes/results.md`)"
        line to the Background; remove an item left with no box; the
        GUI-subsystem Background's "PowerShell 7 isn't installed" sentence goes
        with its box.
      - Then `grep '^### ' todo.md | sort | uniq -d` and `mise run fmt`.

## Trade-offs and risks

- Fix 3 forgets the original's listed count (matches todo's "no count until
  listed", no disk read) rather than re-listing it. Decided: forget.
- Fix 1 guards both the children list and the node map. Decided: both.
- Fix 4's unit test covers the helper only; `println!` cannot be pointed at a
  failing writer. The PowerShell 7 run in `results.md` is the before evidence;
  a device re-run is left to todo.
- One PR for four unrelated fixes, since the records cite all four.
- Out of scope, candidates for todo in the wrap-up:
  `docs/humans/performance.md` still says "Quitting with `q`"; the usage
  error's `eprintln!` can panic the same way on a closed stderr; a single
  click on the already-open folder's name starts the inline rename.

## Progress
- (2026-11-29) Step 1 complete
