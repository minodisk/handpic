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

# Folder color labels

## Purpose

Let the user give a folder in the left pane's folder tree a color label (Red,
Orange, Yellow, Green, Blue, Pink, Purple, or none), the same palette the
photos' color labels use, so shoots can be told apart at a glance (to cull,
done, delivered, and so on).

The labels are user data, so they get a store of their own: a third SQLite
file, the library store, next to the two that exist.

- `settings.sqlite` stays as it is: the values there are one per app (the
  settings and the last session's state: `lastFolder`, `windowBounds`,
  `updateCheckedAt`). Nothing moves out of it.
- `index.sqlite` stays a cache: Clear Cache and the eviction drop its rows.
- `library.sqlite` (new) holds what the user said about their folders. It is
  never deleted or recreated, and neither Clear Cache nor the eviction touches
  it.

Once done: a label set from the tree's right-click menu shows on the folder's
row, survives a restart and a Clear Cache, follows the folder through the
app's own renames, and can be set and read by an MCP client.

Out of scope: narrowing the tree by label, keyboard shortcuts for folder
labels, per-folder label names, OS tags (Finder tags and the like), and
following a rename done outside the app (the label is lost, which is
accepted).

## Steps

- [x] Step 1: The library store, its path and `--library`, and labels that follow the app's folder rename and date split
  - Done when:
    - The engine has a library store over one SQLite file with a folder path
      to color table. Unit tests cover: a missing or zero-byte file gets the
      schema; a reopened store gives back what was written; a file that is not
      a database, or one with a newer `user_version`, is an error and is left
      byte for byte as it was; a set replaces the stored color and a clear
      deletes the row; a color outside the seven is refused.
    - Unit tests cover the key rule with `ignore_case` both ways: `C:\Photos`,
      `c:/photos/` and `C:\PHOTOS` are one folder with it and the first two
      only without it; a set under another spelling of a stored folder
      replaces its row and leaves no second one.
    - `rename_folder` moves the label rows of the folder and of the folders
      under it to the new path, a sibling whose name only starts with the
      folder's name (`a` and `a2`) untouched, rows already stored under the
      target dropped first; a failed rename changes no row. Unit tests in
      `crates/engine/src/rename.rs` cover these, next to the `folder_counts`
      ones.
    - `split_folder` gives each date folder that received files the original
      folder's label, keeps the original's row when the folder remains and
      deletes it when the folder was removed; a folder with no label gives
      none. Unit tests in `crates/engine/src/datefolder.rs` cover the three
      cases.
    - The app opens the store at `--library <path>`, else at
      `<data dir>/<IDENTIFIER>/library.sqlite`; `datadir.rs` and `args.rs`
      tests cover the default, the flag winning and the flag without a value
      (`USAGE` names it). A store that cannot be opened is logged with its
      path and the app starts without it.
    - The uitest harness opens the store in its temporary folder, so no test
      reads or writes the user's own; the app's `crates/app/src/datefolder.rs`
      tests pass the store through the `Context`.
    - An index test or an engine test shows `Index::clear` and `Index::evict`
      leave the library file's rows alone (the store shares no file and no
      table with the index).
    - `CLAUDE.md`'s layout names the new engine module, the `datadir.rs` path
      and the flag; `docs/agents/app.md` describes the three stores and what
      each is for, and its rule for debug and hand-check runs names
      `--library` beside `--settings`, `--index` and `--log`.
    - `mise run ci:local` passes locally and the PR's GitHub checks pass.
  - Implementation approach (as far as it is known; omit if unknown):
    - New engine module, suggested `crates/engine/src/library.rs` (`Library`),
      table `folder_labels`. Follow `crates/engine/src/store.rs`: the schema
      version in `PRAGMA user_version`, checked before the journal mode is
      set so a newer file's header is not touched, WAL, `synchronous` NORMAL,
      a busy timeout, the schema created in one immediate transaction, never
      deleted or recreated. It has no seed.
    - Keys are the folder tree's spelling of the path, as `folder_counts`
      keys are, but compared folded: the rule is `tree.rs`'s private `fold`
      (`normalize`: forward slashes, no trailing separator, a lower-case
      drive letter; lower-cased as a whole when `ignore_case`). The engine
      cannot call the app's function, so the store needs the same rule of its
      own; keep the two from drifting (a shared test vector, or move the rule
      to the engine and have `tree.rs` call it; the step decides, and a move
      must not change `tree.rs`'s behavior). Whether the folded key is a
      stored column or computed over the loaded rows is the step's choice;
      the rows are few (one per labeled folder), so a rename may load, rebase
      and rewrite them in one transaction rather than match prefixes in SQL.
      `ignore_case` is `cfg!(any(windows, target_os = "macos"))` in the app
      (`tree::IGNORE_CASE`); the tests pass it explicitly both ways.
    - Store the color by its name (`Red` ... `Purple`), the names
      `set_judgment` and the photo labels already use
      (`crates/engine/src/mcp.rs`'s `LABELS`, `strip::Tint::of`).
    - `rename::Context` gains the store as an optional field, like `index`
      (`Option<&Mutex<..>>`). It is built in
      `crates/app/src/folderops.rs` (two places, under the alias `Moves`) and
      in the tests of `crates/app/src/datefolder.rs`.
    - In `rename_folder` the rows move from `dir` to `target` as spelled, the
      same pair `rename_folder_counts` gets. In `split_folder` the original's
      key is `caller` and each date folder's is `Moved.path`. A failed label
      write after a successful rename or split returns `Ok` with a warning,
      as a failed index write does; the wording must not say "cache", and
      must not hide an index warning raised by the same call.
    - The date split never targets an existing folder (`plan.collisions`
      refuses before the run), so an inherited label only ever replaces a
      stale row.
    - `crates/app/src/datadir.rs` gets `library_path(flag, data)` beside
      `index_path` and `settings_path`, fed `dirs::data_dir()`; the folder is
      `IDENTIFIER`, as every other data folder of the app.
    - `open_main` takes the opened store as a parameter, as it takes the
      index and the settings, so `uitest.rs`'s `Ui::open_with` can hand it a
      file in its temporary folder.
    - The store is shared by the view, the rename `Context` and, in Step 2,
      the MCP server, so hold it as the index is held (`Arc<Mutex<..>>`).
    - `crates/app/packaging/windows/handpic.iss` needs no change: the
      uninstaller deletes only the update staging, and user data stays.
- [x] Step 2: Show the label on the tree row, set it from the tree's right-click menu and over MCP, and document it
  - Done when:
    - A tree row whose folder has a label draws it in that label's color; a
      row without one draws as before. `tree.rs` unit tests cover: a row
      takes the stored label, by a key in another case only when
      `ignore_case`; a tree-side rename keeps the label on the renamed row
      and the rows under it.
    - `context::folder_groups` holds a label group of the seven colors and
      `No label`, on a root too, the folder's current one checked, each item
      a Tag as in the strip's menu. `context.rs` unit tests cover the items,
      their order, the checked item for a labeled and an unlabeled folder,
      and the tags.
    - Choosing an item sets or clears the label: the row changes at once, the
      store holds it, and two choices on one folder made in quick succession
      land in the order they were made. A failed write is reported to the
      user and the row shows what the store holds.
    - After a folder rename and after a date split the tree shows the labels
      the store now holds (the renamed folder's under its new name, the date
      folders' inherited ones).
    - A uitest opens the tree's menu on a row, chooses a color, and sees the
      row's label and the stored row; chooses `No label` and sees both gone.
      A uitest (or the Clear Cache test already in `folderops.rs`) shows a
      label still on its row and in the store after a cache clear.
    - MCP: `set_folder_label` sets or clears (`label` null) the label of a
      folder the tree shows and replies with the folder's path as the tree
      spells it and its label; an unknown color and a folder the tree does
      not show are refused; it is refused while the view is `Busy`.
      `list_folders` reports each root's, each child's and the listed
      folder's `label` (null when none). `context_coverage` maps the new menu
      action to `set_folder_label`, the coverage tests pass, and the engine's
      `all_tools_lists_the_apps_full_set` lists the tool.
    - `README.md` and `README.ja.md`, and `docs/humans/usage.md` and
      `docs/humans/usage.ja.md`, describe the folder labels in sync: the menu
      group, what the row shows, that a label follows `Rename…` and
      `Rename by Capture Date…` (the date folders inheriting it) and is lost
      by a rename outside the app, that Clear Cache keeps it, and the two MCP
      tools' rows in the tool table. `CLAUDE.md`'s layout and
      `docs/agents/app.md` (the tool list, the folder tools, the tree)
      describe the new parts.
    - `mise run ci:local` passes locally and the PR's GitHub checks pass.
    - Hands-on, an agent's: on Windows or on Linux with a display, driven
      through MCP tools and `screenshot`, on a `mise run app:dev:screenshot`
      build launched with a fresh `--index`, `--settings`, `--library` and
      `--log` over a folder of test photos with a subfolder. Set a label with
      `set_folder_label`; the screenshot shows it on the row, readable beside
      the name and the count on the dark and a light theme; `rename_folder`
      and `clear_cache` (with `mcpAllowDestructive` seeded on) leave it on
      the row; after a quit and a relaunch on the same `--library` with a
      fresh `--index` it is still there and `list_folders` reports it.
    - Hands-on, the user's: on any platform, a right-click (a pointer press an
      agent cannot drive) on a tree row of any build, for the user's eye: the
      label group reads as the strip menu's label group does (Tags, the
      current one checked) and the menu still fits the window.
  - Implementation approach (as far as it is known; omit if unknown):
    - Assumes Step 1 is merged: the store is open in the view and the
      `Context` already carries it.
    - Tree state: keep the labels in `Tree` the way the cached counts are
      kept (`Cached`, `set_cached_counts`, folded by `ignore_case`), read
      once at startup off the UI thread as `read_folder_counts` is, and put
      the label on `tree::Row` so the window's `tree_row` and the companion's
      `View` both get it from the drawn rows. Re-read (or rebase in memory)
      where `folderops.rs` calls `read_folder_counts` after a rename
      (`folder_renamed`) and after a split (`date_folder_ran`). The Clear
      Cache path there empties the cached counts and must leave the labels.
    - Drawing: `tree_row` in `crates/app/src/main.rs` lays out the folder
      icon, the name (`tree_name`, which also draws the inline rename) and
      the count badge. The label's color is `palette::label(tint).background`,
      the one definition the strip's band and the menus' Tags share. Whether
      it is a dot beside the name or the folder icon's tint is the step's
      choice; it must not shrink (`flex_none`), must leave the name's
      truncation and the scrollbar track's clearance as they are, and must
      read on a selected row.
    - Menu: a new `context::Action` variant carrying the color, and items
      with `Item.tag` set (`Some(Some(tint))`, `Some(None)` for `No label`)
      and `checked` from the folder's label, so `open_context`'s existing Tag
      drawing applies. `tree_context` builds the groups and knows the row, so
      it can pass the current label to `folder_groups`. Dispatch in
      `folder_action`. The existing uitest
      `the_tree_menu_takes_the_arrows_and_enter` counts items from the top
      and wraps from the last; place the group so its meaning holds, or
      adjust its key presses.
    - Writes: off the UI thread and in order. Two `background_spawn`s are not
      ordered, so use one ordered path (a writer thread like `settings.rs`'s
      `Writes`, drained on quit, or a coalescing queue like
      `tree::CountWrites`); the step decides. A rename or split moves the
      store's rows on a background thread, so a label write pending for that
      folder must land before the move (flush before the run, as the sidecar
      writer is flushed there) or the label change must be refused while that
      folder's rename is in flight; settle it with a test.
    - When the store did not open: the app runs, the label items are
      disabled, and `set_folder_label` refuses with the reason.
    - MCP, engine side (`crates/engine/src/mcp.rs`): `set_folder_label` with
      a `path` and a nullable `label` typed like `set_judgment`'s label enum,
      sent through the bridge as `tree_folder` is. `list_folders` never
      reaches the view (it runs on tokio's blocking pool), so `Mcp` needs the
      store itself, handed over like the home directory (`with_home`) from
      `crates/app/src/mcp.rs`; it matches labels to `folders::roots` /
      `folders::list` paths by the store's key rule. Update the tool
      descriptions and, if they list the folder tools, `INSTRUCTIONS`.
    - MCP, app side (`crates/app/src/companion.rs`): answer
      `set_folder_label` like `tree_folder`: find the drawn row with
      `tree_row`, refuse a path the tree does not show, return an `Action`
      the view runs through the same `folder_action` path as the menu item;
      the reply comes from the row after the change. The label is not
      destructive, so it does not depend on `mcpAllowDestructive`. Adding
      `label` to `tree_reply` as well is cheap and keeps the two replies
      alike.
    - A label change is not a judgment and does not enter the undo history.

## Trade-offs and risks

- **Folder name under the data dir.** The plan uses
  `<data dir>/<IDENTIFIER>/library.sqlite` (`dev.minodisk.handpic`), as every
  other data folder of the app is named. The request sketched
  `<data dir>/Handpic/library.sqlite`; taking that literally would give the
  app a second folder naming scheme. On Windows and macOS `dirs::data_dir()`
  is the config dir, so the file lands beside `settings.sqlite`; on Linux it
  is `~/.local/share`.
- **A date split: the date folders inherit the label.** Chosen because the
  label describes the shoot and the date folders are that shoot. The original
  keeps its row while it remains (undated files) and loses it when removed.
  The alternative, no inheritance, is simpler but silently drops the label
  whenever a labeled folder is split and removed.
- **A test run without `--library` opens the user's real store.** The plan
  adds the explicit flag and extends the hand-check rule in
  `docs/agents/app.md`, matching how `--settings`, `--index` and `--log`
  work. The alternative, placing the library beside a given `--settings`
  path, is safer by default but adds an implicit rule. The `develop` skill's
  `SKILL.md` repeats the flag list of a real-device launch; it is left
  unchanged by this plan.
- **Reading over MCP.** The plan puts `label` in `list_folders`, the tree's
  read tool, which costs handing the store to the engine's `Mcp`. Returning
  it only from `set_folder_label` and `tree_folder` would need no such
  handle, but leaves no way to read a label without acting on a row.
- **`set_folder_label` needs a drawn row**, as `tree_folder` does, so the
  stored key is always the tree's spelling (no verbatim prefix, no second
  spelling through a link). Taking any absolute path would be more convenient
  for a client and could store a key the tree never spells.
- **Stale rows are kept.** A folder deleted or renamed outside the app leaves
  its row; nothing prunes it, because pruning by "not on disk" would drop the
  labels of an unmounted volume. A folder created later at the same path
  shows the old label. A folder reached through two spellings (a link) has a
  label per spelling.
- **Case folding only.** Keys fold case on Windows and macOS as the tree's
  comparisons do; Unicode normalization (NFC / NFD on macOS) is not folded,
  the same limit the tree already has.
- **No undo.** A label change is one right-click to reverse and is not in the
  undo history, which holds judgments per open folder and trash runs.
- **Two copies of the path rule.** If the store keeps its own fold next to
  `tree.rs`'s, the two can drift; Step 1 has to pin them with shared test
  cases or one definition.

## Progress

(2026-12-15) Step 1 complete
(2026-12-16) Step 2 complete, except two hands-on checks of its "Done when" that are still pending as `learnings.md` records: the agent's MCP / `screenshot` run of the label on the tree row, and the user's right-click of the label group
