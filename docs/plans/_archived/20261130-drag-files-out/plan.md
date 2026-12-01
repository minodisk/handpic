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

# Drag the strip's files out of the window

## Purpose

Let the user drag the filmstrip's selected files out of the Handpic window
and drop them onto another app (Explorer / Finder, Google Photos in a
browser, an uploader). The typical flow is Select All in the strip, then a
drag of a selected cell out of the window. The drag is a native OS file drag
carrying the files' paths: `CF_HDROP` on Windows, file URLs on macOS,
`text/uri-list` on Wayland.

GPUI (`gpui-pre` 0.3.12) already has the app-side API
(`on_drag(..).external_drag_payload(..)`, promoted by
`Window::promote_external_drag_to_platform` when the pointer leaves the
viewport with the left button down) and implements the platform side on macOS
and Wayland. Windows has none (`gpui-pre-windows` 0.3.12 keeps the
`PlatformWindow` defaults, `can_start_external_drag` false), and upstream's
zed-industries/zed#66635 is open and unmerged, so this plan carries that
change itself in a vendored copy of `gpui-pre-windows`.

## Decisions

Taken at planning time (2026-11-30), each the recommended option:

- A plain press on a member of a multi-selection collapses the selection on
  the release, not the press (otherwise Select All then a drag carries one
  file).
- The Windows code lives in an in-repo vendored copy of `gpui-pre-windows`
  behind `[patch.crates-io]`, not a git fork and not app-side Win32.
- The vendored copy's location (`crates/app/vendor/` or a top-level
  `vendor/`) is settled by Step 2's measurements; `crates/app/vendor/` first.
- No in-window drag image to start (`gpui_kit::Empty`); a file-count chip
  only if the hand check finds the drag hard to read.
- A drag started under ctrl / cmd or shift carries the selection as it stands
  after the press.
- Step 1's macOS / Wayland hand check merges recorded as not run when no such
  machine is at hand.

## Steps

