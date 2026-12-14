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

# Bump jdx/mise-action to v5

## Purpose

Every `windows-latest` job fails at the `jdx/mise-action@v2` step with
`Unable to locate executable file: unzip` right after `Download mise@2026.9.0`
(runs 49195384297 and 49194209697), before any code of this repository runs.
`main` passed on 2026-12-03, so the `windows-latest` image appears to have
dropped `unzip`. mise-action v2 extracts the Windows ZIP with
`exec.exec('unzip', ...)`; v5 (v5.6.1 today) extracts it with PowerShell's
`Expand-Archive`. Moving all seven uses to `@v5` makes the Windows legs of
`ci.yml` pass again and keeps `package.yml`'s Windows leg, which would fail the
same way, able to build a release.

## Steps

- [x] Step 1: Move every `jdx/mise-action@v2` to `@v5`
  - Done when:
    - `grep -rn 'jdx/mise-action@' .github/workflows` lists exactly seven
      lines, all `@v5`, each still followed by `version: 2026.9.0`: three in
      `ci.yml` (`lint`, `test`, `app`), three in `package.yml` (the macOS,
      Windows and Linux legs) and one in `release.yml` (`guard`)
    - `mise run ci:local` passes locally (it runs `actionlint` through the
      lint task for a workflow change; if it does not select it for this
      diff, also run `mise exec -- actionlint`)
    - The PR's GitHub checks pass, the `windows-latest` legs of `test` and
      `app` among them, and the required `ci` check
    - In the PR run's `windows-latest` `app` log, the mise-action step shows
      `Expand-Archive` in place of `unzip`, and the `Lint and test the app`
      step still builds on Rust 1.98.1 (see the `env` point below)
  - Implementation approach:
    - Files: `.github/workflows/ci.yml` (lines 31, 51, 98),
      `.github/workflows/package.yml` (lines 74, 230, 461),
      `.github/workflows/release.yml` (line 123). Change only `@v2` to `@v5`;
      keep `with: version: 2026.9.0` as it is. No comment in the three files
      assumes v2, so no comment changes. Do not touch the archived plans that
      mention `@v2`, nor `docs/plans/20261214-describe-without-tauri/`
    - Keep the repository's convention of pinning actions by major tag
      (`actions/checkout@v4`, `ilammy/setup-nasm@v1`)
    - Commit message: `ci: bump jdx/mise-action to v5 for the Windows runners
      without unzip`
    - What v5 changes, read from its `action.yml` and `src/index.ts` at the
      `v5` tag, and why each should not break a step here:
      - `version` is still an input; with it set, `minimum_release_age`
        (default `24h`) is ignored
      - v5 verifies the downloaded mise against the release's minisign-signed
        `SHA256SUMS`. 2026.9.0 is after its cut-off (2024.12.24), so the
        check applies; it is new, so watch the step's log on the first run
      - On a hosted Windows runner v5 exports `MISE_DATA_DIR=D:\mise` (the
        workspace drive) for the later steps. No workflow, task or script
        here sets `MISE_DATA_DIR` or names a mise directory; the
        `actions/cache` paths are `~/.cargo/...`, `target` and
        `crates/app/target`
      - `cache_key_prefix` went from `mise-v0` to `mise-v1`: one cold mise
        cache per job, nothing else
      - No mise lock file is checked in, so v5 does not add `--locked` to
        `mise install`; no `monorepo.config_roots` either
      - `env` (new in v3, default `true`): after `mise install` v5 exports
        `mise env --json` of the repository root to the later steps:
        `CARGO_HOME`, `RUSTUP_HOME`, `RUSTUP_TOOLCHAIN` (the root's 1.97.x)
        through `GITHUB_ENV`, and the tools' bin directories, `~/.cargo/bin`
        among them, through `GITHUB_PATH`. Every cargo call in the workflows
        goes through `mise run` or `mise exec rust@1.98.1 --`, which set
        `RUSTUP_TOOLCHAIN` themselves, and no step or `tools/package/*.sh`
        script calls a bare `cargo` or `rustc`, so the app should still
        build on 1.98.1. Verify it in the first PR run rather than assume
        it: the exported `CARGO_HOME` in the Windows log must still be the
        `~/.cargo` the `actions/cache` steps name, and the app job must
        compile with 1.98.1. If either is off, add `env: false` to the seven
        `with:` blocks (v2's behavior) and record it in `learnings.md`
      - The action now runs on Node 24, which the hosted runners have
    - `release.yml`'s `guard` job runs on `ubuntu-latest` and cannot be
      dispatched off `main` (the `release` environment allows only `main`);
      its mise-action step first runs on the push to `main` after the merge,
      with the same inputs as `ci.yml`'s `lint` job on the same runner image

## Trade-offs and risks

- **`env` left at its default, or `env: false`.** The plain bump is the
  smallest diff, but later steps then see the root's `RUSTUP_TOOLCHAIN` and
  extra `PATH` entries, which v2 never exported. The plan takes the plain
  bump and falls back to `env: false` only if the first run shows a wrong
  toolchain or a moved `CARGO_HOME`.
- **`package.yml` is not dispatched on the branch.** The PR's checks never
  run `package.yml`; its three uses are verified only by `ci.yml`'s `app` job
  doing the same mise-action step and a `mise exec` build on the same runner
  images (the `macos-15-intel` leg has no such stand-in). Dispatching it would
  cost four release builds of up to 90 minutes each; a `package.yml`-only
  problem would surface at the next release instead.
- **`@v5` or a commit SHA.** A floating major tag picks up later v5 releases
  unreviewed; a SHA pin does not, but no other action in this repository is
  pinned that way and nothing here updates such pins.
- **The root cause is inferred.** That the image dropped `unzip` follows from
  the error and the last green run, not from an image changelog. The fix does
  not depend on it: v5 needs no `unzip` either way.

## Progress

(2026-12-14) Step 1 complete
