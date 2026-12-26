# Learnings

## Step 1

- The rule is `import::Uses::rename_refusal` in `crates/app/src/import.rs`.
  `Uses::Unknown` (the default) refuses every folder, so an import whose
  destination folders never arrive keeps today's refusal without a case of
  its own.
- `import_started` records the used folders before it takes the first
  destination, so a run whose destination folders could all not be created
  still protects its source.
- The companion used to refuse a rename during an import before reading any
  argument. It now needs the path, so a call with a missing or relative `path`
  gets the argument error first, and a confirming call is judged only once its
  `id` matches the `Pending`.
- A gate-held rename is drained by the view's `finished`, not by
  `settle_folder_run`, which only settles the re-listing, a deferred open and
  a held clear. The uitest of the drain calls `finished`.
- A session cut off during a build left `crates/app/target` with an
  incremental cache that made rustc crash (`encountered incremental
  compilation error`) on code this step does not touch.
  `cargo clean -p handpic-app` in `crates/app` fixed it.

## Deferred issues (todo candidates)

- Pending manual check: a folder rename during a real import's copy. Not
  performed; the step's checkbox was ticked on the automated criteria.
  - Platform: Windows, in a display session.
  - Needs: a build of this branch, a source folder with enough photos to copy
    for tens of seconds (a memory card or a large folder), and an import root
    that already holds another date folder. Input: the tree's `Rename…` by
    mouse and keyboard, or the MCP tools `import_folder`, `rename_folder` and
    `get_status` with `mcp_allow_destructive` on; `Handpic.log` shows the
    `rename:` and `import:` lines.
  - Steps: start `Import…` of the source and press `Run`; while the files are
    being copied, rename the other date folder, then try to rename the first
    destination folder, the import root and the source folder.
  - Expected: the other date folder is renamed at once or as soon as the scan
    stops, and the import ends with no failure (`failed=0` in the log line).
    The other three keep their names, each with
    `Rename… is unavailable for a folder the running import uses` on the
    status line.
