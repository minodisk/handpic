# Learnings: drag-files-out

## Step 1: the strip offers its targets as a native file drag

- GPUI's `TestWindow` records the hand-off (`external_drag_files`,
  `set_start_external_drag_result`), but the app cannot reach it:
  `TestAppContext::test_window` is `pub(crate)` and `Window::platform_window`
  too. So the UI tests read what the drag offered from the view instead: a
  test-only `drag_offers` field, which `Handpic::drag_entries` (the
  `external_drag_payload` resolver's body) pushes onto, as `bar_presses`
  does for the title bar. The test window's `start_external_drag` answers
  `false` by default, so the active drag stays in the window after the
  promotion; the release then ends it as any in-window drag.
- The drag source is one transparent `div` per on-screen cell
  (`strip_drag`, id `("strip-drag", file_key)`), over the cell's box only
  (`STRIP_PADDING` from the top, `cell_width` x `cell_height`). Its hitbox
  is a normal one, so the strip `div`'s left / right `on_mouse_down`,
  `on_mouse_up` and `on_scroll` and the tip `div`s' tooltips still get their
  events; GPUI's drag listener stops propagation only on the move that
  starts the drag.
- The held press (`press_held`) is dropped by the drag's constructor (the
  `on_drag` closure, run once on the move past the threshold), by the next
  press and by a release outside the strip (`on_mouse_up_out`). A release
  over the strip with a press still held collapses the selection to it.
- In-window release of the drag: no element has an `on_drop::<FileDrag>`,
  and GPUI clears `active_drag` on any mouse up after the listeners run, so
  it does nothing. `drop_outline` lights on `drag_over::<ExternalPaths>`
  only, a different type, so it stays dark.
- Esc during the in-window part of the drag: decided to leave the keys as
  they are (no `stop_active_drag` in `key_down`). The drag ends on the
  release; a judgment key pressed while the button is held acts on the
  selection as it stands, which the drag's payload, resolved only as the
  pointer leaves, then reflects.
- No MCP tool and no `companion.rs` `Coverage` change: a drag is none of the
  categories the table maps.

## Step 2: vendor `gpui-pre-windows` 0.3.12

- Location: `crates/app/vendor/gpui-pre-windows/`, the plan's first choice;
  no measurement argued for a top-level `vendor/`. It sits under the root
  workspace's `exclude = ["crates/app"]` and under `tools/ci/local.sh`'s
  `crates/app/*` selection, so neither needed a change.
- What was copied: the registry package's normalized `Cargo.toml`,
  `build.rs`, `LICENSE-APACHE` and `src/` (both `.hlsl` files included),
  byte-identical (`diff -r` against
  `$CARGO_HOME/registry/src/index.crates.io-*/gpui-pre-windows-0.3.12`
  shows only the omitted files). Left out: `.cargo-ok` (Cargo's
  extraction marker), `Cargo.toml.orig` (Zed's workspace manifest) and the
  package's `Cargo.lock` (a dependency's lock is ignored). The package has
  no CRLF file, so `.gitattributes`' `* text=auto eol=lf` changes nothing.
- Workspace membership (measured, `cargo metadata` in `crates/app` with
  1.98.1): `workspace_members` is only `handpic-app`; `gpui-pre-windows`
  resolves to the vendored `Cargo.toml`. A `[patch]` path is not
  auto-added as a member (only path *dependencies* inside the workspace
  root are), so no `[workspace] exclude` was needed and the app's
  `cargo test` does not run the vendored crate's tests.
- `Cargo.lock`: the `gpui-pre-windows` entry loses `source` and `checksum`,
  nothing else changes. `cargo tree` shows one `gpui-pre` 0.3.12 and no Zed
  git source.
- fmt (measured): `cargo fmt --manifest-path crates/app/Cargo.toml --all
  -- --check -v` lists core, engine and cli (path dependencies) but no
  vendored file; `--all` follows path dependencies, not `[patch]` entries.
  The vendored sources are rustfmt-clean anyway (`rustfmt --edition 2024
  --check src/gpui_windows.rs`, which walks its modules, exits 0). No
  `rustfmt.toml` was added.
- clippy: `cargo clippy -- -D warnings` lints workspace members only; the
  vendored crate, a non-member path package, is compiled by plain rustc
  with its warnings shown but not denied (CI sets no `RUSTFLAGS`). Not
  measured here: the local `mise run ci:local` (app clippy and tests) was
  refused by this host's permission check, in line with the standing rule
  of leaving cargo builds to the PR's GitHub Actions. Only the link check
  and the app's `cargo fmt --check` ran locally, both clean. Whether the
  vendored crate prints warnings is for the PR's `app` job log to show.
- Tools that walk the tree: `tools/stats/snapshot.sh` records GitHub
  release / traffic stats only, no line counts, so the vendored lines do
  not reach it. No workflow has a path filter. No `.md` in the copy, so
  lychee sees nothing new.

## Step 3: Windows drag-out in the vendored crate

