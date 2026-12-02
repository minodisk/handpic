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

# Strip mark consistency

## Purpose

The marks on a filmstrip cell do not look like one family, and they do not
match the marks in the strip header's `Filter ▾` menu.

Today, in `crates/app/src/main.rs`:

- Stars: the text glyph `★` at 11 px in `STARS_COLOR` (`#ffd050`) over one
  black copy at `MARK_SHADOW`. The menu draws the Lucide `star-filled` icon
  at 12 px.
- Pick / reject dot: a 7 px quad in `PICK_COLOR` (`#6bdc8a`) /
  `REJECT_COLOR` (`#ff6b6b`) with no dark copy, the only over-the-photo mark
  without one.
- Face focus icon: 12 px, `MarkState::color()`, Good a neon `#33ff33`, Low
  `#999999`, with the dark copy. The menu uses `MarkState::menu_color()`.
- Closed-eyes mark: `eye-off`, 12 px, `CLOSED_EYES_COLOR` (`#ffb347`), with
  the dark copy. The menu's `Eyes` rows have no lead.
- Burst badge: 11 px text in `BADGE_COLOR` with the dark copy.
- Color label: a solid name band, `label_color(tint).scale(600)` under a
  `#fafafa` name. The menu draws `Tag::color`, a dim translucent Tag
  (scale 950 at 50 % under scale 300 text on a dark theme).

The colors are hand-picked one by one (Good is fully saturated, pick is
pastel) and none is tied to the label palette.

