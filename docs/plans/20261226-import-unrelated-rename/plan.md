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

# Allow folder renames an import does not touch

## Purpose

While an import is under way, the folder tree's `Rename…` is refused for
every folder (`RENAME_REFUSED`), because `handpic_core::copy` does not
recreate a folder renamed mid-run and the rest of the copy would fail (see
`docs/plans/_archived/20261106-import-from-card/learnings.md`). That reason
only holds for the folders the copy reads from or writes into. An import from
a card can run for minutes, and the user wants to keep organizing other
folders meanwhile.

Once this is done, a rename during the copy is refused only when the folder
is one the import uses, and any other folder (another date folder under the
same import root included) is renamed while the copy goes on and ends
without a failure.

## Steps

- [x] Step 1: Refuse a folder rename during an import only for the folders
      the import uses
  - Done when:
    - While an import's copy runs (after its destination folders exist), a
      `Rename…` of a folder is refused, with the reason in the status note,
      exactly when the folder is
      - a destination folder the run created (`Prepared.folders`) or an
        ancestor of one, or
      - the import's source folder, an ancestor of it, or a folder under it;
      any other folder is renamed as it is with no import under way (run at
      once, or held for the scan and run when it stops).
    - From the import's preview until its destination folders exist
      (previewing, the dialog asking, the run before `import_started`, and a
      run whose folders never arrive), every rename is refused as today.
    - A rename the gate held is judged again by the same rule when it drains
      (`run_rename`): one that the import uses by then is refused, its
      pending mark cleared and the failure recorded, as today's refusal
      does; one it does not use runs.
    - MCP `rename_folder` applies the same rule to the folder's path in the
      preview / ask call and again in the confirming call (the path of the
      `Pending` the id names), and the run it starts passes through
      `request_rename`'s check as well.
    - The rule is one pure function with unit tests: a destination itself,
      each ancestor of a destination up to the root, a folder under a
      destination (allowed), a sibling date folder under the same parent
      (allowed), a sibling whose name shares a prefix (`/photos/2026b`
      against `/photos/2026`, allowed), the source itself, its ancestors and
      its descendants, an unrelated folder, another case of a path with and
      without `ignore_case`, a Windows spelling (`C:\…` against `c:/…/`),
      and "not started yet" refusing everything.
    - The existing companion test of the import refusal
      (`crates/app/src/companion.rs`, the `importing` view near the end of
      the `rename_folder` test) is replaced by ones covering: refused before
      the folders exist, refused for a used folder, previewed for an unused
      one, and the confirming call refused when its pending path is used.
    - A uitest in `crates/app/src/folderops.rs` puts the view into "import
      running, folders known" by setting the flow's state directly (no real
      copy, so no race and no load) and checks that `request_rename` of an
      unused folder renames it on disk, that one of a used folder leaves the
      disk alone and sets the refusal note, and that a held rename whose
      folder is used when it drains is refused.
    - The texts are updated together: `docs/humans/usage.md` (the "While
      importing" item) and `docs/humans/usage.ja.md`, `docs/agents/app.md`
      (the `rename_folder` paragraph naming `RENAME_REFUSED`, the import rule
      ending in "`import_busy` is the flag the folder rename refuses on", and
      the held-rename rule ending in "an import under way refuses it, when
      confirmed and again when it drains"), the `rename_folder` tool
      description in `crates/engine/src/mcp.rs` ("refused while an import
      runs"), and the doc comments of `import_busy`, `request_rename`,
      `run_rename` and the companion's `rename_folder`.
    - `mise run ci:local` passes locally.
  - Implementation approach:
    - Scope: only the tree's folder `Rename…` (`request_rename`,
      `run_rename`, MCP `rename_folder`). `FolderOps::busy` and every other
      refusal during an import (`Rename by Capture Date…`, the trash, the
      sidecar items, sequencing, the settings) stay as they are.
    - `request_rename` and `run_rename` in `crates/app/src/folderops.rs` test
      `FolderOps::import_busy()`, and the companion's `rename_folder` tests
      `View::importing`, filled from `import_busy()` in
      `crates/app/src/main.rs`. Give all three one pure rule (suggested home:
      `crates/app/src/import.rs`, next to `ImportFlow`) that answers, for a
      path, no refusal or the refusal text. The companion's `View` then needs
      the used folders (or the rule's state), not the `importing` bool.
    - `run_import` hands the `ImportPlan` to its thread, so the view must
      keep what the run uses: record it in `import_started` when the run is
      accepted (also when a cancel was asked for and the dialog does not step
      aside, since the copy still runs until it sees the flag) and drop it in
      `import_ran` and wherever else the run ends. Unset while
      `import_busy()` means "refuse everything".
    - Destinations are `Prepared.folders`, which `import_started` already
      receives: the folders created that get at least one copy. A destination
      whose `create_dir_all` failed, or with nothing to copy, has no job, so
      leaving it out is correct.
    - `tree::relation(path, dir, IGNORE_CASE)` is `Some(Same)` when `path` is
      `dir`, `Some(Under)` when `path` is under `dir`. A destination `d`
      refuses the target `t` when `relation(d, t)` is `Some`. The source `s`
      refuses `t` when `relation(s, t)` or `relation(t, s)` is `Some`.
    - Spellings: `tree::fold` evens out separators, a trailing separator, the
      drive letter's case and (with `IGNORE_CASE`) the case; it does not
      strip the Windows verbatim prefix or resolve links. The rename target
      is in the tree's spelling. `ImportPlan.source` is canonical (verbatim
      on Windows), the destinations are the `import_root` setting's spelling
      joined with the pattern. Follow `Handpic::renaming()`: keep the source
      as the tree named it (the `dir` `start_import` is given, which
      `ImportPlan` does not carry today) and as `context::shown_path(source)`,
      and the destinations as `Prepared.folders` gives them.
    - Interactions checked at planning time, none needing a change:
      - an allowed rename can only start after `import_started`, so it never
        overlaps the open of the first destination folder;
      - the engine's `rename_folder` releases the open folder's watcher only
        when it is under the renamed folder;
      - watcher changes and `import_ran`'s `resync.changed()` during the
        rename's `resync.hold()` are kept and re-listed by
        `settle_folder_run`;
      - `running_op` stays `import::LABEL`, so `get_status` keeps reporting
        the import and the folder slot keeps its progress;
      - a held rename cancels the scan of the open folder as today, and the
        re-listing after the rename rescans what it left.
  - Manual check pending (Windows, display session): with an import of a
    source large enough to copy for tens of seconds into a root that already
    holds another date folder, rename that other folder mid-copy (it is
    renamed and the import reports no failure), then the first destination
    folder, the import root and the source (each refused with the note).

## Decisions

- Refusal text: `RENAME_REFUSED` stays for the time before the destination
  folders exist; a used folder gets
  `Rename… is unavailable for a folder the running import uses`. One text for
  both would be wrong in one of the cases.
- Spelling coverage follows `renaming()`. A target reached through a
  symlinked or junction row whose real path is an ancestor of a used folder
  is not caught; the rest of the copy is then listed as failures, with
  nothing overwritten or lost. A second check on the canonical path in
  `run_rename`'s background task was not taken: a second check site for a
  rare case.
- The source's subtree is refused whole; narrowing it to the jobs' parent
  folders needs the job list kept and gains little for a card. A folder under
  a destination is allowed, since no copy path runs through it.

## Risks

- Existing gap, unchanged: `start_import` does not look at a rename in
  flight, so one started before the import's preview can still be running
  when the run creates its folders.
- Renaming the open, unrelated folder just as the import ends re-lists it,
  which clears the pane's import result and listed copy failures, as any
  open after an import does. The toast and `get_status` still carry the
  result.
- No automated test runs a real copy and a rename together: it would race the
  copy thread, and stretching the copy is a load test this host must not run.

## Progress

- (2026-12-26) Step 1 complete, except the manual check on Windows that is
  still pending, as `learnings.md` records.
