# Learnings

## Step 1

- `launch_checks` became `update::auto_checks(release_build, auto, &Updates, last, now)`,
  gated on the new `Updates::rests` (`Idle` or `Failed` with nothing installed),
  so `start_check` / `can_check` stay the button's rule. In practice
  `installed` is only ever set together with `ReadyToRestart`, so the test
  that pairs an installed version with a `Failed` phase sets the private
  field directly to cover the "nothing installed" half of the gate.
- The launch task in `main.rs` returns whether to tick
  (`!cfg!(debug_assertions) && this.remember`) from its first `update`, so a
  debug build and every UI test hold no pending timer.

## Deferred issues (todo candidates)

- Pending manual check (from the plan's Trade-offs, "No hands-on line in
  Done-when"): verify the periodic update check on a release build.
  - Platform: any (Windows, macOS or Linux); release builds are not built on
    this host.
  - Needs: a release build (a `Package` workflow run's artifact), a settings
    store passed with `--settings` whose `updateCheckedAt` is about 59
    minutes old, and `Handpic.log` (a shell command to set the store value
    and read the log).
  - Steps: start the build with that store; watch `Handpic.log`.
  - Expected: no `update: checking` line at launch, then one within about
    two minutes (two `CHECK_TICK`s), and `updateCheckedAt` updated.
  - Step 1's checkbox was ticked on the automated criteria (unit tests of
    `update::auto_checks`, `mise run ci:local`).
  - Files: `crates/app/src/main.rs`, `crates/app/src/update.rs`.
