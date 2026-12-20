# Learnings

## Step 1

- The old secret's name appeared outside `docs/plans/_archived/` only in
  `.github/workflows/release.yml`; `docs/agents/app.md` never named it, so the
  new rule there is an addition, placed after the `assets.sh` rule, so
  the signing key's `env` rule still follows the signing-key bullet it
  describes.
- The change cannot be exercised before the merge: `release-please` runs only
  on a push to `main`, so the merge-time Release run is the first real test of
  the App token and the two secrets.
- actionlint 1.7.12 (the newest release, the one `mise.toml` pins) bundles
  metadata of `actions/create-github-app-token` from before v3: it reports
  `client-id` as undefined and `app-id` as required, though v3's `action.yml`
  defines `client-id` and deprecates `app-id` (checked with `gh api
  'repos/actions/create-github-app-token/contents/action.yml?ref=v3'`). The
  first `mise run ci:local` failed on it. `.github/actionlint.yaml` now ignores
  exactly those two messages for `release.yml`; drop them once an actionlint
  release knows v3.
- After the PR was opened, the user moved the Client ID from a secret to the
  repository variable `RELEASE_APP_CLIENT_ID` (`vars.`), since it is not
  secret; the private key stays a secret. The actionlint ignores were
  unaffected (they name the action's inputs, not the expressions).

## Deferred issues (todo candidates)

- Pending manual check (Step 1): after the user creates the GitHub App,
  installs it on `minodisk/handpic` only with `Contents` and `Pull requests`
  read and write, and registers the repository variable
  `RELEASE_APP_CLIENT_ID` and the secret `RELEASE_APP_PRIVATE_KEY`, merge the PR and
  verify on GitHub that the merge's Release run (`gh run list --workflow
  release.yml`, `gh run view <run ID>`) has a successful `release-please` job
  and that the open PR on `release-please--branches--main` lists #1428 in its
  changelog. Needs: the App and secrets (the user's hands), then `gh` shell
  commands. Basis: plan Step 1 "Done when", lines on the merge-time run;
  files `.github/workflows/release.yml`, `docs/agents/app.md`. The step's
  checkbox was ticked on the automated criteria (grep, workflow shape,
  comment, `app.md`, `mise run ci:local`).
- Remove the two `ignore` entries of `.github/actionlint.yaml` (and the file,
  if it is left empty) once an actionlint release bundles
  `actions/create-github-app-token@v3`'s inputs, and bump `mise.toml`'s
  pin. Basis: Step 1's first `mise run ci:local` failure. Files:
  `.github/actionlint.yaml`, `mise.toml`.
