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

# Drop the automatic seed from the Tauri app's settings.json

## Purpose

`crates/app` still looks, when it creates a new settings store without
`--settings`, for the removed Tauri app's `settings.json` under the config
dir (`dev.minodisk.handpic`, then the `LEGACY_IDENTIFIERS`
`com.minodisk.handpic` and `com.minodisk.riffle`) and seeds the store from
the first one found. The Tauri app is gone, so this lookup, its tests and
`LEGACY_IDENTIFIERS` are removed. After this, a new store starts empty (the
defaults) unless `--import-settings <path>` names a JSON file, which stays:
the real-machine test procedures use it to put `{"mcpEnabled": true}` into a
fresh store. An install that already has a `settings.sqlite` sees no change.

## Steps

- [x] Step 1: Seed a new settings store only from `--import-settings`
  - Done when:
    - A new store is seeded only from the `--import-settings` file. Without
      that flag a new store holds no key, with or without `--settings`,
      even when a `settings.json` exists under the config dir. A test in
      `settings.rs` covers this.
    - With `--import-settings`, a new store is seeded once as before: the
      existing read-rule tests (`the_import_settings_are_read_with_the_backend_rules`
      and the others built on the `seeded` helper),
      `a_malformed_or_missing_seed_gives_the_defaults`,
      `a_second_load_does_not_reread_a_changed_seed` and
      `the_seed_file_is_left_unchanged` still pass unchanged.
    - `git grep LEGACY_IDENTIFIERS -- crates CLAUDE.md docs/agents` prints
      nothing.
    - `CLAUDE.md`, `docs/agents/app.md` and the user docs (`README.md`,
      `docs/humans/usage.md` and their Japanese pairs) no longer say that a
      new store is filled from an earlier install's `settings.json`.
    - `mise run ci:local` passes locally and the PR's GitHub checks pass.
  - Implementation approach:
    - `crates/app/src/settings.rs`:
      - Remove `seed_sources`. `load_from` hands `import` to `seed`
        directly; `seed` takes the one optional path in place of a list.
        Keep `load`'s and `load_from`'s signatures (`main.rs` and
        `uitest.rs` call `load(path, import)`; `config` still places the
        default store through `datadir::settings_path`).
      - Keep what a given `--import-settings` does today: a missing or
        malformed file seeds nothing and the store is still created with
        the defaults; the file is only read; an existing store is never
        seeded again.
      - The log note of a new store (`settings store: new, …`) has three
        cases now: seeded N keys from the file, nothing seeded because the
        file could not be read, nothing seeded because no file was given.
        The `tried: <paths>` list goes with the lookup.
      - The `use crate::datadir::{self, IDENTIFIER, LEGACY_IDENTIFIERS}`
        import shrinks to `datadir`; `IDENTIFIER` has no other non-test use
        in this file.
      - Tests: delete the `tauri_json` helper,
        `the_current_identifier_wins_over_the_legacy_ones`,
        `the_newer_legacy_file_wins_when_the_current_one_is_absent` and
        `the_riffle_file_is_used_when_only_it_exists`. Rework the two other
        tests that use `tauri_json`: `the_import_flag_wins_over_the_config_dir`
        (keep what is still true: with an import and no `--settings`, the
        store under `<config>/<IDENTIFIER>/settings.sqlite` is created and
        seeded from the import) and
        `a_settings_flag_without_an_import_never_looks_under_the_config_dir`
        (becomes the regression test of this change: with a
        `<config>/<IDENTIFIER>/settings.json` present and no import, a new
        store is empty, both with and without a `--settings` path). Write
        the test first and see it fail on the current code for the
        no-`--settings` case.
      - Docs in the file: the module doc and `load`'s doc say the seed is
        the `--import-settings` JSON only. The other Tauri mentions in this
        file (`last_folder`, `Writes`, `shortcuts`) may be reworded too;
        this file is outside the parallel session's range.
    - `crates/app/src/datadir.rs`: delete `LEGACY_IDENTIFIERS` and its doc
      comment; drop "next to where the Tauri app kept its `settings.json`"
      from `settings_path`'s doc.
    - `CLAUDE.md`: in the `src/datadir.rs` sentence drop "and the earlier
      `LEGACY_IDENTIFIERS`"; in the `src/settings.rs` sentence replace "a
      new one seeded once from a Tauri `settings.json`, only read
      (`--import-settings <path>`, else, without `--settings`, the
      `IDENTIFIER` folder's under the config dir, else a
      `LEGACY_IDENTIFIERS` one's)" with a new one seeded once from the JSON
      file `--import-settings <path>` names, only read, else left empty.
    - `docs/agents/app.md`:
      - Section "The settings live in the app's own store, seeded once"
        (around l.1359-1387): the seed is the JSON of
        `--import-settings <path>`, every key verbatim; without the flag
        nothing is seeded and nothing under the config dir is read; drop
        "so the two apps' settings diverge from then on", "(or the paths
        tried)" and "next to where the Tauri app kept its `settings.json`".
      - Around l.3223: drop ", next to `LEGACY_IDENTIFIERS`".
      - Leave every other `--import-settings` procedure as it is, and the
        other port-origin mentions of the Tauri app to the parallel
        session.
    - User docs, each English file with its Japanese pair:
      - `README.md` (the "If you used the earlier app" paragraph) and
        `README.ja.md`: no longer "your settings are taken over once".
      - `docs/humans/usage.md`, "From the earlier app": the Settings bullet
        keeps where `settings.sqlite` lives and says a new install starts
        from the defaults; reword the list's lead-in to fit. In the MCP
        section drop "A new settings store takes its value over from an
        earlier install's (see Installing)". Same in
        `docs/humans/usage.ja.md`.
    - Do not touch `args.rs`, `main.rs`, `uitest.rs`, `crates/engine`,
      `.claude/**`, `todo.md`, `CHANGELOG.md` or `docs/plans/**` other than
      this plan folder.
    - Commit type: `feat(app): …` (not breaking), so the changelog says that
      a new install no longer takes over the 1.x app's settings.

## Decisions

1. User docs are updated in this PR, so they do not describe removed
   behaviour.
2. A user still on 1.10.0 starts from the default settings on upgrade
   (judgments live in the sidecars and are unaffected). This is the intent
   of the removal; every 2.x install already has its `settings.sqlite`.
3. Commit type `feat(app)` (minor bump, a changelog line), not breaking: a
   one-time carry-over from a two-major-old app does not warrant 3.0.0, and
   `refactor` would hide a user-visible change.
4. `.claude/skills/release/references/reinstall-notice.md` is left alone as
   the record of the 2.0.0 notice.
5. The port-origin mentions at `docs/agents/app.md` around l.5142 and
   l.5624 and `crates/app/src/filter.rs` l.222 are left to the parallel
   session rewriting Tauri mentions, which was told about them.
6. `CLAUDE.md` and `docs/agents/app.md` are also edited by that session
   (other sentences); rebase before the PR if it lands first.

## Progress

- 2026-12-14: Step 1 done. A new settings store is seeded only from the file
  `--import-settings` names; without it the store starts empty.
  `LEGACY_IDENTIFIERS` is gone. The regression test was seen failing on the
  old code (noted in `learnings.md`).