- [x] Step 1: The strip offers its targets as a native file drag (app side;
      live on macOS and Wayland)
  - Done when:
    - Dragging a strip cell past GPUI's drag threshold and out of the window
      hands the platform the files of the selection's targets
      (`selection::targets`), in strip order, each path without the Windows
      verbatim prefix; RAW files (JPEGs in a view-only folder) only, no
      `.xmp` / `.dop`.
    - A plain press on a cell that is a member of a multi-selection keeps the
      selection (so Select All then a drag carries every file) and collapses
      it to that cell on the release when no drag started. A plain press on
      an unselected cell, a ctrl / cmd press and a shift press behave as
      today.
    - A press in the strip's gutter (the scrollbar's track and thumb), on the
      strip header or on the strip's top resize handle starts no file drag.
    - Unit tests cover the pure parts: which paths a drag carries (one
      target, a multi-selection in strip order, the `\\?\` and `\\?\UNC\`
      prefixes stripped) and the press / release selection rule.
    - UI tests (`crates/app/src/uitest.rs`) cover: Select All, press on a
      cell, move past the threshold and out of the viewport, and the test
      window's `external_drag_files()` equals the listed files; a plain click
      on a selected cell still ends with that cell alone selected; a press on
      the scrollbar gutter moved out of the window hands the platform
      nothing.
    - `CLAUDE.md`'s layout names the new module.
    - `mise run ci:local` passes locally and the PR's GitHub checks pass.
    - Hand check, macOS (a logged-in desktop session; a pointer drag only the
      user can make; a build of this step and a folder of test photos): drag
      a multi-selection onto Finder and onto a browser upload page; not
      runnable by an agent. The same on a Linux Wayland session if one is at
      hand. Record the result, or that it was not run, in `learnings.md`.
  - Implementation approach (as far as it is known; omit if unknown):
    - A new pure module, e.g. `crates/app/src/dragout.rs`: the paths a drag
      carries, from `selection::targets` over the listed files, through
      `context::shown_path` (listed paths are canonical and carry `\\?\` on
      Windows, which the shell refuses), as the `(PathBuf, false)` entries of
      `FileDragPaths`. The press / release rule goes in `selection.rs` next
      to `click`.
    - Today `strip_clicked` runs on the cells `div`'s left `on_mouse_down`
      and `selection::click` returns `single(..)` for a plain click, so the
      press alone would collapse a Select All before any drag. Defer only
      that case (plain press on a member of a multi-selection) to the
      release. The focus can move to the pressed cell on the press, as
      `strip_context` already does for a right press inside the selection.
    - Where `on_drag` attaches: the cells are painted on one `canvas`, and
      `on_drag` needs a stateful `div`. Preferred: one transparent absolute
      `div` per on-screen cell, as `strip_tips` already makes per cell (id
      from the cell's `file_key`, the cell's box only), carrying
      `.on_drag(value, ..)` and
      `.external_drag_payload(|value, window, cx| ..)`. The gutter, the gaps
      and the empty area then arm no drag. The resolver runs at promotion
      time, so it can read the view through a `WeakEntity` and build the
      payload from the selection then in force.
    - The dragged item's view: `PaneDrag` / `StripDrag` in `main.rs` render
      `gpui_kit::Empty`; the file drag does the same (see Decisions).
    - Verify in the UI tests that these `div`s take nothing from the cells
      `div`'s own listeners (left and right `on_mouse_down`, `on_scroll`),
      from the tip `div`s' tooltips or from gpui-component's horizontal
      scrollbar. GPUI's drag listener calls `stop_propagation` only on the
      mouse move that starts the drag.
    - Verify what an in-window release of the drag does (expected: nothing,
      since no element has an `on_drop` for the type; the root's `on_drop`
      is for `ExternalPaths`), and that `drop_outline` (which lights on
      `ExternalPaths`) stays dark for it.
    - Verify what Esc does during the in-window part of the drag (before the
      pointer leaves): GPUI has `App::stop_active_drag`; decide whether
      `key_down` needs to call it or whether keys are simply ignored while a
      drag is active.
    - GPUI's test window records the hand-off (`TestWindow`'s
      `external_drag_files`, `set_start_external_drag_result`), so the UI
      test needs no real platform. The test platform's
      `can_start_external_drag` answer is at
      `gpui-pre-0.3.12/src/platform/test/window.rs` line 603.
    - No MCP tool: a drag is none of the categories `companion.rs`'s
      `Coverage` table maps (keymap action, right-click item, menu item,
      folder operation, settings page). Confirm the coverage test still
      passes untouched.
    - On Windows and X11 this step changes nothing visible beyond the press
      rule: `can_start_external_drag` is false there, so the drag stays an
      in-window drag that ends on release.

- [x] Step 2: Vendor `gpui-pre-windows` 0.3.12 unmodified and patch it in
  - Done when:
    - The repository holds an unmodified copy of the crates.io
      `gpui-pre-windows` 0.3.12 package (its normalized `Cargo.toml`,
      `build.rs`, `LICENSE-APACHE`, and all of `src/` including
      `shaders.hlsl` and `alpha_correction.hlsl`, which the release build's
      `build.rs` compiles), and `crates/app/Cargo.toml`'s
      `[patch.crates-io]` points `gpui-pre-windows` at it.
    - `crates/app/Cargo.lock` changes only in the `gpui-pre-windows` entry
      (no `source` / `checksum`); `cargo tree` still shows one GPUI.
    - `mise run lint` (both `cargo fmt --all -- --check` runs), the app's
      clippy with `-D warnings` and `cargo test` neither fail on nor rewrite
      the vendored files, and the vendored crate's own tests are not part of
      the app's test run.
    - `crates/app/packaging/NOTICE-gpui` says that `gpui-pre-windows` is
      built from the vendored copy; `docs/agents/app.md` gains the rules (a
      `gpui-kit` bump re-vendors the copy at the new `gpui-pre` version or
      drops it; the copy leaves when upstream ships zed#66635) and its
      "only two patches" section names the third; `CLAUDE.md`'s layout names
      the folder.
    - `mise run ci:local` passes locally and the PR's GitHub checks pass
      (the `app` job on Windows builds against the vendored copy with
      `--locked`).
  - Implementation approach (as far as it is known; omit if unknown):
    - Assumes nothing from Step 1; it is independent and comes second only
      so macOS / Wayland get the feature first.
    - Copy from the registry source of the pinned version (the package is
      about 14,500 lines of Rust, 673 KB). Use the package's normalized
      `Cargo.toml`, not `Cargo.toml.orig`, which refers to Zed's workspace.
      Keep the copy byte-identical in this PR so Step 3's diff is exactly
      the change.
    - Location: decide between `crates/app/vendor/gpui-pre-windows/` and a
      top-level `vendor/`. A path dependency inside a workspace root's
      directory can become a workspace member automatically. Measure
      whether the `[patch]` path does, and if so add it to the `[workspace]`
      `exclude` of `crates/app/Cargo.toml` (and check the root
      `Cargo.toml`, whose `exclude` today is only `crates/app`).
    - `cargo fmt --all` also formats local path dependencies. Measure
      whether `cargo fmt --manifest-path crates/app/Cargo.toml --all -- --check`
      now visits the vendored files; if it does, keep it off them without
      reformatting the copy (a `rustfmt.toml` with
      `disable_all_formatting = true` in the vendored folder is one way).
    - Path dependencies are not lint-capped as registry crates are. Measure
      whether the vendored crate prints warnings under the app's toolchain
      (1.98.1) and whether anything turns them into errors; CI sets no
      `RUSTFLAGS`.
    - Check the tools that walk the tree: `tools/stats/snapshot.sh` (line
      counts), `tools/ci/local.sh`'s path selection (`crates/app/*` selects
      the app check; a top-level `vendor/` would select nothing, so add it),
      `.gitattributes` (`* text=auto eol=lf` applies to the `.hlsl` and
      `.rs` files; confirm the copy has no CRLF file that would differ).
    - `tools/package/notices.sh` ships `NOTICE-gpui` as it is, so the notice
      edit reaches every package without a script change.

- [x] Step 3: File drag-out on Windows in the vendored crate, and the user
      docs
  - Done when:
    - The vendored `gpui-pre-windows` implements `can_start_external_drag`
      and `start_external_drag` as zed-industries/zed#66635 does, and its
      `drop_files_global` round-trip unit test is carried over.
    - Each changed vendored file states that it was changed and why
      (Apache-2.0 section 4(b)), and `NOTICE-gpui` names the change and its
      origin (zed#66635).
    - `docs/humans/usage.md` and `docs/humans/usage.ja.md` describe dragging
      the selection out of the window, in the same PR: which files go (no
      sidecars), and that an X11 session has no drag-out.
    - `docs/agents/app.md` records what the hand check found (Hit /
      Measured).
    - `mise run ci:local` passes locally and the PR's GitHub checks pass.
    - Hand check, Windows 11 (the interactive desktop session; a pointer
      drag and an Esc press only the user can make; a build of this step, a
      folder of test photos, an Explorer window and a browser on an upload
      page such as photos.google.com), all of:
      - Select All, drag a selected cell onto an Explorer folder: every
        selected RAW is copied, no sidecar.
      - The same drag onto the browser page uploads the files.
      - A drag of one unselected cell carries that file alone.
      - Esc during the drag cancels it; afterwards the first click, a
        shift-click, the scrollbar, a pane resize and the strip's resize
        handle all behave as before (no stuck button or capture).
      - Dragging out and back in, then releasing over the Handpic window,
        opens no folder and shows no drop refusal.
      - While the drag is held outside the window during a scan, note
        whether the window keeps repainting and the scan's progress resumes
        after the drop.
      - An agent can then read `Handpic.log` (a shell command) for
        `start_external_drag` warnings and panics.
  - Implementation approach (as far as it is known; omit if unknown):
    - Assumes Steps 1 and 2 are merged.
    - Port the diff of `gh pr diff 66635 --repo zed-industries/zed`
      (+138/-5 in `events.rs` and `window.rs`). The context matches the
      0.3.12 snapshot: `WM_USER + 10` is the last message id, so
      `WM_GPUI_START_EXTERNAL_DRAG` takes `WM_USER + 11`;
      `handle_gpui_events` checks `wparam` against `validation_number`;
      `WindowsWindowState` gets `pending_external_drag`; `with_file_names`
      exists for the test; the `windows` 0.62 dependency already has
      `Win32_System_Memory`, `Win32_System_Ole`, `Win32_System_Com` and
      `Win32_UI_Shell`. Re-read the PR at implementation time for commits
      added since 2026-11-09.
    - The design constraints the PR encodes, to keep: the drag starts from a
      posted message, not inside input dispatch (`SHDoDragDrop` runs a modal
      loop on the window's thread); paths go as `CF_HDROP` in a
      `SHCreateDataObject` object with `DROPEFFECT_COPY` only;
      `FileDropEvent::Ended` is sent after `SHDoDragDrop` returns, which is
      what makes GPUI core drop the suspended drag (`end_platform_drag`).
    - GPUI core already handles the drag coming back over its own window:
      `FileDropEvent::Entered` calls `restore_platform_drag` first, so the
      strip's own drag is restored instead of an `ExternalPaths` drag, and
      the root's `on_drop` (which would open the dropped file's folder) is
      not expected to fire. The hand check confirms it.
    - `events.rs` takes `SetCapture` on a button press (line 485) and the
      modal loop swallows the button release; the hand check's "no stuck
      button or capture" item is for this.
    - The vendored crate's unit test is not run by the app's `cargo test`
      (the crate is not a workspace member); say so in the PR rather than
      widening the test run.

## Trade-offs and risks

- **Where the Windows code lives.**
  - Vendored copy behind `[patch.crates-io]` (chosen): the app uses GPUI's
    own hook on every platform, so the app code is already in its final
    form, and when upstream ships #66635 the change is deleting the folder
    and one patch line. Cost: about 14,500 vendored lines in the repository,
    a re-vendor on every `gpui-kit` bump until then, and the fmt / lint /
    stats measurements of Step 2.
  - The same patch as a git fork (`gpui-pre-windows = { git = .., rev = .. }`,
    like the two Zed forks already patched in): no vendored lines and no
    fmt / lint questions, but it needs a new public repository under the
    user's account, adds a third git source to `Cargo.lock`, and the change
    is reviewed outside this repository.
  - App-side Win32 (`SHDoDragDrop` called by the app with the `HWND` from
    `Window`'s `HasWindowHandle`): not taken. GPUI core's promotion returns
    early when `can_start_external_drag()` is false, so the app would need
    its own detection of the pointer leaving, its own hand-off and clean-up
    of `cx.active_drag` (`hand_active_drag_to_platform` and
    `end_platform_drag` are crate-private), a guard against its own files
    coming back as an `ExternalPaths` drop, a way to run the modal loop
    outside an `App` update, a direct `windows` dependency with `unsafe`
    code in the app, and a second code path beside macOS / Wayland that has
    to be removed and rewritten when upstream merges.
- **The press rule changes one in-window behaviour.** A plain press on a
  member of a multi-selection now collapses the selection on the release
  instead of on the press (as file managers do). Without it, Select All then
  a drag carries one file. The alternative, restoring the pre-press
  selection when a drag starts, keeps the press behaviour but makes the
  selection flicker, and a judgment key pressed while the button is held
  sees the collapsed selection.
- **In-window drag image.** GPUI draws the dragged item's view under the
  pointer until it leaves the window. On Windows the native part shows only
  the shell's default cursor, since the data object carries no drag image.
- **Which files.** RAW (or JPEG in a view-only folder) only. Uploaders that
  refuse RAW (mitene; Google Photos accepts some RAW formats only) will
  reject them: "export the embedded JPEG and drag that" is a follow-up, not
  in this plan.
- **X11.** `gpui-pre-linux` implements the drag on Wayland only; an X11
  session keeps an in-window drag that does nothing. Documented as a limit,
  not fixed.
- **The modal loop on Windows.** `SHDoDragDrop` blocks the UI thread's
  normal loop until the drop or the cancel. Whether GPUI's posted main-thread
  tasks (scan progress, repaint) run during it is not known from the
  sources; the hand check observes it.
- **Upstream drift.** #66635 is unmerged and may change before it lands;
  the vendored change can differ from what ships. The `docs/agents/app.md`
  rule makes the next `gpui-kit` bump compare and drop the copy.
- **Vendored code and the repository's checks.** If the measurements of
  Step 2 show that fmt or clippy cannot be kept off the copy without
  editing it, the choices are a formatting-only commit over the copy (it
  stops being byte-identical to the registry package) or a change to the
  `fmt` / `lint` tasks; decide then and record it in `learnings.md`.
- **macOS / Wayland verification.** Step 1 ships the feature there on the
  strength of GPUI's implementation and the UI test's hand-off check; a
  real drag there needs the user at such a machine.

## Progress
- (2026-12-01) Step 1 complete (macOS / Wayland hand check not run, see learnings.md). The UI test reads the hand-off from the view's `drag_offers`, not the test window's `external_drag_files()`, because the app cannot reach the latter (learnings.md).
- (2026-12-01) Step 2 complete
- (2026-12-01) Step 3 implemented; its box is back to `[ ]` because the Windows hand check (Done-when: `docs/agents/app.md` records Hit / Measured) has not been run. This host is Windows 11, so the user can run it; it is the only check of the `SetCapture` / modal-loop release, the drag-back-opens-no-folder and the repaint-during-drag risks. Tick the box once it is recorded, or record here an explicit decision to merge without it.
- (2026-12-01) Step 3 complete: the user ran the Windows 11 hand check on a debug build and reported the drag-out working; no `start_external_drag` warning or panic in the stderr log. The sub-checks were not reported one by one (docs/agents/app.md).
