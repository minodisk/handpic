# Learnings

## Step 1

- No local cargo build or test was run (this host's rule); the four fixes and
  their tests are verified by the PR's GitHub checks only. `mise run fmt` ran.
- Fix 2's UI test cannot select the Culling page by a selector: gpui-component
  0.9.1's `Settings` keeps the selected page in its own state and its sidebar
  items carry no `debug_selector`. The test presses down the sidebar's left
  side until the field's `group-field` selector (a wrapper `div` added around
  the `NumberInput`) is drawn, then clicks the increment button at the right
  end of the 120 px field. If the sidebar's geometry changes, that loop is the
  place to look.
- `NumberInput`'s buttons and its `up` / `down` actions both go through
  `on_step`, which focuses the state and calls the private
  `apply_number_step`; a test emitting `NumberInputEvent::Step` by hand would
  pass without the fix, so the test drives the drawn button.
- Fix 1 needs both guards: the parent's listing drops a stale child only when
  it holds the old child, and the node map drops a stale node only when a
  node at the old path exists. `Tree::set_children` creates a node for every
  listed child (`known`), so after a re-listing that already holds the new
  name both nodes exist and the old one replaces the fresh one.
- Fix 3's folderops test calls `date_folder_ran` with a hand-built `Split`
  (`removed: false`) and empties the cached counts in the same update, since
  the engine's split, which drops the original's `folder_counts` row, is not
  run there; it asserts on `Tree::rows` before the async re-reads land.
- Fix 4: the helper takes `impl Display`, so the call sites pass
  `format_args!` or the `String` the line builders return, and the bytes are
  `writeln!`'s, the same as `println!`'s.
- todo.md had moved on since `97760424` (about 275 lines fewer), so the edits
  were matched by item title and box text, not by the plan's line numbers.

## Deferred issues (todo candidates)

- Pending manual check (fix 1), Windows 11: in a folder tree whose parent is
  expanded and watched, run the inline `Rename…` on a folder slowly enough
  for the parent's watcher re-listing to land first (the 2026-11-28 case was a
  1254 ms rename of `collide` to `collidex`). Expect the renamed row to stay
  drawn with its expansion and count, no `Refresh` needed. Needs: a debug or
  release build with this plan's fix, a test folder under
  `D:\Photos\tests\`, the MCP `screenshot` / `list_folders` tools or the
  user's eye, and posted or real key input for the rename. Step 1's checkbox
  was ticked on the automated criteria (the `tree.rs` unit test
  `rename_folder_keeps_the_row_of_a_parent_re_listed_before_the_rename`).
  Related: `crates/app/src/tree.rs` (`rename_folder`),
  `crates/app/src/folderops.rs` (`folder_renamed`).
- Pending manual check (fix 4), Windows 11 with PowerShell 7.7.0: run the
  release build `& handpic.exe <folder> --auto 5 > out.txt`. Expect the
  prompt to return at once, `out.txt` empty, and the app to run to its normal
  quit with no `panic:` line in `Handpic.log` (before the fix it panicked at
  its first `page` line with `os error 232`). Needs: a release build with
  this plan's fix, `pwsh` installed, a shell command and the log. Step 1's
  checkbox was ticked on the automated criteria (the `logger.rs` unit test of
  `write_line` against a failing writer). Related: `crates/app/src/logger.rs`
  (`print_line`), `docs/agents/app.md` ("A Windows release build is a
  GUI-subsystem binary"). Run in the wrap-up on 2026-11-29 on a release
  build of `33647c8f` (incremental, 2 m 28 s): PASS, normal quit and no
  `panic:` line (`results.md`, the PowerShell 7 section).
- `docs/humans/performance.md` (and `.ja.md`) still says "Quitting with `q`";
  the GPUI app has no `q` quit key (seen on 2026-11-28, results Step 5).
  Basis: the plan's out-of-scope list. Files: `docs/humans/performance.md`,
  `docs/humans/performance.ja.md`.
- The usage error's `eprintln!` in `crates/app/src/main.rs` (`main`) can panic
  the same way on a closed stderr; fix 4 left it as the plan scoped only the
  stdout lines. Basis: the plan's out-of-scope list and fix 4. File:
  `crates/app/src/main.rs`.
- A single click on the already-open folder's name in the tree starts the
  inline rename (seen on 2026-11-28; Escape cancels it). Decide whether that
  is the slow-click rule working as meant or a bug. Basis: notes.md, the
  context-menu keys run. Files: `crates/app/src/folderops.rs`
  (`SLOW_CLICK_DELAY`, `start_rename`), `crates/app/src/main.rs`.