After this work every mark color comes from one palette module, every mark
over the photo has the same legibility treatment, and a mark in the filter
menu (and the strip's right-click menu, which shares the drawing) is the
same icon, size and hue as on the strip. No behavior changes: which mark a
cell or a row shows is untouched.

## Steps

- [x] Step 1: One palette and one treatment for the strip's and the menus' marks
  - Done when:
    - A new `crates/app/src/palette.rs` is the only place a mark color or a
      label color is defined. `main.rs` no longer defines `STARS_COLOR`,
      `PICK_COLOR`, `REJECT_COLOR`, `CLOSED_EYES_COLOR` or `label_color`,
      and `mark.rs` holds no color literal for Good or Low. The strip's
      paint functions, `menu_row`, `menu_label` and `label_tag` all read the
      palette.
    - Every mark over the photo (stars, pick / reject dot, face focus icon,
      closed-eyes mark, burst badge) is painted over one black copy at
      `MARK_SHADOW`; the dot gains it. Nothing over the photo uses another
      treatment (`overlay::HALO` stays with the `f` overlay's face labels
      only).
    - The strip's stars are the Lucide `icons::STAR_FILLED` at the same size
      as the menu's (one shared icon size constant replaces `FACE_ICON` and
      `MENU_ICON`; one shared dot size replaces `FLAG_DOT` and the menu's
      literal `7.`).
    - A color label's Tag in the filter menu and the strip's right-click
      menu has the strip band's background and name color (one palette
      function gives both).
    - The `Eyes` section's `Closed` and `Anyone closed` rows lead with
      `eye-off` in the closed-eyes color; `Open`, `Unknown` and
      `Anyone soft` keep an empty slot of the icon's width so the section's
      texts align.
    - Unit tests in `palette.rs` pin: each `Tint`'s `ColorName`; that the
      band color and the Tag color of a label are the same value; that every
      chromatic mark is the same scale step of its `ColorName`; the
      light-surface variant. The `mark.rs` and `menu.rs` tests are updated
      to the new values and the new `Lead`.
    - `CLAUDE.md`'s layout paragraph names `palette.rs`, and
      `docs/agents/app.md`'s "Fixed in every theme" paragraph and its filter
      menu leads rule describe the new rule (the Tag no longer "left to its
      own dark / light choice"). `docs/humans/usage.md` and `usage.ja.md`
      are changed together only if "bright green" / "gray" no longer
      describe the face focus colors.
    - `mise run ci:local` passes and the PR's GitHub checks pass.
    - Hands-on check, Windows, agent-drivable: a `mise run app:dev:screenshot`
      build on a scratch copy of test photos (RAW files with stars, a pick,
      a reject and color labels set through `set_judgment`, at least one
      burst, one Good, one Low and one closed-eyes frame, some marks over a
      bright photo area), with a fresh `--index`, `--settings` and `--log`,
      driven through the MCP tools; `wait_for_idle`, then `screenshot`,
      before and after, with zoomed crops kept in the plan folder. They show
      the same dark edge down and right of every mark, the dot included.
    - Hands-on check, Windows, the user's click and eye: with the
      `Filter ▾` menu and the strip's right-click menu open (no MCP tool
      opens them; the agent can take the `screenshot` once the user has
      opened one), the label Tags match the strip's bands and the stars,
      dots, face icons and `eye-off` match the strip's, in a dark theme and
      in a light theme (Appearance page). Whether the new colors read well
      is the user's to judge; record it as a pending manual check if not
      done in the PR.
  - Implementation approach (as far as it is known; omit if unknown):
    - The rule, to be written at the top of `palette.rs`: colors come from
      gpui-component's `ColorName` scales (`ColorName::scale` needs no
      `cx`, so the module is pure and testable). A label is its `ColorName`
      at step 600 (today's `LABEL_BAND_SCALE`) under the fixed `#fafafa`
      name, on the strip band and in the menus alike. A chromatic mark is
      its `ColorName` at step 400 over the photo and on a dark surface:
      stars `Amber`, pick `Green`, reject `Red`, Good `Green`, closed eyes
      `Orange`. Low is the achromatic `Neutral` 400 and the badge stays
      `#fafafa`. On a surface `theme::is_light` calls light, a chromatic
      mark takes step 700 of the same `ColorName`, which keeps today's
      Good menu value `#15803d` exactly and generalizes
      `MarkState::menu_color`.
    - Keep `mark::af_eye_state` / `MarkState` the one source of the face
      focus state. `MarkState::color` and `menu_color` either delegate to
      the palette or are replaced by it; `overlay.rs:375` reads the same
      value, so the `f` overlay's AF mark follows (see Trade-offs).
      `Neutral` stays white.
    - `label_tag` becomes `Tag::custom(band, name, band).small()`; `No label`
      stays `Tag::secondary().outline().small()`. `context.rs` needs no
      change, as it only names the `Tint`.
    - Strip stars: paint `marks.stars` copies of `icons::STAR_FILLED` with
      `window.paint_svg`, right-aligned at the image box's top-right, 2 px
      in, as `paint_face_icon` paints its icon, each over its `MARK_SHADOW`
      copy. One helper that paints an icon with its dark copy can serve the
      stars, the face icon and `eye-off`. Five 12 px stars with 1 px gaps
      are 64 px; the narrowest image box is 96 px (`stripheight::MIN`) and
      the dot takes 12 px at the left, so they fit. Check the gap against
      the menu's 2 px and pick one.
    - The dot's dark copy is the same rounded quad in black at
      `MARK_SHADOW`, painted first.
    - `menu.rs`: `Lead` gains an eyes variant (for example
      `Lead::Eyes(bool)`, the bool whether the icon is drawn) set on the
      `Eyes` rows; `menu.rs` still names the kind, never an asset path.
      `menu_row` draws it like `Lead::Face`.
    - Do not touch: `Roles` (`band`, `band_dimmed`, `rejected_dim`, `name`),
      the reject dim being painted last over the whole cell, the menu's
      neutral leads (`Untagged`'s muted dot, the orientation icons, the
      unlit stars), the rating rows' order, `overlay::HALO`.
    - `docs/agents/app.md` records that the strip marks take one copy at
      `MARK_SHADOW` and why the halo is not used
      (`../_archived/20261127-strip-marks-outline/learnings.md`); keep that
      rule and add the dot to it.

## Trade-offs and risks

- Mark colors. Taken: every chromatic mark at step 400 of the palette the
  labels use, so hue, saturation and lightness come from one family. Not
  taken: keep the hand-picked `#ffd050` / `#ff6b6b` / `#ffb347` and move
  only Good and pick toward them. That is a smaller visual change, but the
  values stay unrelated to the label palette. The exact step is the user's
  eye; changing it is one constant.
- The `f` overlay's AF mark shares `MarkState::color()`. Taken: it follows
  the new Good green, so the strip icon, the menu and the overlay stay one
  color. Not taken: keep `#33ff33` for the overlay's thin lines, which
  keeps their visibility as measured before but leaves two greens for one
  state. `docs/humans/usage.md` calls the color "bright green"; green 400
  is still a bright green, but re-read the wording.
- Pick, Good and the `Green` label are all green, as today (`#6bdc8a`,
  `#33ff33`, green 600); they differ by shape and place. With the default
  rule pick and Good become the same green 400.
- Label Tags. Taken: `Tag::custom` in the band's solid color, the same in
  dark and light themes, reversing the documented choice to leave the
  Tag's colors to the component. Not taken: keep `Tag::color` and share
  only the hue mapping, which leaves the menu's Tag dim and translucent
  next to a solid strip band.
- Strip stars as the Lucide icon. Taken for one icon in both places and no
  font-dependent glyph. Five stars get about 19 px wider than the glyph
  run. Not taken: keep `★`, leaving the strip's star shape to the
  platform's font.
- `Eyes` leads. The request names the menu's `Eyes` icons, but the section
  has none today. Taken: add `eye-off` to `Closed` and `Anyone closed`,
  the two states the strip's closed-eyes mark stands for. Not taken: leave
  the section without leads, which changes nothing in the menu but leaves
  that mark with no menu counterpart.
- Light-surface menus. Taken: step 700 for every chromatic mark on a light
  popover, as Good already does. Not taken: Good only, as today, leaving
  the stars and dots at 1.5 to 2:1 on white.
- Size. This is one PR by request. If the review grows, the cut is the
  palette, colors and Tags first, then the star icon, the dot's dark copy
  and the `Eyes` leads.
- The final look cannot be asserted by a test. The unit tests pin the
  shared source; legibility over real photos and the menu's look are
  checked on screen.

## Progress

- (2026-12-02) Step 1 complete
