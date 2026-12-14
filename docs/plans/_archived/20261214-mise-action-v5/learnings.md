# Learnings

## Step 1

- The bump is a one-token change on seven lines (`@v2` to `@v5`); every
  `with: version: 2026.9.0` stays as it was.
- The step's checkbox was ticked on the local criteria (the grep and
  `mise run ci:local`). The PR-side criteria are recorded below.

## Deferred issues (todo candidates)

- **Pending manual check (PR CI): the Windows legs with mise-action v5.**
  Basis: plan.md Step 1's Done when, which needs the PR's GitHub run.
  Files: `.github/workflows/ci.yml`, `.github/workflows/package.yml`,
  `.github/workflows/release.yml`. What to verify, on GitHub Actions'
  `windows-latest`: the PR's checks pass, the `test` and `app` Windows legs
  and the required `ci` check among them; in the Windows `app` log the
  mise-action step extracts with `Expand-Archive` rather than `unzip`, the
  exported `CARGO_HOME` is still `~/.cargo` (the path the `actions/cache`
  steps name), and `Lint and test the app` compiles on Rust 1.98.1. Needs:
  the PR's run logs, read with `gh run view --log` (a shell command). If the
  toolchain or `CARGO_HOME` is off, add `env: false` to the seven `with:`
  blocks. The step's checkbox was ticked on the automated local criteria.
  Settled at wrap-up: not filed in `todo.md`. The PR's own required checks
  run these legs before the merge, and the main agent reads the Windows
  `app` log with `gh run view --log` before asking for the merge approval
  (the PR body and the merge report carry what it saw).
