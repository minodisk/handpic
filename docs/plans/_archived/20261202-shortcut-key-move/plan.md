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

# Move a shortcut key between actions and allow unassigned actions

## Purpose

On the settings' Keyboard Shortcuts page, swapping keys between two actions
is hard today. With action A holding only `x` and action B only `y`, adding
`y` to A is refused because B holds it (`Keymap::add` in
`crates/engine/src/shortcuts.rs`), and removing `y` from B is refused because
it is B's last key (`Keymap::remove`). The user has to go through a temporary
key.

After this work:

- Capturing a key another action holds asks
  "<key> is bound to <other action>. Move it to <this action>?". Confirming
  moves the key (removed from the other action, added to this one);
  cancelling changes nothing.
- An action may have no key. `Keymap::remove` removes the last key, the
  stored `shortcuts` value keeps and loads back an empty key list, and the
  row shows `Unassigned`. An action with no key never fires. `Reset` and
  `Reset all` still restore the defaults.
- The MCP `set_settings` tool can do both: a `move` shortcut op, and a
  `remove` of the last key.

Out of scope: giving the robbed action the mover's old key automatically (a
swap in one gesture).

Decisions taken (by the user: options 1 + 3; by the develop run: the inline
row prompt over a dialog, and a lenient `move` that acts as an add on a free
key; see "Trade-offs and risks").

## Steps

