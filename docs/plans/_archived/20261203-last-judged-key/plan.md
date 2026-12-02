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

# `lastJudged`: jump to the photo after the last judged one

## Purpose

A culling session over a large folder is often interrupted. On coming back,
the user has to scroll the strip to find where the judgments stop. The new
keymap action `lastJudged` (default key `l`) moves the current file to the
photo right after the last judged photo among the shown files, so rating
resumes where it left off. MCP clients reach the same move as
`navigate`'s `last_judged`.

## Steps

- [x] Step 1: Add the `lastJudged` action, its `navigate` direction and its docs
  - Done when:
    - `l` (the default key of `lastJudged`) moves the current file to the
      photo after the last judged one among the window's `files` (after the
      sort and the filter). A photo is judged when it has stars, a pick or
      reject flag, or a color label. With the last judged photo at the end
      it lands on the last photo, with no judged photo on the first, and
      with no shown file it does nothing.
    - Unit tests of the pure rule cover: an empty list, no judged photo, a
      judged photo in the middle, the last judged photo at the end, a gap
      (an unjudged photo before the last judged one is not chosen), and
      stars only, a flag only (pick and reject) and a label only each
      counting as judged.
    - A UI test in `crates/app/src/uitest.rs` presses `l` through
      `simulate_keystrokes` and finds the current file after the last
      judged one (after the existing
      `the_paging_keys_move_through_the_keymap_and_wrap` and
      `a_judgment_key_judges_the_current_file_in_the_view_the_index_and_the_strip`).
    - MCP `navigate` accepts `last_judged` (the engine's `Direction`, the
      tool description, `NavigateArgs`' doc comment) and
      `companion::navigate` answers it with the new `Key`; the tests
      `navigate_answers_each_direction_with_its_key`,
      `key_of_action_names_the_keymap_actions_a_tool_shares` and
      `the_coverage_table_names_every_keymap_action_once` include it and
      pass.
    - `shortcuts.rs`'s `the_defaults_are_the_full_table` and
      `the_defaults_bind_no_key_twice` pass with
      `("lastJudged", "l")`; `settingsmodal.rs`'s
      `every_action_has_its_own_group` passes and a test asserts
      `shortcut_group("lastJudged") == ShortcutGroup::Filmstrip`; the row
      has a label in `shortcut_label`.
    - `docs/humans/usage.md` and `docs/humans/usage.ja.md` list the key in
      their Keys tables and the direction in their `navigate` rows, in the
      same PR; `README.md` / `README.ja.md` are changed together if either
      is; `docs/agents/app.md` and `CLAUDE.md` name the new rule where they
      already enumerate the moves.
    - `mise run ci:local` passes locally and the PR's GitHub checks pass.
    - Hands-on, optional beside the UI test: Windows, any display session;
      input an agent can drive (the MCP `navigate` tool with
      `to: "last_judged"`, then `get_view`, on a `mise run app:dev:screenshot`
      build); material: that build and a folder of test RAW photos with a
      few judged. The physical `l` press itself is the user's; the UI test
      stands in for it.
  - Implementation approach (as far as it is known; omit if unknown):
    - Keymap (`crates/engine/src/shortcuts.rs`): add
      `("lastJudged", &["l"])` to `DEFAULTS` after `burstFrameNext` and
      before `extendPrevious`, so it sits with the moves; the Filmstrip
      group's rows and `companion::coverage::KEYMAP` follow the keymap's
      order, so the same position goes into `KEYMAP` and the
      `the_defaults_are_the_full_table` expectation. `l` is bound by no
      default today (checked: none of `DEFAULTS` uses it, and a plain key is
      never forbidden).
    - A stored override that already holds `l` keeps it and leaves
      `lastJudged` keyless: that is the existing merge rule, and
      `a_stale_default_in_an_old_store_keeps_its_key` already stores
      `"next": [.., "l", ..]`. It keeps passing as written; add one
      assertion there that `lastJudged` has no key, so the case is pinned.
    - Pure rule: put it in `crates/app/src/judgment.rs`, next to `State`
      (a `State` is judged when `rating` is `Some`, `flag` is not the
      unflagged variant of `handpic_core::Flag`, or `label` is `Some`;
      `State::from(&IndexedFile)` already maps a rating outside 1..=5 to
      `None`). A function over the shown files' judged states in strip
      order that returns the target index: `None` for an empty list, `0`
      with none judged, else `min(last judged + 1, len - 1)`. Its unit
      tests live in the same module.
    - Move path (`crates/app/src/main.rs`, `crates/app/src/companion.rs`):
      add `Key::LastJudged`, `"lastJudged"` in `Key::of_action`, and an arm
      in the view's `perform` that computes the index from `self.files` and
      `self.judgments` (a path missing from the map is unjudged, as
      `passes` and `judge` treat it) and calls `self.go(Move::To(at), cx)`,
      as `move_burst` does. `go` is the one path of `previous` / `next`:
      `focus_on` (the latency key, `scroll_into_view`, `strip_moved` and so
      the scan focus, `zoom_page`, `request` and so the prefetch) and
      `select_current`. No new move path and no new `pager::Move` variant.
      `key_down` needs no arm: its `(_, Some(action))` fallback already
      runs `Key::of_action`.
    - As with `first` / `last`, `go` selects the landed file alone only
      when the current file changed, so pressing `l` while already on the
      target leaves a multi-selection as it is.
    - MCP (`crates/engine/src/mcp.rs`): `Direction::LastJudged`
      (`snake_case` gives `last_judged`), the `NavigateArgs` doc comment and
      the `navigate` tool description; in `companion::navigate` the
      `"last_judged"` arm and the refusal text's list (the existing test
      only checks its `to must be one of previous, next` prefix).
      `shown(view)?` already refuses an empty view, as for the other
      directions.
    - Settings page (`crates/app/src/settingsmodal.rs`): `"lastJudged"` in
      `known_group`'s Filmstrip arm and a `shortcut_label` (wording is the
      implementer's, e.g. `After the last judged photo`).
    - Tree passthrough (`crates/app/src/treekeys.rs`): leave
      `TREE_PASSTHROUGH` unchanged and add `"lastJudged"` to the
      `swallows_the_culling_actions` list (see Trade-offs).
    - View-only folder: no special case, as the burst moves have none
      (`docs/agents/app.md`: "They run in a view-only folder too"). The
      rule runs over whatever `self.judgments` holds, which with no
      judgment lands on the first photo. Verify during implementation
      whether a view-only folder's `judgments` map can hold a judged entry
      (the index rows of JPEGs), and note the answer in the doc line.
    - Docs: `docs/humans/usage.md` / `usage.ja.md` (the Keys table near the
      burst rows, and the `navigate` row of the MCP tools table);
      `README.md` / `README.ja.md` only if a one-clause mention fits the
      Filmstrip bullet, both files together; `docs/agents/app.md` (the
      burst-move rule and the "The app's tools run what their keys run"
      paragraph, and the tree rule's list of swallowed keys);
      `CLAUDE.md`'s `src/judgment.rs` clause gets the new function's name.
      `CHANGELOG.md` is release-please's; do not edit it.
    - Optional one-liner: `("l", "lastJudged")` in `keys.rs`'s
      `the_default_keymap_binds_the_named_keys`.

## Trade-offs and risks

- **Tree passthrough (decided: not passed through).** `tree_key_down` runs
  before `tree_gate` and takes every printable key without Ctrl / Alt / Meta
  as type-ahead (`keys::typed_char`), so the default `l` would never reach
  the action in the tree either way; a passthrough entry would only take
  effect after a rebind to a modified or non-printable key. Not adding it
  keeps it with the burst moves, which are swallowed.
- **View-only folder (decided: no special case).** The rule runs and
  normally lands on the first photo, matching the other moves, rather than
  returning early as `judge` does and refusing in MCP.
- **Existing users who bound `l`.** A stored override holding `l` (the old
  defaults had it on `next`) keeps it, and `lastJudged` starts with no key
  for that user until they bind one in the settings. This is the keymap's
  existing rule.
- **"Last judged" is positional, not temporal.** It is the judged photo
  furthest along the shown order, so under a rating sort or a filter that
  hides judged photos the landing point follows that order. No judgment
  timestamp exists to do otherwise.

## Progress

- (2026-12-03) Step 1 complete. The optional hands-on MCP check is still pending, as `learnings.md` records.
