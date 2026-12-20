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

# Release-please on a GitHub App token

## Purpose

The `release-please` job of `.github/workflows/release.yml` authenticates with
the fine-grained personal access token in the repository secret
`RELEASE_PLEASE_TOKEN`. That token was registered on 2026-09-18 and has
expired: the Release run 50435624689, started by the merge of #1428 on
2026-12-19, failed with `release-please failed: Bad credentials`, so no release
PR was opened for that fix. A PAT expires again however it is renewed.

This plan moves the job to an installation token of a GitHub App, minted on
every run by `actions/create-github-app-token`. Such a token is created fresh
for each job from the App's private key, which does not expire, so an expiry no
longer stops releases. Like the PAT, and unlike `GITHUB_TOKEN`, it makes the
release PR trigger `ci.yml`, so the required `ci` check still reports on it.

Out of this plan, done by the user by hand and checked by the main agent before
the merge: creating the App, installing it on this repository only with
`Contents: Read and write` and `Pull requests: Read and write`, and registering
the two repository secrets `RELEASE_APP_CLIENT_ID` (the App's Client ID) and
`RELEASE_APP_PRIVATE_KEY` (its PEM private key). Deleting
`RELEASE_PLEASE_TOKEN` is not part of this change either.

## Decisions

- `actions/create-github-app-token@v3` (the current major, v3.5.0; v3.0.0
  moved to Node 24), pinned by major tag as the repository's other actions are.
- The `client-id` input, not `app-id`: at v3 `app-id` carries
  `deprecationMessage: "Use 'client-id' instead."`. Hence the secret
  `RELEASE_APP_CLIENT_ID` rather than `RELEASE_APP_ID`.
- (2026-12-20, the user's decision) The Client ID is read from the
  repository variable `vars.RELEASE_APP_CLIENT_ID`, not a secret: it is not
  secret, and a value that is not secret goes in a variable. Only
  `RELEASE_APP_PRIVATE_KEY` stays a repository secret. The plan's earlier
  wording of two secrets is kept as the history.

## Steps

- [x] Step 1: Mint a GitHub App installation token in the `release-please` job
      and describe it in the workflow comment and `docs/agents/app.md`
  - Done when:
    - `grep -rn RELEASE_PLEASE_TOKEN .github docs/agents CLAUDE.md
      CONTRIBUTING.md README.md` prints nothing (the name stays only in
      `docs/plans/_archived/`, which is not touched, and in this plan)
    - The `release-please` job's first step is
      `actions/create-github-app-token@v3` with an `id`, given `client-id` and
      `private-key` from the two repository secrets, and the
      `googleapis/release-please-action@v4` step's `token` is that step's
      `token` output. The job's `outputs` (`release_created`, `tag_name`), its
      `if` and the `id: release` of the release-please step are unchanged
    - The comment above the job says the token is a GitHub App installation
      token, why (a `GITHUB_TOKEN`-authored PR does not trigger `ci.yml`; the
      PAT used before expired), and that the App needs `Contents` and
      `Pull requests` write access on this repository
    - `docs/agents/app.md`, section "The `Release` workflow publishes a
      release", states the same and names the two secrets
    - `mise run ci:local` passes locally (it selects `actionlint` for a
      `.github/workflows/*` change and `lychee` for the Markdown change; if it
      does not select `actionlint` for this diff, also run
      `mise exec -- actionlint`)
    - The PR's GitHub checks pass, the required `ci` check among them
    - Before the merge (the main agent's check, not the implementer's):
      `gh secret list` shows both new secrets. It cannot tell an empty secret
      from a set one (see `docs/agents/github-actions-workflows.md`, "An empty
      secret looks set in `gh secret list`"), so the proof is the next line
    - After the merge, on GitHub (`gh run list --workflow release.yml`,
      `gh run view <run ID>`): the Release run started by the merge has a
      successful `release-please` job, and an open PR on the branch
      `release-please--branches--main` lists #1428 in its changelog
      (`gh pr list --head release-please--branches--main --state open`)
  - Implementation approach:
    - Files: `.github/workflows/release.yml` (the job comment at lines 40-42
      and the steps at lines 49-53) and `docs/agents/app.md` (the section at
      line 1052). Nothing else names the secret outside
      `docs/plans/_archived/`. Do not touch `docs/plans/_archived/`
    - Leave `owner` and `repositories` unset: the token then covers the
      current repository only
    - The shape:

      ```yaml
      steps:
        - id: app-token
          uses: actions/create-github-app-token@v3
          with:
            client-id: ${{ secrets.RELEASE_APP_CLIENT_ID }}
            private-key: ${{ secrets.RELEASE_APP_PRIVATE_KEY }}
        - id: release
          uses: googleapis/release-please-action@v4
          with:
            token: ${{ steps.app-token.outputs.token }}
      ```

    - Leave the workflow-level `permissions` block as it is
    - `docs/agents/app.md`: add the fact where the section's rules are (the
      `- Rule:` list after the jobs, from line 1115), in the style of the
      `UPDATE_SIGNING_KEY` rule: the secrets' names, that they are repository
      secrets (the `release-please` job declares no environment), that the App
      is installed on this repository only with `Contents` and
      `Pull requests` read and write, the two reasons (a
      `GITHUB_TOKEN`-authored PR triggers no `ci.yml`, so the required `ci`
      check would never report; a PAT expires, as `RELEASE_PLEASE_TOKEN` did
      on run 50435624689), and that the App, its key and the secrets are the
      user's to change. Do not write the old secret's deletion as done
    - The release PR's author changes from `minodisk` to `<app-slug>[bot]`;
      nothing keys on it (the skills find it by its branch), and `main`'s
      protection requires the `ci` check and no approving review
    - Commit message: `ci: authenticate release-please with a GitHub App
      token`
    - Pushing a workflow change needs the `workflow` scope on the `gh` token
      (`docs/agents/github-actions-workflows.md`)

## Trade-offs and risks

- **No `Workflows` permission on the App.** The PAT it replaces had only
  `contents: write` and `pull-requests: write` and kept working across
  workflow changes on `main`, so the same two are expected to be enough. If
  the first run after the merge fails naming the `workflows` permission, the
  user adds `Workflows: Read and write` to the App and the job is re-run;
  record it in `learnings.md` and `app.md`.
- **No `permission-*` inputs.** The App is installed with exactly the two
  permissions, so the inputs would only repeat its settings.
- **The change cannot be tested before the merge.** `release-please` runs only
  on a push to `main`. A missing or malformed secret (the private key must be
  the whole PEM) fails the merge's run at the token step; the user fixes the
  secret and the job is re-run. Nothing is published by a failure.
- **A private key instead of a PAT.** It does not expire, but it is a
  long-lived credential; rotating it is manual.
- **The old secret.** `RELEASE_PLEASE_TOKEN` stays registered and unused;
  whether to delete it is asked after the merge-time run has passed.

## Progress

- (2026-12-20) Step 1 complete, except the merge-time checks of its "Done when" (the two secrets registered, the Release run's release-please job passing and the release PR listing #1428) that are still pending as learnings.md records
