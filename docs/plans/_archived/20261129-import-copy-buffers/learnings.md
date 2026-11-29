# Learnings: import-copy-buffers

## Step 1

- The only code change is `buffers: 16` in `impl Default for Options`
  (`crates/core/src/copy.rs`); `run_plan` and `copybench` reach it without an
  edit, and no test depends on the default count.
- The step's Done-when names `todo.md` edits (the defaults sentence and the
  measurement to-do), so the step edited that existing item directly rather
  than routing it through this file.
- On the Windows host, a bare `python3 -` hangs in Git Bash waiting on stdin
  (the heredoc was attached to the fallback only); the Edit tool was the
  reliable route for these small replacements.

## Deferred issues (todo candidates)

- **Pending manual check (Windows 11, the user's USB card reader and Crucial
  BX500):** compare 4 and 16 buffers with `handpic-cli copybench`. Steps:
  build `handpic-cli` in release from the merged main; run
  `cargo run --release -p handpic-cli -- copybench <card-dir> <dst-dir> 8 4`
  and `cargo run --release -p handpic-cli -- copybench <card-dir> <dst-dir>`
  (its line starts `chunk 8 MiB, 16 buffers:`), alternating 4, 16, 4, 16 with
  idle time between runs, each into an empty `<dst-dir>` and on files not
  read since the card went in, watching the card's and the SSD's busy time.
  Expected: the MB/s of both counts recorded in `docs/humans/performance.md`
  and `.ja.md`, and the default of 16 kept or changed back. Needs: the
  physical card and reader, a release build, a shell command only the user
  can run (a load run, which `CLAUDE.md` forbids on the shared host). Already
  filed as a TODO under "Core: re-measure the import copy pipeline against
  Explorer on a fast destination" in `todo.md`. Step 1's checkbox was ticked
  on the automated criteria. Basis: plan Step 1 Done-when. Files:
  `crates/core/src/copy.rs`, `crates/cli/src/main.rs`,
  `docs/humans/performance.md`, `docs/humans/performance.ja.md`.
