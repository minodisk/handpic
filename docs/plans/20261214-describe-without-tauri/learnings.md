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

## Deferred issues (todo candidates)

- Comments still point at the removed web frontend under names the plan's
  greps do not match, left alone by rewrite rule 4 ("do not hunt for
  others"). In the app: `style.css`'s tokens in `crates/app/src/theme.rs`
  (the `danger_hover` field and `DARK`) and `crates/app/src/perfgraph.rs`
  (the color constants), and "`commands.rs`'s three `filter_setting` tests"
  in `crates/app/src/filter.rs`'s tests. In the engine: "the frontend" in
  `crates/engine/src/{diagnostics,exif,index,sidecar,trash,watch}.rs` (with
  `scan_folder` and `openDir` in `watch.rs`, the `sidecar-error` event in
  `sidecar.rs`) and "the webview" in `crates/engine/src/shortcuts.rs`. Basis:
  the final whole-tree check of Step 3.
