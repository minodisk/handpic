# Learnings: folder-color-labels

## Step 1

- **The path key rule is moved, not copied.** `tree.rs`'s private
  `normalize` and `fold` moved verbatim to `handpic_engine::folders`
  (`pub fn normalize`, `pub fn fold`), and `tree.rs` imports them. One
  definition means the tree and the library store cannot drift, and the code
  is byte for byte the same, so the tree's behavior does not change (its
  tests pass unchanged). `folders.rs` was chosen over `library.rs` because the
  rule is about the tree's path spelling, which `folders.rs` already lists.
- **The plan's key-rule vector did not match the rule.** The plan said
  `C:\Photos` and `c:/photos/` are one folder without `ignore_case`, but the
  rule only lower-cases the drive letter, so `c:/Photos` and `c:/photos`
  differ case-sensitively. The tests use `c:/Photos/` as the second spelling
  (one folder with `C:\Photos` both ways) and `C:\PHOTOS` as the third (one
  only with `ignore_case`); the rule itself was kept, since the plan requires
  the move not to change the tree's behavior.
- **The folded key is computed over the loaded rows, not stored.** The table
  is `folder_labels (folder TEXT PRIMARY KEY, color TEXT NOT NULL)` with the
  tree's spelling as the key; `set_label`, `rename_folder` and `split_folder`
  load every row in one immediate transaction and compare by `fold`. The rows
  are one per labeled folder, and a stored folded column would go wrong if
  `ignore_case` ever differed between the writer and a reader.
- `Library::open(path, ignore_case)` takes the comparison once; the app passes
  `tree::IGNORE_CASE`. A rename rebases a row under the old folder by
  counting the folded prefix's `/` segments and keeping the row's tail in its
  own spelling (separators included), and collects the moved rows before it
  deletes the rows under the target, so a case-only rename under
  `ignore_case` keeps its labels (tested).
- A failed label write after a rename or a split joins the index's warning
  with `; ` (`rename::add_warning`) rather than replacing it, and its wording
  says "color labels", not "cache".
- `open_library` logs `no library: <path>: <error>` and the app runs with
  `None`; the uitest harness asserts its temporary store opened.

## Step 2

- **The label is a dot between the name and the count, not the icon's tint.**
  The folder icon is a thin Lucide outline, and a step 600 color on it reads
  worse on the dark theme than a filled 10 px circle in the same
  `palette::label(tint).background`; a tinted icon would also say "open" and
  "labeled" with one mark. Right of the name, so labeled and unlabeled rows
  keep one left edge. `flex_none`, so only the truncating name gives up room.
  How it reads on both themes and on a selected row is unverified by eye (see
  the pending manual checks).
- **The writes go through one thread, `labels::Queue`**, shaped like
  `judgment::Queue`: ordered by construction, and `drain` gives the rename,
  the split and the quit their barrier. `tree::CountWrites`' coalescing queue
  lives in the view, so a background run cannot wait on it. The view's reads
  go through the same thread: a choice queues its write and then a read, so
  the row always ends on what the store holds, and a failed write needs no
  rollback of its own. A read counter drops every answer but the latest's.
- **Pending writes and a rename or split**: both, flush and refuse. The run
  drains the queue before it moves anything, so a label chosen before it
  follows the folder
  (`a_label_chosen_just_before_a_rename_follows_the_folder`). A label chosen
  during the run, on the folder or below it, is refused with the rename's own
  note (`a_label_is_refused_while_its_folder_is_being_moved`), because the
  row's path is about to go. The date split needed its own check
  (`DateFolderFlow::running`): `RenamesInFlight` holds only `Rename…`, and a
  split confirmed over MCP shows no dialog, so the tree's menu can be opened
  during it.
