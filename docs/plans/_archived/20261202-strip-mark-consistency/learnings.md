# Learnings

## Step 1

- `ColorName::scale` returns the `Hsla` gpui-component parses from its
  `default-colors.json` `hsl` field, so a test that pins a hex value rounds
  `to_rgb()` to 8 bits first (`palette.rs`'s `hex`). Green 700 rounds to
  `#15803d`, so the old Good menu value survives exactly.
- `MarkState::color` and `menu_color` became one `color(light_surface)` that
  returns the palette's `Hsla`; the strip and the `f` overlay pass `false`,
  the menus `theme::is_light(popover)`.
- The strip's stars are `STAR_GAP` (2 px, the menu's gap) apart: five 12 px
  icons take 68 px, right-aligned 2 px in, which leaves the dot's 12 px at
  the left of the narrowest 96 px image box clear.
- A heredoc holding a Python script with many quotes and backticks broke the
  Bash tool's parsing once ("unexpected EOF while looking for matching");
  writing the script to the scratchpad with the Write tool avoided it.
- `docs/humans/usage.md` / `usage.ja.md` are unchanged: green 400
  (`#4ade80`) is still "bright green" and neutral 400 (`#a3a3a3`) still
  "gray".

## Deferred issues (todo candidates)

- The folder operations' dialog highlights a row's accent text in the pick
  green (`folderops.rs`, the `folder-dialog-list` `HighlightStyle`). It now
  reads `palette::mark(Mark::Pick, false)`, the dark-surface step, as it
  read the fixed `#6bdc8a` before; on a light theme's dialog that green is
  low contrast. Taking the light step there (`theme::is_light` of the
  dialog's surface) is outside this step's marks. Basis: Step 1
  implementation. Files: `crates/app/src/folderops.rs`,
  `crates/app/src/palette.rs`.
- Pending manual check (Windows, agent-drivable): build with
  `mise run app:dev:screenshot` on a scratch copy of test photos (RAW files
  with stars, a pick, a reject and color labels set through
  `set_judgment`, at least one burst, one Good, one Low and one closed-eyes
  frame, some marks over a bright photo area), launched with a fresh
  `--index`, `--settings` and `--log`, driven through the MCP tools:
  `wait_for_idle`, then `screenshot`, before and after this change, with
  zoomed crops kept in the plan folder. Expected: the same dark edge down
  and right of every mark, the pick / reject dot included; the strip's
  stars are the Lucide filled star. Needs: Windows, a build, test photos,
  MCP tools and screenshots. The step's checkbox was ticked on the
  automated criteria.
- Pending manual check (Windows, the user's click and eye): with the
  `Filter ▾` menu and the strip's right-click menu open (no MCP tool opens
  them; the agent can take the `screenshot` once the user has opened one),
  in a dark theme and in a light theme (Appearance page). Expected: the
  label Tags match the strip's bands (solid step-600 background, `#fafafa`
  name); the stars, dots, face icons and the `Eyes` section's `eye-off`
  (on `Closed` and `Anyone closed`, the other rows' text aligned) match the
  strip's, darker (step 700) in the light theme. Whether the new colors
  read well is the user's to judge. Needs: Windows, a build, a folder of
  photos, the user's clicks and eye. The step's checkbox was ticked on the
  automated criteria.
