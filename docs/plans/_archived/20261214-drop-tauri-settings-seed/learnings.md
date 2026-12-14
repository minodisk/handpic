# Learnings

## Step 1

- `crates/app` did not build on this Linux host at first: no `nasm`, no
  `pkg-config` and no fontconfig / X11 / Wayland development packages
  (`yeslogic-fontconfig-sys`'s build script panics, `ci:local` stops at
  `clippy app` with `NASM is not on PATH`). The user installed `nasm`,
  `pkg-config`, `libfontconfig-dev`, `libwayland-dev`, `libx11-xcb-dev`,
  `libxkbcommon-x11-dev` and `libvulkan1`, after which it builds.
- The regression test `without_an_import_a_new_store_is_empty_despite_a_settings_json`
  was run against the old implementation (the old `settings.rs` body and
  `datadir.rs` with the new tests): it failed with `left: Dop, right: Xmp`,
  the old `seed_sources` seeding `load_from(None, None, Some(config))` from
  `<config>/<IDENTIFIER>/settings.json`. On the new code all 24
  `settings::tests` pass.
- The new store's log note now has three cases: `seeded N keys from <file>`,
  `nothing seeded, failed to read <file>: <e>` (a missing file lands here
  too, where it used to be `nothing to seed; tried: …`) and
  `nothing to seed, no file given`.