- zed#66635 had no commit after 2026-11-09: its only change commit is
  `7db22ccb08` (2026-11-06), then one merge of Zed's `main`; still open on
  2026-12-01. `gh pr diff 66635`, with `crates/gpui_windows/` rewritten to
  `crates/app/vendor/gpui-pre-windows/`, applied to the 0.3.12 files by
  `git apply` without a conflict or fuzz (+138 / -5). Every API it uses is
  in 0.3.12 (`ExternalDragPayload::Files`, `FileDragPaths::{new, entries}`,
  `with_file_names` re-exported crate-wide, the `windows` features
  `Win32_System_Memory` / `Ole` / `Com` / `UI_Shell`).
- The Apache-2.0 4(b) notice is a `//` comment at the top of each changed
  file, above `window.rs`'s `#![deny(..)]` inner attribute (comments may
  precede inner attributes).
- The vendored crate's test can run without widening the app's test run:
  `cargo test --locked -p gpui-pre-windows --lib -- window::tests` in
  `crates/app` (the crate has no dev-dependencies, so the app's lock
  covers it). Measured 2026-12-01 on Windows 11: 3 passed, among them
  `test_drop_files_global_round_trips_paths`; about 55 s from the app's
  warm `target/`. A plain `cargo build -p gpui-pre-windows` after touching
  `window.rs` printed no warning.
- Found while writing the user docs: the drag's operation differs by
  platform. macOS offers only a copy outside the app
  (`dragging_session_source_operation_mask`), Windows `DROPEFFECT_COPY`,
  but Wayland's source sets `DndAction::Copy | DndAction::Move`
  (`gpui-pre-linux` 0.3.12 `wayland/client.rs`), so a Wayland file manager
  can move the photos. The docs say so rather than "the files stay".
- Tripped up: a stray bare `python -` in a Git Bash command blocked on
  stdin until killed (CLAUDE.md's warning about bare `python` on this
  host); other sessions' processes stuck the same way were left alone.

## Deferred issues (todo candidates)

- Pending manual check (Step 1, from the plan's Done-when hand check): on
  macOS, in a logged-in desktop session, with a build of this step and a
  folder of test photos, select several files in the strip (or Select All),
  drag a selected cell out of the window onto a Finder folder and onto a
  browser upload page (for example photos.google.com). Expected: every
  selected RAW (JPEG in a view-only folder) is copied / uploaded, no `.xmp`
  / `.dop` sidecar. The same on a Linux Wayland session if one is at hand.
  Needs the platform, a pointer drag only the user can make (the user's
  hand and eye), a build and test photos. Not run: no macOS or Wayland
  machine at hand here. The step's checkbox was ticked on the automated
  criteria (unit tests and the UI tests on GPUI's test platform).
- Pending manual check (Step 3, from the plan's Done-when hand check):
  Windows 11, the interactive desktop session, with a build of this step, a
  folder of test photos, an Explorer window and a browser on an upload page
  (for example photos.google.com). Steps and expected results: (1) Select
  All, drag a selected cell onto an Explorer folder: every selected RAW is
  copied, no `.xmp` / `.dop`; (2) the same drag onto the browser page
  uploads the files; (3) a drag of one unselected cell carries that file
  alone; (4) Esc during the drag cancels it, and afterwards the first click,
  a shift-click, the strip's scrollbar, a pane resize and the strip's
  resize handle all behave as before (no stuck button or capture); (5) a
  drag out and back in, released over the Handpic window, opens no folder
  and shows no drop refusal; (6) while the drag is held outside the window
  during a scan, note whether the window keeps repainting and whether the
  scan's progress resumes after the drop. Then an agent reads `Handpic.log`
  (a shell command) for `start_external_drag` warnings and panics. Needs
  the platform, a pointer drag and an Esc press only the user can make
  (the user's hand and eye), a build and test photos. Record the findings
  (Hit / Measured) in `docs/agents/app.md`'s "The strip's file drag leaves
  the window on Windows" section, replacing its pending line. Done on
  2026-12-01: the user ran it on a debug build, dragging a JPEG-only
  folder's selection, and reported it working; no `start_external_drag`
  warning or panic in the stderr log. Recorded as a Hit in
  `docs/agents/app.md`; the sub-checks (4) to (6) were not reported one by
  one, and the user did not ask for them, so no todo item.
- Wayland's drag-out offers a move as well as a copy (`gpui-pre-linux`
  0.3.12 `src/linux/wayland/client.rs`, `start_external_drag`:
  `source.set_actions(DndAction::Copy | DndAction::Move)`), so a Wayland
  file manager can move the photos out of the open folder, which the app
  would see as a watcher change. Upstream GPUI's choice, not this plan's;
  documented in `docs/humans/usage.md` / `usage.ja.md` and
  `docs/agents/app.md`. A candidate: ask upstream for copy only on an
  outbound file drag, or carry it if Handpic ever vendors `gpui-pre-linux`.
  Found in Step 3 while writing the user docs.
