<plan-guide>
When you start executing this plan, record the in-flight plan path in auto memory (`MEMORY.md`).
After every step's PR is merged, the `develop` skill's wrap-up phase (normally a chore PR, or the same PR as the implementation in single-PR mode) does the archive move and removes the auto memory entry.

Update this file as you go if problems or design changes come up.
Record additional important information (investigation results, design details) in separate files in this folder.
Record what you learn during implementation, and notable events (CI failures, review feedback, plan changes, user intervention), in `learnings.md` as they happen.
After finishing a step, continue to the next without asking the user.
lychee (`mise run lint`) resolves a relative link in `docs/plans/**` from the linking file's own directory, so write links relative to the plan folder and put an example path that is not a real link target in backticks.
A plan folder moves under `_archived/` when it completes, so link another plan only at its archived path (`../_archived/<folder>/...`) or link a stable non-plan path, and name a plan still in flight as a backticked path. After rebasing onto a main where plan folders moved, re-run the link check (`mise run ci:local` runs lychee when the branch changed Markdown; `mise run lint` always does).

<pr-rules>
- Include the plan.md update (marking the step done + the Progress entry) in the implementation PR
- Include `Plan: [path]` and `Step: [number]` in the PR description
</pr-rules>
</plan-guide>

# README for photographers

## Purpose

`README.md` and `README.ja.md` are the first thing a photographer reads when
deciding whether Handpic is for them. Today the lead says little about what
the app judges or which cameras it reads, and `## Key features` carries
reference-level detail (the Focus mark item alone is about 60 lines of
thresholds, evaluation numbers and scan internals). This work rewrites the
lead into a few photographer-facing lines and shortens every Key features item
to what it does for the photographer, with the detail left to
`docs/humans/usage.md` and `docs/humans/usage.ja.md`. Nothing is lost: every
fact removed from a README is either already in the usage guide or is added
there in the same PR. Docs only, no code changes.

## Steps

