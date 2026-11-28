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

# Close five todo.md checks from CI and transcript evidence (todo-ci-checks)

## Purpose

Five `todo.md` items were waiting for evidence that has now been gathered:
a throwaway CI run, an audit of the `pr-runner` transcripts, the durations
of cold-cache macOS CI jobs, a scan of the UI test watchdog in CI, and a
Windows 11 run of the portable updater against a test feed. This work
records those results in `results.md` of this plan folder and removes the
closed items from `todo.md`, so `todo.md` lists only work that is still
open. It changes no code, re-runs nothing and leaves no manual check.

## Steps

- [x] Step 1: Record the five results in `results.md` and close the items in `todo.md`
  - Done when:
    - `docs/plans/20261129-todo-ci-checks/results.md` exists, in English,
      with a `## Setup` section and one section per item, each headed with
      its outcome, holding the evidence listed under "Evidence to record"
      below.
    - `todo.md` no longer holds these four sections (heading, Background
      and TODO, whole):
      - `### App: confirm the split-deferred-open test fails without its fix`
      - ``### Agents: confirm `pr-runner` script calls carry no `cd` prefix and are not doubled on a real `/pr` run``
      - `### App: watch the macOS app CI job's cold-cache duration against the 30-minute timeout after the test-support dev-dependency (native-qa)`
      - ``### App: `uitest::opens_with_no_folder` hung on `app (ubuntu-latest)` ``
    - The section ``### App: real-device checks of the capital executable name (`Handpic.exe`, `Contents/MacOS/Handpic`)``
      holds only its TODO boxes 1 (the Inno Setup upgrade over a 2.0.0
      install) and 4 (the macOS 2.0.0 `Handpic.app` update), its
      Background carries the Windows 11 results of 2026-11-28 citing
      `docs/plans/_archived/20261129-todo-ci-checks/results.md`, and its
      test-copies line carries the `Restart Now` warning.
    - `git diff main -- todo.md` shows no change outside those five
      sections and the one `---` rule named below.
    - The PR's GitHub checks pass (lychee, the repository's only Markdown
      check). The local `mise run ci:local` was not run; CI replaced it
      (see `learnings.md`).
  - Implementation approach (as far as it is known; omit if unknown):
    - Files changed: `todo.md`, `docs/plans/20261129-todo-ci-checks/results.md`
      (new), and this `plan.md` (step mark and Progress). No code, no
      workflow, no agent definition, no other document.
    - The evidence is complete. Run no test, no CI run, no build and no
      app; do not reopen PR #1362 or republish a test release. Write the
      numbers and identifiers below as given.
    - `results.md` format: follow
      `docs/plans/_archived/20261126-macos-device-checks-mcp/results.md`:
      a `# Results: ... (2026-11-28)` title, a short summary paragraph,
      `## Setup`, then one `## <todo item title>: <OUTCOME>` section per
      item, with a "Not done:" line where something was left. Outcomes:
      items 1, 2, 3 and 5 `PASS`; item 4 is not a pass (the watchdog fired
      and the cause was not identified), so head it with an outcome that
      says so, such as `CAUSE NOT FOUND`.
    - `## Setup` holds what the items share: the repository
      (`minodisk/handpic`), the date (2026-11-28), that items 1 to 4 were
      read from GitHub Actions runs and Claude Code subagent transcripts
      with nothing run locally, and that item 5 ran on Windows 11 with the
      test builds and the isolation described under item 5.
    - Links: `mise run lint`'s lychee resolves a relative link from the
      linking file's folder. In `results.md` and in `todo.md`, name plan
      paths, source files and run numbers in backticks or plain text, not
      as Markdown links, except links to archived plans written relative
      to the file. `todo.md` cites this plan's results at its post-archive
      path `docs/plans/_archived/20261129-todo-ci-checks/results.md` in
      backticks, as the section already cites the 2026-11-26 results.
    - `todo.md` deletions: remove each of the four sections from its `###`
      heading to the line before the next `###` heading or `---` rule. The
      macOS cold-cache section stands between two `---` rules; remove one
      of them with it so no two rules end up adjacent. The other three
      have no rule around them. Leave one blank line between the
      neighbouring sections, as elsewhere in the file.
    - Capital-exe section edits:
      - Delete TODO box 2 ("a portable copy whose exe is `handpic.exe` ...
        updates from a test feed") and box 3 ("a 2.0.0 portable copy
        offered the new release fails its install"). Keep boxes 1 and 4
        unchanged.
      - Append the Windows 11 results (item 5 below) to the Background
        paragraph as a "Seen on Windows 11 on 2026-11-28 (results in
        `docs/plans/_archived/20261129-todo-ci-checks/results.md`): ..."
        passage, in the style of the paragraph's existing "Seen on macOS
        on 2026-11-26" passage, before the closing "Plan: ..." sentence.
      - The paragraph's sentence "Nobody ran a real upgrade over a 2.0.0
        install, a real portable update from a test feed or the macOS
        bundle." is no longer true for the portable update. Narrow it to
        what is still unrun (the real upgrade over a 2.0.0 Inno Setup
        install and the macOS bundle's update), changing nothing else in
        the paragraph.
      - Amend the line "Test copies get their own `--settings`, `--index`,
        `--log` and `--mcp-port`, and are quit by their own PID, never by
        image name." with the warning: `Restart Now` relaunches the exe
        without the launch's arguments (seen on 2026-11-28: both
        relaunched copies opened the default settings store and index),
        so quit a test copy by its PID rather than relaunching it when the
        default store must stay untouched.
    - Evidence to record (item numbers match the `results.md` sections):
      1. **App: confirm the split-deferred-open test fails without its
         fix.** Throwaway draft PR #1362 reverted the `gone` lines of
         `date_folder_ran` (`crates/app/src/folderops.rs`). CI run
         46151010591 failed
         `folderops::tests::a_held_click_on_a_folder_a_split_removed_opens_the_first_date_folder`
         on ubuntu, macOS and Windows with "timed out waiting for the
         first date folder's open: dir None ..." (`uitest.rs:330`), every
         other test passing (1191 / 1189 / 1191 passed, 1 failed). The PR
         was closed and its branch deleted. With the fix the test passes
         on main.
      2. **Agents: `pr-runner` script calls carry no `cd` prefix and are
         not doubled.** 26 `pr-runner` subagent transcripts from
         2026-11-27T15:45Z to 2026-11-28T13:43Z (PRs #1338, #1342, #1345
         to #1361, #1363, #1364), 313 script calls. No script call was
         sent twice in one message. 57 calls in 4 transcripts (PRs #1346,
         #1351, #1352, #1355) carried a `cd <worktree> &&` prefix, but
         all 4 parent sessions started (13:57Z to 14:43Z on 2026-11-27)
         before `c8affa70` (#1341) merged at 15:42:54Z, so they ran the
         agent definition loaded at session start; all 22 transcripts of
         sessions started after it are clean. No wording change to
         `.claude/agents/pr-runner.md`.
      3. **App: the macOS app CI job's cold-cache duration against the
         30-minute timeout.** Since `7b85a325` (#1325), every
         `app (macos-latest)` job whose `cargo-app-macOS` cache step
         logged "Cache not found for input keys" finished in 15 to 22
         minutes, among them three consecutive PRs: #1333 (run
         46016394572, 18 min), #1334 (run 46018081656, 21 min) and #1335
         (run 46018460019, 15 min). The longest took 22 minutes (the
         release-please run 46027502396). None hit the 30-minute limit;
         two cancelled jobs were concurrency cancels at 17 to 18 minutes.
         `timeout-minutes` stays 30.
      4. **App: `uitest::opens_with_no_folder` hung on
         `app (ubuntu-latest)`.** Across the 71 `app (ubuntu-latest)`
         jobs (all attempts) of the CI runs since 2026-11-27T15:00Z the
         watchdog fired once: job 140643454824 (run 46040271690, a push
         to main, 2026-11-27T17:22Z), "UI test watchdog: phase `quitting`
         has run for 60.0s, over 60.0s; aborting" in
         `uitest::opens_with_no_folder`, that is, inside `cx.quit()`
         (GPUI's `App::shutdown`: the quit observers, then
         `block_with_timeout`). Its log held only the index and settings
         lines: `log_lines` in `crates/app/src/uitest.rs` keeps only the
         lines naming the test's temporary folder, so the quit handlers'
         `quit: ...` lines cannot appear and the hang cannot be placed
         among the handlers. The cause was not identified and nothing was
         fixed. The item is removed by the user's decision that `todo.md`
         items which only wait for a future event are removed; say so in
         the section.
      5. **App: real-device checks of the capital executable name, the
         two Windows portable boxes.** Seen on Windows 11 on 2026-11-28.
         Test builds from the `Package` runs 46152476113 (2.2.1-rc.1) and
         46152478884 (2.2.1-rc.2), both with
         `update_test_repo=minodisk/handpic-update-test`, were published
         there by `tools/package/test-release.sh` and deleted afterwards.
         Two rc.1 portable copies, one with the exe renamed to
         `handpic.exe` and one left `Handpic.exe`, each with its own
         `--settings`, `--index`, `--log` and `--mcp-port`, were offered
         2.2.1-rc.2, logged `update: installed` within 5 s, and after the
         user's `Restart Now` ran 2.2.1-rc.2 under the same file name. A
         2.0.0 portable copy (`Handpic-2.0.0-windows-x64.zip` of the
         v2.0.0 release, isolated the same way) was offered 2.2.0 on the
         real feed and logged
         `update: install failed: ZipError: specified file not found in archive`
         (the Updates page's text is `Update failed: <message>`); its exe
         stayed 2.0.0. Also record the `Restart Now` observation: the
         relaunch carries none of the launch's arguments, and both
         relaunched copies opened the default settings store and index.
         Not done: boxes 1 and 4 of the section (the Inno Setup upgrade
         over a 2.0.0 install, the macOS bundle's update), which stay in
         `todo.md`.

## Trade-offs and risks

- **The watchdog hang leaves `todo.md` with its cause unknown.** Item 4 is
  deleted by the user's decision, not because it was solved. After this
  PR the only record of the `quitting`-phase hang is `results.md`, so the
  next firing will be filed as a new item without a pointer to this one.
  Widening `log_lines` or documenting the firing in
  `docs/agents/github-actions-workflows.md` was left out of scope.
- **`docs/agents/app.md` keeps only the expectation for the cold-cache
  duration.** The measured 15 to 22 minutes are recorded only in
  `results.md`.
- **The `Restart Now` argument loss is recorded only as a warning for
  test copies.** Whether a relaunch should carry `--settings` / `--index`
  / `--log` is a product question this plan neither answers nor files.
- **Narrowing the "Nobody ran ..." sentence** in the capital-exe
  Background goes one sentence beyond "add the results": left as is, the
  paragraph would contradict the text added after it.

## Progress

- 2026-11-29: Step 1 done (results.md, learnings.md, todo.md). The local
  `mise run ci:local` was replaced by the PR's GitHub checks (lychee).