- **The MCP reply waits for the write.** `list_folders` reads the store
  without the view, so a reply sent at the choice could be followed by a
  listing with the old label. `set_folder_label` therefore replies from the
  row once the write is over, and a failed write is an error of the call as
  well as a failure line. For that it calls the view's `set_folder_label`,
  which the menu's `folder_action` arm also calls, rather than
  `folder_action` itself, which returns nothing to wait on.
- `set_folder_label`'s `label` may be null but not left out, so a client that
  forgets it does not clear the label. serde needs a `deserialize_with` for
  that (a plain `Option` takes a missing field as `None`), and schemars leaves
  an `Option` field out of `required`, so the struct extends the schema; a
  test pins both.
- The label group sits after `Refresh`: the items the existing tree menu
  uitest steps over from the top keep their places, and its wrap from the last
  item still holds, so its key presses are unchanged.
- A failed write is tested with a color the store refuses (`Teal`), which
  needs no second connection holding a lock.
- In a UI test the platform runs `background_spawn` on the test's own thread,
  so a lock the test holds across `ui.update` would deadlock a run that waits
  on it; the rename test holds the store from a thread of its own.

## Wrap-up

- The agent's hands-on check ran on Linux on 2026-12-16 and passed
  ([results.md](results.md)). The user's right-click check is still not run
  and is filed in `todo.md`.
- The `screenshot` tool cannot capture on Linux. Launching with
  `WAYLAND_DISPLAY` empty puts the window under XWayland, where `XGetImage`
  through `libX11.so.6` (Python's `ctypes`, no extra package) reads that window
  alone.
- The repeated re-listing below was reproduced in the running app.

## Deferred issues (todo candidates)

- **Pending manual check (an agent's): the label on the tree row, over MCP.**
  Step 2's checkbox was ticked on the automated criteria; this was not run.
  - Platform: Windows, or Linux with a display.
  - Needs: MCP tools and `screenshot` only, a `mise run app:dev:screenshot`
    build, a folder of test photos with a subfolder. No camera body.
  - Steps: launch with a fresh `--index`, `--settings`, `--library` and
    `--log` and a fixed `--mcp-port`, `mcpEnabled` and `mcpAllowDestructive`
    seeded on through `--import-settings`. Open the folder, call
    `set_folder_label` on the subfolder's row and take a `screenshot`, on a
    dark and on a light theme (`set_settings`), also with the labeled folder
    open (the selected row). Then `rename_folder` the subfolder and
    `clear_cache` (preview, then confirm), a `screenshot` after each. Quit,
    relaunch on the same `--library` with a fresh `--index`, and call
    `list_folders` on the parent.
  - Expected: a dot in the label's color right of the name, readable beside
    the name and the count on both themes and on the selected row; still there
    after the rename (under the new name), after the clear and after the
    relaunch, where `list_folders` reports the label too.
- **Pending manual check (the user's): the label group of the tree's
  right-click menu.** Step 2's checkbox was ticked on the automated criteria;
  this was not run.
  - Platform: any, any build.
  - Needs: a right press (which an agent cannot drive) and the user's eye; any
    folder.
  - Steps: right-click a folder in the folder tree, choose a color, then
    right-click it again; also right-click a row near the window's bottom.
  - Expected: the label group reads as the strip menu's label group does (the
    names as Tags, the current one checked), and the menu still fits the
    window.
- **An open folder may be re-listed about every 0.5 s on Linux.** Seen once
  while debugging this step: the log of a failed UI test (WSL2, an empty open
  folder under `/tmp`) shows `resync: dir=...` every 500 ms for its whole 10 s
  wait, with nothing changing the folder. Not confirmed on `main` or in the
  running app, and the cause is a guess: `crates/engine/src/watch.rs`'s handler
  (`set`, `triggers`) looks only at an event's paths, not its kind, and inotify
  also reports opens, so a re-listing's own `read_dir` could trigger the next
  one. This step does not touch that file. Related:
  `crates/engine/src/watch.rs`, `crates/app/src/resync.rs`.
