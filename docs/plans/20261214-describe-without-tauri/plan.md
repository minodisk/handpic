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

### Out of scope (never touched)

- `docs/plans/**`, `CHANGELOG.md`, `todo.md`.
- `crates/app/Cargo.lock` (`tauri-winrt-notification`).
- `crates/core/src/xmp.rs` (the legacy `xmp:Rating` -1).

The plan first also left out `crates/app/src/settings.rs`, `args.rs`,
`datadir.rs` and every passage about the `settings.json` seed,
`--import-settings` or `LEGACY_IDENTIFIERS`, because the parallel PR #1419
was deleting that code and text. #1419 has merged, so what it left is in
scope: the remaining lines of `docs/agents/app.md` in Step 2, and
`crates/app/src/settings.rs` (four comment lines) and `CLAUDE.md` in Step 3.
#1419 removed the automatic `settings.json` seed and `LEGACY_IDENTIFIERS`;
the `--import-settings` flag stays. A passage about a stored value describes
it as the stored value, or one given through `--import-settings`, with no
Tauri `settings.json`.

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

- [x] Step 2: Rewrite `docs/agents/app.md`
  - Done when:
    - `git grep -n -i tauri -- docs/agents/app.md` prints nothing (a line
      that cites the archived plan folder `20261118-remove-tauri` would be
      allowed; there is none).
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
    - The MCP test-run rule ("an earlier Tauri build may hold it") and the
      "no AI toggle" rule ("a store seeded from the Tauri app"), first left
      to #1419, are in scope: name no app in the first, and in the second
      keep the user's dated decision and describe the unread key as one a
      store already holds or `--import-settings` copies in.

- [x] Step 3: Rewrite `CLAUDE.md`, the remaining guides, the comments of
      `crates/app/src/settings.rs` and the comments that still describe the
      removed web frontend, and verify the whole tree
  - Done when:
    - `git grep -il tauri -- . ':!docs/plans' ':!CHANGELOG.md' ':!todo.md'`
      lists only `crates/app/Cargo.lock`, `docs/agents/app-log.md` and
      `docs/agents/shared-crates.md`.
    - In those two guides the remaining lines are only the plan paths
      `docs/plans/_archived/20261118-remove-tauri/...` in `app-log.md`
      (line 63) and `shared-crates.md` (lines 1372 and 1820), which name a
      folder that cannot be renamed.
    - The diff of `crates/**/*.rs` holds only comment lines (and the blank
      line after a deleted comment), except one test `fn` rename in
      `crates/app/src/meta.rs` (`keeps_meta_ts_order_across_groups` to
      `keeps_the_row_order_across_groups`), which dropped the removed `meta.ts`.
    - `git grep -n -i -E 'style\.css|commands\.rs|frontend|webview' --
      crates CLAUDE.md docs/agents CONTRIBUTING.md` lists only history kept
      under rule 3: lines of `docs/agents/shared-crates.md` about the earlier
      webview app, and the removed CI step's name in
      `docs/agents/github-actions-workflows.md`.
    - `git grep -n -E '\b[a-z]+(\.test)?\.ts\b|index\.html' -- crates
      CLAUDE.md docs/agents` prints nothing.
    - `docs/humans/performance.md` and `docs/humans/performance.ja.md`
      changed together and say the same thing.
    - `mise run ci:local` passes locally and the PR's GitHub checks pass.
  - Implementation approach (as far as it is known; omit if unknown):
    - Assumes Steps 1 and 2 are merged, so the tree-wide greps above are
      the final check.
    - `crates/app/src/settings.rs`: four comment lines (4, 56, 89 and 167 at
      `5e5c85f4`): the module doc ("as the Tauri app did"), `last_folder`
      ("the Tauri app's key"), the logged write failure ("as in the Tauri
      app") and the shortcuts write ("as the Tauri `update_keymap` saves
      them"). Describe the stored values and the rule itself.
    - Comments that name the removed frontend without "Tauri" (added on
      review; an exception to rule 4's "do not hunt for others"):
      `theme.rs` and `perfgraph.rs` (`style.css`), `filter.rs`
      (`commands.rs`'s tests), `main.rs` and `peaking.rs` (a CSS selector,
      the canvas `drawImage`) in `crates/app/src`, and `diagnostics.rs`,
      `exif.rs`, `import.rs`, `index.rs`, `shortcuts.rs`, `sidecar.rs`,
      `trash.rs` and `watch.rs` in `crates/engine/src` ("the frontend", "the
      webview", and the removed commands, events and menu beside them). Also
      the same names in `CLAUDE.md` and `docs/agents/photolab.md`. Check each
      against its caller in `crates/app`.
    - `CLAUDE.md`: about 45 lines hold a Tauri or `.ts` reference. Remove "a port of `X.ts`" / "the port of
      `X.ts`" / "after `index.html`'s ..." and the Tauri references from
      the module descriptions; each description already says what the
      module holds, so most edits are deletions. Delete the closing
      paragraph "The `.ts` files a `crates/app` module is called a port of
      ... they are in git history." (lines 811-814), which has nothing left
      to explain.
    - `CLAUDE.md` wraps the Layout section as one long paragraph. Do not
      re-wrap it.
    - `docs/agents/shared-crates.md`: lines 1301, 1325, 1338 (measurement
      entries: "the earlier app's `faces_of` / `eyes_of` command"), 827
      (`focus.ts` `photoTier`), 1371 ("before the remove-tauri plan": name
      the plan by its path only), 1814 (`tauri-app.md`, the removed guide's
      file name in a lesson: say "two removed guides" or name only
      `ui-styling.md`).
    - `docs/agents/app-log.md:22` (the log folder's shape: describe the
      shape, `data_local_dir()/<identifier>/logs`, which the sentence
      already does), `docs/agents/tract-onnx-inference.md:323`,
      `CONTRIBUTING.md:126` ("the earlier app's releases (up to 1.10.0)",
      as its 0.x releases count too),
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
  identifier in the same way, so the plan treats them as in scope too.
- **Unavoidable residue.** The archived plan folder is named
  `20261118-remove-tauri`, so three guide lines that cite it still match
  `git grep -i tauri`. The acceptance check has to allow those paths.
- **`docs/humans/performance.md` / `.ja.md`.** Not in the requirement's
  enumeration command, but not out of scope either; Step 3 includes them
  (two lines each, both languages).
- **The parallel PR merged first.** #1419 merged before Step 2, which is why
  the lines first left to it moved into Steps 2 and 3 (see "Out of scope").
- **Invented rationale.** Replacing "as the Tauri app's" on a constant
  tempts a made-up reason. The rule is to state the value and what it
  controls, and to give a reason only when the surrounding code or guide
  already states one.

## Progress

- (2026-12-16) Step 1 complete
- (2026-12-16) Step 2 complete
- (2026-12-16) Step 3 complete
