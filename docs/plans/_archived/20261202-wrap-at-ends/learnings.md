# Learnings: wrap at the ends

## Step 1

- The rule lives in `crates/app/src/wrap.rs` (`Wrap::moves`) in front of the
  pager, which keeps wrapping; `key_down` now takes `KeyDownEvent::is_held`
  and routes the `previous` / `next` actions to the window's `page`, ahead of
  the generic `companion::Key::of_action` arm. `perform`'s `Key::Previous` /
  `Key::Next` call `page` with `held == false`, so MCP `navigate` is a fresh
  press.
- The count clears on any key-up (not only the paging key's): a key-up only
  restarts the count, which is the safe direction.
- `get_settings` names the choices `wrap_at_ends_choices` (beside
  `sidecar_formats` for `sidecar_format`); the engine's `SettingsArgs` takes
  `wrap_at_ends` as a plain string and the app refuses an unknown one, as
  the plan asked, rather than an enum like `FormatName`.
- The radios are wrapped in `div`s with `debug_selector("wrap-<value>")`, so
  the UI test `a_wrap_choice_on_the_culling_page_applies_and_persists_it`
  clicks `Never` the way the group threshold test drives its field, then
  checks the stored `wrapAtEnds` and that a `left` press on the first file
  stays there.
- On the Windows host `python3` hangs in Git Bash (as `CLAUDE.md` warns);
  edit with the Edit tool or `sed`.
- `docs/humans/usage.md` lists no settings in its MCP section, so only the
  `navigate` row changed there; `README.md` / `README.ja.md` describe
  neither the wrap nor the Culling settings and were left alone.

## Deferred issues (todo candidates)

- **Pending manual check (held key, Windows)**: on Windows (the host; any
  platform with a real keyboard would do), with a dev build
  (`mise run app:dev`) and any folder of three or more photos, input only
  the user can give (a held key, the user's eye). Under `Hold to wrap`,
  holding `ArrowRight` stops on the last file and wraps to the first after
  about 0.6 s; releasing before that and pressing once wraps; the same with
  `ArrowLeft` at the first file; `Always` wraps without a stop; `Never`
  stays. This also confirms GPUI reports the OS auto-repeat as
  `KeyDownEvent::is_held` on Windows. Needs: Windows, a dev build, a
  folder of three or more photos, a key press held by the user. Step 1's
  checkbox was ticked on the automated criteria. Basis: plan Step 1
  Done-when; files `crates/app/src/wrap.rs`, `crates/app/src/main.rs`.
- **Pending manual check (MCP drive, Windows)**: on Windows, the same dev
  build with `mcpEnabled` on, input an agent can drive (MCP tools):
  `set_settings` with each `wrap_at_ends` value (`hold`, `always`, `never`)
  is echoed by `get_settings`, and `navigate` `next` from the last photo
  (`navigate` `last` first) wraps to the first under `hold` and `always` and
  stays under `never`. Needs: Windows, a dev build, a folder of photos, the
  Handpic MCP tools. Step 1's checkbox was ticked on the automated
  criteria. Basis: plan Step 1 Done-when; files `crates/app/src/companion.rs`,
  `crates/engine/src/mcp.rs`.
- **macOS / Linux `is_held`**: whether GPUI reports the OS auto-repeat as
  `KeyDownEvent::is_held` on macOS and Linux is unverified; if not,
  `Hold to wrap` behaves as `Always` there. Basis: plan Trade-offs;
  `crates/app/src/wrap.rs`, `crates/app/src/main.rs`.
