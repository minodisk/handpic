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
