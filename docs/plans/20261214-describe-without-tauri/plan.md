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

# Describe the app without the removed Tauri app

## Purpose

The Tauri app was removed in #1150, but comments, test function names and
guides still explain the code by pointing at it ("as the Tauri app's", "a port
of the Tauri X", `the_tabs_are_in_the_tauri_order`, "a port of `sort.ts`").
The thing pointed at exists only in git history, so a reader cannot follow the
reference. This plan rewrites those passages to say what the code does or
what the value is. No behavior changes: only comments, documentation, test
function names and one test-local variable name change.

### Rewrite rules (all steps)

1. A reference used as the explanation ("as the Tauri `refilter`", "the Tauri
   strip's", "a port of `filter.ts`", "Ported from `tree.test.ts`") is
   replaced by the content: the rule, the value, or the reason. When the
   sentence already states the content and the reference only adds the
   origin, delete the reference.
2. A "deliberate difference from" note (for example `treekeys.rs`, the strip
   menu's judgment groups in `context.rs`, natord in `sort.rs`) keeps the
   behavior and its reason, stated on its own terms ("Left / Right are not
   tree keys, so they page the strip"), without naming what it differs from.
3. A historical fact where the history itself is the information (a
   measurement's conditions, the 1.x releases' assets, the `riffle` deb, an
   API the engine once served) keeps the fact and names the subject "the
   earlier app" / "the earlier webview app", the wording
   `docs/agents/shared-crates.md` already uses, or "the 1.x releases".
4. Web-frontend identifiers that come with such a reference (DOM ids such as
   `#side` or `#filter-menu`, CSS variables, JS function names such as
   `positionEl` or `menuPosition`, removed command names such as
   `scan_folder`) go with it. Do not hunt for others beyond the lines the
   two greps below find.
5. Do not re-wrap untouched lines. Keep each edit inside the lines it must
   change, so the diff stays reviewable and stays clear of the out-of-scope
   lines.

### Out of scope (never touched; a parallel PR deletes this code and text)

- `crates/app/src/settings.rs`, `crates/app/src/args.rs`,
  `crates/app/src/datadir.rs`.
- Every passage about the `settings.json` seed, `--import-settings` or
  `LEGACY_IDENTIFIERS`. As of main `89788c67` that is:
  - `CLAUDE.md` lines 295-302 (the `datadir.rs` description) and 328-332 (the
    `settings.rs` seed description).
  - `docs/agents/app.md`: the section "The settings live in the app's own
    store, seeded once" (Tauri on lines 1366, 1373, 1378), the MCP test-run
    rule (2007-2008), the "no AI toggle" rule (2898-2900), and the lines that
    mention `--import-settings` or `LEGACY_IDENTIFIERS` without the word
    Tauri (1430, 3025, 3223, 4282).
- `docs/plans/**`, `CHANGELOG.md`, `todo.md`.
- `crates/app/Cargo.lock` (`tauri-winrt-notification`).
- `crates/core/src/xmp.rs` (the legacy `xmp:Rating` -1).

In scope although they mention the seed (the parallel PR removes the
automatic `settings.json` seed and `LEGACY_IDENTIFIERS`; the
`--import-settings` flag stays): the `lastFolder` rule and the `panels` rule
of `docs/agents/app.md` (lines 5141-5142 and 5623-5624) and
`crates/app/src/filter.rs:222`. They are rewritten to describe the stored
value, or a value given through `--import-settings`, with no Tauri
`settings.json`.

## Steps

- [x] Step 1: Rewrite the comments and test names in `crates/app/src` (and
      one engine comment)
  - Done when:
    - `git grep -il tauri -- crates` lists only `crates/app/Cargo.lock`,
      `crates/app/src/datadir.rs` and `crates/app/src/settings.rs`.
    - `git grep -n -E '\b[a-z]+(\.test)?\.ts\b|index\.html' -- crates`
      prints nothing.
    - The diff of `crates/**/*.rs`, with comment lines removed, holds only
      the nine test `fn` renames, the two lines of the test-local variable
      in `meta.rs`, and the `reason = "..."` string of the `#[expect]` at
      `main.rs:1972`. Check with `git diff origin/main -- crates | grep -E
      '^[+-]' | grep -v -E '^(\+\+\+|---)' | grep -v -E '^[+-]\s*//'`.
    - No test is added, removed or changed in body.
    - `mise run ci:local` passes locally and the PR's GitHub checks pass.
  - Implementation approach (as far as it is known; omit if unknown):
    - Files with Tauri mentions (about 150 lines): `main.rs` (18),
      `settingsmodal.rs` (10), `scan.rs` (8), `filter.rs` (7), `strip.rs`
      (6), `sort.rs`, `settingsview.rs`, `overlay.rs` (5 each), `zoom.rs`,
      `cache.rs` (4 each), `viewed.rs`, `peaking.rs`, `menu.rs`, `logger.rs`
      (3 each), `sequence.rs`, `rename.rs`, `pager.rs`, `meta.rs`,
      `judgment.rs`, `history.rs` (2 each), and one line each in `tree.rs`,
      `trash.rs`, `thumbs.rs`, `stripheight.rs`, `sidecars.rs`,
      `session.rs`, `resync.rs`, `perfgraph.rs`, `panewidths.rs`,
      `panels.rs`, `mark.rs`, `import.rs`, `idle.rs`, `folderops.rs`,
      `focus.rs`, `faces.rs`, `facemesh.rs`, `eyes.rs`, `exif.rs`,
      `dropped.rs`, `dialog.rs`, `datefolder.rs`, `context.rs`,
      `companion.rs`.
    - Files with `.ts` / `index.html` references but no Tauri mention (about
      115 lines in total, many on the same lines as above): `burst.rs`,
      `empty.rs`, `keys.rs`, `perf.rs`, `prefetch.rs`, `progress.rs`,
      `selection.rs`, `treekeys.rs`, `viewonly.rs`, and
      `crates/engine/src/index.rs:490` (`focus.ts`'s tier).
    - Test function renames, each keeping what the test asserts (read the
      body before naming). Suggested names; the implementer may choose
      better ones:
      - `cache.rs` `the_texts_are_the_tauri_ones` ->
        `the_texts_are_the_cache_pages`
      - `logger.rs`
        `the_default_is_the_identifier_folder_in_the_tauri_log_dir_shape` ->
        `the_default_is_the_identifier_folder_under_the_os_log_dir`
      - `menu.rs` `every_exif_heading_follows_the_tauri_names` ->
        `every_exif_heading_has_its_name`
      - `settingsmodal.rs` `a_preset_fills_the_fields_in_the_tauri_order` ->
        `a_preset_fills_the_fields_in_color_order`
      - `settingsmodal.rs` `every_action_has_its_tauri_label` ->
        `every_action_has_its_label`
      - `settingsmodal.rs` `the_tabs_are_in_the_tauri_order` ->
        `the_tabs_are_in_order`
      - `settingsmodal.rs` `the_formats_are_the_tauri_radios_in_order` ->
        `the_formats_are_the_radios_in_order`
      - `sort.rs` `the_stored_sort_order_follows_the_tauri_rule` ->
        `the_stored_sort_order_is_parsed_by_its_rule`
      - `strip.rs` `the_default_geometry_is_the_tauri_strips` ->
        `the_default_geometry_has_its_numbers`
    - `meta.rs:482`: the test-local `let tauri = [...]` gets a name that says
      what the list is (for example `eye_rows`).
    - Before renaming, check that the new name does not collide inside its
      `mod tests`. No file outside `docs/plans/**` names these tests
      (checked with `git grep`); the archived plans that do are not updated.
    - `main.rs:1972` is a `reason = "the Tauri `trashed`'s parameters"`
      string inside an `#[expect(...)]` attribute: reword the reason only.
    - Constants explained by origin (`overlay.rs` mark arm / gap, colors and
      line widths, `zoom.rs` `CROP_MAX` and the debounce, `scan.rs` read
      slots and thread counts, `logger.rs` 1 MB, `thumbs.rs`
      `MAX_IN_FLIGHT`, `panewidths.rs` 220 px, `strip.rs` / `stripheight.rs`
      144 x 96 box): state what the value is for. Where the only known
      reason is "inherited", describe the value itself and add no invented
      rationale.
    - Test-module comments such as "Ported from `tree.test.ts`. Left out:
      ...": say what the tests cover. Keep a "left out" note only when it
      still tells the reader about a missing feature of this app (for
      example the `Genre` section in `filter.rs`, file rename in
      `rename.rs`), phrased as what this app does not have.
    - `companion.rs:82` ("The Tauri app's features Handpic does not have
      yet") becomes a statement about the tools kept for features not
      implemented yet.
    - `filter.rs:222` ("the Tauri `settings.json`'s `filter`") is in scope:
      describe it as the stored `filter` value of the settings store (saved
      by an earlier session or given through `--import-settings`) and keep
      the rest of the comment, which states its shape.
    - `filter.rs:235`, `sort.rs:14`, `sort.rs:19`, `session.rs:2` and
      `panels.rs:2` describe stored setting keys and their parse rules.
      Reword them the same way ("the stored `filter` by its rule: ...", "a
      value an earlier version stored, whose ranking was removed"). Do not
      mention `settings.json`. See "Trade-offs and risks" on whether they
      are in scope.
    - `cargo fmt` does not re-wrap comments here (no `rustfmt.toml`), so
      keep lines within the surrounding width by hand.

- [ ] Step 2: Rewrite `docs/agents/app.md`
  - Done when:
    - `git grep -n -i tauri -- docs/agents/app.md` prints only the
      out-of-scope lines listed under "Out of scope" (six lines at main
      `89788c67`: 1366, 1373, 1378, 2007, 2898, 2900; fewer or none if the
      parallel PR merged first), and `git diff` shows none of those lines
      changed.
    - `git grep -n -E '\b[a-z]+(\.test)?\.ts\b|index\.html' --
      docs/agents/app.md` prints nothing.
    - `mise run ci:local` passes locally (lychee with `--include-fragments`)
      and the PR's GitHub checks pass.
  - Implementation approach (as far as it is known; omit if unknown):
    - About 120 in-scope Tauri lines and 25 `.ts` lines, following the
      rewrite rules above. Step 1 need not be merged first, but where the
      guide and a module comment describe the same thing, use the wording
      Step 1 chose.
    - Two headings name Tauri: "A sidecar format switch keeps the Tauri
      order (Inferred)" (line 3148) and "`keypressToPixels` differs from the
      Tauri app's (Inferred)" (line 6664). Rename both by content. No
      `.md#...` fragment link points at either (checked), but line 4590
      quotes the second heading's title; update it in the same edit.
    - One more heading holds a `.ts` reference: "The `Face focus` state is
      `mark.rs`'s port of `focus.ts` (Inferred)" (line 2233). Rename it too
      and `git grep` for its title before changing it.
    - History kept under rule 3: the deb `Package: riffle` of v1.10.0 (1026),
      `verify-release.sh` on `v1.10.0` (1196), the draft-then-publish
      workflow of #364 (1076), the 537-crate measurement (1290), the two
      Zed patches kept out of the root workspace (71), the moire and latency
      comparisons (3626-3628, 6664-6669, 6944), and the engine's callbacks
      section (1229, 1244).
    - Line 774 ("`IDENTIFIER`, the one the Tauri app had") is about the
      bundle identifier, not `LEGACY_IDENTIFIERS`. It is treated as in
      scope; see "Trade-offs and risks".
    - Line 2551-2554 (`icons.ts`, `LICENSE-lucide` "first copied from the
      Tauri app's"): keep the license fact, drop the origin.
    - The `lastFolder` rule (lines 5141-5142) and the `panels` rule (lines
      5623-5624) are in scope. Rewrite each as a statement about the stored
      value: `lastFolder` is a plain string, and a store that holds one
      (saved by an earlier session or given through `--import-settings`)
      reopens that folder on the first launch; `panels` is
      `{"left": bool, "strip": bool, "right": bool}`, and a store that holds
      one comes up with those panes. Keep the rest of each rule (where
      `lastFolder` is written; a missing or non-boolean entry meaning shown)
      as it is. Do not say the value is seeded automatically or name a
      `settings.json`.
    - If the parallel PR has merged and already reworded either rule, keep
      its wording and only confirm no Tauri reference is left.

- [ ] Step 3: Rewrite `CLAUDE.md` and the remaining guides, and verify the
      whole tree
  - Done when:
    - `git grep -il tauri -- . ':!docs/plans' ':!CHANGELOG.md' ':!todo.md'`
      lists only: `CLAUDE.md`, `crates/app/Cargo.lock`,
      `crates/app/src/datadir.rs`, `crates/app/src/settings.rs`,
      `docs/agents/app.md`, `docs/agents/app-log.md`,
      `docs/agents/shared-crates.md` (fewer if the parallel PR merged
      first).
    - In those files the remaining lines are only: `CLAUDE.md` line 329
      (the seed description); the six out-of-scope lines of `app.md` (1366,
      1373, 1378, 2007, 2898, 2900); and the plan paths
      `docs/plans/_archived/20261118-remove-tauri/...` in `app-log.md`
      (line 64) and `shared-crates.md` (lines 1372 and 1820), which name a
      folder that cannot be renamed.
    - `git grep -n -E '\b[a-z]+(\.test)?\.ts\b|index\.html' -- crates
      CLAUDE.md docs/agents` prints nothing.
    - `docs/humans/performance.md` and `docs/humans/performance.ja.md`
      changed together and say the same thing.
    - `mise run ci:local` passes locally and the PR's GitHub checks pass.
  - Implementation approach (as far as it is known; omit if unknown):
    - Assumes Steps 1 and 2 are merged, so the tree-wide greps above are
      the final check.
    - `CLAUDE.md`: 45 lines hold a Tauri or `.ts` reference (lines 346 to
      813, plus 329, which stays). Remove "a port of `X.ts`" / "the port of
      `X.ts`" / "after `index.html`'s ..." and the Tauri references from
      the module descriptions; each description already says what the
      module holds, so most edits are deletions. Delete the closing
      paragraph "The `.ts` files a `crates/app` module is called a port of
      ... they are in git history." (lines 811-814), which has nothing left
      to explain.
    - `CLAUDE.md` wraps the Layout section as one long paragraph. Do not
      re-wrap it, and leave lines 295-302 and 328-332 byte-identical, so
      the parallel PR's hunks there do not conflict. The nearest in-scope
      edits are at lines 346 and 348.
    - `docs/agents/shared-crates.md`: lines 1301, 1325, 1338 (measurement
      entries: "the earlier app's `faces_of` / `eyes_of` command"), 827
      (`focus.ts` `photoTier`), 1371 ("before the remove-tauri plan": name
      the plan by its path only), 1814 (`tauri-app.md`, the removed guide's
      file name in a lesson: say "two removed guides" or name only
      `ui-styling.md`).
    - `docs/agents/app-log.md:22` (the log folder's shape: describe the
      shape, `data_local_dir()/<identifier>/logs`, which the sentence
      already does), `docs/agents/tract-onnx-inference.md:323`,
      `CONTRIBUTING.md:126` ("the 1.x releases (up to 1.10.0)"),
      `.claude/skills/develop/README.md:673`, `tools/app-icon/gen.py:27`
      (a comment naming the `tauri icon` command: describe the entry set
      kept instead).
    - `docs/humans/performance.md` lines 206 and 221 and
      `docs/humans/performance.ja.md` lines 127 and 136: "the earlier Tauri
      app" -> "the earlier app" (measurement conditions, rule 3), both
      languages in this PR.
    - `.claude/skills/delegate/SKILL.md:79` names `src/filter.ts` as a
      generic example of a backticked path, not this app's file. Leave it.

## Trade-offs and risks

- **`.ts` references: removed (decided).** Remove every "a port of `X.ts`"
  and `X.test.ts` reference together with the Tauri ones, and delete
  `CLAUDE.md`'s closing paragraph. The files exist only in git history,
  exactly like the Tauri commands; the closing paragraph exists only to
  explain them and itself says "Tauri"; and most of the `.ts` references sit
  on the same lines as the Tauri ones. Cost: about 180 more lines.
- **"The earlier app" for history.** For measurements and release history
  the earlier app is the content, so rule 3 keeps it under the name
  `shared-crates.md` already uses.
- **Lines that describe stored settings but not the seed.** `filter.rs:222`
  and the two `app.md` rules (5141-5142, 5623-5624) are in scope by the
  caller's decision. `filter.rs:235`, `sort.rs:14` and `19`, `session.rs:2`,
  `panels.rs:2` and `app.md:774` mention the Tauri app's keys, values or
  identifier in the same way; they are outside the three excluded files and
  do not mention the seed, so the plan treats them as in scope too. If the
  parallel PR also edits any of these, the later PR to merge gets a small
  comment-only conflict to resolve by taking the wording without Tauri.
- **Unavoidable residue.** The archived plan folder is named
  `20261118-remove-tauri`, so three guide lines that cite it still match
  `git grep -i tauri`. The acceptance check has to allow those paths.
- **`docs/humans/performance.md` / `.ja.md`.** Not in the requirement's
  enumeration command, but not out of scope either; Step 3 includes them
  (two lines each, both languages).
- **Order against the parallel PR.** If it merges first, the out-of-scope
  residue shrinks and a rebase may touch `CLAUDE.md` and `app.md`; re-run
  the greps after the rebase. If this plan's steps merge first, the
  parallel PR rebases over comment-only changes outside its lines.
- **Invented rationale.** Replacing "as the Tauri app's" on a constant
  tempts a made-up reason. The rule is to state the value and what it
  controls, and to give a reason only when the surrounding code or guide
  already states one.

## Progress

- (2026-12-16) Step 1 complete
