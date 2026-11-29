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

# Import copy: more buffers between the reader and the writer

## Purpose

An import from a USB SD card reader (exFAT, a LEICA M card, likely UHS-I) to a
DRAM-less SATA SSD (Crucial BX500) ran at about 124 MB/s on both sides while
Windows' counters showed the card about 70 % busy and the SSD about 50 % busy:
the pipeline stalls instead of saturating either disk.

The likely cause is the writer's per-file `sync_all` (`finish` in
`crates/core/src/copy.rs`). The default `Options` are 8 MiB x 4 buffers, 32 MiB,
about 0.25 s of reading at 124 MB/s. While the writer waits in a file's flush,
the reader fills the bounded channel and blocks, and the card idles.

Raising the default buffer count lets the reader keep reading through the
flush. The per-file flush, the temp file, the rename that never overwrites and
the cancel handling stay as they are. The gain is not proven: the card's bus
may cap it, and the measurement the user runs afterwards decides whether the
new default stays (see "Trade-offs and risks").

## Steps

- [x] Step 1: Raise the default buffer count of the import copy from 4 to 16
  - Done when:
    - `Options::default()` in `crates/core/src/copy.rs` gives `buffers: 16`
      with `chunk` still `8 << 20`, and a comment there says why (the reader
      keeps reading through the writer's per-file flush) and what it costs (at
      most `buffers + 2` chunks alive, 144 MiB, only during a run).
    - No text in the repository outside `docs/plans/_archived/`,
      `docs/plans/review-history/` and `CHANGELOG.md` states 4 buffers as the
      current default: `docs/humans/performance.md` ("Copying from a memory
      card", its opening paragraph) and `docs/humans/performance.ja.md` (the
      same paragraph) say 16 in the same PR, and the `todo.md` item "Core:
      re-measure the import copy pipeline against Explorer on a fast
      destination" no longer says the defaults stay at 8 MiB x 4.
    - The measured rows of the table in both performance files ("pipeline,
      8 MiB × 4", runs A, E, F and G) are unchanged: they record the settings
      of those runs.
    - That `todo.md` item holds the measurement below as a to-do, with its
      reason for not being run by an agent (it needs the user's card and
      reader, and `CLAUDE.md` forbids load tests on the shared host).
    - `mise run ci:local` passes locally and the PR's GitHub checks pass. The
      existing tests of `crates/core/src/copy.rs` pass unchanged.
    - Not a gate of the PR, the user's hands-on check, filed in `todo.md`.
      Platform: Windows 11, the machine with the USB card reader and the
      BX500. Input kind: a shell command only the user can run, since it needs
      the physical card and is a load run. Material: a release build of
      `handpic-cli` from the merged main, the card with files not read since
      it went in, and an empty destination folder per run.
  - Implementation approach (as far as it is known; omit if unknown):
    - The only code change is the one constant in `impl Default for Options`
      (`crates/core/src/copy.rs`). `crates/engine/src/import.rs`'s `run_plan`
      reaches it through `copy::copy_files`, and `crates/cli/src/main.rs`'s
      `copybench` through `copy::Options::default()`, so neither needs an
      edit. `COPYBENCH_USAGE` names no default and stays as it is.
    - Do not touch `finish`, `rename_into_place`, the `Msg` protocol or the
      tests. No test depends on the default count (they use `small()` or
      `copy_files` on tiny files), and a test asserting the constant adds
      nothing.
    - Memory: buffers are allocated lazily (`free.try_recv().unwrap_or_default()`)
      and recycled, at most `buffers + 2` chunks alive (the channel's capacity
      plus one in each thread's hands): 18 x 8 MiB = 144 MiB at worst against
      48 MiB before, reached only while the writer lags and freed when the run
      ends. State this in the comment and in the PR body.
    - Cancel: the reader sends `Msg::Canceled` through the same channel, so
      the writer first writes the chunks queued ahead of it, now up to
      128 MiB instead of 32 MiB, before it removes the temp file. The
      behavior is the same; only the latency can grow. Say so in the PR body.
    - `docs/humans/performance.md` and `docs/humans/performance.ja.md` are a
      pair and change together. Change only the sentence "feeds up to 4
      buffers" (and its Japanese counterpart, 最大 4 個のバッファー). Do not
      claim a speedup there: no number exists yet.
    - How the user measures it, to write into the `todo.md` item. The
      arguments are positional: `handpic-cli copybench <src-dir> <dst-dir> [chunk-mib] [buffers]`.
      - Old defaults: `cargo run --release -p handpic-cli -- copybench <card-dir> <dst-dir> 8 4`
      - New defaults: `cargo run --release -p handpic-cli -- copybench <card-dir> <dst-dir>`
        (the output line starts `chunk 8 MiB, 16 buffers:`), or `8 16`
        spelled out.
      - Each run prints the files, bytes, seconds and MB/s. One build serves
        both, since the old count stays reachable through the fourth argument.
      - Give each run an empty `<dst-dir>`: a destination that exists fails
        as `exists:` and is not copied.
      - Give each run files not read since the card went in (a different
        folder of the card per run, or the card taken out and put back
        between runs), or the OS cache answers instead of the card.
      - Alternate the two settings (4, 16, 4, 16) with idle time between
        runs: the earlier measurement on this SSD fell from run to run
        whatever the method, so one pair of runs cannot tell them apart.
      - Watch the card's and the SSD's busy time during the runs, as in the
        report that started this plan. Done when the MB/s of both settings
        are recorded in `docs/humans/performance.md` (and `.ja.md`) and the
        default is confirmed or changed back.

## Trade-offs and risks

- **Measure first or merge first.** `copybench <card-dir> <dst-dir> 8 16`
  on a build of the current main already runs the proposed setting, so the
  user could compare 4 and 16 before any code changes. This plan merges
  first: a one-constant, reversible change whose measurement then confirms or
  reverts it, as the request asked for the change.
- **The cause is a hypothesis.** In the archived measurement
  ([import-from-card](../_archived/20261106-import-from-card/plan.md), run E)
  dropping the per-file flush showed no gain, though that run was capped by
  the nearly full drive at 8 to 22 MB/s and so says little. If the SSD's
  sustained write rate is below the card's read rate, a longer queue only
  delays the stall and the gain is nil. The card's bus limit (the card alone
  read at about 135 MB/s) caps the gain at roughly 10 % over the observed
  124 MB/s in any case.
- **16 or another count.** 16 gives about 1 s of read-ahead at 124 MB/s for
  144 MiB at worst. 8 gives about 0.5 s for 80 MiB. The measurement can try
  any count through the fourth argument; the plan takes 16 as the request
  suggested.
- **Memory.** Up to 144 MiB during an import instead of 48 MiB, next to the
  app's preview and prefetch memory. Acceptable for a desktop app, and only
  reached when the writer lags.
- **Cancel latency.** Up to 128 MiB of queued chunks are written before the
  writer sees the cancel, against 32 MiB. On a destination writing slowly
  this is seconds longer. Having the writer check the cancel flag itself
  would remove it, but it changes the cancel path, which this plan leaves
  alone.
- **Not taken: `sync_all` and the rename on a thread of their own**, so the
  next file's writes overlap the flush. It reorders the results, touches the
  never-overwrite rename and the cancel and failure paths, and needs new
  tests. Reconsider it, as a plan of its own, only if the measurement shows
  16 buffers gain nothing while both disks still idle.

## Progress

- (2026-11-29) Step 1 complete
