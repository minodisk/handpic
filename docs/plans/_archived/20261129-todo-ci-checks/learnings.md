# Learnings: todo-ci-checks

- Step 1: the four sections were removed by heading with a small script, not by
  line number, since `todo.md` moves under other sessions. The macOS
  cold-cache section stood between two `---` rules; its trailing rule went with
  it, leaving the leading one between the `screenshot` section and the window
  centering section.
- The watchdog hang (item 4) is deliberately not filed as a deferred issue:
  the user decided that `todo.md` items which only wait for a future event are
  removed, and `results.md` is its record.
- `mise run fmt` and `mise run ci:local` were not run locally for this step, as
  instructed (docs only, no local tests or CI); the PR's GitHub checks run
  lychee.
