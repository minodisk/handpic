# Results: five todo.md checks from CI and transcript evidence (2026-11-28)

Five `todo.md` items that waited for evidence: a throwaway CI run of the
split-deferred-open test without its fix, an audit of the `pr-runner`
transcripts, the durations of cold-cache `app (macos-latest)` jobs, a scan of
the UI test watchdog in CI, and the Windows portable boxes of the capital
executable name. Four passed; the watchdog's firing was read but its cause was
not found.

## Setup

- Repository: `minodisk/handpic`. Date: 2026-11-28.
- Items 1 to 4 were read from GitHub Actions runs and Claude Code subagent
  transcripts. Nothing was run locally for them.
- Item 5 ran on Windows 11 with the test builds and the isolation described
  under item 5.

## App: confirm the split-deferred-open test fails without its fix: PASS

- Throwaway draft PR #1362 reverted the `gone` lines of `date_folder_ran`
  (`crates/app/src/folderops.rs`).
- CI run 46151010591 failed
  `folderops::tests::a_held_click_on_a_folder_a_split_removed_opens_the_first_date_folder`
  on ubuntu, macOS and Windows with "timed out waiting for the first date
  folder's open: dir None ..." (`uitest.rs:330`). Every other test passed
  (1191 / 1189 / 1191 passed, 1 failed).
- The PR was closed and its branch deleted. With the fix the test passes on
  main.

## Agents: `pr-runner` script calls carry no `cd` prefix and are not doubled: PASS

- Read: 26 `pr-runner` subagent transcripts from 2026-11-27T15:45Z to
  2026-11-28T13:43Z (PRs #1338, #1342, #1345 to #1361, #1363, #1364), 313
  script calls.
- No script call was sent twice in one message.
- 57 calls in 4 transcripts (PRs #1346, #1351, #1352, #1355) carried a
  `cd <worktree> &&` prefix. All 4 parent sessions started (13:57Z to 14:43Z
  on 2026-11-27) before `c8affa70` (#1341) merged at 15:42:54Z, so they ran
  the agent definition loaded at session start. All 22 transcripts of
  sessions started after it are clean.
- No wording change to `.claude/agents/pr-runner.md`.

## App: the macOS app CI job's cold-cache duration against the 30-minute timeout: PASS

- Since `7b85a325` (#1325), every `app (macos-latest)` job whose
  `cargo-app-macOS` cache step logged "Cache not found for input keys"
  finished in 15 to 22 minutes.
- Among them, three consecutive PRs: #1333 (run 46016394572, 18 min), #1334
  (run 46018081656, 21 min) and #1335 (run 46018460019, 15 min).
- The longest took 22 minutes (the release-please run 46027502396).
- None hit the 30-minute limit; two cancelled jobs were concurrency cancels
  at 17 to 18 minutes.
- `timeout-minutes` stays 30.

## App: `uitest::opens_with_no_folder` hung on `app (ubuntu-latest)`: CAUSE NOT FOUND

- Across the 71 `app (ubuntu-latest)` jobs (all attempts) of the CI runs
  since 2026-11-27T15:00Z the watchdog fired once: job 140643454824 (run
  46040271690, a push to main, 2026-11-27T17:22Z), "UI test watchdog: phase
  `quitting` has run for 60.0s, over 60.0s; aborting" in
  `uitest::opens_with_no_folder`, that is, inside `cx.quit()` (GPUI's
  `App::shutdown`: the quit observers, then `block_with_timeout`).
- Its log held only the index and settings lines: `log_lines` in
  `crates/app/src/uitest.rs` keeps only the lines naming the test's temporary
  folder, so the quit handlers' `quit: ...` lines cannot appear and the hang
  cannot be placed among the handlers.
- The cause was not identified and nothing was fixed.
- Earlier leads: the original 2026-11-23 hang from before the watchdog (run
  45091844682 attempt 1, job 137424185183, cancelled at the 30-minute
  limit), and `docs/plans/_archived/20261128-uitest-watchdog/plan.md`
  ("Trade-offs and risks"), which lists what was ruled out and the
  unbounded `join`s still to suspect.
- The item is removed from `todo.md` by the user's decision that `todo.md`
  items which only wait for a future event are removed. This section is the
  remaining record of the `quitting`-phase hang.

Not done: the cause of the hang, and a wider `log_lines` that would place it.

## App: real-device checks of the capital executable name, the two Windows portable boxes: PASS

- Test builds from the `Package` runs 46152476113 (2.2.1-rc.1) and
  46152478884 (2.2.1-rc.2), both with
  `update_test_repo=minodisk/handpic-update-test`, were published there by
  `tools/package/test-release.sh` and deleted afterwards.
- Two rc.1 portable copies, one with the exe renamed to `handpic.exe` and one
  left `Handpic.exe`, each with its own `--settings`, `--index`, `--log` and
  `--mcp-port`, were offered 2.2.1-rc.2, logged `update: installed` within
  5 s, and after the user's `Restart Now` ran 2.2.1-rc.2 under the same file
  name.
- A 2.0.0 portable copy (`Handpic-2.0.0-windows-x64.zip` of the v2.0.0
  release, isolated the same way) was offered 2.2.0 on the real feed and
  logged `update: install failed: ZipError: specified file not found in archive`
  (the Updates page's text is `Update failed: <message>`); its exe stayed
  2.0.0.
- `Restart Now`: the relaunch carries none of the launch's arguments, and
  both relaunched copies opened the default settings store and index.

Not done: boxes 1 and 4 of the section (the Inno Setup upgrade over a 2.0.0
install, the macOS bundle's update), which stay in `todo.md`.
