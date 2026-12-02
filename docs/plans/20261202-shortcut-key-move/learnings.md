# Learnings: shortcut-key-move

## Step 1

- `Keymap::move_key` ends with `refill`, like `remove` and `reset`. The three
  cases the plan named all round-trip
  (`from_overrides(overrides()) == keymap`): the robbed action holding only
  that key (its default; not stored, so a later load displaces it again), the
  robbed action holding it as a non-default key (it falls back to its
  defaults and is not stored), and an overridden robbed action whose default
  is free (stored as `[]`, so it stays unassigned). Tests in
  `crates/engine/src/shortcuts.rs` pin each.
- `merge` needed no change for an empty override: it is in `pending`, so the
  displaced-defaults loop skips it, and the first inner pass applies it
  (`all` over no keys is true). `parse_keys` now returns `Some(vec![])` for a
  literally empty array and still `None` for a list emptied only by dropping
  modifier-only keys.
- The engine gained `shortcuts::refusal(key)` (the platform's `forbidden`
  rule as the message `add` gives) and `Keymap::holder_of(key)`, so
  `settingsmodal::captured` refuses an unbindable key before it offers a
  move without duplicating the engine's scan.
- A pending move is not dropped by a pointer press (`cancel_capture` leaves
  it): clearing it in the capture phase would redraw the row without its
  `Move` button before the button's click. Escape, `Cancel`, another capture,
  any edit and a close drop it. The `SettingsCapture` key context stays set
  while a move is pending, so Tab does not walk the focus onto a control and
  Enter / Escape keep reaching the box's `key_down`.
- Per the user's standing rule, no local cargo build, clippy or test run was
  made (`mise run ci:local` skipped); only `mise run fmt` ran. The PR's
  GitHub checks are the compile and test gate for this step.

## Deferred issues (todo candidates)

- **Pending manual check** (Step 1's hands-on Done-when; the step's checkbox
  was ticked on the automated criteria). Platform: Windows 11 on the host's
  own display, a dev build (`mise run app:dev`). Needs: the user's clicks and
  key presses and the user's eye (MCP calls that change anything are refused
  while the settings are open, so an agent cannot drive it). Steps: open the
  settings (`Ctrl+,`), Keyboard Shortcuts page; click `+` on the `Pick` row
  and press `x` (held by `Reject`). Expected: the row shows
  `x is bound to Reject. Move it to Pick?` with `Move` and `Cancel`; `Move`
  (or Enter) adds `x` to `Pick` and the `Reject` row shows `Unassigned` in the
  muted color. Repeat with another bound key and press Escape: nothing
  changes and the settings stay open. Also click `×` on an action's only key:
  the row shows `Unassigned`. Related files:
  `crates/app/src/settingsview.rs`, `crates/app/src/settingsmodal.rs`.
- A pending move survives a sidebar page switch (the view cannot observe the
  component's page change, and a press does not drop the move, see above).
  Enter on the other page would then confirm a question no longer on screen.
  Basis: the Step 1 implementation's choice for `cancel_capture`. A fix would
  need the press to skip only the row's own `Move` / `Cancel` buttons (for
  example a hit test against their bounds). Files:
  `crates/app/src/settingsview.rs` (`cancel_capture`, `layer`).
