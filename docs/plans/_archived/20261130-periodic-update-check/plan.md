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

# Periodic Update Check

## Purpose

Handpic checks for a newer release only at launch (at most once an hour, by
the settings store's `updateCheckedAt`) and when the user presses
`Check for Updates`. A window left open for days never learns of a release.
This plan adds a check while the app stays open, about every hour, through
the existing check flow, so a long-running window is offered a new release
the same way a fresh launch is.

## Steps

- [x] Step 1: Check for updates about every hour while the app runs
  - Done when:
    - A release build that is not under `--auto` runs a timer for the life
      of the window that asks the scheduling rule and, when it says so,
      writes `updateCheckedAt` and calls `check_for_updates`, exactly as the
      launch check does. The launch check and the timer share the one rule
      and the one `updateCheckedAt` value, so a launch that checked puts
      the first timer check an hour later, and a launch that did not check
      (one within the hour) is followed by a check once the hour is up.
    - The scheduling rule is a pure function in `crates/app/src/update.rs`
      with unit tests covering: not in a debug build; not under `--auto`;
      at most hourly by `updateCheckedAt` (none stored, one second short of
      the interval, exactly the interval, a stored time in the future);
      not while the phase is `Available`, `Downloading`, `Verifying` or
      `ReadyToRestart`; not once this process installed a version; not
      while a check is already under way; allowed from `Idle` (and from
      `Failed`, see Trade-offs).
    - A skipped tick writes nothing to the settings store.
    - `Check for Updates` behaves as before: it always checks and writes
      nothing.
    - `CLAUDE.md`'s `crates/app` `src/update.rs` description, the
      "Rule: the launch check" bullet of `docs/agents/app.md`, the module
      comment of `crates/app/src/update.rs`, and the "When it checks" item
      of `docs/humans/usage.md` and `docs/humans/usage.ja.md` describe the
      periodic check; the two usage files stay in sync.
    - `mise run ci:local` passes locally and the PR's GitHub checks pass.
  - Implementation approach (as far as it is known; omit if unknown):
    - Files: `crates/app/src/update.rs`, `crates/app/src/main.rs`,
      `CLAUDE.md`, `docs/agents/app.md`, `docs/humans/usage.md`,
      `docs/humans/usage.ja.md`. `README.md` and `README.ja.md` do not say
      when checks run and stay as they are. The engine's
      `crates/engine/src/update.rs` and the install flow are out of scope.
    - `Updates::start_check` refuses only while a check or an install is
      under way or once a version is installed; it does not refuse in
      `Phase::Available`. The automatic rule therefore needs its own phase
      gate (for example a method on `Updates` that is true only in `Idle`
      and `Failed` with nothing installed); do not change `start_check` or
      `can_check`, which are the button's rule.
    - Use one rule for both callers: replace
      `launch_checks(release_build, auto, last, now)` with a rule that also
      takes the `Updates` state (at launch the phase is always `Idle`, so
      the launch's behavior does not change), and extend or rename the
      test `the_launch_checks_at_most_hourly_in_a_release_build_without_auto`
      accordingly. Reuse `due` and `CHECK_INTERVAL_SECS` unchanged.
    - In `main.rs`, the task spawned next to the settings subscription
      (the one that calls `sync_updates` and `launch_update_check`) becomes
      the loop: the launch's call first, then
      `cx.background_executor().timer(..).await` and the same method again,
      ending when `this.update(..)` errs, as the redraw loop of
      `crates/app/src/perfgraph.rs` does. `launch_update_check` becomes the
      one method both use (it already reads `self.settings.update_checked_at`,
      sets it, writes `LAST_CHECK_KEY` through `self.settings.writes` and
      calls `check_for_updates`); `sync_updates` still runs once at launch.
    - Enter the loop only in a release build that is not under `--auto`
      (`!cfg!(debug_assertions)` and `self.remember`, the two values the
      rule is already given and that never change in a process). A debug
      build, and so every UI test on `TestAppContext`, then holds no
      pending timer. The rule still takes both flags and is tested on them.
    - The tick is a constant in `update.rs` beside `CHECK_INTERVAL_SECS`:
      a short fixed tick (about a minute) that asks the wall-clock rule.
    - Keep the existing log line (`update: checking <version>`); a skipped
      tick logs nothing.

## Decisions

- Timer rhythm: a fixed one-minute tick asking the rule, over sleeping the
  exact remaining time, because the wall-clock rule then handles system
  sleep and clock changes, and a tick declined by the phase cannot spin.
- `Failed` is retried hourly, as VS Code does, so a window that was offline
  recovers by itself; the constraints name only the other phases.
- One rule for launch and tick, replacing `launch_checks`, so the two cannot
  drift apart.

## Trade-offs and risks

- **`Failed` is retried.** After a failed install the app also downloads
  again about hourly until it succeeds.
- **`Available` is not refreshed.** A deb or unknown install that was
  offered a version keeps showing that version until a restart or a press
  of `Check for Updates`, even when a later release ships.
- **The Updates page changes by itself.** A periodic check moves the page
  through `Checking for updates…`, and a failed one (offline) leaves
  `Update failed: …` there until the next check.
- **No hands-on line in Done-when.** The behavior can be checked with a
  release build (a `Package` run's artifact) started with `--settings` on a
  store whose `updateCheckedAt` is about 59 minutes old, expecting no
  `update: checking` line at launch and one in `Handpic.log` within two
  ticks. Release builds are not built on this host; the wrap-up decides
  whether it goes to `todo.md`.
- **Two running instances.** `updateCheckedAt` is read once at launch and
  kept in memory, so two processes each check hourly on their own. Not
  addressed here.

## Progress

- (2026-11-30) Step 1 complete (release-build check pending, see learnings.md)
