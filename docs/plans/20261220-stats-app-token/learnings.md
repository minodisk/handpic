# Learnings: stats-app-token

## Step 1

- `mise exec -- actionlint` (1.7.12) on the new token step reports exactly
  the two expected errors without `.github/actionlint.yaml` (`missing input
  "app-id"` and `input "client-id" is not defined`) and nothing with it. Its
  bundled metadata already knows `permission-administration` and
  `permission-contents`, so no extra ignore was needed.
- `origin/main` had no `.github/actionlint.yaml` at implementation time, so
  the file was created with the `stats.yml` entry only. The release-please
  branch adds the same file with a `release.yml` entry; whichever merges
  second keeps both entries under the one `paths:` key.
- Drafts: the step keeps `permission-contents: read` (decided by the main
  agent), and `CONTRIBUTING.md` now says "prereleases included, drafts not".
  Not yet verified against the API; if the pre-merge run lists a draft row,
  restore the old wording.
- The new rule in `docs/agents/github-actions-workflows.md` is tagged
  **Inferred**: no run with the App token has happened yet. Once the
  pre-merge run succeeds (or the token step fails on an unaccepted
  permission), the tag can become Measured / Hit.
