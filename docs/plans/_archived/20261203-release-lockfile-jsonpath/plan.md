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

# Bump only Handpic's crates in the lockfiles

## Purpose

The release PR #1411 (`chore(main): release 2.6.0`, branch
`release-please--branches--main`) fails `app (ubuntu-latest)` with `cannot
update the lock file crates/app/Cargo.lock because --locked was passed`.

`release-please-config.json` bumps the lockfiles through a `toml` extra-file
whose JSONPath is `$.package[?(@.source === undefined)].version`: every
package without a `source`. Since #1404 vendored `gpui-pre-windows` 0.3.12
behind `[patch.crates-io]`, that crate has no `source` in
`crates/app/Cargo.lock` either, so release-please rewrites it from 0.3.12 to
2.6.0 and the lockfile no longer matches the vendored manifest.

Once this is merged, release-please bumps only Handpic's own crates in both
lockfiles and regenerates #1411 with `gpui-pre-windows` left at 0.3.12.

## Steps

- [x] Step 1: Select the lockfile entries release-please bumps by crate name
  - Done when:
    - `release-please-config.json` is valid JSON and its two `Cargo.lock`
      entries use the paths below; the other four entries are unchanged.
      - `Cargo.lock`:
        `$.package[?(@.name.value === 'handpic-cli' || @.name.value === 'handpic-core' || @.name.value === 'handpic-engine')].version`
      - `crates/app/Cargo.lock`:
        `$.package[?(@.name.value === 'handpic-app' || @.name.value === 'handpic-core' || @.name.value === 'handpic-engine')].version`
    - `docs/agents/shared-crates.md`'s release-please section no longer
      calls `source` the working discriminator, and says how to filter by
      name (`@.name.value`) and why.
    - `docs/agents/app.md`'s vendoring section says a vendored
      `[patch.crates-io]` crate is sourceless in the lockfile and that the
      release-please paths therefore name Handpic's crates.
    - `mise run ci:local` passes locally and the PR's GitHub checks pass.
    - The commit is a `fix` (for example
      `fix(release): bump only handpic's crates in the lockfiles`).
  - Implementation approach:
    - The filter must compare `@.name.value`, not `@.name`. release-please's
      `GenericToml` updater parses TOML with a tagged parser
      (`src/util/toml-edit.ts`) that wraps every scalar as
      `{start, end, value}`, so `@.name` is an object and
      `@.name === 'handpic-app'` matches nothing; the updater then only
      warns `No entries modified` and leaves the file as it was.
    - Measured on 2026-12-03 with release-please 17.11.2 (jsonpath-plus
      10.4.0), `GenericToml.updateContent` over the lockfiles of main at
      `5e5786fc`, target version 2.6.0:
      - `crates/app/Cargo.lock`, `@.source === undefined`: 4 entries
        change, `gpui-pre-windows` 0.3.12 to 2.6.0 among them.
      - `crates/app/Cargo.lock`, `@.name === ...`: 0 entries change.
      - `crates/app/Cargo.lock`, `@.name.value === ...` as above: exactly
        `handpic-app`, `handpic-core` and `handpic-engine` change.
      - `Cargo.lock`, `@.name.value === ...` as above: exactly
        `handpic-cli`, `handpic-core` and `handpic-engine` change, the same
        three as today's path.
    - Keep the filter to `===` and `||`: jsonpath-plus's safe evaluator
      rejects `startsWith` / `match`.
    - Files: `release-please-config.json`, `docs/agents/shared-crates.md`
      (the bullet under "release-please: the `rust` strategy fails on a
      workspace root with no `[package]`"), `docs/agents/app.md` (the
      vendored `gpui-pre-windows` section, next to "`Cargo.lock` loses only
      the entry's `source` and `checksum`"). `CLAUDE.md` does not describe
      the path and needs no change.
    - The root `Cargo.lock` has no sourceless package besides the three
      handpic crates today; its path changes for consistency only.
    - The commit type matters: release-please rewrites an open release PR
      only when its changelog changes, so a `chore` commit would leave
      #1411 as it is until the next `feat` / `fix` merge (see "Expect the
      release PR to lag a `chore` merge" in `docs/agents/app.md`).
    - `release-please-config.json` is a release-shaping path: the merge
      asks the user first.
    - After the merge (outside this step's Done-when): release-please
      regenerates #1411; its diff of `crates/app/Cargo.lock` then changes
      only the three handpic entries and its `app (ubuntu-latest)` check
      passes. Any platform, a shell command an agent can run:
      `gh pr diff 1411` and `gh pr checks 1411`.

## Trade-offs and risks

- **A name list or an exclusion.** The name list (planned) must be edited
  when a Handpic crate is added or renamed; a missed edit leaves that crate
  at its old version in the lockfile and the release PR fails `--locked`.
  The alternative, `@.source === undefined && @.name.value !==
  'gpui-pre-windows'`, must be edited for every newly vendored crate
  instead; a missed edit is #1411's failure again. Both fail loudly on the
  release PR. The `&&` / `!==` form was not measured.
- **The root `Cargo.lock`.** It is not broken today. Changing it keeps the
  two entries alike and removes the same trap from the root workspace;
  leaving it is the smaller change.
- **No check before the merge.** No PR check runs release-please against
  the config, so the measurement above is the only evidence before the
  merge, and it used the current npm release, not necessarily the version
  `googleapis/release-please-action@v4` bundles. If the regenerated #1411
  bumps no handpic entry in a lockfile, the path matched nothing there.
- **The release stays blocked until this lands.** #1411 must not be merged,
  closed or hand-edited to work around it.

## Progress

(2026-12-03) Step 1 complete
