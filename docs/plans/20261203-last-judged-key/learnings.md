# Learnings: `lastJudged`

## Step 1

- The rule is two pieces in `crates/app/src/judgment.rs`: `State::judged`
  and `after_last_judged(&[bool])`; the view's `last_judged` maps
  `self.files` through `self.judgments` (a missing path is unjudged) and
  calls `go(Move::To(..))`, as `move_burst` does.
- A view-only (JPEG-only) folder's `judgments` normally holds no judged
  entry: `sidecar::reconcile_of` is skipped there and `judge` returns early,
  so the index rows carry no rating, flag or label. The key lands on the
  first file there.
- The UI test relies on Auto-advance being on by default (`3` on `a.dng`
  moves to `b.dng`, `p` on `c.dng` to `d.dng`); `end` reaches the last file
  first so `l` visibly moves back.
- Python heredoc edits: a `\` at a line end inside a (non-raw) triple-quoted
  string is a line continuation, and a raw string cannot end in `\`; the
  Rust string continuations were easier to change with the Edit tool.
- `README.md` / `README.ja.md` were left unchanged (the Filmstrip bullet has
  no list of moves to extend).

## Deferred issues (todo candidates)

- Pending manual check (optional; the step was ticked on the automated
  criteria, the UI test standing in for the key press): on Windows, any
  display session, with a `mise run app:dev:screenshot` build and a folder
  of test RAW photos with a few judged (stars, a flag or a label), call the
  MCP `navigate` tool with `to: "last_judged"`, then `get_view`; expected:
  the current photo is the one after the last judged photo in the strip
  (the last photo when that one is last, the first when none is judged).
  Needs: MCP tools and the build; the physical `l` press is the user's.
  Basis: plan Step 1 Done-when, hands-on item. Files:
  `crates/app/src/main.rs` (`last_judged`), `crates/app/src/companion.rs`
  (`navigate`).
