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

# Focus Mask Overlay

## Purpose

The `e` focus peaking lights single strong-edge pixels in opaque red. It is a
detail check: in the downscaled fit view the lit pixels are thin lines, and the
extent of the in-focus range is hard to read at a glance.

This plan adds a second, independent overlay, the focus mask on `m`, in the
manner of Capture One's Focus Mask. It paints the sharp *regions* of the viewed
image as a semi-transparent colored area, in the fit view and in the 1:1 crop.
Peaking (detail) and the mask (region overview) have different roles, so both
stay. Peaking's behaviour and its key `e` do not change.

## Steps

- [x] Step 1: Add the focus mask overlay on `m` (module, drawing, keymap, MCP, docs)
  - Done when:
    - `m` toggles the focus mask. It is drawn over the fit view and over the
      1:1 crop, off at launch and not remembered, independently of `e`.
    - With both on, both are drawn, the mask under peaking. The order over the
      photo is: photo, mask, peaking, the `f` marks, the performance graph.
      This is recorded in `docs/agents/app.md`.
    - The keymap has the action `mask` with the default key `m`
      (`crates/engine/src/shortcuts.rs` `DEFAULTS`, right after `peaking`).
      The Keyboard Shortcuts page shows it as `Focus mask` in the `Preview`
      group (`settingsmodal.rs`).
    - MCP `set_overlays` accepts `mask` and `get_view`'s `overlays` reports
      `mask` (`crates/engine/src/mcp.rs` `OverlaysArgs`, the tool description
      and the "set at least one of" name lists; `crates/app/src/companion.rs`
      `Overlays`, `set_overlays`, the view JSON). The coverage table maps
      `mask` to `set_overlays`.
    - Unit tests cover the pure parts of `crates/app/src/focusmask.rs`:
      - a flat image paints nothing;
      - a textured (sharp) area is painted and a flat area away from it is not;
      - painted pixels are the mask color with an alpha no higher than the
        maximum, and the output is BGRA of the image's size;
      - an edge response under the threshold paints nothing;
      - the box blur is normalized at the borders (a uniform field stays
        uniform up to the edge);
      - the radius rule for each view;
      - tiny images do not panic.
    - The existing peaking tests pass unchanged. The existing keymap, coverage
      and `set_overlays` tests are extended for `mask`.
    - Docs are updated:
      - `README.md` and `README.ja.md` (a feature bullet next to focus peaking);
      - `docs/humans/usage.md` and `docs/humans/usage.ja.md` (a feature bullet,
        the key table row `m`, the MCP tools row of `set_overlays`);
      - `docs/agents/app.md` (the mask's rules next to peaking's);
      - `CLAUDE.md`'s layout (the new `src/focusmask.rs`, and the lists that
        name the overlays `set_overlays` flips and `companion::Overlays`).
    - The PR's GitHub checks pass. Local `mise run ci:local` and cargo builds
      are skipped by the user's standing instruction (GitHub Actions verifies);
      the PR says so.
    - Hands-on check: Windows 11, driven by an agent through MCP
      (`set_overlays` with `mask`, `set_view` for the 1:1 crop, `screenshot`),
      on a `mise run app:dev:screenshot` build and a folder of test photos
      with a clear in-focus subject and a blurred background.
      - Expected: the mask covers the sharp subject as an area and leaves the
        blurred background mostly clear, in the fit view and at 1:1.
      - Expected: with `peaking` also on, the red peaking pixels show on top
        of the mask.
      - Expected: after `set_panes` changes the canvas size, the mask is
        redrawn at the new size.
      - The threshold, radius, opacity and color are tuned on these
        screenshots, and the values and what was seen are recorded in
        `learnings.md`.
  - Implementation approach (as far as it is known; omit if unknown):
    - **Module.** A new `crates/app/src/focusmask.rs` holds the constants, the
      pure `mask` computation, the radius rule, `compute` (resize to the drawn
      size as `peaking::compute` does, then the mask, then a `RenderImage`),
      a timing line (`mask WxH resize= compute=`, in the form of peaking's)
      and `send`. Declare it in `main.rs` next to `mod peaking`.
    - **Layer state.** Reuse the generic `peaking::Peaking<S, O>` machine and
      `peaking::Paint` / `View` / `Job` as they are. The view gets a second
      field (for example
      `mask: Peaking<Arc<RenderImage>, Arc<RenderImage>>`), so the mask has its
      own two layers and its own one job in flight. Do not copy the state
      machine. The rule "an overlay is drawn only for the `ImageId` and device
      size it was computed for" then holds for the mask as well.
    - **Shared arithmetic.** Share peaking's luminance and 3x3 Sobel
      (`|gx| + |gy|` on BT.601 luma of BGRA) by extracting small helpers from
      `peaking::peaking`. Peaking's output must stay bit-identical, so its
      existing tests are the guard. Prefer helpers that keep peaking's single
      pass (a luma buffer plus a per-pixel magnitude function) over a full
      magnitude buffer that peaking would newly allocate.
    - **Method (starting point, tune during the hands-on check).**
      - Take the Sobel magnitude per pixel and smooth it with two box blurs.
      - Each blur is separable and O(pixels) by running sums. Its window is
        clipped at the borders and divided by the actual count.
      - Alpha is 0 below the threshold and ramps to a maximum opacity (about
        0.6) above it, so the region edges are soft.
      - The color is green, about `#2fd27a`, defined as constants in the
        module as `PEAKING_COLOR` is in `peaking.rs`.
      - The explainer's values were radius 6, threshold 60 on the smoothed
        magnitude, opacity 0.62.
    - **Radius per view.** A pure function gives the blur radius for a view
      and drawn size. In the fit view it scales with the drawn image's long
      edge (about long edge / 200, with a floor), so the region size is stable
      across window sizes and display scales. In the 1:1 crop the pixels are
      native JPEG pixels and in-focus detail is spread wider, so it likely
      needs a larger radius, and perhaps a different threshold. Decide the
      crop's rule on the screenshots and record it.
    - **Verify the alpha convention.** Peaking writes only opaque or fully
      transparent pixels, so nothing in the app shows yet whether a
      `RenderImage`'s BGRA is drawn as straight or premultiplied alpha. Check
      it with a half-transparent mask pixel on a screenshot (or in GPUI's
      sprite shader) and write the bytes accordingly.
    - **Measure the cost.** Read the timing line on a fit view and on a
      1024x1024 crop (`zoom::CROP_MAX` bounds the crop). Peaking's job takes
      25-60 ms on a fit view. If the mask's is clearly worse, compute it at a
      reduced size: `peaking::Paint::paint` stretches the overlay to the
      target bounds, and a smooth mask loses nothing by it. Whichever is
      chosen, the layer stays keyed by the drawn device size.
    - **Wiring in `main.rs`**, mirroring peaking:
      - `toggle_mask`, `want_mask`, `send_mask` and `mask_arrived`, with
        retired overlays going through `retire`;
      - the key dispatch arm `(_, Some("mask"))` next to `peaking`'s;
      - `companion::Overlays { mask: .. }` in the view snapshot, and the
        `flips.mask` branch of `Action::Overlays`;
      - in the fit view's paint closure, paint the mask before
        `fit_peaking.paint`.
    - **Two wanted layers.** The closure's `want` holds one
      `(View, image, size)` today. It has to carry the mask's wanted layer
      beside peaking's (two options or a small struct), and the early-return
      test and the `cx.defer` have to cover both.
    - **Wiring in `zoom.rs`.** `zoom::Paint` gets a `mask: peaking::Paint`
      field, painted over the crop before peaking. `Paint::paint` now returns
      the crop and peaking's wanted size through a `?`. It has to report the
      mask's wanted size too without one hiding the other.
    - **Grayscale.** Overlays are painted with the grayscale flag off, so the
      mask keeps its color while `g` is held, as peaking does. Keep that.
    - **Keymap.** Add `("mask", &["m"])` to `DEFAULTS` after `peaking`, and to
      the defaults table test near line 806. Add `("m", "mask")` to
      `a_stored_key_stays_when_a_later_version_makes_it_a_default`. A user who
      already bound `m` to another action keeps it and `mask` starts unbound,
      through the existing merge. Check the test near line 1500, which
      overrides `zoom` to `m`: its expected `overrides()` must still hold now
      that `m` is a default of another action.
    - **Keys not to touch.** Do not use or touch `l`. Do not add `mask` to
      `treekeys::TREE_PASSTHROUGH`; peaking is not there either.
    - **`settingsmodal.rs`.** Add the label `"mask" => "Focus mask"` and add
      `"mask"` to the `Preview` arm of `known_group`.
    - **`companion.rs`.** Add `("mask", Coverage::Tool("set_overlays"))` to
      the coverage `KEYMAP` right after `peaking`; a test holds it in
      `DEFAULTS` order. Add `Overlays.mask`, the `"mask"` entry of the view
      JSON, and `switch(args, "mask")` in `set_overlays`. Update the refusal
      text and its tests (near lines 2536, 3603, 3633, 3944 and 3965).
    - **`mcp.rs`.** Add `mask: Option<bool>` to `OverlaysArgs` with a doc
      comment (`The m focus mask; kept when omitted.`). Update the
      `set_overlays` description, the names passed to `switches`, and the test
      near line 2179.
    - **Docs.** Describe the mask next to peaking: what it shows, that it is
      measured at the size the image is drawn (so the fit view's mask comes
      from the preview, not the full-size image), off at launch, not
      remembered, and shown under peaking when both are on. Do not copy
      peaking's "Holding `g` grays the red too" sentence: the code keeps
      overlay colors under `g`. State what the code does.
    - **Coordination.** Another session is adding `lastJudged` on `l` to the
      same tables. Expect a rebase over `DEFAULTS`, the coverage `KEYMAP`,
      `settingsmodal.rs`, the key tables in the docs and `CLAUDE.md`.

## Trade-offs and risks

Decided by the orchestrator (recommended options taken):

- **Color.** Green (about `#2fd27a`) follows the explainer and Capture One's
  default. It is close to the `f` mark's Good green and is weak on foliage.
  Decision: green, checked on the screenshots; the color is a constant, not a
  setting.
- **What the fit view's mask measures.** As with peaking, the mask is computed
  on the image at its drawn size. In the fit view that is the downscaled
  preview, so a slightly soft area can still be painted. Measuring on the
  full-size JPEG would be a different and much costlier feature. Decision:
  accept the limit, document it, rely on the 1:1 crop's mask for the precise
  check. If the screenshots show the fit view's mask cannot separate subject
  from background at all, stop and bring it back to the user.
- **Two job queues.** The mask's own `Peaking` instance means up to two
  background jobs at once when both overlays are on, each capped at one.
  Decision: two instances; a shared queue would need a refactor of
  `peaking.rs`, out of scope. No local load test is to be run.
- **Stale sentence in the usage docs.** `docs/humans/usage.md` and
  `usage.ja.md` say holding `g` grays peaking's red; the code keeps overlay
  colors. Decision: out of scope (peaking's docs); record it as a deferred
  issue in `learnings.md`.
- **Names.** The action and MCP switch are `mask`, after `peaking`.
- **One PR.** The coverage table test requires every keymap action to have its
  tool mapping, so the key and the tool belong together.
- **Local gate.** Skipped by the user's standing instruction; GitHub Actions
  verifies.

## Progress


(2026-12-03) Step 1 complete
