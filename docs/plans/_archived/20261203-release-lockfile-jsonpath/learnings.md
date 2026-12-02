# Learnings

## Step 1

- The change is config and docs only; nothing in the repository runs
  release-please against `release-please-config.json`, so the plan's
  measurement with release-please 17.11.2 is the only check before the
  merge. The real check is the regenerated release PR #1411 after the merge.
- The old `shared-crates.md` bullet already said equality on `@.name`
  matches nothing, which is why `source === undefined` was chosen; the
  missing piece was the tagged parser's `{start, end, value}` wrapping, so
  `@.name.value` works.

## Deferred issues (todo candidates)

- **Pending check after the merge**: release-please regenerates #1411 and
  its `crates/app/Cargo.lock` diff changes only `handpic-app`,
  `handpic-core` and `handpic-engine` (`gpui-pre-windows` stays at 0.3.12),
  the root `Cargo.lock` diff only `handpic-cli`, `handpic-core` and
  `handpic-engine`, and its `app (ubuntu-latest)` check passes. Any
  platform; a shell command an agent can run: `gh pr diff 1411` and
  `gh pr checks 1411`. Needs the merged fix and release-please's rerun on
  `main`. Basis: plan.md Step 1's "After the merge"; files:
  `release-please-config.json`, `Cargo.lock`, `crates/app/Cargo.lock`. The
  step's checkbox was ticked on the automated criteria.
