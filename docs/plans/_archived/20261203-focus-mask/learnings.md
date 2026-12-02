# Learnings: Focus Mask Overlay

## Step 1

- The mask is a second `peaking::Peaking` instance (`Handpic::mask`). A
  `peaking::Job` carries no view, and the fit view and the crop want different
  radii, so `Peaking::view_of(tag)` was added (a new peaking test covers it)
  rather than a `view` field on `Job`, which would have changed the existing
  peaking tests' `job` helper.
- Peaking's arithmetic was split into `peaking::luma` and `peaking::sobel`
  (same f64 expression order, so peaking's output is bit-identical; its
  existing tests are unchanged) and the resize-then-draw of `peaking::compute`
  into `peaking::overlay_of(name, ..)`; `peaking::Overlay` gained a `name`
  field so the timing line reads `peaking ...` or `mask ...`.
- `zoom::Paint::paint` now returns `Option<zoom::Wanted>` (the crop and the
  mask's and peaking's wanted sizes), so the crop's two overlays never hide
  each other's request; `None` only without a crop.
- Alpha convention: the vendored `gpui-pre-windows` creates the polychrome
  sprite pipeline with `create_blend_state` (`SrcBlend = SRC_ALPHA`,
  `DestBlend = INV_SRC_ALPHA`) and `polychrome_sprite_fragment` returns the
  sampled color as is (alpha multiplied by opacity only), so a
  `RenderImage`'s BGRA is straight alpha on Windows. The mask writes
  `MASK_COLOR` unpremultiplied with alpha up to 153. The macOS / Linux
  backends were not read here; the hands-on screenshot is the check.
- Starting values (untuned, the hands-on check tunes them):
  `MASK_THRESHOLD` 60 on the smoothed `|gx| + |gy|`, `MASK_RAMP` 60 (full
  opacity at 120), `MASK_OPACITY` 0.6, `MASK_COLOR` `#2fd27a`, fit radius
  long edge / 200 with a floor of 3 (12 on a 2400 px canvas), crop radius 12
  native pixels (larger than a typical fit radius, as in-focus detail spreads
  wider at 1:1).
- Cost not measured (no local build by the user's standing instruction).
  Estimate: Sobel plus four O(n) box passes over an f32 buffer, the column
  passes strided; read the `mask` timing line during the hands-on check and
  drop to a reduced size if it is clearly above peaking's 25-60 ms.
- Local `mise run ci:local` and cargo builds were skipped by the user's
  standing instruction; GitHub Actions verifies. Only `mise run fmt` ran.
- A later `mise run ci:local` failed on clippy's `manual_is_multiple_of`
  (`-D warnings`) at the test helper `focusmask::tests::stripes`'s
  `(x / 2) % 2 == 0`; it is `(x / 2).is_multiple_of(2)` now. Clippy runs on
  the test targets too, so a skipped local run lets a test-only lint through.
- The stale usage sentence ("Holding `g` grays the red too." in
  `docs/humans/usage.md` and its `usage.ja.md` line), first deferred here,
  was fixed in the local review round instead, so it left the deferred list.

## Deferred issues (todo candidates)

- Pending manual check (the step's checkbox was ticked on the automated
  criteria; this one is not done):
  - What: the focus mask on real photos, and tuning of its constants.
  - Platform: Windows 11, driven by an agent through the handpic MCP server
    (`set_overlays` with `mask`, `set_view` for the 1:1 crop, `set_panes`,
    `screenshot`) and the `Handpic.log` timing lines.
  - Needs: a `mise run app:dev:screenshot` build and a folder of test photos
    with a clear in-focus subject and a blurred background.
  - Steps and expected results:
    1. `set_overlays {"mask": true}` in the fit view, `screenshot`: the mask
       covers the sharp subject as a green area and leaves the blurred
       background mostly clear.
    2. `set_view` to the 1:1 crop, `screenshot`: the same at 1:1.
    3. `set_overlays {"peaking": true}` too: the red peaking pixels show on
       top of the green mask.
    4. `set_panes` to change the canvas size, `screenshot`: the mask is
       redrawn at the new size.
    5. A half-transparent mask pixel looks blended (not too bright / not
       washed out), confirming straight alpha.
    6. Read the `mask WxH resize= compute=` lines for a fit view and a
       1024x1024 crop; if clearly worse than peaking's 25-60 ms, compute at a
       reduced size.
    7. Tune `MASK_THRESHOLD`, `MASK_RAMP`, `MASK_OPACITY`, `MASK_COLOR`,
       `FIT_RADIUS_DIVISOR` / `FIT_RADIUS_MIN` and `CROP_RADIUS` in
       `crates/app/src/focusmask.rs` and record the values and what was seen
       here. If the fit view's mask cannot separate subject from background at
       all, stop and bring it back to the user (plan's Trade-offs).
  - Related files: `crates/app/src/focusmask.rs`, `crates/app/src/main.rs`,
    `crates/app/src/zoom.rs`.