- [x] Step 1: Rewrite the lead and shorten Key features in both READMEs, moving any fact the usage guide lacks into it
  - Done when:
    - The lead under `# Handpic` in `README.md` is a one-line description plus
      4-5 photographer-facing bullets (formats, automatic judgments, sidecar
      hand-off, speed, choosing only), and still links `#compatibility` and
      `./docs/humans/cameras.md`. `README.ja.md` says the same and links
      `#対応状況` and `./docs/humans/cameras.ja.md`.
    - Every claim in the lead is true of the app as `docs/humans/usage.md`
      describes it (see the wording constraints below).
    - Each `## Key features` item in `README.md` is at most about 4 wrapped
      lines; the `README.ja.md` items are the same sentences in Japanese, one
      line per item as that file is written today.
    - The `Offline face detection` and `HDR PQ (HEIF) CR3 previews` items are
      gone from both READMEs, and one remaining item says the detection runs
      locally with no network access.
    - The `## License` third-party list of both READMEs names YuNet (MIT),
      the MediaPipe Face Landmarker (Apache-2.0, converted to ONNX from
      Google's TFLite), the Lucide icons (ISC) and hpvcd
      (BSD-3-Clause OR Apache-2.0), and keeps the entries it has today.
    - The PR description holds a checklist of every fact removed from the
      READMEs with where `usage.md` and `usage.ja.md` state it (or
      `cameras.md` / `cameras.ja.md`, or the License list); any fact that was
      missing was added to both languages of that document in this PR.
    - Sections outside the lead, `## Key features` and `## License` are
      unchanged in both READMEs.
    - `mise run ci:local` passes locally (it runs lychee with
      `--include-fragments` because the branch changes Markdown, so every new
      `usage.md#…` / `usage.ja.md#…` link resolves to an existing anchor) and
      the PR's GitHub checks pass.
  - Implementation approach:
    - Files: `README.md`, `README.ja.md`, and, only where a fact is missing,
      `docs/humans/usage.md` with `docs/humans/usage.ja.md` (kept in sync, per
      `CLAUDE.md`). No file under `crates/` or `tools/` changes.
    - Style: `README.md` and `usage.md` are hard-wrapped at about 80 columns;
      `README.ja.md` and `usage.ja.md` put a whole paragraph or list item on
      one line. Keep each file's style.
    - Links: the usage guides' per-feature entries are bold list items with no
      anchor of their own, so each Key features item links
      `./docs/humans/usage.md#features` (`./docs/humans/usage.ja.md#機能`), and
      the MCP companion item `#mcp-companion` (`#mcp-コンパニオン`). No anchors
      are added to the usage guides.
    - Lead wording constraints, from what the usage guide says:
      - Formats: Sony ARW, Canon CR3, Nikon NEF, Fujifilm RAF, OM System /
        Olympus ORF and DNG; a folder holding only JPEGs opens view-only.
      - Bursts: the UI groups frames shot within 1 s into a band with a
        position / size badge and has keys to move between and within bursts
        and to reject the rest of one. The rank of a burst's frames by eye
        sharpness is not shown in the UI (only the MCP companion's `get_view`
        gives it), so the lead does not mention the rank.
      - Eye focus and closed eyes are judged for the face nearest the AF
        point (else the largest face), and the eye focus needs a full-size
        embedded JPEG: RAF, ORF, HDR PQ CR3 and some Sony bodies get no
        bright green or gray. Do not write that every file is judged.
      - "No network" applies to the detection only (the updater contacts
        GitHub; the MCP endpoint can be served), so do not call the app
        offline; say the face and eye detection runs locally with no network
        access.
      - Sidecars: Lightroom, Lightroom Classic and DxO PhotoLab are the
        verified software. Keep "The RAW files themselves are never written".
      - Speed: only the embedded JPEGs are read.
    - Key features items after the rewrite, in today's order: Folder tree,
      Import from a card, Filmstrip, 1:1 focus check, Focus peaking, Focus
      mark, Bursts, Sequence JPEG Timestamps, JPEG-only folders, Appearance,
      MCP companion. 1:1 focus check, Focus peaking and Appearance are
      already within the limit and stay as they are (`usage.md` does not
      describe the Appearance page's modes and themes).
    - Focus mark item keeps only: `f` shows the AF point; bright green =
      likely sharp, eyes open, facing the camera; gray = eyes clearly soft at
      full size; white = everything else (in between, no face, no full-size JPEG such as RAF or ORF, or not computed yet); the
      strip's face icons and closed-eyes icon; the filter narrows by them;
      the detection runs locally with no network access; a link to the usage
      guide for the rules.
    - Facts missing from the usage guide, resolved in the License list:
      - hpvcd (name, link to its upstream repository, BSD-3-Clause OR
        Apache-2.0): it is a crates.io dependency with no license file in
        the repository, so its entry links upstream and the list's introducing
        sentence is reworded to cover a bundled dependency too.
      - "Converted to ONNX from Google's TFLite" goes into the MediaPipe entry.
    - The License list's "the two icons derived from" Lucide becomes "the
      three icons derived from" (the filled star, the frowning `scan-face`,
      the thin `settings` gear).
    - Facts checked as already present in `usage.md` / `usage.ja.md` (re-check
      each against the final diff): the 0.162 / 0.110 cuts, openness 41,
      yaw 35° / pitch 45°, the ILCE-7M5 evaluation numbers and AUC 0.69
      against 0.62, passes 2 and 3 and their priority, the group number 2 to
      20, the meta pane rows, the filter's `Face focus` and `Eyes` items, the
      cyan boxes and magenta mesh, the 60 px / 0.6 / 0.8 / eight-face limits,
      YuNet (MIT), Lucide `scan-face` and `eye-off` (ISC), the tree's keys and
      menu, the import rules and `%Y/%F`, the strip's selection, Move to Trash
      and its undo / redo, Delete Permanently, the pane keys and resizing, the
      Sony `Maker note` rows, the sequencing order, preview, output copy and
      reveal, the burst rules and keys, the view-only rules, and the MCP
      companion's defaults and confirmations.
    - Commit message:
      `docs: rewrite the README's lead and key features for photographers`.

## Decisions

- Feature links go to `#features` / `#機能` rather than new per-entry anchors:
  no change to the usage guides' structure, and inline HTML anchors are
  untested with lychee.
- hpvcd is credited in the License list with an upstream link; shipping a
  `LICENSE-hpvcd` through `notices.sh` is a packaging change, left out.
- The lead says bursts are grouped and does not mention the eye-sharpness
  rank, which only the MCP companion exposes.
- Only the detection is called offline.
- The Lucide derivative count is corrected to three in this PR.

## Progress

- (2026-12-01) Step 1 complete
