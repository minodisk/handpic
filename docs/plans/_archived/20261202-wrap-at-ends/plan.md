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

# Wrap at the ends of the filmstrip: a setting, with hold-to-wrap as the default

## Purpose

Today the filmstrip's `previous` / `next` always wrap from the last shown file
to the first and back (`Pager::go` in `crates/app/src/pager.rs`, `% len`), so a
held arrow key flies past the end of the folder without the user noticing.
After this work a held key stops at the end and wraps only when it is kept
held there for a moment, and a `Wrap at the ends` setting on the settings'
Culling page chooses between that (`Hold to wrap`, the default), today's
behavior (`Always`) and no wrap at all (`Never`). MCP clients read and set it
through `get_settings` / `set_settings`, and `navigate`'s `previous` / `next`
follow it.

## Decisions

- A fresh press at an end wraps at once (the literal rule below), not "bump
  first": the user's request is about a held key stalling at the end, and the
  literal rule keeps the existing paging UI test and a deliberate
  first-to-last `ArrowLeft` working.
- MCP `navigate`'s `previous` / `next` count as fresh presses: they wrap under
  `hold` and `always` and stay under `never`.

## Steps

- [x] Step 1: Add the `wrapAtEnds` setting and the hold-to-wrap rule to `previous` / `next`
  - Done when:
    - A new pure module (suggested `crates/app/src/wrap.rs`) has unit tests,
      with injected `Instant`s and no sleeps, for all three modes:
      - `Hold to wrap`: a fresh press that reaches the end moves there and
        stops; the next fresh press at that end wraps; held repeats at the
        end do not wrap before the hold time and wrap once it has passed,
        counted from the first repeat that found the end; a key release
        resets the count (a repeat after it starts a new count); the count
        also restarts after a wrap, so a key held on stops at the far end
        again.
      - `Always`: a press or a repeat at the end wraps at once.
      - `Never`: neither a press nor a repeat at the end, however long held,
        wraps.
    - `crates/app/src/settings.rs` tests: `wrapAtEnds` read from the store
      (`"hold"`, `"always"`, `"never"`; missing or invalid is `Hold to wrap`),
      and written through `Writes` and read back.
    - `crates/app/src/companion.rs` tests: `get_settings` reports
      `wrap_at_ends` (and the choices); `set_settings` with a valid value
      yields the change, with the value in force yields none, with an unknown
      value is refused. `crates/engine/src/mcp.rs`'s `settings_args` test
      covers the new field.
    - The Culling page shows the three choices next to auto-advance and a
      choice applies and persists at once; a UI test in
      `crates/app/src/uitest.rs` covers it if the radios can be driven as
      `a_step_up_on_the_group_threshold_field_applies_it` drives the group
      field (`debug_selector`), else the pure `*_change` rule is tested in
      `settingsmodal.rs`.
    - The existing UI test `the_paging_keys_move_through_the_keymap_and_wrap`
      still passes (its presses are all fresh presses, which wrap under the
      default) or is updated with the reason.
    - Docs updated in the same PR: `CLAUDE.md`'s Layout (the new module, the
      `wrapAtEnds` key in the `src/settings.rs` list, the Culling page, the
      `get_settings` / `set_settings` mentions), `docs/agents/app.md` (the
      settings values list near "`sidecarFormat`, `labelNames`, ..." and the
      `apply_setting` change list near "`AutoAdvance` sets ..."),
      `docs/humans/usage.md` and `docs/humans/usage.ja.md` in sync (the key
      table's `ArrowLeft` / `ArrowRight` rows "from the first, the last" /
      "from the last, the first", a Culling settings bullet next to
      Auto-advance, the MCP `navigate` row and the settings the MCP section
      lists), and `README.md` / `README.ja.md` only if a grep shows they
      describe the wrap or list the Culling settings.
    - `mise run ci:local` passes locally and the PR's GitHub checks pass.
    - Hands-on, Windows (the host; any platform with a real keyboard would
      do), a dev build (`mise run app:dev`) and any folder of three or more
      photos, input only the user can give (a held key): under `Hold to
      wrap`, holding `ArrowRight` stops on the last file and wraps to the
      first after about the hold time; releasing before it and pressing once
      wraps; the same with `ArrowLeft` at the first file; `Always` wraps
      without a stop; `Never` stays. This also confirms GPUI reports the OS
      auto-repeat as `KeyDownEvent::is_held` on this platform.
    - Hands-on, Windows, the same build with `mcpEnabled` on, input an agent
      can drive (MCP tools): `set_settings` with each `wrap_at_ends` value is
      echoed by `get_settings`, and `navigate` `next` from the last photo
      (`navigate` `last` first) wraps under `hold` and `always` and stays
      under `never`.
  - Implementation approach:
    - Keep `Pager::go` and `Move::Next` / `Move::Previous` wrapping as they
      are. `--auto`'s presses (`main.rs`, `this.go(Move::Next, cx)` in the
      `auto` loop) call it directly and must keep wrapping whatever the
      setting, so the benchmark does not change; `prefetch.rs`'s `neighbours`
      and `Heading` also assume the pager's wrap. The new rule sits in front
      of the pager: it decides, for a `previous` / `next` at an end, whether
      to call `go` or do nothing.
    - New pure module, suggested `crates/app/src/wrap.rs` (`mod wrap;` in
      `main.rs`): the mode enum (three variants, `Hold` the `Default`,
      `setting()` / `from_setting()` as `theme::Mode` has them, stored values
      `"hold"` / `"always"` / `"never"`), the labels table for the radios
      (after `settingsmodal::FORMATS` / `MODES`: `Hold to wrap`, `Always`,
      `Never`), the hold constant (0.6 s, within the asked 0.5 to 0.7 s) and
      a small state holding since when which direction's held key has been
      at the end. One decision function taking the mode, the direction,
      whether the current file is at that direction's end
      (`pager.current() == 0` / `== files.len() - 1`), `held` and `now:
      Instant`, answering whether to move; and a `release` that clears the
      state. Rules: not at the end, always move and clear; at the end,
      `Always` moves, `Never` does not; `Hold` moves on a fresh press
      (`held == false`, also clearing the state), and on a repeat starts the
      count if none is running for this direction, and moves and clears once
      `now - since` reaches the constant.
    - `main.rs` wiring:
      - The root `on_key_down` listener passes `e.is_held` into `key_down`
        (the trash dialog's `capture_key_down` already reads `e.is_held`, the
        precedent). `key_down` routes the `previous` / `next` actions with
        that flag to one new method (for example `page(direction, held,
        cx)`) that asks the rule and then calls `self.go(Move::Previous |
        Move::Next, cx)`. The tree's passthrough of `previous` / `next`
        (`treekeys::tree_gate`) goes through the same `key_down`, so it
        follows.
      - `perform`'s `Key::Previous` / `Key::Next` call the same method with
        `held == false`, so the MCP `navigate` call is a fresh press.
        `perform` stays the one path a key and its tool share.
      - Reset on release: the root `on_key_up` listener (today only
        `grayscale.key_up`) also clears the wrap state, and so do the
        window-deactivation observer and the `on_blur` handler where
        `grayscale.release()` is called, because key-up reaches only the
        focus path. `grayscale.rs`'s `Hold` is the model for a held-key
        state. Whether to clear on any key-up or only the held key's is the
        implementer's choice; any key-up only restarts the count.
      - A list of one file: `go` returns unchanged either way; no special
        case needed, but cover it in the unit tests if the rule reads the
        length.
    - Setting plumbing, following `autoAdvance` / `groupMinFaces` end to end:
      - `crates/app/src/settings.rs`: a field on `Settings`, read in
        `from_values` from `wrapAtEnds`; add it to the startup `settings:`
        log line in `main.rs` only if that stays one line.
      - `crates/app/src/settingsview.rs`: a `Change` variant, a field set in
        the method that copies the settings in (where `auto_advance` /
        `group_min_faces` are), and in the Culling page builder (the one
        holding the auto-advance `Switch` and `group-field`) a
        `SettingItem` titled `Wrap at the ends` with three `Radio`s, built as
        the Sidecar page's `Format` radios are (`Radio::new(..).small()
        .checked(..).label(..).text_size(px(13.))`, `leave_field` before the
        choice). Update the doc comment of that builder.
      - `crates/app/src/settingsmodal.rs`: the pure "choice in force changes
        nothing" rule next to `format_change` / `mode_change`, if the labels
        table lives there rather than in `wrap.rs`.
      - `main.rs` `apply_setting`: set the value, `self.settings.writes.set(
        "wrapAtEnds", ..)`, and clear the wrap state.
      - `crates/app/src/companion.rs`: `get_settings` adds `wrap_at_ends`
        (the stored value string) and the list of choices (as
        `sidecar_formats` is given beside `sidecar_format`); `set_settings`
        reads it with `text(args, "wrap_at_ends")`, refuses an unknown value
        naming the three, and pushes the change only when it differs. Check
        whether the `Coverage` table lists settings by page (then nothing to
        add) or by item.
      - `crates/engine/src/mcp.rs`: `SettingsArgs` gets
        `wrap_at_ends: Option<String>` with its doc comment, the field name
        joins the list passed to `switches` in `settings`, the `get_settings`
        and `set_settings` tool descriptions name it, and `navigate`'s
        description replaces "(wrapping around)" with the setting's rule
        (each call is a fresh press). The server's `instructions` text needs
        no change unless it lists settings.
    - Burst moves are out of scope and do not share the wrap path:
      `burst::burst_step` and `burst_frame_step` clamp at the ends and reach
      the pager as `Move::To`; `extend` (`Shift+Arrow`) goes through
      `selection::extend` and `Move::To`; `First` / `Last`, `NextClamped`
      (auto-advance) and clicks never wrap. Leave them all untouched.
    - `docs/agents/app.md` holds measured records that say "the arrows wrap
      both ways" (the auto-advance verification) and the prefetch ring's
      "wrapping at the ends of the list as the pager's `Next` / `Previous`
      do"; the first is a dated measurement and stays, the second stays true
      of the pager. Add the new rule where the settings are described rather
      than rewriting those.

## Trade-offs and risks

- **A fresh press at an end wraps at once, however the user got there.**
  Under `Hold to wrap` single taps behave exactly as under `Always`; only a
  held key differs. The rejected alternative, "bump first" (a fresh press at
  the end does nothing the first time and wraps on the second), would add a
  dead press when the user deliberately goes from the first file to the last
  with `ArrowLeft` and change `the_paging_keys_move_through_the_keymap_and_wrap`.
  The rule function is the only place that would change.
- **The prefetch ring still reads the wrap neighbour at an end under
  `Never`** (`prefetch::neighbours` wraps unconditionally). It costs one
  decoded preview that is never shown from that side; passing the mode into
  the ring is left out to keep the change small.
- **`is_held` is assumed to be set for OS auto-repeat on all three
  platforms.** If a platform reports repeats as fresh presses, `Hold to wrap`
  degrades to `Always` there (never worse than today); the hands-on check
  covers Windows, and macOS / Linux stay unverified by this plan.
- **A lost key-up** (the focus moving to a dialog or the settings mid-hold)
  could leave a stale count that makes the next repeat wrap at once; clearing
  on blur and deactivation, and on every fresh press, is the mitigation.
- **Setting key and names**: store key `wrapAtEnds`, values `hold` /
  `always` / `never`, MCP field `wrap_at_ends`, UI title `Wrap at the ends`,
  hold time 0.6 s.
- **One step.** If the PR grows too large in review, the split point is:
  (1) the rule with the mode fixed to its default plus the store key,
  (2) the Culling page, MCP and docs.

## Progress

- (2026-12-02) Step 1 complete. Two hands-on checks (held key, MCP drive) are still pending, as `learnings.md` records.
