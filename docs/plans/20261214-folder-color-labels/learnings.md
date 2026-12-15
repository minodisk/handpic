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
