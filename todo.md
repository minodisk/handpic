# todo

## Cross-cutting / other
### Release: check that the GitHub App token lets release-please open the release PR (release-please-app-token)

#### Background

The `release-please-app-token` feature moved the `release-please` job of `.github/workflows/release.yml` from the expired `RELEASE_PLEASE_TOKEN` PAT to an installation token of a GitHub App (`actions/create-github-app-token@v3`, the repository variable `RELEASE_APP_CLIENT_ID` and the secret `RELEASE_APP_PRIVATE_KEY`). CI covers the workflow's syntax (actionlint), but `release-please` runs only on a push to `main`, so the token step, the variable and the secret and the release PR were never exercised before the merge. The Release run 50435624689 (the merge of #1428) failed with `Bad credentials` and opened no release PR. Plan: `docs/plans/_archived/20261220-release-please-app-token/plan.md`.

Files: `.github/workflows/release.yml`, `docs/agents/app.md`.

#### TODO

- [ ] On any platform, after the user has created the App, installed it on `minodisk/handpic` only (Contents and Pull requests, Read and write) and registered the variable `RELEASE_APP_CLIENT_ID` and the secret `RELEASE_APP_PRIVATE_KEY`, and the change is merged: `gh run list --workflow release.yml`, then `gh run view <run ID>` on the merge's run. Expected: the `release-please` job succeeds, and `gh pr list --head release-please--branches--main --state open` shows a PR whose changelog lists #1428. If the job fails naming the `workflows` permission, the user adds `Workflows: Read and write` to the App and the job is re-run (record it in `docs/agents/app.md`). Not runnable here: needs the user's App, variable and secret and the merge first.
- [ ] Ask the user whether to delete the unused `RELEASE_PLEASE_TOKEN` secret once the run above has passed.

### CI: drop the actionlint ignores for `actions/create-github-app-token@v3` once actionlint knows v3 (release-please-app-token)

#### Background

The `release-please-app-token` feature mints the release-please token with `actions/create-github-app-token@v3` and its `client-id` input. actionlint 1.7.12, the newest release and the one `mise.toml` pins, bundles the action's metadata from before v3: it reports `client-id` as undefined and `app-id` as required, though v3's `action.yml` defines `client-id` and deprecates `app-id`. `.github/actionlint.yaml` therefore ignores exactly those two messages for `release.yml`. Plan: `docs/plans/_archived/20261220-release-please-app-token/plan.md`.

Files: `.github/actionlint.yaml`, `.github/workflows/release.yml`, `mise.toml`.

#### TODO

- [ ] Once an actionlint release bundles `actions/create-github-app-token@v3`'s inputs, bump the `mise.toml` pin, remove the two `ignore` entries of `.github/actionlint.yaml` (and the file, if it is left empty), and check that `mise run ci:local` still passes on `release.yml`.

### Release: check that the regenerated release PR bumps only Handpic's crates in the lockfiles

#### Background

The `release-lockfile-jsonpath` feature changed `release-please-config.json` so release-please selects the lockfile entries it bumps by crate name (`@.name.value`) instead of by a missing `source`. This stops it rewriting the vendored `gpui-pre-windows` in `crates/app/Cargo.lock`, which made release PR #1411's `app (ubuntu-latest)` check fail with `--locked`. The plan's measurement with release-please 17.11.2 is the only evidence so far: nothing in CI runs release-please against the config, and the version `googleapis/release-please-action@v4` bundles was not measured. Only the regenerated release PR can confirm it. If it bumps no handpic entry in a lockfile, the path matched nothing there. Plan: `docs/plans/_archived/20261203-release-lockfile-jsonpath/plan.md`.

Files: `release-please-config.json`, `Cargo.lock`, `crates/app/Cargo.lock`.

#### TODO

