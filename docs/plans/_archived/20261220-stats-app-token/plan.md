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

# Stats workflow on a GitHub App token

## Purpose

`.github/workflows/stats.yml` reads the release download counts, the traffic
and the star counts with the fine-grained personal access token in the
repository secret `STATS_TOKEN`. That token was registered on 2026-09-28 and
has expired: every scheduled Stats run since 2026-12-16 fails with
`gh: Bad credentials (HTTP 401)` (run 50469982808 for one), and the last
successful run is that of 2026-12-15. A PAT expires again however it is
renewed.

This plan moves the snapshot step to an installation token of a GitHub App,
minted on every run by `actions/create-github-app-token`. Such a token is made
fresh for each job from the App's private key, which does not expire, so an
expiry no longer stops the snapshots. The traffic API needs
`Administration: Read-only`, which `GITHUB_TOKEN` cannot be granted, so
`GITHUB_TOKEN` alone is still not enough.

GitHub keeps traffic for 14 days. `views.csv` and `clones.csv` are rewritten
from that whole window on every run, so a successful run by about 2026-12-29
fills in every day missed since 2026-12-16. The rows `referrers.csv`,
`paths.csv`, `stars.csv` and `downloads.csv` would have had for the failed
days are lost either way.

Decided by the user: the workflow shares the GitHub App that the
`release-please` job of `release.yml` moves to in the plan
`docs/plans/_archived/20261220-release-please-app-token/plan.md` of the branch
`chore/release-please-app-token` (not merged when this plan was written). It
uses the same repository variable `RELEASE_APP_CLIENT_ID` (the App's Client
ID, not a secret) and repository secret `RELEASE_APP_PRIVATE_KEY` (its PEM
private key).

Out of this plan, done by the user by hand and checked by the main agent:

- Creating the App if the release-please work has not created it yet, with the
  repository permissions `Contents: Read and write` and
  `Pull requests: Read and write` (what release-please needs) and
  `Administration: Read-only` (what the traffic API needs). If the App already
  exists, adding `Administration: Read-only` to it and then accepting the new
  permission on its installation (GitHub asks the account that installed the
  App to approve an added permission; until then a token asking for it is
  refused).
- Installing the App on `minodisk/handpic` only.
- Registering the repository variable and the repository secret, on their
  pages on github.com.
- Deleting `STATS_TOKEN`. It is not part of this change; the user is asked
  after the first successful run on `main`.

`release.yml` and everything around release-please are not touched.

## Steps

