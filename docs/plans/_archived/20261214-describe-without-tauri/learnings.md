# Learnings

## Step 1

- After #1419 merged, `crates/app/src/datadir.rs` no longer mentions Tauri,
  so the first Done-when grep lists only `crates/app/Cargo.lock` and
  `crates/app/src/settings.rs`. #1419 had not reworded the `filter.rs`,
  `sort.rs`, `session.rs` or `panels.rs` comments, so Step 1 did.
- The `.ts` grep without `-i` does not match the vendored
  `gpui-pre-windows` URL (`workspacesHistoryMainService.ts`); with `-i` it
  does. The Done-when grep has no `-i`.
- Test modules whose only doc comment was "Ported from `X.test.ts`" and
  single tests documented only as "`X.test.ts`'s ... cases" lost that comment
  where the test name already says what it covers.
- `main.rs`'s `#[expect(clippy::too_many_arguments)]` on `trashed` now gives
  the parameters themselves as its reason.
- Rule 5 (no re-wrap) was relaxed for three short paragraphs (`exif.rs`,
  `history.rs`, `context.rs` module docs) where keeping the old breaks left a
  one-word line.

## Step 2

- #1419 and #1421 had merged, so the six `app.md` lines first left to #1419
  were down to the MCP test-run rule, the "no AI toggle" rule and two lines of
  the settings store section, and all were rewritten here. `plan.md`'s "Out of
  scope" and Done-when follow; `settings.rs`'s four comment lines moved to
  Step 3.
- Five headings were renamed, two of them beyond the plan's three: "The engine
  names no event and no `AppHandle`" (a type only the removed app had) and
  "The pieces both apps needed live in the engine". Outside `docs/plans/**`
  only the `keypressToPixels` heading was quoted anywhere (the performance
  overlay section), and no `.md#...` link points at any of them.
- The two greps miss names that came with a reference but sit on the next
  line. Listing every backticked camelCase word of the guide that occurs
  nowhere in `crates`, `tools` or `.github` found them (`dropCounter`,
  `openDirectory`, `forceLabel`, `changePanels`). After the rewrite only
  `aiEnabled` is left, the stored key the "no AI toggle" rule is about.
- Corrected against the code rather than only reworded: a format switch
  clears the judgment entries of the undo histories (`drop_judgments`), not
  the whole histories, and `lastFolder` is reopened at launch only while it is
  a directory (`session::startup_folder`).
- Left as they are, having no Tauri or `.ts` reference: the rules that compare
  with JavaScript's `toFixed` / `Math.round` (the meta pane's numbers, which a
  test name also mentions) and "the DOM's `detail`" in the delete dialog's
  rule.

## Step 3

- The two greps miss names that came with a reference here too. Listing every
  backticked camelCase or snake_case word of `CLAUDE.md` that occurs nowhere
  in `crates`, `tools` or the root scripts found `metaGroups`, `toggleZoom`,
  `requestCrop` and `burstOf`; all are gone.
- Corrected against the code rather than only reworded: `CLAUDE.md` said the
  no-folder message had no drop clause, while `empty.rs`'s `OPEN_TEXT` starts
  with "Drop a folder onto the window"; and the `Analysis` rows left to
  "`metaGroups`' rows" are now named (the eye state with its openness, the
  head pose), as `meta::analysis` lists them.
- `CONTRIBUTING.md` says "the earlier app's releases (up to 1.10.0)" rather
  than the plan's "the 1.x releases": `CHANGELOG.md` starts at 0.1.0.
- `shared-crates.md` cited the remove-tauri plan at its path from before the
  archive move; it now cites the `_archived/` one.
- The removed frontend and its commands were also named without "Tauri" or a
  `.ts` file (`style.css`, "the frontend", "the webview"), and fixing those
  turned up more beside them: `.setup()` and the log plugin, managed state,
  muda and `app_menu`, the `commands::*` names, `faces-progress` /
  `sidecar-error` events, `File > Reload Folder`. Listing every backticked
  name in the `crates` comments that occurs in no code line found the ones no
  grep word covers.
- Two comments were wrong for this app, not only worded for the old one: a
  failed folder watch has no rescan on focus and no `File` menu to fall back
  on (the tree menu's `Refresh` re-lists the open folder), and the panic hook
  is installed in `main`, right after the logger.

## Deferred issues (todo candidates)

- `Keymap::accelerator_for` and `accelerator` in
  `crates/engine/src/shortcuts.rs` have no caller outside that file's tests:
  the app has no menu bar. Decide whether to delete them with their tests.
  Basis: rewriting their comments in Step 3.
  Checked on 2026-12-16 with `git grep -n -w -E 'accelerator_for|accelerator'
  -- crates`: the only non-test caller of `accelerator` is `accelerator_for`
  itself. Done when: both functions and their tests are gone with
  `mise run ci:local` passing (`forbidden` and its "is a menu accelerator"
  refusal stay, the app uses them), or a comment on them says why they are
  kept.