- [ ] On any platform, once the fix is merged and release-please has regenerated the release PR (#1411, or its successor), run `gh pr diff <PR>` and `gh pr checks <PR>`. Expected: the `crates/app/Cargo.lock` diff changes only `handpic-app`, `handpic-core` and `handpic-engine` (`gpui-pre-windows` stays at 0.3.12), the root `Cargo.lock` diff changes only `handpic-cli`, `handpic-core` and `handpic-engine`, and `app (ubuntu-latest)` passes. Not runnable here: needs the merged fix and release-please's rerun on `main` first.

### Core: the time of pass 3 at the new default (group threshold 2) and at the 0.6 floor is unmeasured (core-analysis-closeouts)

#### Background

`core-analysis-closeouts` Step 4 lowered `group::DEFAULT` from 5 to 2, so pass 3 (`checking faces`) now runs on every frame at gate count 2 or more. On the 300-file `D:\photos\2026\2026-11-07` slice that is 252 frames instead of 37. On `D:\photos\2026\2026-02-01` it is 37 instead of 3. No timing was taken, because the host was shared and the rules forbid generated load. The cost of the 0.6 floor for the no-AF path (`candidates-floor`) is likewise unmeasured on an idle host. Needs a run on an idle host with the user's go-ahead. Plan: `docs/plans/_archived/20261128-core-analysis-closeouts/plan.md`. Files: `crates/app/src/group.rs` (`DEFAULT`), `docs/humans/performance.md`.

#### TODO

- [ ] On an idle host, with the user's go-ahead, time pass 3 over the two slices above at the default 2 and record the per-frame cost in `docs/humans/performance.md`. If it is too long, consider raising `DEFAULT` or folding the all-faces check into pass 2's decode.

### Core: tuning ideas for pass 3's candidates from core-analysis-closeouts

#### Background

Step 3 put AF frames' candidates back at 0.8, which dropped 6 non-faces and the undecidable one but also 6 real faces. Step 4's `nonmain-eyes.md` (agent labels) found 12 of 40 non-judged closed readings undecidable. Details are in `docs/plans/_archived/20261128-core-analysis-closeouts/measurement.md` and `nonmain-eyes.md`. Dump patches: `candidates-dump.patch` and `nonmain-eyes-dump.patch` in that folder. Files: `crates/core/src/allfaces.rs` (`candidate_floor`, `candidates`, `measured`, `counts`), `crates/core/src/scan.rs` (`other_faces`, `extract_face_counts_unless`), `crates/core/src/eyes.rs` (`EYES_CLOSED_EAR`).

#### TODO

- [ ] A mesh presence floor of about 10 on the AF path's 0.6 to 0.8 candidates would have kept 4 of the 6 real faces (presence logits 20.1 to 24.3) and dropped every non-face (-6.7 to 6.7). It is fitted on 13 faces of one folder: needs a second AF folder before adoption and an `ALLFACES_VERSION` bump to 4.
- [ ] Closed readings of blurred 60 to 120 px non-judged faces are undecidable as often as they are right (10 of the 12 undecidable were 60 to 80 px; all 5 undecidable frames at gate 2 to 4 owe their mark to one). A floor on a candidate's closed reading (its full-size eye sharpness or a larger size) might drop them. Needs the user's review of the closed labels first, and an `ALLFACES_VERSION` bump.
- [ ] Large faces with shut eyes read open just over `EYES_CLOSED_EAR` (two of three sampled: 178 and 204 px, EAR 0.152 and 0.141 against the 0.137 cut). Three faces are not enough to move the cut. Look again when the closed-eyes cut is next re-checked.

### Core: the review of the non-judged faces' closed labels is still open (core-analysis-closeouts)

#### Background

`core-analysis-closeouts` Step 4 measured the accuracy of pass 3's readings on faces that are not the judged face. CI and the tests cover the default change. The 26 faces read closed and labeled closed, and the 3 labeled closed among the sampled open readings, are the agent's labels. The user's review of them is still open. Plan: `docs/plans/_archived/20261128-core-analysis-closeouts/plan.md`. Files: `docs/plans/_archived/20261128-core-analysis-closeouts/nonmain-eyes.md`, `crates/core/src/eyes.rs`.

#### TODO

- [ ] Open the sheets `D:\Photos\tests\2026-11-30-nonmain-eyes\sheets\s000.png` to `s034.png` (four blind crops each, numbered) and compare each with its row in `nonmain-eyes.md`'s table (the `Crop` column); `key.tsv` beside them maps the numbers to files. Note any closed label to change. If labels change, re-count the per-frame table (`analyze.py` there) and update `nonmain-eyes.md`. Not runnable here: needs the user's by-eye judgment.

### App: real-device check of the periodic update check on a release build (periodic-update-check)

#### Background

The `periodic-update-check` feature makes a release build that is not under `--auto` ask the one scheduling rule (`update::auto_checks`) every `CHECK_TICK` (about a minute) while the window stays open, so a long-running window is offered a new release about hourly. Unit tests cover the rule (`update::auto_checks`: debug build, `--auto`, the hourly interval by `updateCheckedAt`, the phase gate `Updates::rests`) and `mise run ci:local` passes. The timer loop in `main.rs` on a real release build was never run: debug builds and every UI test on `TestAppContext` start no timer. Plan: `docs/plans/_archived/20261130-periodic-update-check/plan.md`.

Files: `crates/app/src/main.rs`, `crates/app/src/update.rs`.

#### TODO

- [ ] On any platform (Windows, macOS or Linux), start a release build (a `Package` workflow run's artifact) with `--settings` on a store whose `updateCheckedAt` is about 59 minutes old, and watch `Handpic.log`. Expect no `update: checking` line at launch, then one within about two minutes (two `CHECK_TICK`s), and `updateCheckedAt` updated in the store. Not runnable here: no release build is built on this host.

### CLI: scale focusbox's default frame for a point with no frame to the grid

#### Background

`handpic-cli focusbox` (`crates/cli/src/main.rs`, `focusbox`) draws a point that has no frame at a fixed 219x219 box in the point's own units. On the ORF AF grid (640x480, 200x200 on one E-P3 file) that is a third of the frame or more, so the check images from the camera-sample-closeouts Step 7 were large and only the box's center was usable. The archived plan is `docs/plans/_archived/20261129-camera-sample-closeouts/plan.md`.

Files: `crates/cli/src/main.rs`.

#### TODO

- [ ] Scale the default frame of `focusbox` to the point's grid (for example a fraction of the grid's width) so a point with no frame draws a small box on any grid

### App: real-device Ctrl+C and window check of the app:watch task

#### Background

The `app:watch` mise task (the native-watch feature) runs the debug GPUI app under watchexec and rebuilds and restarts it on a `.rs`, `.toml` or `.json` change under `crates/app`, `crates/core` and `crates/engine`. It was checked by hand on Windows (Git Bash), but only from a non-interactive shell under `timeout`. That run covered the watchexec install, the launch, the restart on a source touch, no `os error 5` on the relink, no restart from the build's own output, and a folder argument holding spaces passed on every restart. The agent could see only processes and the app's log. Two things were never exercised: pressing Ctrl+C in a real terminal, and the window itself. A forced `taskkill /F` of `watchexec.exe` leaves `cargo` and the app running, because the job object is not kill-on-close. Ctrl+C is a different path (the console's ctrl event), so it needs a real terminal. Plan: `docs/plans/_archived/20261115-native-watch/plan.md`.

Files: `mise.toml` (`[tasks."app:watch"]`)

#### TODO

- [ ] On Windows (Git Bash), run `mise run app:watch` in a terminal and wait for the app's window. Press Ctrl+C in that terminal. Expect watchexec, `cargo` and `handpic.exe` all to exit (none left in Task Manager) and the prompt to return.
- [ ] On Windows (Git Bash), run `mise run app:watch`, save a `.rs` file under `crates/app/src`, and confirm the window reappears and repaints after the restart (the earlier check saw only the process and its log).

### Core: real-device check of the `.dop` flag on a PhotoLab virtual copy

`sidecar-and-keymap-decisions` Step 1 made `dop::read_flag` read a pick on any `Items` entry and `dop::write_rating` write `ShouldProcess` to every item, stamping every item's `ModificationDate`. The tests build a two-item `.dop` from a one-item fixture; no real virtual-copy sidecar was tried, and whether PhotoLab honours the per-item `ModificationDate` is unverified. The step's checkbox was ticked on the automated criteria. Plan: `docs/plans/_archived/20261123-sidecar-and-keymap-decisions/plan.md`. Files: `crates/core/src/dop.rs`, `docs/agents/photolab.md`.

#### TODO

- [ ] Pending manual check, with PhotoLab: give a frame a virtual copy in PhotoLab, close PhotoLab, change the frame's flag in Handpic (with `.dop` sidecars on), reopen the folder in PhotoLab and confirm it shows the new flag on both the master and the virtual copy. If it does not, file the per-item `ModificationDate` rule as the suspect.

### App: real-device checks of the four display fixes (todo-four-display-fixes)

#### Background

`todo-four-display-fixes` made a strip cell whose thumbnail encode panics read the panic's own message (libjpeg's) with no path, showed `The 1:1 view of this file could not be shown.` over the 1:1 canvas when the current file's crop read fails, reworded the `Rewrite Sidecars from Index…` dialog's third row to `N files with no judgment on record (skipped)`, and drew the strip no taller than leaves the preview `stripheight::PREVIEW_MIN` in a shorter window, the user's height kept. Unit tests cover each rule; nobody has seen them in the running app. The step's checkbox was ticked on the automated criteria only. Existing error rows keep the old text until Clear Cache or a change of the file (`EXTRACTOR_VERSION` was not bumped), so start from a fresh `--index`. Plan: `docs/plans/_archived/20261123-todo-four-display-fixes/plan.md`. Files: `crates/core/src/scan.rs`, `crates/app/src/zoom.rs`, `crates/app/src/empty.rs`, `crates/app/src/sidecars.rs`, `crates/app/src/stripheight.rs`, `crates/app/src/main.rs`.

Run each check with `--settings <fresh test store>`, `--index <fresh test index>` and `--log <test file>`, never the real store.

#### TODO

- [ ] On Windows, open a folder holding `NIKON_D70_Nikon.nef` and `CGO3P_YUN00007.dng` (malformed embedded JPEGs). Expect each strip cell and its hover text to read the libjpeg reason (`libjpeg fatal error: Not a JPEG file: starts with ...`) with no `panic` wording and no path.
- [ ] On Windows, press `z` on those files. Expect `The 1:1 view of this file could not be shown.` centered over the canvas; paging to a good file shows its crop and no message, and `z` off shows the fit view's own state.
- [ ] On Windows, drag the strip to `MAX`, then drag the window's bottom edge up. Expect the preview canvas to stay at 240 px or more; dragging the edge back down gives the strip its height back, and after a relaunch the stored height is still `MAX`.
- [ ] On Windows, run `Rewrite Sidecars from Index…` in a folder with scanned but never-judged files that have no sidecar. Expect the third row to read `N files skipped (no judgment on record, or a sidecar larger than 4 MiB)` (reworded by `sidecar-and-keymap-decisions` Step 2).

### App: measure shared_height against the strip wrapper's bounds on Linux (client-side decorations) and macOS

#### Background

`todo-four-display-fixes` draws the strip no taller than leaves the preview `stripheight::PREVIEW_MIN`, using `shared_height` in `crates/app/src/main.rs` (the viewport height less the client-side frame's top and bottom padding, `TITLE_BAR_HEIGHT` and `STATUS_ROW_HEIGHT`). The step's measurement ran only on GPUI's test platform on Windows (`bounds=936 computed=936` on every frame, through a temporary `canvas` in the wrapper `div` the `StripDrag` listener sits on). Nobody has run it on a real Linux window with client-side decorations, where `window_paddings` is non-zero, or on macOS. A mismatch would leave the preview a few px off `PREVIEW_MIN` in a short window. Plan: `docs/plans/_archived/20261123-todo-four-display-fixes/plan.md`. Files: `crates/app/src/main.rs` (`shared_height`), `docs/agents/app.md` (the strip-height section's "unmeasured" sentence).

#### TODO

- [ ] On Linux with client-side decorations, print the `StripDrag` wrapper's bounds height next to `shared_height(window)` (a temporary `canvas`, as in the Windows measurement). Expect the two equal on every frame, or correct `shared_height`.
- [ ] On macOS, do the same measurement and expect the same result.
- [ ] Replace the "unmeasured" sentence in `docs/agents/app.md`'s strip-height section with the result.

### App: the macOS / Linux manual checks for Move to Trash are still open

The strip's `Move to Trash…` moves files through the engine's mover and records `trash::Runs` runs, and that mover has never been run by a human on macOS or Linux (the app checks in `### App: real-device checks of the folder tree, the strip's selection and right-click menu, and Move to Trash undo / redo` are Windows only). On macOS the mover is `trash::trash_file` (`crates/engine/src/trash.rs`, `undo-trash-rejected` #547), which calls `NSFileManager.trashItemAtURL` directly rather than the `trash` crate's `DeleteMethod::NsFileManager`; one point is specifically unverified: whether the Trash's "Put Back" entry is actually created, since the `trash` crate documents that on some macOS systems files moved through `NSFileManager` get no "Put Back" entry (trash-rs#14); dragging them out of the Trash still restores them. Seen on macOS on 2026-11-26 (results in `docs/plans/_archived/20261126-macos-device-checks-mcp/results.md`): through MCP `trash_photos` with `mcpAllowDestructive` on, the preview read `Move 1 file to the Trash?` / `Move to Trash`. A confirmed run moved the RAW, its `.xmp` and its `.ARW.dop` to `~/.Trash` and the strip showed the neighbouring file. `undo` restored all three with the reject flag and the 2 stars kept in the index and both sidecars. With a file of the same name placed at the original location, the undo reported `already exists at the original location`, left the two sidecars in the Trash and did not touch the placed file. The right-click path, the dialog's `Cancel` and Finder's "Put Back" were not run. Files: `crates/engine/src/trash.rs`, `crates/app/src/trash.rs`, `crates/app/src/main.rs`. Sources: `docs/plans/_archived/20260928-undo-trash-rejected/learnings.md` Step 2 (#547) and `docs/plans/_archived/20261113-gpui-tree-trash/plan.md`.

#### TODO

- [ ] On macOS, right-click a strip cell and pick `Move to Trash…`: the dialog opens with `Move to Trash` / `Cancel`; Cancel leaves the folder untouched; after a confirmed move, a "Put Back" from the Trash restores the file with its judgment, and if no "Put Back" entry exists, dragging it out does. (On 2026-11-26 the dialog's text, the move of the RAW with its `.xmp` and `.ARW.dop` and the neighbour shown were seen through MCP `trash_photos`, with no dialog and no right-click.)
- [ ] Verify the whole flow on Linux: the dialog asks `Move 1 file to the Trash?`, Cancel leaves the folder untouched, confirming moves the RAW plus its `.xmp` and `.ARW.dop` to the Trash and the strip shows the neighbouring file, and a restore from the Trash brings the file back with its judgment (the `trash` crate's freedesktop backend has never been run here).

### Core: face/eye-aware focus check for culling

Face/eye-aware detection and scoring (`crates/core/src/faces.rs`, `crates/core/src/sharpness.rs`) now runs at scan time: sharpness is scored on the Sony eye-AF frame, else on the AF point, else on the eyes of a detected face when there is no trusted AF point, else on the sharpest tile; an AF point off the face no longer scores a bystander's eyes (see `docs/plans/_archived/20260922-face-aware-sharpness/` and `docs/plans/_archived/20260924-face-catch-state/`). Without a trusted AF point the whole-preview search now runs at a 640x448 input on a DCT-scaled decode, which raised small-face recall at about 1.7x the earlier per-file cost; closed eyes were found to need a second model (see `docs/plans/_archived/20261005-face-detection-recall-cost/`), which now judges the shown file's eyes on demand, outside the scan, for the meta pane's `Eyes` row (see `docs/plans/_archived/20261007-closed-eyes-detection/`). What remains:

#### TODO

- [ ] Measure the good-photo mark's precision on labels. Decision B rests
      on the user's stars and the mark rate; no labeled set was made. Done
      when 100-150 faced AF frames drawn stratified around the cuts and at
      random are labeled blind (`ok`, `miss` with `blur` / `focus` /
      `closed`, `turned`, `unsure`; the agent first, the user's review
      final) and the precision and coverage of the mark at its cuts are
      written with a Wilson interval, with `full_eye_sharp >= SOFT_BELOW`
      alone as the baseline (the procedure is in `docs/plans/_archived/20261008-burst-keep-score/plan.md` Step 5). Files: the plan
      folder of that work, `crates/engine/src/index.rs` if the cuts move.
- [ ] Re-check the good-photo cuts after the closed-eyes and head-pose label
      reviews (the items in the sections below). If the user's review
      moves `EYES_CLOSED_EAR` in `crates/core/src/eyes.rs` or changes the
      pose labels' frontal / oblique boundary, re-read `GOOD_EYE_EAR` (and
      `EYES_WIDE_OPEN_EAR` in `crates/app/src/meta.rs`, which anchors the
      openness against the core's `EYES_CLOSED_EAR`) and `GOOD_MAX_YAW` on
      the rated frames of `D:\photos\samples\ARW\good-mark-2026-10-09\`.
      Files: `crates/engine/src/index.rs`, `crates/app/src/meta.rs`,
      `crates/core/src/eyes.rs`.
- [ ] Review the mesh misfit labels: open the sheets
      `D:\Photos\tests\2026-10-09-mesh-roll\sheets\s00.png` to `s15.png`
      and compare each tile to its row of
      `docs/plans/_archived/20261010-mesh-roll/misfit-truth.md` (`before` / `after`
      `on` or `off` with its kind, and `yunet ok` / `yunet off`). The
      Decision's shares rest on the agent's labels; if labels change,
      re-run `compare.py` in that plan folder and update `compare.md` and
      the Decision if a number moves.
- [ ] AF on a person in the background gives a sharp face and a false Good:
      the measure says the eyes of the face nearest the AF point are sharp,
      not that it is the subject. Files: `crates/core/src/candidate.rs`.
- [ ] Back-of-head and upturned faces find no face in the crop, so their
      Face focus state is Neutral (white), even when the camera tracked
      them. Files: `crates/core/src/candidate.rs`, `crates/core/src/faces.rs`.

Related: `crates/core/src/sharpness.rs`, `crates/core/src/faces.rs`, `crates/core/src/arw.rs`, `crates/engine/src/index.rs`, `crates/app/src/burst.rs`.

---

### Core: the review of the closed-eyes labels is still open

`closed-eyes-detection` (`docs/plans/_archived/20261007-closed-eyes-detection/plan.md`) set the closed-eyes threshold (0.137) and measured its AUCs on a truth set the agent labeled. The user's review of its `closed` faces is still open. Files: `crates/core/src/eyes.rs`, `docs/plans/_archived/20261007-closed-eyes-detection/eyes-truth.md`.

#### TODO

- [ ] Review the faces labeled closed: for each file in the "Faces with a closed eye" list of `docs/plans/_archived/20261007-closed-eyes-detection/eyes-truth.md`, open its tile `D:\Photos\tests\2026-10-07-closed-eyes\tiles\<stem>.png` (or the crops under `arw\` / `dng\`) and confirm that the eye marked `c` shows no iris; note any that are open. If labels change, re-run `handpic-cli eyes` on `labeled-paths.txt` and `scratch\auc.py` there, and re-fit the threshold and the slope in `crates/core/src/eyes.rs` if the best F1 moves.

### Core: the review of the head-pose labels is still open

`head-pose` (`docs/plans/_archived/20261007-head-pose/plan.md`) measured the angles against 190 labels (159 readable) that the agent made from the face crops: yaw class and direction, pitch, roll, or `x`. The user's review is pending, and the plan's Decision rests on these labels. Step 2 was ticked on the automated criteria (the labels exist, the measurement and Decision are written, `mise run ci` passes).

Files: `docs/plans/_archived/20261007-head-pose/pose-truth.md`, `docs/plans/_archived/20261007-head-pose/pose-results.md`.

#### TODO

- [ ] On Windows, open the sheets `D:\Photos\tests\2026-10-07-head-pose\sheets\s00.png` to `s16.png` (4 tiles across, row by row in the `#` order of the `pose-truth.md` table; crops in `crops\`) and compare each tile to its row. Note any label to change. If labels change, re-run `aggregate.py` (in `D:\Photos\tests\2026-10-07-head-pose\`) and update `pose-results.md` and the plan's Decision if a number moves.

### Agents: confirm `pr-runner` waits for a review-round child's hand-back on a real `/pr` run

#### Background

The `long-wait-timeouts` fix is confirmed on 240 `pr-runner` and 225 `merger`
transcripts: every `wait-pr-actionable.sh` / `wait-post-merge-runs.sh` call
passed `timeout: 600000`, and the runs the harness still moved to the
background were `TaskStop`ped and re-run in the foreground. What remained was
`pr-runner` polling (`wait-pr-actionable.sh`, `sleep`, `until` / `while`,
`git ls-remote`, `gh pr view`) while a child it had dispatched was still
running. The `pr-runner-child-handback` plan added a rule to
`.claude/agents/pr-runner.md` that the runner ends its turn after an `Agent`
dispatch and waits for the child's hand-back.

An audit of the `pr-runner` transcripts from 2026-11-13 to 2026-11-27 found
158 runs with 207 dispatches (`pr-check-fixer` 84, `pr-conflict-resolver`
123), every one of which ended the turn and waited for the hand-back with no
polling in between. `pr-review-planner` and `pr-review-addresser` were never
dispatched, so the review-round path is still unexercised. Plan:
`docs/plans/_archived/20261128-agent-rules-from-transcript-audit/plan.md`

#### TODO

- [ ] On the next real `/pr` run that reaches a review round, read the
      `pr-runner` subagent transcript (the subagent `.jsonl` files under the
      Claude Code project directory for that session) and confirm that after
      each `pr-review-planner` / `pr-review-addresser` dispatch the runner
      ended its turn, the next event is the "[Subagent hand-back]" message,
      and there is no `wait-pr-actionable.sh`, `sleep`, `until` / `while`,
      `git ls-remote` / `git fetch` or `gh pr view` call in between. If not
      clean, adjust `.claude/agents/pr-runner.md`.

### Engine: PhotoLab Uuid lookup on macOS: real-device checks and external volumes

`crates/engine/src/photolab.rs` looks up the registered Uuids on macOS too
(`docs/plans/_archived/20261005-photolab-uuids-macos/plan.md`), verified by
hand on macOS (PhotoLab 10, 2026-10-05; see `docs/agents/photolab.md`). Paths
under `/Volumes` get no lookup yet, so a fresh `.dop` there still gets random
Uuids and may become a virtual copy.

#### TODO

- [ ] Real-device check: give a source a virtual copy in PhotoLab and confirm
      the master is the lowest `ZDOPINPUTITEM.Z_PK`.
- [ ] External volumes: open a folder on `/Volumes/X` in PhotoLab, find how it
      records the volume (`ZTYPE`, `ZNAME`, `ZUNIQUEID` in `ZDOPFOLDER`), then
      extend `folder_names` / `query`'s macOS mapping in
      `crates/engine/src/photolab.rs`.

### Engine: PhotoLab after a file or folder rename

From Step 3's check of the PhotoLab Uuid lookup (`crates/engine/src/photolab.rs`
queries `Sources` by `FolderId` and `Name`; `crates/core/src/dop.rs` writes
the RAW's `Name` into the `.dop`). The Tauri app's `rename_file` moved the
`.dop` unchanged (the app has no file rename yet, `not_in_app`),
so its inner `Name` still named the old file and PhotoLab's database still
held the old name. A folder rename (`crates/engine/src/rename.rs`) leaves
PhotoLab's database holding the old folder.

#### TODO

- [ ] Find out (checked with PhotoLab) whether PhotoLab re-matches a renamed
      RAW with its moved `.dop` or imports it as a new image / virtual copy,
      and either patch the `.dop`'s `Name` on rename or document what to
      expect.

### Core: re-measure the import copy pipeline against Explorer on a fast destination
#### Background

The import-from-card feature's `riffle-cli copybench` measured the copy pipeline (8 MiB x 4 buffers, per-file `sync_all`) only against `D:` (a Crucial BX500, DRAM-less, 96 % full). That drive capped every method at 8-22 MB/s, including `robocopy`, while the card read alone ran at 135 MB/s. The numbers cannot tell the methods apart, and Explorer itself was never timed. `FILE_FLAG_SEQUENTIAL_SCAN` and dropping `sync_all` showed no gain on that drive. Plan: docs/plans/_archived/20261106-import-from-card/plan.md.

A later import from the card to the BX500 ran at about 124 MB/s with the card about 70 % busy and the SSD about 50 % busy, so the pipeline stalled instead of saturating either disk. `import-copy-buffers` raised the default buffer count from 4 to 16 (8 MiB x 16) so the reader keeps reading through the writer's per-file `sync_all`; the gain is unproven, and the card's bus caps it at roughly 10 %. Plan: `docs/plans/_archived/20261129-import-copy-buffers/plan.md`.

Neither measurement below can be run by an agent: it needs the user's card and USB reader, and `CLAUDE.md` forbids load tests on the shared host.

Files: `crates/core/src/copy.rs`, `crates/cli/src/main.rs`, `docs/humans/performance.md`.

#### TODO

- [ ] Copy the same fresh, never-read files from the card into a destination on a faster or emptier drive (the NVMe `C:`) by `handpic-cli copybench <card-dir> <dst-dir>` and by an Explorer copy, with idle time between runs, and record the MB/s. Done when the table in `docs/humans/performance.md` has the Explorer row and the 8 MiB x 16 defaults and the per-file `sync_all` are confirmed or changed.
- [ ] Compare 4 and 16 buffers on Windows 11, from the USB card reader to the BX500, with a release build of `handpic-cli` from the merged main. Old count: `cargo run --release -p handpic-cli -- copybench <card-dir> <dst-dir> 8 4`; new default: `cargo run --release -p handpic-cli -- copybench <card-dir> <dst-dir>` (its line starts `chunk 8 MiB, 16 buffers:`) or `... 8 16`. Give each run an empty `<dst-dir>` (an existing destination fails as `exists:`) and files not read since the card went in (another folder of the card per run, or the card taken out and put back), or the OS cache answers. Alternate 4, 16, 4, 16 with idle time between runs, since runs on this SSD fell from run to run whatever the method, and watch the card's and the SSD's busy time. Done when the MB/s of both counts are in `docs/humans/performance.md` and `docs/humans/performance.ja.md` and the default of 16 is kept or changed back. Not runnable here: needs the user's physical card and reader, and a load run that `CLAUDE.md` forbids on the shared host.


### Core: the cold-disk cost of pass 2's full-size eye read is unmeasured

#### Background

`full-size-eye-check` Step 3 measured pass 2 on `D:\Photos\2026\2026-11-07` (3638 ARW) with a warm file cache: a measured frame cost about 51 ms more (mean and median), and the whole `riffle-cli features` run went from 80 s to 98 s. The cost of the second read on a cold disk is unmeasured, and the plan's "Cost" trade-off names it as the case to watch. Plan: `docs/plans/_archived/20261108-full-size-eye-check/plan.md`. Files: `crates/core/src/scan.rs` (`full_eye_sharp`).

#### TODO

- [ ] Time `handpic-cli features` (or a pass 2 in the app) on a freshly mounted card or after a reboot, with the same 8 threads and release build as Step 3, and compare it with the warm figures. If the second read is a noticeable share of the cost, consider reusing the first read's bytes.

### App: measure the scan pause in `load` on the SATA SSD with presses on files pass 1 has not read yet

`gpui-strip-index` Step 5's during-scan run stepped to the next file, which the hot list had already made the scan read (a cache hit of about 1 ms), so `ReadSlots::pause` around `read_preview` showed no effect at p50 / p95. Tauri's figure (14-16 ms read wait at cap 2 with the pause) is for a read of an unscanned file on the SATA SSD. On 2026-11-23 the comparison was made on the NVMe drive instead: release builds at cap 2, pause on against off, MCP `show_photo` jumps to files pass 1 had not read, cold copies of 1800 ARW, and the pause made no measurable difference (8.8-9.6 against 9.3 ms p50 at about 10 % CPU load; `docs/agents/app.md`, "A preview holds the scan's pause until its image is painted"). The SATA runs could not be taken: another process was reading `D:` at 250 to 480 MB/s throughout (`docs/plans/_archived/20261123-todo-measurements/learnings.md`, with the driver and the pause-off patch). Plan: `docs/plans/_archived/20261110-gpui-strip-index/plan.md`. Files: `crates/app/src/main.rs` (`load`), `docs/agents/app.md`. Seen on Windows 11 on 2026-11-28 (results in `docs/plans/_archived/20261129-windows-device-checks-fixes/results.md`): not run: `D:` was idle, but other sessions kept the CPU 16 to 54 % busy throughout, and the method needs a settled host (the 2026-11-23 runs gated on 15 % or less).

#### TODO

- [ ] On the SATA SSD (`D:`), with nothing else reading it, repeat the 2026-11-23 method: equal cold copies (`robocopy /J`, one per run, under `D:\Photos\tests\`), a settled disk, pause on against off alternated, at least two runs each, and record `read` p50 / p95 next to Tauri's in `docs/agents/app.md`, saying whether the pause shortens the read there. (Not run on 2026-11-28: the CPU was 16 to 54 % busy from other sessions.)

### App: `present` p95 rose from about 0.2 ms to 0.55-0.85 ms on ARW with the strip

In `gpui-strip-index` Step 5's A/B (`results.md`), `present`'s p95 on the ARW compare folder rose with the strip while RAF was unchanged. It is not gated and stays under 1 ms. Plan: `docs/plans/_archived/20261110-gpui-strip-index/plan.md`. Files: `crates/app/src/main.rs` (`paint_strip`). Seen on Windows 11 on 2026-11-28 (results in `docs/plans/_archived/20261129-windows-device-checks-fixes/results.md`): three release `--auto 60` runs on the ARW compare folder gave `present` p50 / p95 / max of 0.60 / 1.18 / 1.55, 0.70 / 2.03 / 2.36 and 0.77 / 1.60 / 2.06 ms with the host 21, 39 and 54 % busy from other sessions: over 1 ms, but not the quiet-host same-session A/B the box asks for, so inconclusive.

#### TODO

- [ ] When a later strip change (marks, badges) lands, re-run the same-session A/B and check that `present` p95 has not grown past 1 ms; if it has, look at `paint_strip` first. (Inconclusive on 2026-11-28: 1.18 / 2.03 / 1.60 ms p95 on a 21-54 % busy host; run it on a quiet host.)

### App: by-eye checks of the scaled fit-view decode (fit-preview-downscale)

#### Background

`fit-preview-downscale` made the fit view decode the preview JPEG at the smallest `n/8` DCT scale that covers the preview canvas in device pixels (Step 2, `crates/app/src/fitscale.rs`), re-reading the current file after a debounce when the canvas grows (`refit`, `refitted`, `fit_settled` in `crates/app/src/main.rs`). Steps 2 and 3 were ticked on their automated criteria (unit tests, `--auto` runs, the Step 3 latency A/B, which checked the `page` lines' `decoded=` sizes). Nobody has looked at the window: the image quality at each scale, the sharpening after a resize, and the overlays and the 1:1 view over the smaller image are unverified. Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-mcp/results.md`): on the RAF compare folder, a debug build, through MCP `set_overlays` and `screenshot`: the grayscale latch the `g` key's hold shares drew the photo gray in the fit view and in the 1:1 crop with the strip thumbnails and the peaking overlay in color; the peaking layer showed in the fit view and at 1:1, and after `set_panes` hid both sides and the strip (the canvas growing from about 1150x765 to 1400x935 logical px) it was redrawn at the new size, its lines thin and on the edges. The boxes below were not run: they compare against a build from before `d3794643` or need captures during a resize. Plan: `docs/plans/_archived/20261121-fit-preview-downscale/plan.md`. Files: `crates/app/src/main.rs`, `crates/app/src/fitscale.rs`, `crates/app/src/peaking.rs`, `crates/app/src/zoom.rs`.

#### TODO

- [ ] On Windows, a release build on `D:\Photos\tests\20261108-gpui-compare\RAF` with prefetch on, run from a terminal so the `page` lines show. Page through it, resizing the window so the `page` line's `decoded=` shows 3/8, 4/8 and 6/8 of `px=`. Expect no visible softness or aliasing against a `main` build from before `d3794643` at the same window size.
- [ ] Same folder: press `z`. Expect the placeholder at the same place and size as before `d3794643` (softer), then the crop; page while zoomed and expect each page's placeholder then crop.
- [ ] Same folder: `f`. Expect the face boxes, the landmark dots and the AF mark where a build from before `d3794643` puts them.
- [ ] Same folder: enlarge the window, hide the side panes (`toggleSides`) and drag the strip down. Expect the image soft for at most about 150 ms plus a decode, then sharp, with no flash, no meta pane flicker and the `f` marks kept.

### App: real-device checks of the strip's sort order, the filter and the filter / sort menus

`gpui-filter-sort` added the strip's sort order, the filter (flags, stars, labels, orientation, `Face focus`, `Eyes`, `Output`) and the status row's `Sort ▾` / `Filter ▾` menus to the GPUI app (`crates/app`). CI, the unit tests (`sort.rs`, `filter.rs`, `menu.rs`) and debug `--auto` runs covered the page order and the log lines headlessly. Clicks and key presses cannot be driven by `--auto`, so nobody has watched the strip's drawing, pressed a judgment key under a sort or a filter, or clicked a menu. On Windows 11 on 2026-11-22 the sort order, the filter through the judgment keys and undo, `Face focus` and `Eyes`, both menus and the `Output` section were exercised on a debug build with synthetic input (results in `docs/plans/_archived/20261122-windows-device-checks-4/learnings.md`). On 2026-11-23 the MCP companion (a `--features screenshot` debug build, `get_view` and `screenshot`) covered the `Face focus` box, a pick then `Picked`, and `Sort ▾` rating on a folder longer than the strip (results in `docs/agents/app.md` and `docs/plans/_archived/20261123-todo-measurements/learnings.md`); what is left open is in the boxes below, the parts that need a real mouse or keyboard. The good set of `faces` is now `ILCE-1M2_sony_a1_ii_03` and `_DSC1758` (`DSC00405` is no longer Good; the rule changed after the check was written), the mark is the green `scan-face` icon rather than an `f` mark, and a click on a strip cell that closes the filter menu also selects the cell. Windows only. Plan: `docs/plans/_archived/20261113-gpui-filter-sort/plan.md` (the pending manual checks in `learnings.md` in the same folder). Files: `crates/app/src/main.rs`, `crates/app/src/sort.rs`, `crates/app/src/filter.rs`, `crates/app/src/menu.rs`.

Build in `crates/app` with `PATH="/c/Users/daisu/AppData/Local/bin/NASM:$PATH" mise exec -- cargo build`, then run `target\debug\handpic.exe <folder> --index <fresh path> --settings <fresh .sqlite path> --import-settings <file>`, with a fresh index and settings store per run (the store is seeded from the `--import-settings` JSON only when new); "with `settings-x.json`" below means `--import-settings` that file. The folders and settings files below are copies under `D:\Photos\tests\20261113-filter-sort\`; use only those, and never open a folder under `D:\Photos\` outside `D:\Photos\tests\`. Record what was seen in `docs/agents/app.md`, above all whether a click inside the deferred popover reaches its `on_click` before the strip's `on_mouse_down`.

#### TODO

- [ ] The menus (Steps 3 and 4): open `menu\raw` with `settings-name.json`. If `Filter ▾` can be made to open over a strip cell, a click on an item does not also select the cell under it (in the 2026-11-22 run the menu opened upward over the preview and the meta pane and never overlapped the strip). With the filter menu open, hold `→` on a real keyboard: the pager pages continuously.

### App: real-device check of the Japanese IME in the settings' label name fields

`gpui-settings` gave the GPUI app (`crates/app`) its own settings store (a SQLite file seeded once from the Tauri `settings.json`), persisted the strip's filter and sort order in it, and ported the settings modal: the Culling, Sidecar, Keyboard Shortcuts and Import tabs, opened with Ctrl+, (Meta+, on macOS). CI and the unit tests (`settingsmodal.rs`, `settings.rs`, `textinput.rs`, `filter.rs`, the engine's `store.rs`, `sidecar.rs` `switch_to` and `import.rs` `today_example`) cover the pure models and the store. The store, the settings' shell, the Culling, Sidecar, Keyboard Shortcuts and Import pages, the text fields and the `Lightroom language` `Select` were exercised on Windows 11 on 2026-11-21; only the Japanese IME's composition in a text field was not. Windows only. Plan: `docs/plans/_archived/20261113-gpui-settings/plan.md` (the steps are in `learnings.md` in the same folder). Files: `crates/app/src/main.rs`, `crates/app/src/settings.rs`, `crates/app/src/settingsmodal.rs`, `crates/app/src/settingsview.rs`, `crates/app/src/textinput.rs`, `crates/engine/src/store.rs`, `crates/engine/src/sidecar.rs`, `crates/engine/src/import.rs`.

Build in `crates/app` with `PATH="/c/Users/daisu/AppData/Local/bin/NASM:$PATH" mise exec -- cargo build` first. Work only on copies under `D:\Photos\tests\20261113-settings\` with a fresh `--index` per run and an explicit `--settings <test store>.sqlite` (plus `--import-settings <test json>` where a seed is needed); never the default index or store, never the real Tauri `settings.json`, and never a folder under `D:\Photos\` outside `D:\Photos\tests\`. In every command below, `...\` stands for `D:\Photos\tests\20261113-settings\`, and the run is `target\debug\handpic.exe <folder> --index ...\<index> --settings ...\<store> --log ...\Handpic.log`.

#### TODO

- [ ] On Windows, the Japanese IME in a label name field. Run on a folder of RAW copies with a fresh `--index`, `--settings` and `--log`, format XMP. Ctrl+, → Sidecar; with the Japanese IME on, type a name in the Yellow field: the composition is underlined, the candidate window sits at the field, Enter commits the composition (not the field), a second Enter commits the field.

### App: real-device checks of the folder tree and Move to Trash… left open (gpui-tree-trash)

`gpui-tree-trash` gave the GPUI app (`crates/app`) the left-hand folder tree (roots, expand, RAW count, watchers, the keyboard, a right-click menu with `Expand All` / `Collapse All`), the strip's multi-selection, the strip's right-click menu, `Move to Trash…` / `Delete Permanently…` with the hold during a scan, and Trash undo / redo. CI and the unit tests (`tree.rs`, `treekeys.rs`, `keys.rs`, `context.rs`, `selection.rs`, `strip.rs`, `judgment.rs`, `trash.rs`, `idle.rs`, `history.rs`, `resync.rs`, and the engine's `folders.rs`, `treewatch.rs`, `trash.rs`) cover the pure models. Only the `notify` 8.2.2 collapse / re-expand timing and the `SHParseDisplayName` rejection of the `\\?\` prefix were measured headless. On Windows 11 on 2026-11-22 the tree, its menus and the trash dialog, Explorer, the clipboard, the Recycle Bin and the keyboard focus model were exercised on a debug build with synthetic input (results in `docs/plans/_archived/20261122-windows-device-checks-3/learnings.md`); what is left open is in the boxes below. The run's findings are their own items: the Sort / Filter menus opening with no folder (settled: they do not open, see `docs/agents/app.md`), the Undo's count and reason after the Recycle Bin was emptied by hand (the item below), and the held rename's `Access denied` (under the inline rename item). Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-mcp/results.md`): an `open_folder` (the tree click's `open_from_tree`) at `analyzing 45/400` stopped the first folder's pass 2 and reopening it resumed the 354 files left, and a launch with no folder quit on the window's close; a `trash_photos` confirmed during pass 1 was held with `Move to Trash: waiting for the scan to finish`, the scan was canceled and the file moved, and with another folder opened before the scan ended the run was dropped (`dropped: another folder was opened`), the note cleared and the file stayed; a 3-star file restored by `undo` came back with its `.xmp` and its three stars in the strip, a run made in `a` and undone from `b` left `a` listing the file when reopened, and a `redo` reported `moving to Trash 0 / 1`, then `Moved 1 file to the Trash`. Not run: the dialog (an MCP-confirmed run opens none), the delete's judgment-undo and the Ctrl-click. Seen on Windows 11 on 2026-11-28 (results in `docs/plans/_archived/20261129-windows-device-checks-fixes/results.md`): Ctrl+click added files to the selection (`1 / 300 · 4 selected`) and a Ctrl+click on a middle one dropped it with the focus kept on the current file (Step 5); a left click on another cell, a press on the preview and Escape each closed the strip's menu, the click still paging (Step 6). Windows only. Plan: `docs/plans/_archived/20261113-gpui-tree-trash/plan.md` (the full steps and their expected results are in `learnings.md` in the same folder). Files: `crates/app/src/main.rs`, `crates/app/src/tree.rs`, `crates/app/src/treekeys.rs`, `crates/app/src/context.rs`, `crates/app/src/selection.rs`, `crates/app/src/trash.rs`, `crates/app/src/idle.rs`, `crates/app/src/history.rs`, `crates/engine/src/folders.rs`, `crates/engine/src/treewatch.rs`, `crates/engine/src/trash.rs`.

Build in `crates/app` with `PATH="/c/Users/daisu/AppData/Local/bin/NASM:$PATH" mise exec -- cargo build` first (rename a locked `handpic.exe` aside, never kill it). Work only on copies under `D:\Photos\tests\20261113-gpui-tree-trash\` with a fresh `--index` per run and an explicit `--settings` test file; never the Tauri index or the app's default index. The tree may list and watch the roots and the ancestors of a test folder; open (click the name of, or press Enter on) only folders under `D:\Photos\tests\`. Trash and delete only the copies.

#### TODO

- [ ] On Windows, the rest of the tree's disk following and its right-click menu (Step 3). Under `RUST_LOG=debug`, with `...\tree` collapsed, create `e` in Explorer: no re-list in the log. With a row's menu open, a right press on another row opens that row's menu. Switch to another app and back: no flicker or collapse; a USB drive plugged in meanwhile appears as a new root.
- [ ] On Windows, the rest of the tree's keyboard (Step 4). With the tree holding the keyboard, a click on the preview hands the keys back, and the right-click rules hand the keys back / keep them as in the learnings. After `Expand All` on `b`, a folder created in Explorer under an expanded one still appears.
- [ ] On Windows, the rest of Move to Trash… and Delete Permanently… (Step 7). With the dialog open, clicks on the tree, strip and status menus do nothing. On `...\trash-large` with a fresh `--index`, during pass 1 pick `Move to Trash…` and confirm: the dialog closes at once and `moving to Trash 0 / 1` shows briefly once the held run starts. Judge a file, then `Delete Permanently…` it: the earlier judgment is no longer undoable. (The waiting note, the held run and the drop by a folder open were seen through MCP on 2026-11-27, with no dialog.)

### App: real-device check of the restored window on a second monitor (gpui-session-restore)

#### Background

`gpui-session-restore` made the GPUI app (`crates/app`) reopen the last folder and the window's position, size, display and maximized state on a launch without arguments (`session.rs`, the `lastFolder` and `windowBounds` keys of the settings store, written on open and in the quit handler). Step 1 was ticked on its automated criteria (the `session.rs` unit tests, `mise run ci`, `mise run app:check`) and a hand check on one Windows 11 display at 96 DPI: a moved and resized window, a maximized quit, a minimized quit, bounds off every display, an unknown display UUID, a relaunch without arguments, a renamed remembered folder, and `--auto 1 <other folder>`. A quit with `q`, a snapped window, a taskbar docked left, the paged file and `--auto` were seen on Windows 11 on 2026-11-21 and recorded in `docs/agents/app.md`; a second monitor, especially one with a different scale factor, was not available. macOS and Linux are covered by the CI build and the unit tests only. Run each check with `--settings <fresh test store>`, `--index <test index>` and `--log <test file>`, never the real store. Record the results as `(Measured)` in `docs/agents/app.md` ("A launch restores the last folder and the window") and remove that section's "Not seen yet" bullet. Plan: `docs/plans/_archived/20261114-gpui-session-restore/plan.md`. Files: `crates/app/src/session.rs`, `crates/app/src/main.rs`, `crates/app/src/settings.rs`.

#### TODO

- [ ] On Windows with a second monitor, ideally with a different scale factor, move the window there, quit, relaunch, both windowed and maximized. Expected: the window comes back on that monitor, windowed and maximized respectively.

### App: real-device checks of the status row's StatusBar and progress circle

`native-status-bar` rendered the GPUI app's status row (`crates/app`) through gpui-component's `StatusBar` and replaced the 2 px top-edge progress bar (`gpui-progress-bars`) with a 12 px `ProgressCircle` in the bar's right region, left of `Sort ▾`. CI, the `progress.rs` and `theme.rs` unit tests, a measured preview canvas (1160 x 842 in the default 1600 x 1000 window) and screenshots of the row, a forced-shown circle and a long status text cover the build. The menus, a live scan (the circle's fill and the pass 1 to pass 2 restart), the Move to Trash run and paging cost during a scan were never exercised by hand. On Windows 11 on 2026-11-22 (results in `docs/plans/_archived/20261122-windows-device-checks-4/learnings.md`) the row showed as a bar with a top border and muted small text, and both menus, a tall `Filter ▾` too, opened upward with their right edge on the button's, unclipped, and closed on a press outside; on a cold 600-file folder pass 1 took about 1.1 s, too short to see the circle, which filled from empty through pass 2 (161 s) and went at the end; a 600-file `Move to Trash…` with the right pane hidden showed the run's progress in the circle, which went at the end. When the circle goes, the position text shifts right by about 20 px (settled: the row now always reserves the circle's slot, see `docs/agents/app.md`), and after the folder emptied the status line read `no RAW files in \\?\D:\Photos\tests\20261122-strip\cold` (its own item, after the Import dialog's `Source:` item). On Windows 11 on 2026-11-22 (results in `docs/plans/_archived/20261122-windows-device-checks-7/results.md`) a cold 600-file folder's pass 1 (4.3 s) filled the circle from empty to full, and at pass 2's start it drained to empty within about 240 ms (frames 80 ms apart, consistent with the 180 ms animation) and filled again from empty, which was judged to read as a reset; paging during pass 2 with the circle filling took 12 to 29 ms keypress to pixels (`source=read`) against 5 to 21 ms after the scan (after a first 140 ms page, `source=prefetch`), judged not visibly slower on a debug build (paging during pass 1 was not taken); a 300-file `Move to Trash…` with the strip and the left pane hidden showed the run in the circle, which went at the end, with the canvas's edges unmoved, and the default layout's canvas was 1158 x 767 with the circle shown and gone; in a 563 px window a long error text was cut at its region's edge while the position and the circle kept their place, the error reading clearly in the muted color. On Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-folder-dialogs/results.md`) the canvas was recorded in the three other layouts, 1379 x 767 with the right pane hidden, 1600 x 767 with both side panes hidden and 1158 x 936 with the strip alone hidden, and did not resize when the circle appeared or went in any of them. What is left open is macOS and Linux, below. Plan: `docs/plans/_archived/20261115-native-status-bar/plan.md` (and `docs/plans/_archived/20261114-gpui-progress-bars/plan.md` for the removed bar).

Files: `crates/app/src/main.rs` (`status_row`, `progress_circle`), `crates/app/src/progress.rs`, `crates/app/src/theme.rs`.

#### TODO

- [ ] On macOS and Linux, repeat the menu, scan and Move to Trash checks above when at hand.

### App: real-device checks of the burst bands, badges, burst keys and reject the rest

#### Background

`gpui-bursts` ported the Tauri app's burst grouping to the GPUI app (`crates/app`): `burst.rs` groups the listing (`BURST_GAP_MS` 1000 ms), the strip paints a band behind each burst of two or more cells with a `position/size` badge, `burstPrevious` / `burstNext` / `burstFramePrevious` / `burstFrameNext` move through them, `rejectRest` rejects the rest of the current file's burst as one undo entry, and the MCP companion's `get_view` reports the current file's `burst`. CI and the unit tests cover the pure parts (`burst.rs` with every `burst.test.ts` case, the `reject_rest` change builder, `companion.rs`'s burst cases). The band's and the badge's look, the keys on a real keyboard, and `rejectRest`'s sidecars and undo on real files were never exercised, because the implementing session could not run the app's window. Plan: `docs/plans/_archived/20261114-gpui-bursts/plan.md`. Files: `crates/app/src/main.rs` (`paint_strip`, `move_burst`, `reject_rest`, `mcp_request`), `crates/app/src/burst.rs`, `crates/app/src/companion.rs`.

On Windows 11 on 2026-11-22 both checks passed on a Sony folder with `.xmp` sidecars (results in `docs/plans/_archived/20261122-windows-device-checks-4/learnings.md`): the bands and the badges, dimmed on rejected members, the burst and burst-frame keys, `shift+x` under a Picked filter rejecting the hidden member with the current file kept and nothing advancing, its undo and redo, a singleton doing nothing, and `get_view`'s `burst`. Not run there: a Leica whole-second folder, the keys under a non-capture sort, in a JPEG folder and with the tree holding the keyboard, a `.dop`, and the two-frame burst's undo move. Seen on macOS on 2026-11-26 (results in `docs/plans/_archived/20261126-macos-device-checks-mcp/results.md`): on a Sony folder with bursts at 0.1 s the band drew behind each burst with rounded ends, the `n/size` badges at the bottom-right, dimmed on a rejected member; one burst ended at `16/16` and the next started at `1/3`; the selected cells' outline was distinct from the band; a JPEG folder looked the same. MCP `navigate`'s burst and burst-frame moves were right in name order, under a stars filter with a rating sort, and in the JPEG folder. On a 16-frame burst with one member already rejected and one hidden by the filter, `reject_rest` rejected the 14 others (the `.xmp` and the `.dop` of each, stars and label kept), with the current file kept and nothing advancing. `undo` / `redo` reported `Undid 14 files` / `Redid 14 files`; a two-frame burst's undo moved to the other frame; a singleton and a JPEG folder did nothing; `get_view`'s `burst` listed the members with `visible: false` on the hidden one. Not run: no key was pressed (the tools and the keys share the view's `perform`); a Leica whole-second folder, a failed cell next to a band, and the keys while the tree holds the keyboard.

#### TODO

- [ ] On macOS, open a Leica whole-second burst folder in `handpic`: expect its bursts banded and badged as a Sony folder's. Expect a band to be distinguishable from a failed cell next to it, and `arrowup` / `arrowdown` and `alt+arrowleft` / `alt+arrowright` to do nothing while the folder tree has the keyboard. (The rest of this check passed on 2026-11-26 through MCP.)

### App: real-device check of the folder drop (gpui-folder-drop)

#### Background

`gpui-folder-drop` ported the Tauri window drop to the GPUI app (`crates/app`): a dropped folder opens through `open(path, None, None, cx)`, a dropped file opens its parent, and a drop of none or several paths shows `Drop a single folder or RAW file.` on the status line. While an OS file drag is over the window, a 3px `--ring` outline is drawn. CI and the unit tests of `dropped.rs` cover which single path a drop names and which folder it resolves to, and `mise run ci:local` passed. Nobody has dropped anything onto the running window: the drop, the outline drawing and clearing, and the swallowing of a drop by an occluded dialog are unverified. Step 1's checkbox was ticked on the automated criteria only. On Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-folder-dialogs/results.md`) a synthetic OLE drag started by an agent session did not reach the window (a `DoDragDrop` with the agent's own `IDropSource` failed with `E_FAIL`, and a WinForms `DoDragDrop` from an injected left press drew no outline and returned `None`; a `mouse_event` drag from Explorer reached other sessions' Handpic windows lying over this one at the target), so the boxes below need a hand drag from Explorer, or a run with the checked window topmost. Plan: `docs/plans/_archived/20261114-gpui-folder-drop/plan.md` (the pending check is also in `learnings.md` in the same folder). Files: `crates/app/src/main.rs` (`drop_paths`, `drop_outline`), `crates/app/src/dropped.rs`, `docs/agents/app.md`.

#### TODO

- [ ] On Windows, with `mise run app:dev` running, drag a folder from Explorer over the window. Expect a 3px `#737373` outline on the main area (tree, preview, meta pane), also while the pointer is over the strip or the status row. Drop it: the folder opens and is revealed in the tree, and the outline goes.
- [ ] On Windows, drop one file (a RAW, then a non-RAW such as a `.txt`). Expect its parent folder to open and the file not to be selected.
- [ ] On Windows, drop two folders at once. Expect nothing to open and the status line to read `Drop a single folder or RAW file.`
- [ ] On Windows, open the settings modal (`ctrl+,`) and drop a folder over it. Expect nothing to open (the occluded layer swallows the drop).
- [ ] On Windows, drag a folder into the window and back out without dropping. Expect the outline to clear.
- [ ] Record the results in `learnings.md` and turn the "Not verified in the running app" bullet of "A folder dropped onto the window opens, a later drop winning" in `docs/agents/app.md` into a Measured one.

### App: real-device checks of the filter menu's icons and headings (gpui-filter-menu-icons)

`gpui-filter-menu-icons` gave the GPUI app's strip `Filter ▾` menu (`crates/app`) a shape per kind of row, drawn with Lucide icons from a new asset source, and a non-clickable heading over every section. The rating rows are now ordered 5 stars down to 0 and drawn as five star icons. The color labels are squares, the `Face focus` rows use `scan-face` and its frown derivative, and Portrait / Landscape use `rectangle-vertical` / `rectangle-horizontal`. New headings are `Flag`, `Rating`, `Color label` and `Orientation`. Unit tests cover the row model (order, headings, leads, checked items) and the asset source (every icon path loads SVG bytes, an unknown path loads `None`), and `mise run ci:local` passes. The window was never run, so how the icons and headings look and behave is unchecked: no agent can see the window, and Step 1's checkbox was ticked on the automated criteria only. On Windows 11 on 2026-11-22 (results in `docs/plans/_archived/20261122-windows-device-checks-4/learnings.md`) a heading showed over every section, the flag dots, the star rows 5 to 0 lit and dim, the orientations' rectangles and the `Face focus` icons with `Neutral` aligned were seen, each section's rows started at the same x, clicks toggled and the menu scrolled. The color labels are now gpui-component `Tag`s, not the squares described above (a later change). The headings' hover and click were not run, and no HiDPI display was at hand. Seen on Windows 11 on 2026-11-23 (results in `docs/plans/_archived/20261123-windows-device-checks-mcp-visual/results.md`): hovering the `Flag` heading drew no highlight, and a click on `Rating` changed nothing and left the menu open. Plan: `docs/plans/_archived/20261114-gpui-filter-menu-icons/plan.md`.

Files: `crates/app/src/main.rs` (`menu_row`), `crates/app/src/menu.rs`, `crates/app/src/icons.rs`.

#### TODO

- [ ] On a HiDPI or fractional-scale display, if available, check that the 1 px stroke icons read cleanly at 12 px. If a shape reads badly, pick a size per kind (the shared `MARK_ICON` in `main.rs` now covers the strip's icons and the menus' alike, so this means splitting it again). (Not run on 2026-11-27: the Windows host has one display at 100 %.)

### App: real-device checks of the tree's inline folder rename (gpui-folder-dialogs Step 7)

#### Background

`gpui-folder-dialogs` Step 7 ported the folder `Rename…` to the GPUI app: the inline editor over the tree row (`textinput.rs`), the held rename with its pending name during a scan, the slow second click and the cancel and refusal rules (`rename.rs`, `folderops::start_rename` / `gate_request` / `run_rename`). CI and the unit tests of `rename.rs`, `idle.rs` and `context.rs` cover the model and the gate. On Windows 11 on 2026-11-22 the refusals, Escape and an empty name, the field's keys and clipboard, Alt+Tab, the held rename's pending row, tooltip and note, its two cancels and the slow click were seen (results in `docs/plans/_archived/20261122-windows-device-checks-3/learnings.md`); the held rename failed once in two tries with `Access denied (os error 5)` (fixed since; 5 of 5 held renames succeeded on 2026-11-27 and its item was removed), two clicks about 480 ms apart opened the field (borderline with the 500 ms double-click time), and the IME and a rename during an import run were not run. Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-c5/results.md`): the right-click `Rename…` put a field in the row with the name selected whole; Enter renamed the folder in place with the strip's files, judgments and position kept, no pass 1 work after it and the tree keeping the keyboard; a case-only rename worked; a single click on a root's name opened it with no field; a rename during an import run was refused with `Rename… is unavailable while an import runs`. The IME was not run. The step's checkbox was ticked on the automated criteria only. Seen on Windows 11 on 2026-11-28 (results in `docs/plans/_archived/20261129-windows-device-checks-fixes/results.md`): a 1254 ms rename of `collide` to `collidex` lost the renamed row when the parent's watcher re-listing landed first; fixed since, the `tree.rs` unit test `rename_folder_keeps_the_row_of_a_parent_re_listed_before_the_rename` covers it and the device re-run is open. The refusal of a rename during an import run seen on 2026-11-27 was the rule of that time: since `import-unrelated-rename` (`docs/plans/_archived/20261226-import-unrelated-rename/plan.md`; `Uses::rename_refusal` in `crates/app/src/import.rs`), only the folders the running import uses are refused, and every folder until its destination folders exist. The unit and UI tests cover the rule, the recording of the used folders and the held rename; an allowed rename during a real copy has not been run. Plan: `docs/plans/_archived/20261113-gpui-folder-dialogs/plan.md` (the full steps are in the `learnings.md` of the same folder). Files: `crates/app/src/rename.rs`, `crates/app/src/folderops.rs`, `crates/app/src/textinput.rs`, `crates/app/src/idle.rs`.

#### TODO

- [ ] On Windows, with the Japanese IME on, `Rename…`, type `しゃしん` and convert to `写真`. Expect an underlined composition, the candidate window at the field, the first Enter committing the conversion only and the second renaming the folder to `写真`.
- [ ] On Windows (`mise run app:dev` or a release build with the fix), with a test folder under `D:\Photos\tests\` expanded and watched in the tree, run the inline `Rename…` on a child slowly enough for the parent's watcher re-listing to land first (the 2026-11-28 case was a 1254 ms rename of `collide` to `collidex`). Expect the renamed row to stay drawn with its expansion and count, no `Refresh` needed. Not runnable here: the race depends on a rename slow enough for the watcher to land first, which cannot be staged on demand.
- [ ] On Windows (a build with `import-unrelated-rename`), with a source folder or memory card large enough to copy for tens of seconds and an import root that already holds another date folder, start `Import…` and press `Run`; while the files are being copied, rename the other date folder, then try to rename the first destination folder, the import root and the source folder (by the tree's `Rename…`, or MCP `import_folder`, `rename_folder` and `get_status` with `mcpAllowDestructive` on). Expect the other date folder renamed at once or as soon as the scan stops and the import ending with `failed=0` in `Handpic.log`; the other three keep their names, each with `Rename… is unavailable for a folder the running import uses` on the status line. Not runnable here: it needs Windows, and the host was Linux (WSL2).

### App: real-device checks of the app icon on Windows, macOS and Linux

#### Background

The `native-app-icon` feature gave the GPUI app its icon: `crates/app/build.rs` embeds `crates/app/icons/icon.ico` as icon resource ID 1 on a Windows target (through `winresource`), `crates/app/packaging/macos/Info.plist` and the `app:bundle:macos` mise task produce `Handpic.app`, and the window opens with `app_id: Some(IDENTIFIER)` with `crates/app/packaging/linux/dev.minodisk.handpic.desktop` and the `app:install:linux` task for Linux. CI and the tests cover the resource: the icon resource ID 1 was verified in the built Windows exe with `FindResourceW` / `LoadImageW`, the `datadir.rs` consistency test checks the `Info.plist` and `.desktop` file against `IDENTIFIER` and the binary's name on all three legs, and the macOS CI leg runs `plutil -lint` and checks that the executable and the `.icns` exist. Nobody has looked at the icon as the OS shows it: the taskbar, title bar and Explorer on Windows, the Dock and Finder on macOS, and the dock / taskbar / alt-tab of a running window on a Wayland and an X11 session. The Step 1 checkbox was ticked on the automated criteria only. Seen on macOS on 2026-11-26 (results in `docs/plans/_archived/20261126-macos-device-checks-mcp/results.md`): after `mise run app:package:macos` (which runs `app:bundle:macos`) and a launch of the bundle, `NSRunningApplication.icon` (what the Dock draws) and `NSWorkspace`'s `iconForFile` (Finder) both gave the Handpic icon; the Dock was hidden and not captured. Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-c5/results.md`): the window class's big and small icons, the taskbar button and Explorer's icon of `crates/app/target/debug/handpic.exe` all showed the Handpic icon, and the title bar draws it at its left end. Plan: `docs/plans/_archived/20261114-native-app-icon/plan.md`.

Files: `crates/app/build.rs`, `crates/app/src/main.rs`, `crates/app/packaging/macos/Info.plist`, `crates/app/packaging/linux/dev.minodisk.handpic.desktop`, `mise.toml`, `docs/agents/app.md`.

#### TODO

- [ ] On Linux, on a Wayland session and on an X11 session, run `mise run app:install:linux` with `~/.local/bin` on `PATH`, then launch Handpic from the application menu. Expect the running window to show the Handpic icon in the dock / taskbar / alt-tab. If it does not, check `StartupWMClass` (X11) and the `.desktop` file's base name (Wayland) against `IDENTIFIER`. Once it passes, remove the "Pending manual check" bullet under `## Packaging` in `docs/agents/app.md`.

### App: real-device checks of the strip's face focus icon and cell tooltips

#### Background

The `native-strip-face-icon-tooltips` feature gave the GPUI app's strip the Tauri strip's face focus icon (a smiling `scan-face` in bright green on a good frame, the frowning variant in gray on a low one, nothing on a neutral one, painted with `paint_svg` at the image box's bottom-left) and its hover texts (the scan's full error on a failed cell, the label's name over a labeled cell's name band). The tooltips are transparent region `div`s over the strip's canvas that build gpui-component's `Tooltip`. The tree's pending rename icon moved from the hand-drawn `Tip` to the same `Tooltip`. The unit tests of `MarkState::icon` and `strip::tip_regions`, clippy and the app tests cover the pure rules. Nobody has watched the running window: the icon's appearance during pass 2, its crispness at 100 % and 150 % scale, the dimming on a rejected cell, the tooltips' delay, wrapping and placement, and whether a region `div` leaves the strip's click, right-click and wheel input alone were never exercised. The Step 1 checkbox was ticked on the automated criteria only. On Windows 11 on 2026-11-22 (results in `docs/plans/_archived/20261122-windows-device-checks-4/learnings.md`) the frowning gray and the smiling green icons showed at the image box's bottom-left on low and good frames at 100 % scale; a truncated RAW copy showed `preview out of range` in a themed tooltip on hover, a Red-labeled cell's name band `Red`, and a plain cell nothing. The tree's pending rename tooltip `Renames when the scan finishes` was seen on hover in the batch before (`docs/plans/_archived/20261122-windows-device-checks-3/learnings.md`). Seen on Windows 11 on 2026-11-23 (results in `docs/plans/_archived/20261123-windows-device-checks-mcp-visual/results.md`): on a fresh index the icons appeared on cells during pass 2 with no input, and none on neutral frames or JPEGs; no 150 % display was at hand. Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-c5/results.md`): rejecting a good frame dimmed its green icon with the cell; on a failed and Blue-labeled cell the error showed as a tooltip over the cell and `Blue` over its name band, the tooltip swapped to the next cell's band (`Red`), a wheel scroll under the still pointer removed it, and a cell cut by the window's left edge still showed its own inside the window; over the tooltip regions a click, a Ctrl+click, a Shift+click, a right-click and the wheel still selected, extended, opened the menu and scrolled. The 500 ms delay was not measured (a capture takes about 0.3 s) and the only error at hand was too short to wrap. Seen on Windows 11 on 2026-11-28 (results in `docs/plans/_archived/20261129-windows-device-checks-fixes/results.md`): on a file held open with no sharing, the long `os error 32` error showed as a tooltip 544, 570 and 552 ms after the hover (three runs, captured every 20 to 30 ms), wrapped to two lines in a box inside the window. What is left open is in the boxes below. Plan: `docs/plans/_archived/20261114-native-strip-face-icon-tooltips/plan.md`.

Files: `crates/app/src/main.rs` (`strip_tips`, `paint_face_icon`), `crates/app/src/strip.rs` (`tip_regions`), `crates/app/src/mark.rs` (`MarkState::icon`), `crates/app/src/folderops.rs` (`tree_name`).

#### TODO

- [ ] On Windows, expect the strip's 12 px face focus icon to be crisp at 150 % display scale. (Not run on 2026-11-23: no HiDPI display; the icons' appearance during pass 2 was seen.)
- [ ] On macOS and Linux, when at hand: reject a good frame and expect its icon dimmed with the cell; hover a failed cell and a labeled cell's name band and expect the error and the label's name as tooltips, swapping from cell to cell, going when the strip scrolls under a still pointer, and shown for a cell cut by the window's left edge; over a cell with a tooltip, click, ctrl / shift click, right-click and wheel still select, open the menu and scroll. (Seen on Windows on 2026-11-22 and 2026-11-27.)

### App: real-device check of the strip marks' one dark outline (strip-marks-outline)

#### Background

On Windows 11 on 2026-11-23 the strip's stars showed a dark outer outline and the face focus icons did not, and the user wanted the strip's marks drawn one way, like the stars. The `strip-marks-outline` change paints the face focus icon, the closed-eyes mark and the burst badge as the stars are painted: the mark over one black copy of itself 1 px down and right (`MARK_SHADOW`), in place of the eight copies at `overlay::HALO`'s offsets, which the `f` overlay's face labels keep. CI, the unit tests and a capture through the MCP `screenshot` tool showed the new drawing on Windows; the capture showed no burst badge, and colors and legibility are left to the user's eye. The Step 1 checkbox was ticked on the automated criteria only. Plan: `docs/plans/_archived/20261127-strip-marks-outline/plan.md`.

Files: `crates/app/src/main.rs` (`paint_marks`, `paint_face_icon`, `paint_burst_badge`, `MARK_SHADOW`).

#### TODO

- [ ] On Windows, on a scanned folder that includes a burst (frames within `BURST_GAP_MS`, so the badge shows) and a closed-eyes mark over a bright area, check on screen that the strip's stars, face focus icon, closed-eyes mark and burst badge each have the same dark outline (one dark copy down and right), and that each reads over both bright and dark parts of a photo.
- [ ] On macOS and Linux (any platform at hand), repeat the same check.

### App: real-device check of the strip's and the menus' shared mark palette (strip-mark-consistency)

#### Background

The `strip-mark-consistency` change put every mark color in `crates/app/src/palette.rs` (chromatic marks at step 400 of a `ColorName`, step 700 on a light surface, labels at step 600 under `#fafafa`). It gave every mark over the photo one black copy at `MARK_SHADOW`, drew the strip's stars as the Lucide `star-filled`, made the label Tags in the `Filter ▾` and right-click menus match the strip's bands, and added `eye-off` leads to the `Eyes` section's `Closed` and `Anyone closed`. CI and the unit tests (`palette.rs`, `mark.rs`, `menu.rs`) pin the shared values. The final look, the legibility over real photos and the menus' look were never exercised, and the step's checkbox was ticked on the automated criteria only. No MCP tool opens the menus. Plan: `docs/plans/_archived/20261202-strip-mark-consistency/plan.md`.

Files: `crates/app/src/palette.rs`, `crates/app/src/main.rs`, `crates/app/src/menu.rs`, `crates/app/src/mark.rs`.

#### TODO

- [ ] On Windows, with a `mise run app:dev:screenshot` build on a scratch copy of test photos (stars, a pick, a reject, color labels set through `set_judgment`, a burst, a Good, a Low and a closed-eyes frame, marks over a bright area) and a fresh `--index`, `--settings` and `--log`, take `screenshot` after `wait_for_idle` and check that every mark, the pick / reject dot included, has the same dark edge down and right, and that the stars are the Lucide filled star. Not runnable here: local builds are left to CI on this shared host by the user's standing instruction.
- [ ] On Windows, with the `Filter ▾` menu and the strip's right-click menu open, in a dark theme and in a light theme (Appearance page), check that the label Tags match the strip's bands (solid step-600 background, `#fafafa` name). Check that the stars, dots, face icons and the `Eyes` section's `eye-off` (on `Closed` and `Anyone closed`, the other rows' text aligned) match the strip's, darker (step 700) in the light theme, and that the new colors read well. Not runnable here: the user opens the menus (no MCP tool does) and judges the colors by eye.

### App: the folder operations' dialog highlights rows in the dark-surface pick green on a light theme (strip-mark-consistency)

#### Background

The `strip-mark-consistency` change moved every mark color into `crates/app/src/palette.rs`. The folder operations' dialog highlights a row's accent text in the pick green (`folderops.rs`, the `folder-dialog-list` `HighlightStyle`). That text now reads `palette::mark(Mark::Pick, false)`, the dark-surface step, as it read the fixed `#6bdc8a` before. On a light theme's dialog that green is low contrast. Taking the light step there (`theme::is_light` of the dialog's surface) was outside that step's marks. Plan: `docs/plans/_archived/20261202-strip-mark-consistency/plan.md`.

Files: `crates/app/src/folderops.rs`, `crates/app/src/palette.rs`.

#### TODO

- [ ] Pass `theme::is_light` of the dialog's surface to `palette::mark(Mark::Pick, ..)` in the `folder-dialog-list` `HighlightStyle`, and check the highlighted rows on a light theme.

### App: real-device checks of the gpui-component adoption (menus, Root, the trash and folder operations' Dialogs)

`gpui-component-adoption` gave the Sort / Filter and right-click menus the theme's look, mounted `Root`, and turned the trash / delete dialog and the folder operations' dialog into `Dialog`s (it also called `gpui_component::init`, replaced the old text input with `Input` and moved the settings modal's controls to gpui-component, which later work superseded: the settings are a full-window layer and `Sort ▾` / `Filter ▾` sit in the strip header). `mise run ci:local`, the pure models' unit tests, the keymap tests and the Step 5 A/B latency gate cover the build and the rules. The crate has no GPUI view test and `--auto` cannot click, so the focus, Tab order, outside click, Escape behavior and look of the steps below were never exercised on screen. Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-c5/results.md`): seen in passing, in a 480 px tall window `Filter ▾` and the right-click menus stop under the title bar, the `Filter ▾` thumb drags and a press on its track scrolls it and leaves it open, and the `Lightroom language` `Select` opens and chooses by keys with Tab / Shift+Tab keeping the focus in the settings; the boxes below were not otherwise run. Seen on Windows 11 on 2026-11-28 (results in `docs/plans/_archived/20261129-windows-device-checks-fixes/results.md`): Step 4 (the Sort and Filter menus' look, placement, outside presses, item clicks, keys and scrolling; no disabled item exists in either menu) and Step 7 (the folder operations' dialog, its keys, backdrop, disabled run, long list, running states, the Import step-aside and the pass-1 hold) passed; Step 5 passed but the IME, which was not run; Step 6 passed but `ctrl+space` and the double-click onto the run button, which cannot be staged on that host. After a folder dialog closes the tree no longer holds the keyboard: a press on the tree's `PopupMenu` item hands it back (`native-context-menu`), so the old Step 7 expectation was stale. Plan: `docs/plans/_archived/20261114-gpui-component-adoption/plan.md`. Files: `crates/app/src/main.rs`, `crates/app/src/theme.rs`, `crates/app/src/settingsview.rs`, `crates/app/src/settingsmodal.rs`, `crates/app/src/folderops.rs`, `crates/app/src/dialog.rs`, `crates/app/src/trash.rs`, `crates/app/src/modal.rs`, `crates/app/src/icons.rs`, `docs/agents/app.md`.

Run only on copies under `D:\Photos\tests\20261114-gpui-component-adoption\`, with a fresh `--index` and a test `--settings`. Build with `cargo build --manifest-path crates/app/Cargo.toml` (rename a locked `handpic.exe` aside, do not kill it). Launch with `crates/app/target/debug/handpic.exe --index <fresh temp>/index.sqlite --settings <test>/settings.sqlite D:\Photos\tests\20261114-gpui-component-adoption\<copy>`.

#### TODO

- [ ] On Windows (Step 5: `Root`), with the Japanese IME on, compose and commit a label name in the settings' Sidecar page: the composition and the commit work as before. (The rest of Step 5 passed on 2026-11-28; there is no `q` quit key in the GPUI app, and the window's close restored the last folder and the window's place.)
- [ ] On macOS (Step 5: `Root::new`'s window hit-test forwarder), click on every pane (tree, preview, strip, meta pane) and on the status row's buttons, and drag the title bar. Expect each to land where it should. Also repeat the Windows Step 5 list when at hand.
- [ ] On Linux (Step 5: client-side decorations), launch on GNOME Wayland and on an X11 session. Expect the window's edges to look acceptable (record what the frame, shadow and resize bands look like), resizing from the edge to work, and a right-click in a settings field to open Cut / Copy / Paste / Select All (a drawn `PopupMenu` on Linux).
- [ ] On Windows (Step 6: trash / delete dialog), on a fresh copy, with `Delete Permanently…` open on Cancel and after Tab on the run button, press `ctrl+space`: nothing is deleted. Not runnable here: Raycast's global hotkey takes `ctrl+space` on the measuring host and opened its own panel.
- [ ] On Windows (Step 6), double-click the `Delete Permanently…` menu item so that the second click lands on the dialog's run button: nothing is deleted. Not runnable here: the menu item (strip bottom) and the run button (dialog top) never overlap on the measuring host, and a second click 120 ms later 230 px away counts as a single click, which deletes by design.

### App: real-device checks of the strip, folder tree and meta pane scrollbars

#### Background

The `native-scrollbars` feature gave the GPUI app's thumbnail strip, folder tree and meta pane gpui-component's scrollbar in the theme's `ScrollbarMode::Scrolling` (shown while the area scrolls, fading out after about 2 s idle, taking a press only while shown). The tree's bar sits on a `relative()` wrapper of its `uniform_list`, the meta pane's body ends in `overflow_y_scrollbar()`, and the strip's horizontal bar goes through `StripBar`, a `ScrollbarHandle` over the strip's own model whose pending offset `Handpic::render` applies through `Strip::scroll_to` and `strip_moved`. `stripbar.rs`'s unit tests and `mise run ci:local` cover the pure logic. Nobody has watched the running window: the bars' look, the fade-out, dragging and track clicks, the thumbnails following a drag, and what a press on a shown bar does and does not reach were never exercised. The Step 1 checkbox was ticked on the automated criteria only. Plan: `docs/plans/_archived/20261115-native-scrollbars/plan.md`. Since `native-scrollbars-always` the mode is `ScrollbarMode::Always`, so the bars show at rest and the fade-out and the press taken only while shown, above, no longer apply (`### App: real-device checks of the always-visible scrollbars` holds that feature's checks). Seen on Windows 11 on 2026-11-22 (results in `docs/plans/_archived/20261122-windows-device-checks-resize-scrollbars/results.md`): on a 295-file folder the strip's thumb dragged to the far end showed the last cells' thumbnails within 3 s, and the thumb followed `→`, `←`, `Home`, `End`, a refilter and its reset, and a 500 px narrower window, the current cell in view each time; a press on the thumb and two track clicks left the current file and the one selected file, and the cell's `Red` tooltip showed before and after; a click, a right press and an inline rename (Enter and `escape`) next to the tree's bar behaved as before; the wheel scrolled the settings modal's `Lightroom language` list and Keyboard Shortcuts page, `Filter ▾` and the strip's right-click menu in a short window, their thumbs moving. Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-c5/results.md`): in a 480 px tall window, dragging the thumbs of `Filter ▾`, the strip's right-click menu, the Keyboard Shortcuts page, the Sidecar page and the `Lightroom language` list scrolled them, a press on the `Filter ▾` track scrolled it and left it open, the tree's right-click menu overflowed the window and scrolled by wheel, and the tree's own thumb drag scrolled the tree. What is left open is in the boxes below.

Files: `crates/app/src/main.rs` (`tree_pane`, `meta_pane`, `render`), `crates/app/src/stripbar.rs` (`StripBar`), `crates/app/src/strip.rs` (`Strip::content_width`).

#### TODO

- [ ] On macOS and Linux, when at hand, repeat the Windows checks the Background records (the strip's, the tree's and the meta pane's bars), and drag the thumbs of the settings' `Lightroom language` list and Keyboard Shortcuts page, of `Filter ▾` and of the strip's right-click menu in a short window, and make the tree's right-click menu overflow in a short window and scroll it. Expect the bars to scroll their areas.

### App: real-device checks of the settings body drawn with gpui-component's `Settings` (native-settings-component Step 2)

#### Background

The `native-settings-component` feature's Step 2 drew the settings body with gpui-component's `Settings` (sidebar with a search field, four `SettingPage`s), mapped the sidebar colors in `theme.rs`, and replaced the old tab-switch capture cancel with a capture-phase pointer-press cancel. The new `editing` rule (an `Input` key context on the focused path) lets the private search field take keys. CI and the remaining `settingsmodal.rs` tests cover the pure model. Typing in the search field, Escape on a non-empty query, the capture cancel, the Tab trap and the search filtering were run on Windows 11 on 2026-11-21 (the sidebar now also lists Cache, MCP, Appearance and Updates); the refusal of `home` / `end` in a capture and the user's visual check of the look are left. Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-c5/results.md`): on Keyboard Shortcuts, `+` then `home` showed `"home" is taken by this app` and `+` then `end` the same for `end`, in red in the settings body, not on the window's status line (the full-window settings layer covers it), the keymap unchanged. Plan: `docs/plans/_archived/20261115-native-settings-component/plan.md`.

Files: `crates/app/src/settingsview.rs`, `crates/app/src/theme.rs`.

#### TODO

- [ ] On Windows, the user's visual check of the settings' look (group headers, label-left / control-right rows, the sidebar's colors).

### App: real-device checks of the drag-resizable tree and meta panes

`native-pane-resize` made the GPUI app's (`crates/app`) folder tree and meta pane drag-resizable by their boundary with the preview, stored under the `panelWidths` key of the settings store (default 220 px, a pane 160 to 480 px, the preview at least 240 px). Unit tests (`panewidths.rs`, `settings.rs`'s read of `panelWidths`) and `mise run ci:local` cover the arithmetic and the setting. On Windows 11 on 2026-11-21 a drag clamped at 480 and 160 px, a narrow window kept the preview at 240 px or more and widening restored the widths, a `Tab` hide and show came back at the width, a restart restored 160 / 480, and `--auto` started at 220 with a drag writing nothing. Seen on Windows 11 on 2026-11-22 (results in `docs/plans/_archived/20261122-windows-device-checks-resize-scrollbars/results.md`): the cursor turns col-resize on the preview's outer 5 px beside each pane and the 3 x 20 px pill shows on hover only, the 1 px line reading as the preview's edge (judged in Neutral dark only, 3 levels from the tree pane's fill); every release, over the preview, a pane, the strip or outside the window, stored the clamped width at once, kept it over a quit and came back at it; the 1:1 crop was re-cut about 3 s after a drag that grew the canvas; the tree's rows, its inline rename input and its thumb work at 160 px; the boundary ignored the first 3 to 5 px of a drag and then sat under the pointer, since fixed by `pane-drag-offset-meta-wrap` to keep the press's offset (re-checked on Windows 11 on 2026-11-22 after the fix: the tree's and the meta pane's boundaries and the strip's top edge kept the press's offset in both directions, the first 1 to 4 px of a drag still moving nothing); the meta pane broke words mid-word at 160 px, since fixed to put a value that does not fit under its label and to break the name after its separators (re-checked on Windows the same day: no word broke at 160 px, and at 220 px only `AF point` and `Metering` went under their labels); the preview has no context menu. Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-empty-text-wrap/results.md`): in a 1200 px window with both panes at 480 the no-folder message, since `empty-text-wrap` wrapped within the preview, sat inside it and a click on it opened the picker, while clicks on the bands and the tree opened nothing. What is left is in the boxes below. The limits (160 / 480 / 240) were not judged by eye. Plan: `docs/plans/_archived/20261115-native-pane-resize/plan.md`. Files: `crates/app/src/main.rs` (`pane_handle`, `drag_pane`, `end_pane_drag`, the root `div` in `render`), `crates/app/src/panewidths.rs`.

Run each check with `--settings <fresh test store>`, `--index <test index>` and `--log <test file>`, never the real store (except where a check says to restart).

#### TODO

- [ ] On macOS and Linux, repeat the hover, drag, narrow-window, restart and hide / show checks above, and in a 1200 px window with both panes at 480 (the preview at 240 px) check that the no-folder message wraps onto centered lines inside the preview, a click on the text opens the picker and a click on a band opens nothing (`empty-text-wrap`, seen on Windows 11 on 2026-11-27, results in `docs/plans/_archived/20261127-empty-text-wrap/results.md`). CI only builds these platforms. Not runnable here: another OS than the host's (Windows).

### App: real-device check of the folder tree's file counts on collapsed rows (native-tree-index-counts, native-folder-count-cache, native-folder-count-prune)

#### Background

The native-tree-index-counts work made every drawn row of the GPUI app's folder tree show its file count, expanded or collapsed, when it is above zero. The native-folder-count-cache work moved the count of a row not listed in this session to the index's `folder_counts` table: one row per folder, keyed by the tree node's own path, written off the UI thread whenever the tree learns a count from disk (an expand, `Refresh`, a tree watcher change, `Expand All`, a reveal's chain, an open's listing), carried by a folder rename and written for a date split's new folders, kept by the eviction, and read whole once at startup and after a rename or a date split. A listed folder shows its `read_dir` count. The table starts empty at the upgrade, so no collapsed row shows a count until its folder has been listed once. `mise run ci:local` and the `tree.rs` / `index.rs` / `rename.rs` / `datefolder.rs` unit tests cover the merge, the case folding, the write coalescing and the table's writes, carry and read. Nobody has seen the pills drawn, the cached count after a restart, or the re-read after a rename or a split in the running app. A write still queued at quit is lost (not drained), which the folder's next listing repairs. The native-folder-count-prune work made every successful tree listing also delete the `folder_counts` rows of the child folders the listing no longer holds, and the rows under them, keeping the child leading to any tree root under the listed folder; `index.rs` and `tree.rs` unit tests cover the prune and its order within `CountWrites`, but nobody has seen it in the running app. Seen on Windows 11 on 2026-11-22 (results in `docs/plans/_archived/20261122-windows-device-checks-3/learnings.md`): expanded and listed folders show the `read_dir` count; collapsed rows listed earlier in the index show their cached count after a quit and restart; a folder renamed in the app keeps its count after a restart; a counted folder renamed outside the app, and a new folder of an old name, show no count after a restart until listed; a folder never listed shows none; a long name next to a count pill truncates with the pill whole. The prune was seen only as far as that outside rename shows. Seen on macOS on 2026-11-26 (results in `docs/plans/_archived/20261126-macos-device-checks-mcp/results.md`): expanded then collapsed never-opened folders, one through a symlink, showed their counts and kept them after a restart; the opened folder too; a never-listed folder showed none. An expanded row's pill looked the same as a collapsed one's. A RAW added outside the app followed a `Refresh`, and the new count showed after a restart. A folder renamed in the app kept its count after a restart. A folder deleted outside and re-created under the old name showed no count until listed. A long name truncated with the pill whole. A `Rename by Capture Date…` split showed each new date folder's count while collapsed, the emptied original removed. Not run: an index upgraded from before the cache table, a network volume, a folder renamed outside the app, and a split whose undated files keep the original. Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-c5/results.md`): an index whose `folder_counts` table was dropped showed no count on collapsed rows; a RAW added outside the app followed a `Refresh` and the new count showed after a restart; a `Rename by Capture Date…` split showed each date folder's count while collapsed, the emptied original removed; a junction and a folder on a mapped network drive kept their counts after a restart; a counted folder deleted outside lost its row on its parent's `Refresh`, and a new folder of that name showed no count after a restart. Not run: a split whose undated files keep the original folder. Seen on Windows 11 on 2026-11-28 (results in `docs/plans/_archived/20261129-windows-device-checks-fixes/results.md`): a split of `split` (6 dated files and one undated, listed once as 7) showed each date folder's count (3 and 3) while collapsed, but `split` itself kept 7 while holding 1; `date_folder_ran` re-read the cached counts, but the count the row was listed with in the session won. Plans: `docs/plans/_archived/20261115-native-tree-index-counts/plan.md`, `docs/plans/_archived/20261116-native-folder-count-cache/plan.md`, `docs/plans/_archived/20261117-native-folder-count-prune/plan.md`.

Files: `crates/app/src/tree.rs` (`set_cached_counts`, `set_listed_count`, `CountWrites`, `prune_keep`), `crates/app/src/main.rs` (the tree row's count pill, `tree_listed`, `cache_count`, `prune_counts`, the read at startup, `opened`), `crates/app/src/folderops.rs`, `crates/engine/src/index.rs` (`folder_counts`, `set_folder_counts`, `rename_folder_counts`, `prune_folder_counts`), `crates/engine/src/rename.rs`, `crates/engine/src/datefolder.rs`, `docs/agents/app.md` (the folder tree section).

#### TODO

- [ ] On Windows (`mise run app:dev`), run `Rename by Capture Date…` with a split that leaves undated files in the original folder: it shows no count until listed. (The rest of this check passed on 2026-11-27. Failed on 2026-11-28, the row kept its count of 7 with 1 file held; re-check after the fix in `docs/plans/_archived/20261129-windows-device-checks-fixes/plan.md`.)
- [ ] On macOS (`mise run app:dev`), launch the app on an index upgraded from before the cache table: expect no collapsed row to show a count yet. Expand a folder reached through a network volume, restart: expect its count. Rename a counted folder outside the app, expand or `Refresh` its parent, quit and restart: expect no count on the new name until it is listed. Run `Rename by Capture Date…` with a split that leaves undated files in the original folder: it shows no count until listed. (The rest of this check passed on 2026-11-26.)
- [ ] On Linux (`mise run app:dev`), launch the app on an index upgraded from before the cache table: expect no collapsed row to show a count yet. Expand a folder that was never opened and holds RAW files, collapse it, then quit and restart: expect its collapsed row to show the count before you expand it. Open a folder and let it list, restart: the same. A folder never listed shows no count. Expand a folder: its number is the `read_dir` count and looks the same expanded or collapsed. Right-click a folder > `Refresh` and add or remove a RAW outside the app: the count follows, and after a restart the new count shows. Rename a listed folder, restart: the renamed row keeps its count. Run `Rename by Capture Date…` with a split: each new date folder shows its count while collapsed, and the original folder (if undated files keep it) shows none until listed. Expand a folder reached through a symlink or a mounted network folder, restart: expect its count. Check a long name next to a count pill still truncates with the pill whole. Delete or rename a counted folder outside the app, expand or `Refresh` its parent, quit and restart, then create a folder of the old name: expect no count on it until it is listed.

### App: real-device checks of the title bar (native-title-bar)

#### Background

The `native-title-bar` feature replaced the OS title bar of the GPUI app with gpui-component's `TitleBar` (34 px, the app icon from `icons/app.png` served through `Icons`, and the text "Handpic"). The window options are `..TitleBar::window_options()` with an explicit `titlebar` title "Handpic", and Linux requests `WindowDecorations::Client`. CI and the tests cover the build on all three platforms and a test that `Icons` loads the icon's PNG bytes. The author saw one debug-build launch on Windows 11 with no folder open. In it the bar showed the icon, "Handpic" and the three controls, the process's main window title read "Handpic", and the tree, the empty-preview message and the status row laid out below the bar. On Windows 11 on 2026-11-21 minimize, maximize, restore, close and the bar's drag worked, the main window title read "Handpic", a double-click on the bar maximized and restored, and the bottom-right corner resized; a folder's preview and overlays under the bar, the menus' height cap, the other resize borders, Snap Layouts, the bar under a dialog, saved window geometry, macOS and Linux are not exercised. The Step 1 checkbox was ticked on the automated criteria and that launch screenshot only. Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-c5/results.md`): with a folder open the preview, `f`, `d`, `z`, the tree, the meta pane, the strip and the status row lay out below the bar, and in a 480 px tall window `Filter ▾` and the right-click menus stop under it; drags from all four edges (the top one is the client's top 1 px, over the bar) and all four corners resized the window, the maximize button's hover showed Snap Layouts, and the maximized bar spans the display; a stored `windowBounds` placed the window at the same rectangle on three launches; five themes each gave the bar and its border their colors at once. Failed: under the trash dialog or a folder operation's dialog, minimize, maximize and the bar's drag are dead. Not run: the drop outline. Seen on Windows 11 on 2026-11-28 (results in `docs/plans/_archived/20261129-windows-device-checks-fixes/results.md`): with the Cache page's `Clear the index cache?` confirmation over the settings, minimize, maximize, the bar's drag and a double-click on the bar worked with the bar undimmed, the dialog still waiting afterwards, and Escape and Cancel closed it. Plan: `docs/plans/_archived/20261116-native-title-bar/plan.md`.

Files: `crates/app/src/main.rs`, `crates/app/src/icons.rs`, `crates/app/src/modal.rs`, `crates/app/src/session.rs`, `crates/app/src/theme.rs`, `docs/agents/app.md`.

#### TODO

- [ ] On Windows, open a folder and drag a folder over the window. Expect the drop outline to lay out below the bar with nothing clipped. (The rest of this layout check passed on 2026-11-27.)
- [ ] On macOS and on Linux (client-side decorations), with the trash dialog and a folder operation's dialog open, click the window controls and drag the bar. Expect them to work, the bar not dimmed, and a press on the bar or on the dimmed area below it to leave the focus on the dialog's focused button (Enter / Escape still act on the dialog). The bar is a `deferred` draw above the dialog layer since `title-bar-over-dialogs`; Windows was measured working on 2026-11-28 (`docs/plans/_archived/20261128-title-bar-over-dialogs/results.md`). Not runnable here: needs macOS and Linux.
- [ ] On macOS, expect the traffic lights to sit inside the bar without overlapping the icon and title (80 px left padding), the content to start below the bar, and double-click on the bar to follow the system setting.
- [ ] On Linux, under client-side decorations expect the bar to draw its controls and `Root`'s frame and shadow. Under server-side decorations (X11 without a compositor, or a Wayland compositor that insists) expect no second set of controls. WSLg can serve as a first pass once a WSL distribution is installed, but it does not replace a check on a regular GNOME / KDE desktop.

### App: real-device checks of the title bar's settings button (native-title-bar-settings)

#### Background

The `native-title-bar-settings` feature added a gpui-component `Button` with the Lucide `settings` icon as the second child of the app's `TitleBar`, at the right end of the bar. A click opens the settings modal through `Handpic::open_settings`, the same method `ctrl+,` (`meta+,` on macOS) uses, with the same refusals. The press does not move the window: a wrapping `div` stops the left mouse-down from propagating. The tooltip is "Settings" with the `OPEN_KEY` as a `Kbd`. CI and the unit tests cover the tooltip's text and key per platform and that `icons/settings.svg` loads through `Icons`. By hand on Windows 11 (debug build, driven by a script) the author saw the following:
- A press and drag on the gear left the window where it was, and a drag on the empty bar moved it.
- A click opened the settings.
- `Escape` closed the settings and `ctrl+,` reopened them right away.
- The tooltip showed on hover.
- The gear and its hover fill were visible in Neutral Light and Dark.

Seen on Windows 11 on 2026-11-21: the window controls and the bar's drag after the change, a judgment key and paging right after closing the settings the gear opened, and the gear pressed with the tree holding the keyboard, with `Sort ▾` open and with a right-click menu open; never exercised: a shipped non-Neutral theme, the gear during an inline rename, macOS, Linux. Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-c5/results.md`): the gear, its hover fill and its tooltip `Settings Ctrl+,` showed in Neutral dark, Gruvbox Dark and Solarized Light, and a click on the gear during an inline rename opened the settings and closed the field with the name unchanged. The Step 1 checkbox was ticked on the automated criteria and the checks above. Plan: `docs/plans/_archived/20261117-native-title-bar-settings/plan.md`. The `title-bar-tweak` feature then retuned the bar: 13 px text, an 18 px app icon and a gear with a thinner stroke (`icons::SETTINGS_THIN`, 14 px) in a `TITLE_BAR_HEIGHT`-wide, full-height, square-cornered ghost `Button` with no `mr_2` margin, after the window controls' own box. That look was seen and approved only on Windows 11 in a dev build; macOS and Linux are unseen. Plan: `docs/plans/_archived/20261127-title-bar-tweak/plan.md`.

Files: `crates/app/src/main.rs` (`settings_button`, `open_settings`), `crates/app/src/settingsmodal.rs`, `crates/app/src/icons.rs`, `docs/agents/app.md`.

#### TODO

- [ ] On macOS (`mise run app:dev`), open a folder and look at the title bar. Expect the gear flush at the bar's right edge (no `mr_2` margin), its hover fill filling the bar's height with square corners, the 14 px icon not clipped, and the 18 px app icon and 13 px text looking right beside the traffic lights. A press and drag on the gear should not move the window (the bar's `start_window_move`), while the rest of the bar still drags. A click should open the settings and the tooltip should show `Cmd+,`.
- [ ] On Linux, under client-side decorations, open a folder and look at the title bar. Expect the gear flush beside the window controls, its hover fill filling the bar's height with square corners, the icon not clipped, and the 18 px app icon and 13 px text looking right. A press and drag on the gear should not move the window, the rest of the bar should still drag, and a click should open the settings.


### App: real-device check of the OS notification when an import ends while the window is inactive (native-import-notification)

#### Background

The native-import-notification work makes the GPUI app (`crates/app`) post one system-only OS notification when an `Import…` run ends while the main window is not active. The title is `Import finished`, or `Import canceled` after a cancel, and the body is the status line's summary (`import::done_status`). The app also now sets its process identity at startup (`cx.set_app_identity`), which on Windows sets the explicit AppUserModelID `dev.minodisk.handpic`. `mise run ci:local` and the unit tests of `import::done_notification` (the decision and the text) cover the pure part. The toast's actual delivery was never observed, nor was the click activation or the taskbar icon and grouping after the AppUserModelID was set. The step's checkbox was ticked on the automated criteria only. On Windows 11 on 2026-11-22 (results in `docs/plans/_archived/20261122-windows-device-checks-5/learnings.md`) the toast was delivered at the desktop's bottom-right with the header `Handpic`, the title `Import finished` and the status line's summary as its body (`Imported 60 files (3.16 GB)`); its app icon is a generic one, not Handpic's, as `docs/agents/app.md` expects (no icon is registered). Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-c6/results.md`): a cancel with Notepad in front posted `Import canceled` / `Import canceled, 13 files copied`; a finished run posted `Import finished` / `Imported 18 files (676.5 MB)` about 0.9 s after `Run`, and a click on the toast brought the Handpic window to the front; a run with the window kept in front posted nothing for 10 s; no log had a `failed to register AppUserModelID` or `cannot show a system notification` line. `docs/agents/app.md`'s section is now (Measured). The taskbar button's icon and grouping were not seen. Plan: `docs/plans/_archived/20261116-native-import-notification/plan.md`.

Files: `crates/app/src/folderops.rs` (`import_ran`, the deferred post), `crates/app/src/main.rs` (`set_app_identity`), `crates/app/src/import.rs` (`done_notification`), `docs/agents/app.md` (the section "An import's end posts a system-only notification while inactive").

#### TODO

- [ ] On Windows, with the taskbar shown (it is auto-hidden on the 2026-11-27 host, so no instance's button was seen), run `mise run app:dev` and check that the taskbar button's icon and grouping of the running app look unchanged (an existing pin of the exe may no longer group with the running window). If the grouping misbehaves, file a fix issue.

### App: real-device checks of the gpui-kit umbrella crate (native-gpui-kit)

#### Background

`native-gpui-kit` Step 1 made `crates/app` depend on `gpui-kit` `=0.9.1` alone (no direct `gpui-pre`, `gpui-pre-platform`, `gpui-component` or `gpui-kit-assets`), import GPUI through `gpui_kit::*`, start through `gpui_kit::init` / `gpui_kit::open_window`, and optimize the framework crates in the dev profile. The umbrella crate also turns `font-kit`, `x11`, `wayland` and `runtime_shaders` on for `gpui-pre-platform` (read from manifests and sources, not run): before, macOS had no `font-kit` and Linux had neither backend. `mise run ci:local` (879 native tests, clippy) and the `native` CI job cover the build. On Windows a debug launch ran 20 s without a panic. No one has looked at the window on any platform, and macOS and Linux were never run. The Step 1 checkbox was ticked on the automated criteria only. Seen on macOS on 2026-11-26 (results in `docs/plans/_archived/20261126-macos-device-checks-mcp/results.md`): the debug window drew its text (the title bar, the tree, the no-folder message, the status row, the meta pane, the `Sort ▾` / `Filter ▾` buttons) with no shader error on stderr or in the log; the popover menus were not opened. Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-c6/results.md`): with a copy of the real settings store the window restored its saved place (`window: restored on display 0` at the stored bounds, a 1409 x 856 client) and the copy held the same bounds after `q`; the Lucide icons (tree, strip and menu stars, orientation, face focus) and the settings' `Radio`s, `Input`s, `Select`s, `Switch` and `NumberInput` drew in Neutral dark and Gruvbox Dark (the app no longer has a `Checkbox`); `tab` toggled both side panes in the main view and walked the focus between `Move to Trash` and `Cancel` in its dialog. Plan: `docs/plans/_archived/20261116-native-gpui-kit/plan.md`. Files: `crates/app/Cargo.toml`, `crates/app/Cargo.lock`, `crates/app/src/main.rs`, `crates/app/src/theme.rs`, `crates/app/src/icons.rs`, `docs/agents/app.md`.

#### TODO

- [ ] On Linux, in an X11 session and in a Wayland session, run `mise run app:dev` (the build now compiles both backends). Expected: the window opens, draws, and takes the keyboard.

### App: real-device checks of the Appearance tab (mode, shipped themes) (native-themes)

The `native-themes` feature made the GPUI app's theme a setting: Step 2 stored `theme` (mode System / Light / Dark), added a Neutral light palette and an `Appearance` tab; Step 3 vendored gpui-component's 21 theme files (36 themes) and added a light-theme and a dark-theme `Select`. `mise run ci:local` and the unit tests cover the setting rule, the mode resolution, the palette mappings, the `Roles` derivations and the theme-file parsing. Nobody has looked at the result on a real machine: both steps' checkboxes were ticked on the automated criteria only, so Light, System following the OS, the shipped themes' readability, the fixed judgment colors on light surfaces and the pickers' keys were never exercised on screen. Seen on Windows 11 on 2026-11-23 (results in `docs/plans/_archived/20261123-windows-device-checks-mcp-visual/results.md`): Neutral Light, Catppuccin Latte, Tokyo Night and Neutral dark, set through MCP `set_settings`, applied at once to the panes, the strip, the status row, the title bar and the menus; in the light themes a rejected cell's dim was too faint and the filter menu's `Face focus` `Good` green too bright (since fixed by `light-theme-dim-and-menu-green`); System, a restart and the pickers' keys were not run. Seen on macOS on 2026-11-26 (results in `docs/plans/_archived/20261126-macos-device-checks-mcp/results.md`): set through MCP `set_settings`, Light (Neutral) turned the panes, the strip, the title bar and the meta pane light and readable, the stars and the burst badges too. In System mode with Catppuccin Latte and Tokyo Night chosen, switching the OS appearance swapped the app between them live, both ways. Dark stayed Tokyo Night with the OS in light, and a restart restored the theme on the first frame. Not run: the dialogs and the settings box under each theme (no MCP tool opens the settings), and the pickers' keys. Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-c6/results.md`): under Light (Neutral), Catppuccin Latte and Tokyo Night, set through MCP, the settings box (Appearance page) and the `Move to Trash` dialog took each theme and stayed readable; the strip's stars and pick dot read on the light strip, and the label Tags stayed readable on a hovered row in Neutral light and dark. The pickers' keys passed: a click opened the dark theme `Select`, Escape closed the menu only, Space opened it, Down moved, Enter picked (`Tokyo Moon`), Enter on the focused box opened it again, and a second Escape closed the settings. A quit and relaunch with Catppuccin Latte in Light mode came up in Latte (the first frame was not captured). Plan: `docs/plans/_archived/20261115-native-themes/plan.md`.

Files: `crates/app/src/theme.rs`, `crates/app/src/main.rs`, `crates/app/src/settingsview.rs`.

#### TODO

- [ ] On Windows, on a host whose desktop no other session is using, in the Appearance page (`ctrl+,`): choose System and switch the OS appearance while the app runs (also with two non-Neutral themes chosen): the app follows it without a restart. Choose Dark: it stays dark whatever the OS does. (Not run on 2026-11-27: switching the OS appearance changes the shared desktop under other sessions' checks.) In Light, check the tree cursor's ring and the progress bar. With a shipped dark theme (e.g. Tokyo Night) and a shipped light theme (e.g. Catppuccin Latte), check the burst band, the preview's surround taking the darkest of the theme's surfaces (`Roles::preview`; black in Neutral dark, per `preview-theme-background`, plan `docs/plans/_archived/20261118-preview-theme-background/plan.md`) and the strip's file names and failures, plus the reject dim on both themes and the stars and pick dot on the dark one (only the light strip's stars and pick dot were seen on 2026-11-27). Pick Neutral again: the app looks exactly as before (Neutral dark unchanged). Restart: the choice is restored before the window is drawn (restored on 2026-11-27, the first frame not captured). Record what is hard to read in the archived plan's `learnings.md`.
- [ ] On macOS, open the settings (`meta+,`), Appearance: expect the dialogs and the settings box to turn light under Light and to take a shipped dark and a shipped light theme, staying readable. Pickers' keys: Space / Enter open the menu, the arrows move, Enter picks, Escape with the menu open closes the menu only, with it closed closes the settings. (On 2026-11-26 Light, System following the OS with two shipped themes, Dark and the restart were seen, set through MCP.)
- [ ] On Linux, open the settings (`ctrl+,`), Appearance: expect the dialogs and the settings box to turn light under Light and to take a shipped dark and a shipped light theme, staying readable; Dark stays dark whatever the desktop does; a restart restores the choice. Pickers' keys: Space / Enter open the menu, the arrows move, Enter picks, Escape with the menu open closes the menu only, with it closed closes the settings. Check System with `window.appearance()` following the desktop's appearance switch.

### App: real-device check of the catalog-served icons (native-catalog-icons)

#### Background

`native-catalog-icons` made the GPUI app (`crates/app`) serve `star`, `square`, `rectangle-vertical`, `rectangle-horizontal` and `scan-face` from `gpui-kit-assets` instead of its own copies of the Lucide SVGs. `star` and `square` come from the default `Assets` set, and the other three are selected with `icon_assets!`. The app keeps only the three derivatives the catalog lacks: the filled star, the filled square and the frowning `scan-face`. Unit tests cover the asset source: every one of the eight icon paths loads an SVG, each catalog const equals its `IconName` variant's `path()`, a derivative loads its own bytes, and an unknown or empty path loads nothing. `mise run ci:local` and clippy pass. The catalog's SVGs differ from the old copies only in whitespace and in carrying `width="24" height="24"`, so no visible change is expected. Nobody has looked at the rendered icons in the running window, and Step 1's checkbox was ticked on the automated criteria only. Seen on Windows 11 on 2026-11-23 (results in `docs/plans/_archived/20261123-windows-device-checks-mcp-visual/results.md`): the `Filter ▾` menu's star rows (filled and outlined), the orientation rectangles and the `Face focus` icon, and the strip's good and low face icons, were judged OK by the user in Neutral dark; the label squares are gpui-component `Tag`s now and no longer catalog icons. Plan: `docs/plans/_archived/20261116-native-catalog-icons/plan.md`.

Files: `crates/app/src/icons.rs`.

#### TODO

- [ ] On macOS and Linux (any platform at hand), open the `Filter ▾` menu and a scanned folder and confirm the star rows, the orientation rectangles, the `Face focus` faces and the strip's face focus icon on a good and a low frame look right.

### App: real-device check of the strip menu's judgment order and star rows (native-strip-menu-order)

#### Background

`native-strip-menu-order` made the strip's right-click menu in the GPUI app (`crates/app`) follow the Filter menu for its judgment groups. The flag group now runs Pick, Unflag, Reject. The rating group runs from 5 stars down to the unrated item, and each row draws the Filter menu's star icons in place of the `N stars` / `No stars` text. The label group is unchanged. Each item keeps its shortcut, its checked state and its `Action::Judge` action. `context::Item.label` now reuses `menu::Label`, and `main.rs` draws both menus' labels through one `menu_label` helper. Unit tests in `context.rs` assert the new order and the star counts, and a pin test compares the flag, rating and label order with `filter_rows`. `menu.rs`'s tests pass unmodified, and `mise run ci:local` and the PR's GitHub checks pass. Nobody has right-clicked a strip cell in the running app, and Step 1's checkbox was ticked on the automated criteria only. Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-c6/results.md`): on a picked, 3-star, Yellow file the menu read Pick, Unflag, Reject, five rows of 5 to 1 lit stars and a row of five dim stars, Red to Purple then No label, with the checks on Pick, the 3-star row and Yellow and the shortcuts (`P`, `U`, `X`, `5` … `0`, `Ctrl+Alt+1` … `Ctrl+Alt+0`) at the right end; a click on the 4-star row set 4 stars. Plan: `docs/plans/_archived/20261116-native-strip-menu-order/plan.md`.

Files: `crates/app/src/context.rs`, `crates/app/src/main.rs`.

#### TODO

- [ ] On macOS and Linux (any platform at hand), run `mise run app:dev` with `--settings` and `--log` pointing into a test folder (as `docs/agents/app.md` requires, so the real store is not touched). Open a folder and right-click a strip cell of a picked, rated (for example 3 stars), labeled file. Expected: the flag group reads Pick, Unflag, Reject. The rating group shows five rows of 5 down to 1 lit yellow stars, then a row of five dim stars. The label group is Red to Purple, then No label. The checks sit on Pick, the 3-star row and the file's label. Each row shows its shortcut at the right end (`P`, `U`, `X`, `5` ... `1`, `0`, the label keys). Clicking a star row sets that rating.

### App: real-device checks of the drag-resizable strip height (native-strip-resize)

`native-strip-resize` made the thumbnail strip's height in the GPUI app (`crates/app`) draggable by its top edge, stored under the `stripHeight` key of the settings store (default 128 px, 96 to 302 px, the preview at least 240 px), with the cells' image box scaling with the height. Unit tests (`stripheight.rs`, `strip.rs`'s geometry, hit test, range, content width and carried-offset tests, `settings.rs`'s read of `stripHeight`) and `mise run ci:local` cover the arithmetic and the setting. On Windows 11 on 2026-11-21 a drag moved the strip between 96 and 302 px with the current cell staying in view, and the marks were legible at 96 px. Seen on Windows 11 on 2026-11-22 (results in `docs/plans/_archived/20261122-windows-device-checks-resize-scrollbars/results.md`): the cursor turns row-resize on y 802 to 807 under the 1 px line at y 801, which reads on black in Neutral dark, with a cell click and the scrollbar's thumb drag and track clicks still working; at 302 px and 100 % the 404 px thumbnails are drawn at about 1:1 and were legible; every release, over the preview, a pane, the status row or outside the window, stored the height at once (302 `MAX`, 179, 96 `MIN`, 302) and came back at it after a restart; `toggleStrip` hid the strip, its header and its line and brought them back at the dragged 302 px; with 199 stored, `--auto 40` started at 128 and a drag wrote nothing. The 1:1 re-cut after a strip edge drag was seen in batch 7 on the same day (`docs/plans/_archived/20261122-windows-device-checks-7/results.md`, the always-visible scrollbars' box 7), and the same re-cut after a pane drag in this run. The sharpness on a HiDPI display is left. The limits (96 / 302 / 240) were not judged by eye. Plan: `docs/plans/_archived/20261117-native-strip-resize/plan.md`. Files: `crates/app/src/main.rs` (`strip_handle`, `StripDrag`, `drag_strip`, `end_pane_drag`, the wrapper `div` around the middle row and the strip in `render`), `crates/app/src/stripheight.rs`, `crates/app/src/strip.rs` (`Geometry`, `Strip::set_geometry`).

Run each check with `--settings <fresh test store>`, `--index <test index>` and `--log <test file>`, never the real store (except where a check says to restart).

#### TODO

- [ ] On Windows, at 302 px on a HiDPI display, check the thumbnails' sharpness. At 100 % (96 DPI) the 404 px thumbnails are drawn at about 1:1 in the 405 x 270 box and were legible on 2026-11-22; no HiDPI display was at hand.
  - Not run on 2026-11-27 either: the host has one 5120 x 1440 display at 100 %, and changing its scale would disturb the desktop other sessions share.
- [ ] On macOS and Linux, repeat the hover, drag, scaling, restart, 1:1 and hide / show checks above. CI only builds these platforms.

### App: real-device checks of the always-visible scrollbars

#### Background

The `native-scrollbars-always` feature made `theme::apply` set the GPUI app's theme `scrollbar_mode` to `ScrollbarMode::Always` (in `theme.rs`'s `finish`). The folder tree's bar, the strip's `StripBar`, the meta pane's bar and the dialog bodies' bars now show at rest and take a press without scrolling first. The mode is global, so the settings modal's lists, the `Sort ▾` / `Filter ▾` popovers, `PopupMenu` and `Select` lists show their bar when they overflow too. A unit test on a plain `Theme` and `mise run ci:local` cover that the mode is `Always` after a vendored config. Nobody has watched the running window: the bars' look and drag were never exercised. gpui-base 0.9.1 still skips a bar whose content fits, so a short folder should show no bar. Plan: `docs/plans/_archived/20261117-native-scrollbars-always/plan.md`. The `native-scrollbar-gutter` feature then reserved the bars' 16 px track instead of leaving them over content: the tree row's right padding and the meta pane's body padding (`theme::SCROLLBAR_TRACK`) and `stripheight::GUTTER`, a 9 px band under the strip's cells. `mise run ci:local` and the unit tests (`SCROLLBAR_TRACK` against gpui-base's `Scrollbar::width()`, `stripheight::dragged` with the gutter) cover the arithmetic; the on-screen result was never exercised, and both features' checkboxes were ticked on the automated criteria only. Plan: `docs/plans/_archived/20261117-native-scrollbar-gutter/plan.md`. On Windows 11 on 2026-11-22 (results in `docs/plans/_archived/20261122-windows-device-checks-7/results.md`) the tree's, the strip's, the meta pane's and an overflowing `Import…` dialog body's bars showed at rest, and the settings' list, a `PopupMenu` and a `Select` list showed theirs; dragging the tree's, the strip's and the dialog body's thumbs and clicking their tracks scrolled them (the strip's thumbnails loading); with three cells and the tree collapsed no bar was drawn and presses reached the cells and the rows; nothing lay under the tree's thumb at rest, hovered or dragged, the badge's pill ending 16 px from the pane's edge and 7 px from the resting thumb (x 218-223), and a press on the pill's right end selected its row; the meta pane's values ended 7 px left of its thumb, and no `Import…` text lay under that dialog's bar; the strip's bar sat under the names with nothing under its thumb, a burst's band included, and a press and a right press on a name band selected the cell and opened its menu; a short folder left an empty 9 px band, the header's line stayed at y 801 from folder to folder, the edge drag stopped at `MIN`, `MAX` and `PREVIEW_MIN`, a 1:1 crop was re-cut after a drag, and a 603 px window's filter menu fitted above the header; the bars looked acceptable in Neutral dark, Neutral light and Catppuccin Mocha. Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-c6/results.md`): in a 637 px window a drag of the meta pane's thumb scrolled it and a press on its track above the thumb scrolled it back, with no wheel first; an error line in the pane's notes wrapped with its ink 13 px from the pane's right edge (the glyph's side bearing plus the 12 px of `pr_3`). Seen on Windows 11 on 2026-11-28 (results in `docs/plans/_archived/20261129-windows-device-checks-fixes/results.md`): against a debug build of the commit before `d8fc4a39` on the same `subst` drive and tree, the tree pane differed only in its three count pills, each exactly 4 px further left; rows, text and icons were the same pixels. What is left open is in the boxes below.

Files: `crates/app/src/theme.rs` (`finish`, `apply`, `SCROLLBAR_TRACK`), `crates/app/src/main.rs` (`tree_pane`, `meta_pane`, `render`), `crates/app/src/stripbar.rs` (`StripBar`), `crates/app/src/stripheight.rs` (`GUTTER`, `dragged`), `crates/app/src/modal.rs` (`shell`), `docs/agents/app.md` ("The strip, the tree and the meta pane draw the theme's scrollbar").

#### TODO

- [ ] On Windows, in System mode on the Appearance page, change the OS appearance (light / dark) and look at the bars. Expect the bar's look to stay acceptable. (Neutral dark, Neutral light and Catppuccin Mocha chosen on the page were judged acceptable on 2026-11-22.)
  - Not run on 2026-11-27: switching the OS appearance changes the desktop other sessions share.
- [ ] On macOS and Linux, check that the tree's, the strip's, the meta pane's and an overflowing dialog body's bars show at rest and that a thumb drag and a track click scroll each without scrolling first, that nothing lies under the bars (the 16 px track and the strip's 9 px gutter), that the meta pane's notes and errors keep 12 px from its right edge, and that the bars look acceptable in a light and a dark theme and under System following the OS appearance.

### App: real-device checks of the strip's header row with Sort and Filter (native-strip-header)

#### Background

`native-strip-header` moved `Sort ▾` and `Filter ▾` of the GPUI app (`crates/app`) from the status row to a new 32 px header row on the strip's top edge. The resize handle now sits on the header's top edge. The status row is pinned to 30 px (`STATUS_ROW_HEIGHT`), and the popover's height cap is `menu_max_height` less the strip pane's height. `stripheight::dragged` takes the pane's wanted height and takes `HEADER` off itself. `stripHeight` still means the cells' area height. CI, the `stripheight.rs` unit tests, the unchanged `companion.rs` / `pager.rs` tests and `mise run ci:local` cover the arithmetic and the build. The layout, the popover's placement and the drag were never seen in the running window. The step was ticked on the automated criteria only. macOS and Linux are covered by the CI build only. Plan: `docs/plans/_archived/20261117-native-strip-header/plan.md`. On Windows 11 on 2026-11-22 (results in `docs/plans/_archived/20261122-windows-device-checks-7/results.md`) the header showed `Sort ▾` and `Filter ▾` at its right end; each menu opened upward from its button and closed on a second press, a press outside and `escape`; the filter button was lit under a filter, its border going to `input` while hovered, and the sort button was dimmed and inert in a JPEG-only folder; in a 603 px window with the strip as tall as allowed the long filter menu stayed inside the window, scrolled and toggled from its button, unclipped; the resize cursor (read with `GetCursorInfo`) showed on y 802-806, the 5 px under the 1 px line at y 801, and the button's hand cursor began at y 808; the drag stopped at `MIN`, `MAX` and `PREVIEW_MIN`; at 128 the image box was 144 x 96; a press, a right press and a wheel on the header selected, opened and scrolled nothing; `toggleStrip` hid the header and closed an open menu, the status row stayed 30 px with the circle shown and gone, and a filter showed `n / shown (all)`; the default window's preview canvas measured 1158 x 767 (1160 x 768 with the pane borders and the header's line), not the 1160 x 810 inferred, the status row 30 px and the header 32 px. What is left is the macOS and Linux box below.

Files: `crates/app/src/main.rs` (`strip_header`, `status_row`, `menu_button`, `change_panels`), `crates/app/src/stripheight.rs` (`HEADER`, `dragged`), `docs/agents/app.md`.

Run each check with `--settings <fresh test store>`, `--index <test index>` and `--log <test file>`, never the real store.

#### TODO

- [ ] On macOS and Linux, repeat the header, popover, handle, drag and `toggleStrip` checks above. CI only builds these platforms.

### App: real-device checks of the packages the Package workflow builds (gpui-packaging)

The `gpui-packaging` feature added the manual `Package` workflow and `tools/package/` scripts. CI covers building, `hdiutil verify` and `codesign --verify` of the DMGs, the silent install, upgrade and uninstall of the setup `.exe` on an elevated runner, `install.sh` under a throwaway `HOME` (including the wrong-digest refusal), and `apt` installing and removing the `.deb`. Never exercised: the local mise package tasks on a real machine, a launch from any package, Gatekeeper's first-launch prompt, the absence of a UAC prompt for a standard Windows user (the hosted runner is elevated), the Start menu entry, the desktop menu entry and window icon matching on Wayland and X11, and the Vulkan-less GL fallback. Plan: `docs/plans/_archived/20261117-gpui-packaging/plan.md`. Seen on macOS on 2026-11-26 (results in `docs/plans/_archived/20261126-macos-device-checks-mcp/results.md`): `mise run app:package:macos` built `Handpic-2.1.0-macos-arm64.dmg` (the name carries the crate's version, not `0.0.0`); it opened and the copied app started. Gatekeeper's first-launch prompt cannot be reproduced with a local build, which carries no `com.apple.quarantine` attribute (only `com.apple.provenance`). `spctl --assess` rejects the ad hoc signed app. The native-release Step 5 install docs (`README.md`, `docs/humans/usage.md` and the `.ja.md` pairs) were written without a macOS or Linux machine. Plan: `docs/plans/_archived/20261121-native-release/plan.md`.

Files: `mise.toml`, `tools/package/macos.sh`, `tools/package/windows.sh`, `tools/package/linux.sh`, `crates/app/packaging/windows/handpic.iss`, `crates/app/packaging/linux/install.sh`, `crates/app/packaging/linux/control`, `README.md`, `README.ja.md`, `docs/humans/usage.md`, `docs/humans/usage.ja.md`.

#### TODO

- [ ] On macOS, with a `Handpic-<version>-macos-<arch>.dmg` that carries the quarantine attribute (a downloaded one; a local `mise run app:package:macos` build has none), drag `Handpic.app` to `Applications` and start it. Gatekeeper asks for the ad hoc signed app's first launch to be allowed under System Settings, Privacy & Security. Expect the app to start. (The local build, the DMG and the launch passed on 2026-11-26.)
- [ ] On Windows, install Inno Setup 6 (`winget install JRSoftware.InnoSetup`), then run `mise run app:package:windows`. Expect `crates/app/target/release/Handpic-0.0.0-windows-x64-setup.exe` and `Handpic-0.0.0-windows-x64.zip`. As a standard (non-admin) user, run the setup. Expect no UAC prompt, the app under `%LOCALAPPDATA%\Programs\Handpic`, and a Start menu entry `Handpic` that starts it. Run the setup again silently (`/VERYSILENT /SUPPRESSMSGBOXES /NORESTART`) and expect no prompt. Uninstall from Settings, Apps.
  - Not run on the 2026-11-27 host: it installs Inno Setup and a per-user Handpic under `%LOCALAPPDATA%\Programs\Handpic`, where the host's own Handpic install lives.
- [ ] On Linux x86_64 with `dpkg-dev` and the GPUI apt list installed, run `mise run app:package:linux`. Expect `crates/app/target/release/Handpic-0.0.0-linux-x64.tar.gz`, `install.sh` and `handpic_0.0.0_amd64.deb`. Run `sh install.sh <tarball> <its sha256sum>`, then start Handpic from the desktop menu on a Wayland and an X11 session. Expect the window to show the Handpic icon (matched by `dev.minodisk.handpic`). Install the deb with `sudo apt install ./handpic_0.0.0_amd64.deb`, start it from the menu, and remove it with `sudo apt remove handpic`. If a machine without a Vulkan driver is at hand, check that the app still starts (wgpu's GL fallback through `libEGL`).
- [ ] On Linux, with a Riffle deb already installed (`dpkg -l riffle`), run `sudo apt install ./handpic_<version>_amd64.deb`. Expect apt to keep Riffle installed (no removal, no `Replaces` / `Conflicts` prompt, no file overwrite), both launchable, and `dpkg -s handpic` to show `libegl1` in `Depends`. (No `Conflicts` / `Replaces: riffle` was decided from the packaging alone in `docs/plans/_archived/20261127-deb-libegl1-no-replaces/plan.md`.)
- [ ] On a Mac with macOS 15 or later, download the latest release's `Handpic-<version>-macos-arm64.dmg` with a browser, drag `Handpic.app` to `/Applications` and open it. Expect Gatekeeper to block it, and System Settings, Privacy & Security, Open Anyway to let it start, as `README.md` / `docs/humans/usage.md` "Installing" (and their Japanese pairs) say.
- [ ] On Linux, run the `install.sh` command of the usage guide against a release's `SHA256SUMS`. Expect `~/.local/bin/handpic` to start from the desktop menu.


### App: real-device check of the screenshot tool's failed-capture path on Linux (native-qa)

#### Background

The `native-qa` feature added a `screenshot` MCP tool, listed only in a `--features screenshot` build of `crates/app`. Its Done-when says a failed capture (Linux's "not implemented for this platform", a lost device) is a tool error with a message, not a panic. The capture was exercised on Windows only. There was no Linux host, so the error path was reasoned about from the code, and no CI job builds or runs the feature on Linux. Plan: `docs/plans/_archived/20261118-native-qa/plan.md`. Files: `crates/app/src/main.rs` (`screenshot`), `crates/app/src/screenshot.rs` (`capture`).

#### TODO

- [ ] On Linux, build the app with `--features screenshot` (`cargo run --features screenshot -- --mcp-port <port>` with `mcpEnabled` on), call the `screenshot` tool through the MCP endpoint, and expect a tool error carrying `render_to_image`'s message ("not implemented for this platform"), the app still running and the window still drawing, not a panic or a bridge timeout.

---

### App: real-device check of the default window's centering on the visible area (todo-ten-closeouts)

#### Background

`todo-ten-closeouts` Step 5 replaced `Bounds::centered` for the default window with `session::default_bounds(primary, workspace)`, which centers 1600x1000 in the primary display's visible area. On Windows (`cfg!(windows)` in `window_placement`) it subtracts the visible area's offset from the display's corner, because GPUI's Windows backend hands the bounds to `SetWindowPlacement` as workspace coordinates. The earlier measurement (one 5120x1440 display, a 62 px left taskbar) put the window 93 px right of the display's center: 31 px (the visible area's center offset) plus the taskbar's 62 px. The unit tests in `crates/app/src/session.rs` and the PR's GitHub checks cover the formula; the window's real rectangle was not read at the time, because no local build was made on that host. Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-c7/results.md`): with the taskbar docked left and a fresh `--settings` store, the window measured 1616x1008 outer (client 1600x1000), centered to the pixel horizontally at x 2591 and within the frame's 3.5 px vertically, 31 px right of the display's center, no longer 93 px; the result is recorded under "A launch restores the last folder and the window" in `docs/agents/app.md`. Plan: `docs/plans/_archived/20261123-todo-ten-closeouts/plan.md`.

Files: `crates/app/src/session.rs` (`default_bounds`), `crates/app/src/main.rs` (`window_placement`), `docs/agents/app.md` ("A launch restores the last folder and the window").

#### TODO

- [ ] On Windows 11, with no `windowBounds` used (`--auto 3 <folder>`, a fresh `--settings` store), open the app with the taskbar at the bottom and read the window's outer rectangle (`GetWindowRect` or a screenshot). Expect the 1600x1000 client centered in the visible area (the display less the taskbar), within the frame's few px. (Not run on 2026-11-27: the host's taskbar setting is the user's; the left-docked case passed.)

---

### App: real-device checks of the update flow on macOS, Linux and a standard Windows account (native-updater)

The `native-updater` feature gave the app a launch check, an Updates page, and an update path per install kind (`self_update` for the portable ZIP and the tarball, the staged setup for Inno Setup, a staged swap of the whole bundle for a `.app`, and a notice with the release page for a deb). CI and the engine's tests cover the updater against a fake GitHub API (the policy table, a ZIP and a `.tar.gz` update, a bundle swap in a temp folder, every digest and signature failure, the setup's staging and both verifications) and, for Inno Setup, a `/WAITPID` and `/RELAUNCH` upgrade on the Windows runner. On the developer's Windows PC the portable ZIP and Inno Setup rows were measured from rc.1 to rc.2 on the test feed `minodisk/handpic-update-test`. Never exercised: the `.app`, tarball and deb paths on a real machine (no macOS or Linux machine was at hand), the real `codesign` swap outside CI, a standard Windows account (the PC's token was non-elevated but the hosted runner is elevated), a real network cut (offline was simulated with `HTTPS_PROXY=http://127.0.0.1:9`), and the gpui-kit matrix rows "a release published mid-install" and "interrupted install, failed relaunch, or downgrade". The dry run with the production key on the real feed `minodisk/handpic` (2026-11-21, the native-release plan's Step 4, `v2.0.0-rc.1` and `v2.0.0-rc.2` kept as prereleases) measured the portable ZIP and Inno Setup rows again on the same Windows PC and answered none of the boxes below, which stay open (no macOS or Linux machine; the standard account, the real network cut and the skipped matrix rows were not run). See "The rc dry run on the real feed" in `docs/plans/20261109-gpui-port/packaging-updater.md`. The rcs on the real feed can serve these boxes in place of the test feed. Test builds come from a `Package` run with `update_test_repo` set and `tools/package/test-release.sh` (see `docs/agents/app.md`). Plan: `docs/plans/_archived/20261118-native-updater/plan.md`.

Files: `crates/engine/src/update.rs`, `crates/app/src/update.rs`, `crates/app/src/main.rs`, `crates/app/src/settingsview.rs`, `tools/package/test-release.sh`, `docs/plans/20261109-gpui-port/packaging-updater.md`.

#### TODO

- [ ] On macOS, with an rc.1 `Handpic.app` in `/Applications` and rc.2 on the test feed, launch it. Expect the Updates page to go `Checking`, `Downloading`, `Verifying`, `ReadyToRestart` without a click, only `Handpic.app` left in `/Applications`, and `Restart Now` to log the three `quit:` drain lines and reopen the bundle as rc.2. Record whether Gatekeeper prompts after the swap and whether the folder-access grants survive it.
- [ ] On macOS, open the same rc.1 build from the mounted DMG or from `~/Downloads` (translocated). Expect `Failed` with the "move Handpic.app to /Applications" message and nothing changed.
- [ ] On Linux, with an rc.1 tarball install from `install.sh` and rc.2 on the test feed, launch it. Expect the same phases without a click, the pane's note, and `Restart Now` to log the three `quit:` drain lines and come back as rc.2 (through the path read at launch, not the ` (deleted)` one). A second launch within the hour must not check (`updateCheckedAt`).
- [ ] On Linux, with an rc.1 deb install (`/usr/lib/handpic`), launch it. Expect the notice with `Open Release Page`, which opens the release in the browser, and nothing installed.
- [ ] On Windows, as a standard (non-admin) user, with an rc.1 Inno Setup install and rc.2 staged, quit plainly and then use `Restart Now`. Expect no UAC and no SmartScreen prompt, rc.2 installed, and a relaunch only after `Restart Now`.
- [ ] On any platform, cut the network for real (disable the adapter) at launch and on `Check for Updates`. Expect the app to stay usable and `Failed` to be retryable. On the Updates page, check that `Check for Updates` is disabled while a check runs and that `Open Release Page` opens the browser (the page's click paths were never driven).
- [ ] On a real machine, try the rows the rehearsal skipped: publish a release while an install is downloading, interrupt an install, and a failed relaunch, and note what is left launchable (the engine claims no rollback beyond the `.app` bundle mode's restore of the old bundle).

### App: real-device check of Handpic installed beside Riffle 1.10.0 on Windows (native-release)

#### Background

The native-release rc dry run (`v2.0.0-rc.1` / `v2.0.0-rc.2` on `minodisk/handpic`, 2026-11-21) measured the portable ZIP and Inno Setup rows on one Windows PC. Only the coexistence of the two installs was seen. Never exercised: what the two uninstall entries and Start menu shortcuts look like with Riffle 1.10.0 installed and used. The user left the row Unverified. Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-c7/results.md`): Riffle 1.10.0 and Handpic 2.1.0 are installed side by side with two uninstall entries (`Riffle`, `dev.minodisk.handpic_is1`), only Handpic has a Start menu shortcut; nothing was uninstalled. The settings seeding from Riffle's `settings.json` this item once also covered no longer exists: `drop-tauri-settings-seed` removed it, and a new store is seeded only from `--import-settings` (plan: `docs/plans/_archived/20261214-drop-tauri-settings-seed/plan.md`). Plan: `docs/plans/_archived/20261121-native-release/plan.md`. Record: "The rc dry run on the real feed" in `docs/plans/20261109-gpui-port/packaging-updater.md`.

Files: `crates/app/packaging/windows/handpic.iss`, `docs/plans/20261109-gpui-port/packaging-updater.md`.

#### TODO

- [ ] On Windows with Riffle 1.10.0 installed and used, install Handpic from `Handpic-2.0.0-rc.1-windows-x64-setup.exe` (or a later release). Expect two uninstall entries and two Start menu shortcuts, each removable on its own, and Handpic's first launch to start from the default settings (it no longer takes anything from Riffle's `settings.json`).

---

### App: the Inno Setup uninstaller leaves the update staging folder (native-release)

#### Background

Observed in the native-release rc dry run (2026-11-21): after an uninstall from Settings, Apps, the staging folder `<cache dir>\dev.minodisk.handpic\update` still held the staged rc.2 setup and its ZIP. `handpic.iss` now deletes it through an `[UninstallDelete]` entry and keeps the index, settings and logs; the uninstall itself is not yet checked. Inno Setup records the entry in the uninstall log at install time, so only an install that a setup built with the entry has installed or upgraded deletes the folder. Plan: `docs/plans/_archived/20261121-native-release/plan.md`.

Files: `crates/app/packaging/windows/handpic.iss`, `docs/agents/app.md`, `docs/plans/20261109-gpui-port/packaging-updater.md`.

#### TODO

- [ ] Pending manual check, on Windows: with an Inno Setup install made by a setup built with the `[UninstallDelete]` entry and an update staged by it, uninstall from Settings → Apps and confirm `%LOCALAPPDATA%\dev.minodisk.handpic\update` is gone while `index.sqlite`, `settings.sqlite` and the logs remain. Once checked, record the result in the rc dry run section of `docs/plans/20261109-gpui-port/packaging-updater.md` and replace the **Unverified** note in the Inno Setup rule of `docs/agents/app.md`.

---

### App: real-device checks of the capital executable name (`Handpic.exe`, `Contents/MacOS/Handpic`)

#### Background

The `capital-exe-name` feature ships the Cargo bin `handpic` as `Handpic.exe` in the Windows portable ZIP and the Inno Setup install, and as `Contents/MacOS/Handpic` in `Handpic.app`; Linux keeps `handpic`. The engine's updater now looks the executable up in an archive by a fixed name per install kind (`Handpic/Handpic.exe`, `Handpic/bin/handpic`) instead of the running exe's own file name, and writes it onto the running exe's path, so a portable `handpic.exe` keeps its name. The unit tests cover the lookup and the kept name, `mise run app:package:windows` was run locally and its ZIP listed, and a throwaway Inno Setup script showed an upgrade writes the new casing (`x.exe` then `DestName` `X.exe` left `X.exe`). Nobody ran a real upgrade over a 2.0.0 Inno Setup install or the macOS bundle's update. A 2.0.0 portable copy is expected to fail its update (it looks for `Handpic/handpic.exe`) and to be reinstalled by hand, as accepted. Seen on macOS on 2026-11-26 (results in `docs/plans/_archived/20261126-macos-device-checks-mcp/results.md`): the DMG of `mise run app:package:macos` passed `hdiutil verify`. Its `Handpic.app`, copied to `~/Applications`, held `Contents/MacOS/Handpic`, passed `codesign --verify --strict` (ad hoc, identifier `dev.minodisk.handpic`) and launched. The update from a 2.0.0 bundle was not run (it needs a test feed). Seen in the v2.1.0 `Release` run 45712125456 on 2026-11-25 (after #1241's merge `3bafc9b`), which ran `package.yml` through `workflow_call`: its Windows job's log listed `Handpic.exe` in the installed folder and `Handpic\Handpic.exe` in the extracted ZIP, and the published v2.1.0 assets (`SHA256SUMS` checked) hold `Handpic/Handpic.exe` in the portable ZIP and `Handpic.app/Contents/MacOS/Handpic` in both macOS tarballs. Seen on Windows 11 on 2026-11-28 (results in `docs/plans/_archived/20261129-todo-ci-checks/results.md`): two portable copies of a 2.2.1-rc.1 test build (`Package` run 46152476113), one with the exe renamed to `handpic.exe` and one left `Handpic.exe`, each with its own `--settings`, `--index`, `--log` and `--mcp-port`, were offered 2.2.1-rc.2 (`Package` run 46152478884) from a test feed published by `tools/package/test-release.sh` to `minodisk/handpic-update-test`, logged `update: installed` within 5 s, and after `Restart Now` ran 2.2.1-rc.2 under the same file name. A 2.0.0 portable copy (`Handpic-2.0.0-windows-x64.zip` of the v2.0.0 release, isolated the same way) was offered 2.2.0 on the real feed and logged `update: install failed: ZipError: specified file not found in archive` (the Updates page shows `Update failed: <message>`); its exe stayed 2.0.0. Both relaunched rc copies came up without the launch's arguments, on the default settings store and index. Plan: `docs/plans/20261123-capital-exe-name/plan.md`.

Files: `tools/package/windows.sh`, `crates/app/packaging/windows/handpic.iss`, `tools/package/macos.sh`, `crates/app/packaging/macos/Info.plist`, `mise.toml` (`[tasks."app:bundle:macos"]`), `crates/engine/src/update.rs` (`portable_asset`, `install`).

Test copies get their own `--settings`, `--index`, `--log` and `--mcp-port`, and are quit by their own PID, never by image name. `Restart Now` relaunches the exe without the launch's arguments (seen on 2026-11-28: both relaunched copies opened the default settings store and index), so quit a test copy by its PID rather than relaunching it when the default store must stay untouched.

#### TODO

- [ ] On Windows 11, over a real 2.0.0 Inno Setup install, run the new setup by hand, then (on another 2.0.0 install) through the updater with `Restart Now`. Expect `Handpic.exe` (and no `handpic.exe`) in `%LOCALAPPDATA%\Programs\Handpic`, the Start menu shortcut starting it, Settings → Apps showing Handpic with its icon, the relaunch starting the new version, and the uninstall removing the folder's files and the entry.
- [ ] On macOS, a 2.0.0 `Handpic.app` in `/Applications` updates to the new bundle from a test feed (`tools/package/test-release.sh`) and restarts into it. (The DMG's launch, `Contents/MacOS/Handpic` and `codesign --verify --strict` passed on 2026-11-26.)

### App: real-device check of the Windows one-line install script (install-scripts)

#### Background

The `install-scripts` feature added `install.sh` (macOS / Linux) and `install.ps1` (Windows) at the repository root, as the primary install method in `README.md` and `docs/humans/usage.md` (and their `.ja.md` pairs). `install.ps1` downloads the latest release's `Handpic-<version>-windows-x64-setup.exe` and `SHA256SUMS`, checks the digest with `Get-FileHash`, and runs the Inno Setup silently. The macOS and Linux scripts were run for real (macOS arm64 against release v2.0.1; Linux in a `debian:stable-slim` container) and `mise run ci:local` passed. At the time `install.ps1` was neither run nor parsed: `pwsh` is not on the development Mac, and CI has no PowerShell check. Never exercised: the install itself, the absence of a SmartScreen warning on the setup and on the first launch, and the `irm | iex` behavior in Windows PowerShell 5.1 and PowerShell 7. Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-c7/results.md`): in Windows PowerShell 5.1, a local copy of `install.ps1` with a wrong digest piped to `iex` downloaded `SHA256SUMS` and the setup, then threw `Checksum mismatch for Handpic-2.1.0-windows-x64-setup.exe; nothing installed.`; the session went on, `$ErrorActionPreference` and `$ProgressPreference` were unchanged, `Handpic.exe` was untouched and no `handpic-install-*` folder was left. Plan: `docs/plans/_archived/20261124-install-scripts/plan.md`.

Files: `install.ps1`.

#### TODO

- [ ] On Windows (x64, in Windows PowerShell 5.1 and again in PowerShell 7), run `irm https://raw.githubusercontent.com/minodisk/handpic/main/install.ps1 | iex`. Expect the download and install lines, then `%LOCALAPPDATA%\Programs\Handpic\Handpic.exe` with `unins000.exe` beside it, the Start menu shortcut and the `HKCU` uninstall entry. Expect no SmartScreen warning on the setup or on the first launch of `Handpic.exe`. (Not run on 2026-11-27: it would replace the user's own install.)
- [ ] On Windows with PowerShell 7, repeat the forced failure (a wrong digest in a local copy of `install.ps1` piped to `iex`). Expect the error to print and the shell to stay open, and `$ErrorActionPreference` and `$ProgressPreference` to be unchanged in the session afterwards. (Passed in Windows PowerShell 5.1 on 2026-11-27; PowerShell 7 is not installed on that host.)
- [ ] On Windows 11 on Arm (if one is at hand), run the same one-liner. Expect the x64 setup to install and start (the setup allows `x64compatible`).

### App: real-device check of the group threshold setting (all-faces-check Step 4)

`all-faces-check` Step 4 added the `groupMinFaces` setting (2 to 20, default 5 when it was added, 2 since `core-analysis-closeouts`) to the GPUI app's (`crates/app`) settings modal, Culling page, as `Faces in a group photo` under the auto-advance switch. Pass 3 takes its threshold from it, and lowering it re-lists the open folder so pass 3 runs on the rows that now qualify. Unit and scan-level tests plus CI cover the parse, the range, the visibility rule and the lowering trigger. Nobody has driven the number field in the running app. The step was ticked on the automated criteria only. gpui-component's own number field was not used, because it commits on every keystroke. This is a custom `NumberInput` committed on Enter, blur or a step. Plan: `docs/plans/_archived/20261123-all-faces-check/plan.md`. Files: `crates/app/src/settingsview.rs`, `crates/app/src/main.rs` (`set_group_min_faces`). Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-c7/results.md`): through the MCP tools, `group_min_faces` was 5 on a fresh store, `set_settings` with 3 started `checking faces 0/4` at once and pass 3 filled exactly the four rows whose `faces_group` was 3 or 4, 25, 1 and a string were refused with the value in force kept, and 3 survived a restart; the field itself was not driven. Seen on Windows 11 on 2026-11-28 (results in `docs/plans/_archived/20261129-windows-device-checks-fixes/results.md`): typing `3` and Enter applied it (`group threshold: 5 -> 3`); `25` and `1` with Enter showed `Faces in a group photo must be a whole number from 2 to 20.` with the field back to 3; `4` and Escape committed and closed the settings; typed digits rated nothing. The `-` / `+` buttons changed only the field's text and applied nothing, because gpui-base 0.9.1's `InputState::new` sets a step of 1, which steps the text silently and never emits the step event.

#### TODO

- [ ] On Windows, open the settings (`ctrl+,`), Culling page, and press `Faces in a group photo`'s `-` / `+`. Expected: each steps by one within 2 to 20 and applies at once (a `group threshold:` log line per step). (On 2026-11-28 they changed only the text; re-check after the fix in `docs/plans/_archived/20261129-windows-device-checks-fixes/plan.md`. Typing, Enter, the refusals, Escape and the digits passed.)
- [ ] On macOS and Linux, open the settings (`meta+,` on macOS, `ctrl+,` on Linux), Culling page. Expected: `Faces in a group photo` under the auto-advance switch shows 2 on a fresh store; typing `3` and Enter (or Tab away) applies it and, with a folder open, the status line shows `checking faces` only when some frame's `faces_group` is 3 or 4; `-` / `+` step by one within 2 to 20 and apply at once; typing `25` or `1` and Enter shows the refusal in the status line and the field goes back to the value in force; Escape in the field commits it and closes; typed digits are not taken as shortcuts; the value survives a restart.

### App: real-device check of the all-faces meta rows and the strip's closed-eyes mark (all-faces-check Step 5)

`all-faces-check` Step 5 added to the meta pane's `Analysis` group the rows `Similar faces`, `Faces judged`, `Faces with closed eyes` and `Faces with soft eyes`. The three counts are read through the group threshold's visibility rule (`group::shown`) and hidden on a frame under the gate. It also widened the strip cell's closed-eyes mark (`mark::closed_eyes_mark`) to turn on for a closed count of at least 1. Unit tests cover the row builders and the pure rule. No test paints the pane or the cell, and the counts were never compared with a real group photo folder. The step was ticked on the automated criteria only. Plan: `docs/plans/_archived/20261123-all-faces-check/plan.md`. Files: `crates/app/src/meta.rs`, `crates/app/src/mark.rs`, `crates/app/src/main.rs`. Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-c7/results.md`): on `_DSC2914` (`Similar faces` 3) at threshold 3 the `Analysis` group ended with `Faces judged 1`, `Faces with closed eyes 0` and `Faces with soft eyes 1`, and at 4 only `Similar faces 3` showed; that folder held no closed count, and the counts were not judged against the photos.

#### TODO

- [ ] On Windows, open a real group photo folder (for example a team-sport ARW folder) and let the scan finish (`checking faces` gone from the status line). Expected: on a frame whose `Similar faces` is at or above `Faces in a group photo`, `Faces judged`, `Faces with closed eyes` and `Faces with soft eyes` agree with what the photo shows (blinks counted, a soft back row counted), and on a frame whose closed count is at least 1 the amber `eye-off` mark sits on the strip cell and goes when the number is raised past its `Similar faces`.
- [ ] On macOS and Linux, open a real group photo folder and let the scan finish (`checking faces` gone from the status line). Expected: on a frame whose meta pane `Similar faces` is at or above `Faces in a group photo`, the `Analysis` group ends with `Faces judged`, `Faces with closed eyes` and `Faces with soft eyes` that agree with what the photo shows, and the amber `eye-off` mark sits on the strip cell exactly when that closed count is at least 1 or the judged face is closed; on a frame under the number only `Similar faces` shows and no mark comes from the counts; raising the number past a marked frame's `Similar faces` hides its count rows and its counts' mark at once, lowering it back brings them back.

### App: real-device check of the Anyone closed / Anyone soft filter items (all-faces-check Step 6)

`all-faces-check` Step 6 added `Anyone closed` and `Anyone soft` to the filter menu's `Eyes` section (stored and MCP names `anyone_closed` / `anyone_soft`). They pass a frame whose closed (soft) count, read through the group threshold's visibility rule, is at least 1, and are OR-ed with the section's other items. Unit tests cover the predicate, the stored round trip, the menu rows and the `companion.rs` cases. No test drives the items through a real scan, and the judged readings were never compared with a real group photo folder. The step was ticked on the automated criteria only. Plan: `docs/plans/_archived/20261123-all-faces-check/plan.md`. Files: `crates/app/src/filter.rs`, `crates/app/src/menu.rs`, `crates/app/src/main.rs`. Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-c7/results.md`): through the MCP tools, `Anyone soft` kept the 2 frames with a soft count of 1 at threshold 3 and none at 4, `Anyone soft` with `Open` kept 19 at 3 (17 at 4), `Anyone closed` kept none (no closed count in that folder), and the threshold and the `anyone_soft` check survived a restart; the readings were not judged against the photos.

#### TODO

- [ ] On Windows, open a real group photo folder whose frames hold a closed count, let the scan finish (`checking faces` gone from the status line), then check `Filter ▾` > `Eyes` > `Anyone closed`. Expected: the strip narrows to the frames whose meta pane `Faces with closed eyes` is at least 1; judge each `Anyone closed` and `Anyone soft` reading against the photo (a real blink or soft face, or a false reading worth noting).
- [ ] On macOS and Linux, open a real group photo folder, let the scan finish (`checking faces` gone from the status line), then check `Filter ▾` > `Eyes` > `Anyone closed`. Expected: the strip narrows to the frames whose meta pane `Faces with closed eyes` is at least 1 (each a real blink on some face, or a false closed reading worth noting), no frame whose `Similar faces` is under `Faces in a group photo` stays; `Anyone soft` likewise against `Faces with soft eyes`; adding `Open` widens the strip to those frames plus the open-eyed ones; raising the number in the settings past a shown frame's `Similar faces` hides it at once; the checks survive a restart.

### App: real-device checks of the settings layer under the title bar (settings-under-title-bar)

#### Background

The `settings-under-title-bar` feature moved the settings layer below the title bar: the layer's wrapper in `Handpic::render` is `absolute` with `top(TITLE_BAR_HEIGHT)`, `left_0`, `right_0` and `bottom_0`, so the title bar (app icon, "Handpic", the folder's name, the gear, the window drag, the traffic lights / window controls) stays drawn and usable while the settings are open. CI and `mise run ci:local` cover the build and a UI test (`the_settings_layer_lies_under_the_title_bar_and_fills_the_rest`) of the layer's bounds, which also clicks the title bar's folder-name overlay with the settings open and finds them still open. The OS-level window drag, the traffic lights, the window controls, the gear while open (inferred from `open_settings` returning while open, not tested), a shortcut capture under way surviving a title bar press, and a file drop on the title bar (inferred from the hit test, no guard, recorded as Inferred in `docs/agents/app.md`) were never exercised on a device. Seen on Windows 11 on 2026-11-28 (results in `docs/plans/_archived/20261129-windows-device-checks-fixes/results.md`): with the settings open, real clicks on minimize and maximize and a drag of the bar (and back) worked, and the settings stayed open. Plan: `docs/plans/_archived/20261125-settings-under-title-bar/plan.md`.

Files: `crates/app/src/main.rs`, `crates/app/src/settingsview.rs`, `docs/agents/app.md`.

#### TODO

- [ ] On macOS, run `mise run app:dev`, open the settings with `cmd+,`, then check each of these. Expected: all as described.
  1. Drag the window by the title bar: it moves.
  2. The traffic lights no longer overlap the "Settings" heading (the heading starts below the 34 px bar).
  3. Press the gear while the settings are open: nothing happens.
  4. Start a shortcut capture on the Keyboard Shortcuts page, then drag the window by the title bar: the capture state still reads sensibly.
- [ ] On Linux, on a device, open the settings with `ctrl+,`. Expect the window controls (minimize / maximize / close) at the title bar's right and the window drag to work while the settings are open. (Windows passed on 2026-11-28.)
- [ ] On any platform, drop a file or folder onto the title bar while the settings are open and record whether it opens that folder under the settings (expected from the hit test: it does). Then update `docs/agents/app.md`'s pointer rule from Inferred to Measured.

### App: real-device check of the strip's closed-eyes mark (eyes-mark-tier-mcp)

#### Background

The `eyes-mark-tier-mcp` feature (Step 2) added a closed-eyes mark to the strip cell: Lucide's `eye-off` in amber (`CLOSED_EYES_COLOR`, `0xffb347`), painted by `paint_face_icon` in a fixed slot right of the face focus icon at the image box's bottom-left, and shown when `mark::closed_eyes_mark` finds the judged face's stored eye state closed. The unit tests of `closed_eyes_mark`, the icon path tests (`every_icon_path_loads_an_svg`) and `mise run ci:local` cover the rule and the icon. Nobody has watched the running window: whether the marks agree with the meta pane and the filter on a real folder, whether the mark appears live during pass 2, and its placement at the minimum strip height were never exercised. The Step 2 checkbox was ticked on the automated criteria only. The mark judges one face (nearest the AF point, else the largest confident one); a face under 60 px is not judged. Seen on Windows 11 on 2026-11-27 (results in `docs/plans/_archived/20261127-windows-device-checks-c7/results.md`): on a 24-ARW people folder the one marked cell, `_DSC1926.ARW`, was exactly the file `Filter ▾` > `Eyes` > `Closed` kept and the one `get_view` gave a closed eye state; on a fresh `--index` the marks appeared live while the status row showed `analyzing 14/24`, with no re-listing; at `MIN` the mark stayed clear of the burst badges, three-digit `117/120` to `120/120` included, and dimmed with a rejected cell. Plan: `docs/plans/_archived/20261123-eyes-mark-tier-mcp/plan.md`.

Files: `crates/app/src/main.rs` (`strip_cells`, `paint_face_icon`), `crates/app/src/mark.rs` (`closed_eyes_mark`).

#### TODO

- [ ] On macOS and Linux, when at hand, open a folder of RAW files with people and let pass 2 finish. Expect the strip cells showing the amber `eye-off` mark at the bottom-left to be exactly the files whose meta pane `Eyes` row says closed, and exactly the files the filter menu's `Eyes` > `Closed` keeps. On a fresh `--index`, expect the mark to appear on cells live as pass 2 reaches them (`analyzing N / M`), with no re-listing. At the minimum strip height (`stripheight::MIN`), expect the mark to sit right of the face focus icon without overlapping it or the burst badge (including a three-digit badge), and to be dimmed with a rejected cell. (All three passed on Windows on 2026-11-27.)

### Agents: confirm the develop session end through herdr `/exit` on a real run (develop-decide-by-recommendation)

#### Background

The develop-decide-by-recommendation work (plan: `docs/plans/_archived/20261128-develop-decide-by-recommendation/plan.md`) made the develop main agent end its Claude Code session after the final report when nothing else is pending. Inside herdr (`HERDR_ENV=1`) it makes `sleep 5; MSYS_NO_PATHCONV=1 herdr pane send-text "$HERDR_PANE_ID" "/exit"; herdr pane send-keys "$HERDR_PANE_ID" enter` its last tool call, as a background, unsandboxed Bash call, so `/exit` lands once the turn is idle. The `herdr pane send-text` and `herdr pane send-keys` commands were confirmed to exist with `herdr pane --help`. The first real run (PR #1343's own run, 2026-11-28, Windows, Git Bash), still without `MSYS_NO_PATHCONV=1`, typed `/exit` as `C:/Program Files/Git/exit`: MSYS path conversion rewrote the leading-slash argument, Enter was delivered, and the session stayed open; the background command's completion re-invoked the agent and did not visibly break anything. SKILL.md was corrected for the conversion (plan: `docs/plans/_archived/20261128-develop-exit-pathconv/plan.md`). The open risk is the timing: the background command's exit re-invokes the main agent close to the moment `/exit` is submitted. Files: `.claude/skills/develop/SKILL.md` (§ Finishing the run).

#### TODO

- [ ] On Windows, in herdr, let one real develop run reach the final `MERGED` with nothing else pending. Check that the "Decisions taken without asking" list is written, that the background `/exit` call is the last tool call, and that `/exit` lands once the turn is idle and the session closes with the worktree left for `wrangle`'s reap. Note whether the command's completion re-invokes the agent before `/exit` is submitted. Done when one real develop run in herdr, with the `MSYS_NO_PATHCONV=1` fix, ends with `/exit` submitted once the turn is idle and the session closed, and SKILL.md § Finishing the run is corrected if it was not. Not runnable here: it needs a real develop run inside herdr to its final `MERGED` with the fix in place, and whether `/exit` landed and the session closed is the user's to observe.

### Docs: `docs/humans/performance.md` still says "Quitting with `q`" though the GPUI app has no `q` key

#### Background

On 2026-11-28 the Windows device checks found no `q` quit key in the GPUI app (the window's close was used). `docs/humans/performance.md` and its `.ja.md` twin still say "Quitting with `q`". Found by `windows-device-checks-fixes` (results, adoption Step 5). Plan: `docs/plans/_archived/20261129-windows-device-checks-fixes/plan.md`. Files: `docs/humans/performance.md`, `docs/humans/performance.ja.md`.

#### TODO

- [ ] Reword the quit sentence in both files to say how the app is actually quit and where the quit summary appears, keeping the English and Japanese files in sync.

### App: the usage error's `eprintln!` can panic on a closed stderr

#### Background

`windows-device-checks-fixes` fix 4 made the nine stdout `println!` sites of `crates/app` write through one helper that ignores a write error, after the release exe panicked at its first `page` line when stdout was a pipe whose reader was gone (os error 232). It left the usage error's `eprintln!` in `main` as it was, since the plan scoped only the stdout lines, so a closed stderr can panic the same way. Plan: `docs/plans/_archived/20261129-windows-device-checks-fixes/plan.md`. Files: `crates/app/src/main.rs` (`main`), `crates/app/src/logger.rs`.

#### TODO

- [ ] Route the usage error through the same error-ignoring write (`let _ = writeln!(io::stderr(), ..)`), with a unit test against a failing writer; grep `crates/app/src` for any other `eprintln!` outside tests.

### App: a single click on the already-open folder's name in the tree starts the inline rename

#### Background

Seen on Windows 11 on 2026-11-28 during the context-menu keys run of `windows-device-checks-fixes` (Escape cancels the field). It is unclear whether this is the slow-click rule working as meant (`SLOW_CLICK_DELAY`: a second click on a selected row) or a bug. Plan: `docs/plans/_archived/20261129-windows-device-checks-fixes/plan.md`. Files: `crates/app/src/folderops.rs` (`SLOW_CLICK_DELAY`, `start_rename`), `crates/app/src/main.rs`.

#### TODO

- [ ] Decide whether a single click on the open folder's own row should open the rename field. If the rule is as intended, document it in `docs/agents/app.md`. If it is a bug, require a second click after `SLOW_CLICK_DELAY` on a row that was already selected before the first click, with a test.
### App: doc comments still say "the pane's notes" for lines the meta pane no longer draws (task-indicators)

#### Background

The task-indicators work (Steps 2 and 3) removed the notes and error lines from the meta pane. They now go to the task popover's failures, the toasts and `get_status`. Several doc comments still name the pane. Plan: `docs/plans/_archived/20261128-task-indicators/plan.md`.

Files: `crates/app/src/folderops.rs` (the two "pane's notes keyed by the folder" comments), `crates/app/src/import.rs` (`/// The pane's notes word a run's failure`), `crates/app/src/main.rs` (`outputs_failure`'s "in the pane's notes"), `crates/app/src/scan.rs` ("for the pane's notes"), `crates/app/src/trash.rs` ("What the pane's notes say").

#### TODO

- [ ] Reword each comment to name where the text now goes (the task popover's failures, a toast, `get_status`).

### App: a Linux UI test hung in the quit drain once on PR #1397 (task-indicators)

#### Background

On PR #1397 (task-indicators Step 3), `app (ubuntu-latest)` run 46423252420 aborted from the UI test watchdog. The `quitting` phase of `uitest::the_meta_pane_shows_no_index_rows_of_the_previous_file_across_a_folder_open` ran over `PHASE_MAX` (60 s). That test pushes no toast and the diff did not touch it. Windows and macOS passed, and a rerun of the failed job passed. It was not reproduced or diagnosed. Suspects: what `Ui::drop` (`cx.quit()`) waits on in `crates/app/src/uitest.rs`, and Step 3's in-window toasts (`toast`, `toast_restart`, `set_step_note` in `crates/app/src/main.rs`). A gpui-component notification runs a 50 ms timer while shown, so a toast from an earlier test on the same thread might keep the executor busy. Plan: `docs/plans/_archived/20261128-task-indicators/plan.md`.

Files: `crates/app/src/uitest.rs`, `crates/app/src/main.rs`.

#### TODO

- [ ] If the hang recurs, find and fix its cause. Otherwise, after a stretch of Linux CI runs with no recurrence, delete this item.

### App: real-device checks of the task indicators, popover, toasts and view-only badge (task-indicators)

#### Background

The task-indicators work moved running work out of the meta pane. The status row now shows one icon and progress circle per task kind (scan, trash, folder, update), a failure slot and a click-open task popover. One-off results became toasts, and the view-only state became a badge in the strip header. CI and the unit and UI tests cover the task model, the popover state, the failure dismissal, the view-only badge and `get_status`. These were never exercised by hand: how the icons read beside the 12 px circle (no screenshot was taken), the tooltips, the popover's clicks, Escape, Cancel and linger, the toast's placement against the title bar, the settings layer and an open dialog, and the restart toast. No local build was made during the feature, by the user's standing rule of leaving builds to GitHub Actions. Plan: `docs/plans/_archived/20261128-task-indicators/plan.md`.

Files: `crates/app/src/main.rs` (`task_indicators`, `task_list`, `set_step_note`, `toast`, `toast_restart`, `strip_header`), `crates/app/src/progress.rs`, `crates/app/src/icons.rs`, `crates/app/src/update.rs`.

#### TODO

- [ ] On Windows 11 (Step 1, status row), open a folder of a few hundred RAW files and watch the status row's right end during the scan. Then hold a Move to Trash over a scan and run one. Expected: four fixed slots right of the strip position. The scan's `scan-face` icon sits beside a filling circle. The trash slot's `trash` icon is dim with a loading arc while the run waits, and a filling circle while it runs. Empty slots keep their width so the position does not move. Hovering a slot shows its one line (for example `scanning 3/10`, `Move to Trash: waiting for the scan to finish`). Also judge from a screenshot whether the icon would read inside the 12 px circle (it is drawn beside it). Not runnable here: pointer hover and by-eye judgment are the user's.
- [ ] On Windows 11 (Step 2, popover and failures), open a folder of RAW files and, during the scan, click the scan's indicator. Expected: a 320 px popover opens upward from the status row's right end listing `Scan` with a filling bar and `done/total`. Escape and a click elsewhere close it, and a click on an indicator while it is open closes it without reopening. Start a `Sequence JPEG Timestamps…` run and press the popover's `Cancel`: the run stops as the dialog's Cancel does. After a run ends its row stays about 5 s with its message, then leaves without input. Make a failure (for example a judgment on a read-only card, or a folder whose `Output` cannot be read): a red `triangle-alert` appears in the fifth slot with `1 failure` on hover. The popover lists the line with an `x` dismiss and `Clear All`. A dismiss removes it from the popover and from MCP `get_status`'s `errors`. The meta pane shows no progress, waiting or error lines. Not runnable here: pointer clicks and hovers, and a read-only medium or other write failure, are the user's.
- [ ] On Windows 11 (Step 3, toasts and badge), move a file to the Trash, undo it and rename a folder to a taken name. Expected: each result shows as a toast at the window's top right, below the title bar (not over it), and leaves after about 5 s, a newer one replacing an older. The meta pane shows no note at all. Open the settings and a Move to Trash dialog while a toast is up and judge whether the toast over them is acceptable. Open a JPEG-only folder: a `JPEG folder: view only` tag sits at the left end of the strip's header, the Sort / Filter buttons still at the right. For the restart toast, run a test-feed build (`HANDPIC_UPDATE_TEST_REPO`) that installs an update: one sticky toast with `Restart Now` appears once, its button restarts as the Updates page's does, and its close removes it. Not runnable here: pointer clicks, by-eye judgment, and a test release in a scratch repository are the user's.
- [ ] On macOS and Linux, repeat the three checks above when at hand. Not runnable here: another OS than the host's.

### App: Wayland's file drag-out offers a move as well as a copy

#### Background

`drag-files-out` lets the strip's selection be dragged out of the window as a native file drag. On Wayland, `gpui-pre-linux` 0.3.12's `start_external_drag` sets `DndAction::Copy | DndAction::Move` (`src/linux/wayland/client.rs`). A Wayland file manager can therefore move the photos out of the open folder, which the app would see as a watcher change. macOS offers only a copy and Windows `DROPEFFECT_COPY`. This is upstream GPUI's choice, not Handpic's. It is documented in `docs/humans/usage.md`, `docs/humans/usage.ja.md` and `docs/agents/app.md`. Plan: `docs/plans/_archived/20261130-drag-files-out/plan.md`. Files: `docs/agents/app.md`.

#### TODO

- [ ] Ask upstream (zed / gpui-pre-linux) for copy only on an outbound file drag, or carry that change if Handpic ever vendors `gpui-pre-linux`, as it does `gpui-pre-windows` (`crates/app/vendor/gpui-pre-windows/`).

### App: real-device checks of dragging the strip's files out of the window on macOS and Wayland

#### Background

`drag-files-out` made the strip offer the selection's targets (RAW files, or JPEGs in a view-only folder; no `.xmp` / `.dop`) as a native file drag that GPUI hands to the platform when the pointer leaves the window: file URLs on macOS, `text/uri-list` on Wayland. The unit tests (`dragout.rs`, the press / release rule in `selection.rs`) and the UI tests on GPUI's test platform cover which paths a drag carries and the selection rule. They never exercise a real platform hand-off, because the test window records it where the app cannot reach it. Step 1 was ticked on those automated criteria only. The Windows 11 drag-out was hand-checked on 2026-12-01 and recorded in `docs/agents/app.md`; nobody has run it on macOS or Wayland. X11 has no drag-out by design. Plan: `docs/plans/_archived/20261130-drag-files-out/plan.md`. Files: `crates/app/src/dragout.rs`, `crates/app/src/selection.rs`, `crates/app/src/main.rs` (`strip_drag`, `drag_entries`), `docs/agents/app.md`.

#### TODO

- [ ] On macOS, in a logged-in desktop session with a build of the app and a folder of test photos, Select All in the strip and drag a selected cell out of the window onto a Finder folder, then onto a browser upload page (for example photos.google.com). Expect every selected RAW (JPEG in a view-only folder) to be copied / uploaded, with no `.xmp` / `.dop` sidecar, and the Handpic window to behave normally afterwards (the first click, a shift-click, the scrollbar and the resize handles). Not runnable here: another OS than the host's (Windows), and a pointer drag only the user can make.
- [ ] On a Linux Wayland session, repeat the same drag onto the file manager and a browser upload page. Expect the same files and no sidecars. A move instead of a copy by the file manager is upstream's choice (see the Wayland copy / move item). Not runnable here: another OS than the host's (Windows), and a pointer drag only the user can make.

### App: real-device checks of Wrap at the ends (wrap-at-ends)

#### Background

The `wrap-at-ends` feature added the `Wrap at the ends` setting (`wrapAtEnds`: `Hold to wrap`, the default, `Always`, `Never`) on the settings' Culling page, and `crates/app/src/wrap.rs`'s rule in front of the pager: under `Hold to wrap` a held `previous` / `next` stops at the end of the strip and wraps after 0.6 s held there, while a fresh press wraps at once. MCP `get_settings` / `set_settings` carry `wrap_at_ends` and `navigate` counts as a fresh press. The unit tests of the rule and the setting, the `a_wrap_choice_on_the_culling_page_applies_and_persists_it` UI test and `mise run ci:local` cover the logic. Nobody has held a real key: that GPUI reports the OS auto-repeat as `KeyDownEvent::is_held`, and how the stop and the wrap feel, were never exercised. The Step 1 checkbox was ticked on the automated criteria only. Plan: `docs/plans/_archived/20261202-wrap-at-ends/plan.md`. Files: `crates/app/src/wrap.rs`, `crates/app/src/main.rs` (`page`, `key_down`), `crates/app/src/companion.rs`, `crates/engine/src/mcp.rs`.

#### TODO

- [ ] On Windows, with a dev build (`mise run app:dev`) and a folder of 3 or more photos, under `Hold to wrap`: hold `ArrowRight` and check it stops on the last file and wraps to the first after about 0.6 s; release before that and press once and check it wraps; the same with `ArrowLeft` at the first file. Then check `Always` wraps without a stop and `Never` stays. This also confirms the OS auto-repeat arrives as `is_held`. Not runnable here: input only the user gives (a held key).
- [ ] On Windows, with the same build and `mcpEnabled` on, call `set_settings` with each `wrap_at_ends` value (`hold`, `always`, `never`) and check `get_settings` echoes it; then `navigate` `last` and `navigate` `next` and check the current photo wraps to the first under `hold` and `always` and stays on the last under `never`. Not runnable here: blocked, a local dev build is ruled out on this shared host (local cargo builds kept being killed for low memory).
- [ ] On macOS, repeat the held-key check above (`ArrowRight` held at the last file stops, then wraps after about 0.6 s under `Hold to wrap`) to confirm the OS auto-repeat arrives as `is_held`; if a repeat arrives as a fresh press, `Hold to wrap` degrades to `Always` there. Not runnable here: another OS than the host's (Windows), and input only the user gives.
- [ ] On Linux (X11 and Wayland), the same. Not runnable here: another OS than the host's (Windows), and input only the user gives.

### App: real-device check of moving a bound shortcut key and the Unassigned row (shortcut-key-move)

#### Background

The `shortcut-key-move` feature made a key captured on the settings' Keyboard Shortcuts page, when another action holds it, ask `<key> is bound to <other action>. Move it to <this action>?` inline in the row (`Move` / `Cancel`, Enter / Escape). It also allowed an action with no key (`Keymap::remove` of the last key, stored as an empty list, the row showing `Unassigned`) and added a `move` op and a last-key `remove` to the MCP `set_settings` tool. CI and the unit tests (`crates/engine/src/shortcuts.rs`, `settingsmodal.rs`, `companion.rs`, the engine's `mcp.rs`) cover the keymap rules, the pending-move model and the tool. Nobody has clicked through the prompt in the running app: its text, the `Move` / `Cancel` buttons, Enter and Escape, the `Unassigned` look, and a press on `Move` surviving the capture-phase pointer-press cancel were never exercised. Step 1's checkbox was ticked on the automated criteria only. MCP calls that change anything are refused while the settings are open, so an agent cannot drive this. Plan: `docs/plans/_archived/20261202-shortcut-key-move/plan.md`. Files: `crates/app/src/settingsview.rs`, `crates/app/src/settingsmodal.rs`, `crates/engine/src/shortcuts.rs`.

#### TODO

- [ ] On Windows 11, run `mise run app:dev` with `--settings` and `--log` pointing into a test folder. Open the settings (`Ctrl+,`), Keyboard Shortcuts page. Click `+` on the `Pick` row and press `x` (held by `Reject`). Expect the row to read `x is bound to Reject. Move it to Pick?` with `Move` and `Cancel`. Click `Move` (and again with Enter) and expect `x` added to `Pick` and the `Reject` row showing `Unassigned` in the muted color. Repeat with another bound key and press Escape: expect nothing changed and the settings still open. Click `×` on an action's only key: expect the row to show `Unassigned`. Not runnable here: needs the user's clicks and key presses and the user's eye.

### App: real-device check of the `lastJudged` key's MCP move (last-judged-key)

The `last-judged-key` feature added the `lastJudged` keymap action (default key `l`) and MCP `navigate`'s `last_judged`, which move the current file to the photo after the last judged one among the shown files. The pure rule's unit tests, the `l` UI test in `crates/app/src/uitest.rs`, the companion and keymap tests and `mise run ci:local` cover the logic. The MCP move on a real build over real RAW photos was never exercised, and no physical `l` key was pressed. Plan: `docs/plans/_archived/20261203-last-judged-key/plan.md`. Files: `crates/app/src/judgment.rs`, `crates/app/src/main.rs` (`last_judged`), `crates/app/src/companion.rs` (`navigate`), `crates/engine/src/mcp.rs`.

#### TODO

- [ ] On Windows, on a `mise run app:dev:screenshot` build with `mcpEnabled` on and a folder of test RAW photos with a few judged (stars, a flag or a label), call `navigate` with `to: "last_judged"`, then `get_view`, and check the current photo is the one after the last judged photo in the strip: the last photo when the last judged one is last, the first when none is judged. Not runnable here: blocked, a local dev build is ruled out on this shared host (cargo builds are killed for low memory, and the user's standing rule is to skip local cargo builds).

### App: real-device check of the focus mask on real photos and tuning of its constants (focus-mask)

#### Background

The `focus-mask` feature added a second overlay, the focus mask on `m`: a semi-transparent green area over the sharp regions of the viewed image, in the fit view and the 1:1 crop, drawn under focus peaking (`e`). Unit tests of `crates/app/src/focusmask.rs`, the keymap, coverage and `set_overlays` tests, and the PR's GitHub checks cover the pure parts. Never exercised: the mask on real photos, its starting constants (`MASK_THRESHOLD` 60, `MASK_RAMP` 60, `MASK_OPACITY` 0.6, `MASK_COLOR` `#2fd27a`, fit radius long edge / 200 with a floor of 3, `CROP_RADIUS` 12), the straight-alpha convention (read from the vendored `gpui-pre-windows` shader, not seen on a screenshot, and the macOS / Linux backends were not read), and the `mask` job's cost (not measured). The Step 1 checkbox was ticked on the automated criteria only. Plan: `docs/plans/_archived/20261203-focus-mask/plan.md`. Files: `crates/app/src/focusmask.rs`, `crates/app/src/main.rs`, `crates/app/src/zoom.rs`.

#### TODO

- [ ] On Windows 11, run a `mise run app:dev:screenshot` build on a folder of test photos with a clear in-focus subject and a blurred background, and drive it through the MCP server. (1) `set_overlays {"mask": true}` in the fit view, `screenshot`: expect the mask to cover the sharp subject as a green area and leave the blurred background mostly clear. If the fit view's mask cannot separate subject from background at all, stop and bring it back to the user. (2) `set_view` to the 1:1 crop, `screenshot`: expect the same at 1:1. (3) `set_overlays {"peaking": true}` too: expect the red peaking pixels on top of the green mask. (4) `set_panes` to change the canvas size, `screenshot`: expect the mask redrawn at the new size. (5) Check that a half-transparent mask pixel looks blended (not too bright, not washed out), confirming straight alpha. (6) Read the `mask WxH resize= compute=` lines in `Handpic.log` for a fit view and a 1024x1024 crop; if clearly worse than peaking's 25-60 ms, compute at a reduced size. (7) Tune `MASK_THRESHOLD`, `MASK_RAMP`, `MASK_OPACITY`, `MASK_COLOR`, `FIT_RADIUS_DIVISOR` / `FIT_RADIUS_MIN` and `CROP_RADIUS` in `crates/app/src/focusmask.rs` on the screenshots, and record the values and what was seen in a `learnings.md`. Not runnable here: needs the user's own photos (the repository holds no test set of a sharp subject on a blurred background) and the user's by-eye judgment of the tuned look.
- [ ] On macOS and Linux, with a dev build, `set_overlays {"mask": true}` in the fit view and at 1:1, and check a half-transparent mask pixel looks blended (not too bright, not washed out): the alpha convention was read only from the Windows backend. Not runnable here: another OS than the host's (Windows).

### App: an open folder is re-listed about every 0.5 s on Linux (folder-color-labels)

#### Background

With a folder open and nothing changing it, the app re-lists it over and over on Linux. Reproduced in the running app on 2026-12-16 (WSL2, a debug build of main at `7215a4f2`, a folder of four ARWs under `/tmp`): `Handpic.log` had a `resync: dir=...` line about every 0.5 s, each followed by a listing and a scan with nothing to do. First seen in the log of a failed UI test. The cause is a guess: `crates/engine/src/watch.rs`'s handler (`set`, `triggers`) looks only at an event's paths, not its kind, and inotify also reports opens, so a re-listing's own `read_dir` could trigger the next one. Not checked on Windows or macOS. Results: `docs/plans/_archived/20261214-folder-color-labels/results.md`. Files: `crates/engine/src/watch.rs`, `crates/app/src/resync.rs`.

#### TODO

- [ ] On Linux, log the kinds of the events the open folder's watcher gets while the folder sits idle, and confirm which one starts the next re-listing. Then ignore the kinds that change nothing (an access or an open), with a test that a `read_dir` of the watched folder reports nothing and that a created, a removed and a rewritten file still do. Done when an idle open folder logs no `resync:` line for 10 s, and a check of `crates/engine/src/treewatch.rs` says whether the tree's watches need the same.

### App: real-device check of the tree menu's color label group (folder-color-labels)

#### Background

`folder-color-labels` gave the folder tree a color label per folder: a dot on the row, set from the tree's right-click menu or the MCP `set_folder_label`, kept in the library store. The dot, the rename, the date split, Clear Cache and a relaunch were checked in the running app on Linux through MCP on 2026-12-16 (`docs/plans/_archived/20261214-folder-color-labels/results.md`), and a UI test sets and clears a label through the menu. Nobody has looked at the menu itself. Plan: `docs/plans/_archived/20261214-folder-color-labels/plan.md`. Files: `crates/app/src/context.rs`, `crates/app/src/main.rs`.

#### TODO

- [ ] On any platform, in any build, right-click a folder in the folder tree, choose a color, then right-click it again; also right-click a row near the window's bottom. Expect the label group to read as the strip menu's label group does (the names as Tags, the current one checked) and the menu to fit the window. Not runnable here: a right press and the judgment by eye are the user's.

### Engine: `Keymap::accelerator_for` and `accelerator` have no caller outside their own tests (describe-without-tauri)

#### Background

The `describe-without-tauri` feature rewrote the comments of `crates/engine/src/shortcuts.rs` and found that `Keymap::accelerator_for` and `accelerator` have no caller outside that file's tests, because the app has no menu bar. `git grep -n -w -E 'accelerator_for|accelerator' -- crates` shows the only non-test caller of `accelerator` is `accelerator_for` itself. `forbidden` and its "is a menu accelerator" refusal are used by the app (`crates/app/src/settingsmodal.rs`) and are not part of this item. Plan: `docs/plans/_archived/20261214-describe-without-tauri/plan.md`. Files: `crates/engine/src/shortcuts.rs`.

#### TODO

- [ ] Decide whether to delete `accelerator_for` and `accelerator` with their tests. Done when both functions and their tests are gone with `mise run ci:local` passing (`forbidden` and its "is a menu accelerator" refusal stay), or a comment on them says why they are kept.

### Docs: CLAUDE.md's `src/idle.rs` description names only Move to Trash and Delete Permanently beside `cancels_scan`

#### Background

The `rename-cancels-scan` feature made a held folder `Rename…` cancel the running scan too (`idle::cancels_scan` now covers `Rename…`), so the `src/idle.rs` description in `CLAUDE.md` is incomplete. It was left unchanged because that plan was constrained not to change `CLAUDE.md`. Plan: `docs/plans/_archived/20261219-rename-cancels-scan/plan.md`. Files: `CLAUDE.md`, `crates/app/src/idle.rs`.

#### TODO

- [ ] In `CLAUDE.md`'s `src/idle.rs` description, say that `cancels_scan` also covers a held folder `Rename…`, or reword it so the list of labels cannot go stale.

### App: real-device check that a held folder rename cancels the running scan (rename-cancels-scan)

#### Background

`rename-cancels-scan` made a held folder `Rename…` (the tree's inline rename and MCP `rename_folder`) cancel the running scan instead of waiting for pass 1, 2 and 3 to end; the rename runs once the scan's thread has ended and the reopen rescans what was left. CI and the unit and UI tests (`idle.rs`, `uitest.rs`: `a_held_rename_cancels_the_scan_and_the_renamed_folder_scans_the_rest`) cover the gate and the resume; the Windows file-handle timing (a rename right after a cancel; an earlier held rename once failed with `Access denied (os error 5)`) was never exercised on a device. Plan: `docs/plans/_archived/20261219-rename-cancels-scan/plan.md`. Files: `crates/app/src/folderops.rs` (`request_rename`), `crates/app/src/idle.rs`, `crates/engine/src/rename.rs`.

#### TODO

- [ ] On Windows 11, driven by an agent through the MCP tools and `Handpic.log` (no key press needed): build the branch (`mise run app:dev` or a release build) with `mcpAllowDestructive` on, a fresh `--index`, `--settings` and `--log`, and a copy of a few hundred RAW files under `D:\Photos\tests\`. `open_folder`, then `rename_folder` and its confirm while `get_status` reports pass 2 (`analyzing`). Expect the log's `scan faces` line with `canceled=true`, `rename: … renamed to …` within seconds and no `Access denied (os error 5)`, the folder reopened under the new name, and the scan resuming on the remaining files only. Record the result in `docs/agents/app.md` beside the "Since 2026-12-19 a held rename cancels the scan" entry. Not runnable here: it needs a Windows 11 host, and this host is Linux (WSL2) whose agent cannot drive the Windows side.