- [x] Step 1: Mint a GitHub App installation token for the snapshot step of
      `stats.yml` and describe it in the workflow comment, `CONTRIBUTING.md`
      and `docs/agents/github-actions-workflows.md`
  - Done when:
    - `grep -rn STATS_TOKEN .github CONTRIBUTING.md docs/agents CLAUDE.md
      README.md` prints nothing (the name stays only under `docs/plans/`,
      whose `_archived/` and `review-history/` folders are not touched)
    - The `snapshot` job has an `actions/create-github-app-token@v3` step
      with an `id`, given `client-id` from the repository variable and
      `private-key` from the repository secret and `permission-administration: read` and
      `permission-contents: read`, and the `Take the snapshot` step's
      `GH_TOKEN` is that step's `token` output. The triggers, the
      `concurrency` block, the workflow-level `permissions: contents: write`,
      the checkout, the `Check out the stats branch` step and the
      `Commit and push` step are unchanged, so the push to `stats` still uses
      the `GITHUB_TOKEN` credentials `actions/checkout` persisted
    - The comment above the token and snapshot steps says the token is a
      GitHub App installation token minted on every run, why (the traffic API
      needs Administration read access, which `GITHUB_TOKEN` cannot be given;
      the PAT used before expired), that it is narrowed to Administration and
      Contents read, and keeps the statement that a missing or under-scoped
      one fails the run instead of skipping traffic
    - `.github/actionlint.yaml` exists with a `paths` entry for
      `.github/workflows/stats.yml` ignoring exactly the two false errors of
      actionlint 1.7.12 on `client-id`, with the comment that explains them
    - `CONTRIBUTING.md`, section "Promotion stats": the token paragraph
      describes the App token (the variable and secret names, the App installed on
      this repository only, the `Administration: Read-only` permission the
      traffic API needs and `GITHUB_TOKEN` cannot be granted, the token
      narrowed to Administration and Contents read, that it is minted per run
      and does not expire), and still says that a missing or malformed secret
      or a missing permission fails the run, downloads included, rather than
      silently skipping traffic. The advice to renew the token is gone. The
      "prereleases and drafts included" wording of the `downloads.csv`
      paragraph no longer claims drafts (see "Trade-offs and risks")
    - `docs/agents/github-actions-workflows.md` no longer names `STATS_TOKEN`
      and has a rule for minting an App token in a workflow (see the
      approach)
    - `mise run ci:local` passes locally (it selects `actionlint` for the
      `.github/workflows/*` change and `lychee` for the Markdown change)
    - The PR's GitHub checks pass, the required `ci` check among them
    - Before the merge (the main agent's check, not the implementer's; GitHub
      through `gh` shell commands, no build or other material; it needs the
      user's manual steps above done first): `gh variable list` shows
      `RELEASE_APP_CLIENT_ID` and `gh secret list`
      `RELEASE_APP_PRIVATE_KEY`. The latter cannot tell an
      empty secret from a set one, so the proof is a run of the branch's
      workflow: `gh workflow run stats.yml --ref <branch>`, then
      `gh run list --workflow stats.yml` and `gh run view <run ID>` show it
      succeeded. This run pushes a real snapshot to `stats`, as a daily run
      does
    - After the merge (the main agent, the same `gh` shell commands):
      a `gh workflow run stats.yml` run on `main` succeeds, and the `stats`
      branch has a `chore(stats): snapshot <that UTC date>` commit
      (`gh api repos/minodisk/handpic/commits?sha=stats --jq '.[0].commit.message'`),
      or the run's log says `No change since the last snapshot.`
    - After that run, the user has been asked whether to delete
      `STATS_TOKEN` (the main agent asks; the deletion is the user's)
  - Implementation approach:
    - Files: `.github/workflows/stats.yml` (the comment at lines 49-52 and
      the step at lines 53-57), `.github/actionlint.yaml` (new on `main`),
      `CONTRIBUTING.md` (lines 146-151, and "prereleases and drafts included"
      at line 115), `docs/agents/github-actions-workflows.md` (line 22 and a
      new entry). `tools/stats/snapshot.sh` does not change: it reads
      `GH_TOKEN` from the environment, and its comment about a 403 on the
      traffic endpoints still holds. Do not touch `release.yml`,
      `docs/agents/app.md`, `docs/plans/_archived/` or
      `docs/plans/review-history/`
    - The shape, the token step placed right before `Take the snapshot`:

      ```yaml
      - id: app-token
        uses: actions/create-github-app-token@v3
        with:
          client-id: ${{ vars.RELEASE_APP_CLIENT_ID }}
          private-key: ${{ secrets.RELEASE_APP_PRIVATE_KEY }}
          permission-administration: read
          permission-contents: read
      - name: Take the snapshot
        env:
          GH_TOKEN: ${{ steps.app-token.outputs.token }}
          GH_REPO: ${{ github.repository }}
        run: tools/stats/snapshot.sh stats
      ```

    - `@v3` by major tag, as the repository's other actions are pinned, and
      `client-id`, not `app-id`: v3's `action.yml` gives `app-id` a
      `deprecationMessage`. It defines `permission-administration` and
      `permission-contents` and the output `token` (checked with
      `gh api 'repos/actions/create-github-app-token/contents/action.yml?ref=v3'`)
    - Leave `owner` and `repositories` unset: the token then covers the
      current repository only
    - `.github/actionlint.yaml`, the same shape as the release branch's file
      so the two merge by keeping both `paths` entries:

      ```yaml
      paths:
        .github/workflows/stats.yml:
          ignore:
            # actionlint 1.7.12's bundled metadata of actions/create-github-app-token
            # predates v3, whose action.yml defines client-id and deprecates app-id.
            - 'missing input "app-id" which is required by action "actions/create-github-app-token@v3"'
            - 'input "client-id" is not defined in action "actions/create-github-app-token@v3"'
      ```

      Verify during implementation that `mise exec -- actionlint` reports
      nothing else for the new step. If it also rejects a `permission-*`
      input, add that exact message to the list and record it in
      `learnings.md`
    - The branch `chore/release-please-app-token` creates the same file with
      a `.github/workflows/release.yml` entry. Whichever PR merges second
      gets an add/add conflict on `.github/actionlint.yaml` and resolves it
      by keeping both entries under the one `paths:` key. Before the push and
      again before the merge, check whether `main` already has the file
      (`git fetch origin main && git show origin/main:.github/actionlint.yaml`);
      if it does, rebase and add the `stats.yml` entry beside the
      `release.yml` one
    - `docs/agents/github-actions-workflows.md`: in "An empty secret looks
      set in `gh secret list`", keep the account (it is what happened) but
      refer to the secret without its name, for example "the token secret the
      workflow read then". Add one entry under "Secrets" for an App token
      minted in a workflow, tagged by what this step observes: the
      `permission-*` inputs narrow the token below what the App is installed
      with, a permission the installation lacks fails the token step, and
      actionlint 1.7.12 needs the two ignores in `.github/actionlint.yaml`
      per workflow file. Write only what the step's runs showed; tag the rest
      **Inferred**
    - `CONTRIBUTING.md` has no Japanese pair, so no translation changes
    - Commit message: `ci: read the stats with a GitHub App token`
    - Pushing a workflow change needs the `workflow` scope on the `gh` token
      (`docs/agents/github-actions-workflows.md`, "Pushing a workflow change
      needs the `workflow` scope")

## Trade-offs and risks

- **Draft releases leave `downloads.csv`.** GitHub lists draft releases only
  to a caller with push access; the PAT had `Contents: Read and write`, the
  new token asks for `Contents: read`. A draft exists only between
  release-please's draft and its publication and has no downloads yet, so the
  step keeps `read` and corrects the "prereleases and drafts included"
  wording in `CONTRIBUTING.md`. The other option is `permission-contents:
  write`, which keeps drafts listed and the wording as it is, at the cost of
  a snapshot token that could write to the repository. Not verified against
  the API at planning time: if the pre-merge run shows a draft row, keep the
  wording and record it in `learnings.md`.
- **A shared App.** One App and one private key serve both `release.yml` and
  `stats.yml`, so the release-please token (minted without `permission-*`
  inputs) also carries `Administration: read`, and a rotated or revoked key
  stops both workflows. A separate stats App would keep them apart at the
  cost of a second App and key to look after; the user chose to share.
- **The release branch's description becomes incomplete.** Its
  `docs/agents/app.md` rule and `release.yml` comment say the App has
  `Contents` and `Pull requests` read and write. Once
  `Administration: Read-only` is added that list is short by one. This plan
  does not touch those files; the session doing the release-please work
  decides whether to amend them.
- **An added permission must be accepted.** If the App exists already,
  adding `Administration: Read-only` takes effect only after the installing
  account approves it on the installation's page. Until then the token step
  fails; the pre-merge run shows it.
- **`.github/actionlint.yaml` on two branches.** Both branches add the file.
  The second to merge resolves the conflict by keeping both entries. The
  entries go away when an actionlint release knows v3's inputs.
- **The pre-merge run writes to `stats`.** Dispatching the branch's workflow
  pushes a real snapshot commit. That is what the daily run does, and a
  second run on the same UTC day replaces that day's rows.
- **A private key instead of a PAT.** It does not expire, but it is a
  long-lived credential; rotating it is manual.
- **The old secret.** `STATS_TOKEN` stays registered, expired and unused;
  whether to delete it is asked after the first successful run on `main`.

## Progress

- (2026-12-20) Step 1 complete