- [x] Step 1: Move a bound key on confirmation, allow an action with no key,
      and cover both in `set_settings`
  - Done when:
    - Engine unit tests in `crates/engine/src/shortcuts.rs` cover: removing
      the last key leaves an empty list; an explicitly emptied action is
      stored as an empty list and loads back empty
      (`Keymap::from_overrides(Some(&keymap.overrides())) == keymap`); a move
      takes a key from another action to this one and round-trips the same
      way; a move and an add still refuse a menu accelerator and a
      system-reserved key; an override emptied only by dropping modifier-only
      keys still keeps the default. `remove_refuses_the_last_key` and the
      `{"reject": []}` case of `invalid_shapes_keep_the_defaults` are
      replaced by tests of the new rules.
    - App unit tests in `crates/app/src/settingsmodal.rs` cover: capturing a
      key bound to another action yields a pending move confirmation, not an
      error, and leaves the keymap as it was; confirming moves the key;
      cancelling (Escape) changes nothing; a close drops the pending move;
      `APP_KEYS` and the menu accelerator are refused before any
      confirmation is offered; a row with no keys gives `Unassigned`.
      `a_menu_accelerator_and_the_last_key_are_refused` and
      `a_key_bound_to_another_action_is_refused_with_the_backend_message`
      are updated to the new rules (a plain `Edit::Add` of a bound key stays
      refused).
    - `crates/app/src/companion.rs` tests cover `set_settings` moving a key
      (`{"op": "move", ...}`), leaving an action unassigned (a `remove` of
      its last key, reported by `get_settings` as `"keys": []`), and the
      refusals of a malformed `move` (missing action or key, a key not named
      the keymap's way, one of `APP_KEYS`). The `"p" is the only key for
      pick; use Reset` expectation is removed. `crates/engine/src/mcp.rs`'s
      `settings_forwards_only_the_given_fields` (or a test beside it)
      forwards a `move` edit.
    - `docs/humans/usage.md` and `docs/humans/usage.ja.md` describe the new
      rules in the same PR; `docs/agents/app.md` and the `set_settings` /
      `get_settings` tool descriptions no longer state that a bound key or
      an action's last key is always refused.
    - The PR's GitHub checks pass. A local `mise run ci:local` is not run
      for this plan: the task's constraint is that local cargo builds are
      skipped and GitHub Actions verifies.
    - Hands-on check, on Windows 11 on the host's own display, with a dev
      build (`mise run app:dev`). Input only the user can give: a click on a
      row's `+`, a press of a key another action holds, then `Move`, and
      once more with Escape; the user's eye confirms the prompt text, that
      the key moved, and that the robbed row shows `Unassigned`. An agent
      cannot drive this part: MCP calls that change anything are refused
      while the settings are open. If no build is made, the wrap-up records
      this line as "Not runnable here".
  - Implementation approach (as far as it is known; omit if unknown):
    - Engine, `crates/engine/src/shortcuts.rs`:
      - `Keymap::remove` drops the `keys.len() == 1` refusal and its doc
        comment's "does not load back" sentence; it keeps calling `refill`.
      - `parse_keys` accepts a literally empty array as "no keys". A list
        that becomes empty only because its modifier-only keys were dropped,
        and every other invalid shape, still yields `None` (the action keeps
        its default; `a_modifier_only_override_keeps_the_default` must still
        pass). Update the `log::warn!` text "not a non-empty list of keys"
        and the doc comments of `from_overrides` and `overrides` ("so an
        empty list never is").
      - In `merge`, an empty override applies in the first inner pass (`all`
        over no keys is true) and the action is in `pending`, so the
        displaced-defaults loop skips it. No change is expected there;
        confirm with the round-trip tests.
      - Add the move (for example `Keymap::move_key(action, key)`): the same
        `forbidden` refusal as `add`, a refusal when the action already
        holds the key, then the key is taken from the action that holds it
        and pushed onto this one, and `inactive` is cleared for both. When
        no other action holds the key it is a plain add. Keep `add` refusing
        a key bound to another action.
      - Verify during implementation whether the move must end with
        `refill` so that `from_overrides(overrides())` equals the keymap in
        every case: the robbed action holding only that key, the robbed
        action holding it as a non-default key, and the robbed action being
        an overridden one whose default key is free.
      - The settings view needs to know which action holds a key before it
        asks. Expose that (for example make `holder` public, or add a small
        public lookup by key); do not duplicate the scan in the app.
      - No change to `Bindings` (`crates/app/src/keys.rs`), `accelerator_for`,
        `context.rs`'s `shortcut_of` or `empty.rs`'s `open_hint`: actions
        left keyless by a stored override exist today and these already
        handle an empty key list.
    - App model, `crates/app/src/settingsmodal.rs`:
      - Add `Edit::Move(action, key)`. `edit` refuses `APP_KEYS` for it as
        for `Edit::Add`, then calls the engine's move.
      - Keep the pending confirmation in the pure model: `SettingsModal`
        gains the pending move (this action, the key, the action that holds
        it) next to `capturing`; `close` clears it.
      - A pure function decides what a captured key does: refused
        (`APP_KEYS`, then the engine's forbidden rule), a pending move when
        another action holds it, else `Edit::Add`. The refusals come first
        so that no confirmation is offered for a key that cannot be bound.
      - `SettingsModal::key` while a move is pending: Escape cancels it (the
        settings stay open), Enter confirms, any other key does nothing.
      - The prompt's text is a pure function over `shortcut_label` of both
        actions, with the key spelled as the settings' other running text
        spells it (`display_key`):
        `<key> is bound to <other label>. Move it to <this label>?`.
      - `Unassigned` is a constant here, with the rule (shown when a row has
        no keys) testable without GPUI.
    - App view, `crates/app/src/settingsview.rs`:
      - Confirmation UI: reuse the row's inline prompt slot. Where the row
        draws `Press a key...` in place of `+` while it captures, it draws
        the prompt text with `Move` and `Cancel` `small_button`s while its
        move is pending. This keeps the state in the view's own model and
        needs nothing from the main view.
      - `key_down`'s `ModalKey::Add` arm goes through the new pure decision
        instead of calling `self.edit(Edit::Add(..))` directly. A confirm
        runs `self.edit(Edit::Move(..))`, which emits `Change::Keymap` as
        every edit does, so `main.rs`'s `Change::Keymap` arm and
        `Writes::shortcuts` are unchanged.
      - `cancel_capture` runs on any pointer press inside the box in the
        capture phase, before the pressed control's click, and notifies.
        Decide during implementation how a pending move is dropped without
        losing a press on its own `Move` button. A press that clears the
        pending move and re-renders may remove the button before its click
        fires. One option is to leave the pending move to Escape, `Cancel`,
        another edit, another capture and a close.
      - The box must keep the focus while a move is pending (as `capture`
        focuses it), so Enter and Escape reach `key_down`. Check whether the
        `SettingsCapture` key context should still be set then; it only
        masks `tab` / `shift-tab`.
      - A row with no keys draws `Unassigned` in the muted text color where
        its chips would be, before `+` and `Reset`.
      - Starting a capture or any other edit clears a pending move, and the
        status line stays for refusals only.
    - MCP, `crates/engine/src/mcp.rs` and `crates/app/src/companion.rs`:
      - `ShortcutOp` gains `Move` (serialized `move`); the `ShortcutEdit`
        doc comments name it and say `key` is for `add`, `remove` and `move`.
      - `edited_keymap` maps `("move", Some(action), Some(key))` to
        `Edit::Move` after the same `named_key` check as `add`. The "needs
        an action and a key" refusal covers `move`, and the unknown-op
        message lists it.
      - A plain `add` keeps refusing a key bound to another action; the
        caller sends `move` to take it. There is no dialog on this path:
        the op is the explicit consent.
      - The `set_settings` description replaces "refuses a key bound to
        another action, one of the app's own keys or an action's last key"
        with the new rules (`add` refuses a bound key, `move` takes it,
        `remove` may leave an action with no keys). The `get_settings`
        description says an action's `keys` may be empty.
      - The coverage table needs no change: `page_coverage(Tab::Shortcuts)`
        is already `set_settings`. `get_settings` needs no code change: it
        reports `b.keys` as they are.
    - Docs:
      - `docs/humans/usage.md` (the paragraph starting "Keys can be changed
        on the settings' `Keyboard Shortcuts` page") and the matching
        paragraph of `docs/humans/usage.ja.md`: replace "The last key of an
        action cannot be removed" and "A key already used by another action
        is refused" with the move confirmation and `Unassigned`.
      - `docs/agents/app.md`: the section "The keymap is edited in the modal
        and replaced whole" (the row's contents, `settingsmodal::edit`'s
        engine calls, the capture rule), the `set_settings` paragraph that
        lists the modal's rules, and the "Seen (2026-11-22, Windows 11)"
        note that says the no-key clause cannot be reached from the UI. Keep
        the dated observation; add that it no longer holds since this change.
      - `CLAUDE.md`'s layout sentence on `settingsmodal.rs` ("the keymap
        edits refusing `APP_KEYS`") only if its wording becomes wrong.
      - `docs/agents/shared-crates.md`'s shortcut-override entry: check
        whether it states that an empty list is never stored, and correct it
        if so.

## Trade-offs and risks

- **Confirmation UI: inline row prompt (chosen) or a dialog.** The row's
  inline prompt is the pattern the page already has for a capture: the state
  stays in the pure `SettingsModal`, the acceptance tests need no GPUI, and
  the main view is untouched. A gpui-component `Dialog` as Clear Cache's
  confirmation (`cache_modal`, `dialog.rs`, `cache_dialog` in `main.rs`)
  would give the shared Escape / Enter / Space rules and a focus trap, but
  the main view owns those dialogs, so it adds a new `Modal`, button focus
  handles, key routing and a `Change` round trip for a one-line question.
- **`move` on a key nobody holds (lenient, chosen).** It is a plain add (one
  code path, fewer refusals for an MCP client). The strict alternative
  refuses it, which catches a client's stale view of the keymap but adds an
  error case the settings page can never reach.
- **A robbed action gets its default back later.** An action left keyless
  because another action took its default key is not stored as an override
  (existing rule), so when that key is freed again the action takes it back
  (`refill`, existing test `an_edit_freeing_a_displaced_key_gives_it_back`).
  An action the user emptied with `×` is stored as an empty list and stays
  unassigned. It stops being stored that way once another action takes its
  default key, after which it behaves as a robbed action. This asymmetry
  follows from the existing storage rule and is left as is.
- **A stored empty list changes meaning.** `"action": []` was ignored (the
  action kept its default) and now means unassigned. The app never wrote
  one, so only a hand-edited store is affected.
- **`Reset` on a robbed row is still refused** with `"p" is bound to
  reject`. Offering the same move confirmation from `Reset` is not part of
  this plan.
- **No automatic swap.** After a move the robbed action is `Unassigned`
  until the user gives it a key; swapping two actions takes two captures and
  two confirmations (the second only if the first action still holds the
  other key).
- **An unassigned `open` action** drops the "Or press ..." clause of the
  no-folder message and the `Open Folder` accelerator. Both already happen
  for a keyless action today.

## Progress

- (2026-12-02) Step 1 complete
