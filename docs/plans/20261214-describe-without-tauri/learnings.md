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
