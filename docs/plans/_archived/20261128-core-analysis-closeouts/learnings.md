# Learnings

## Step 1: windowed sharpness luma

- `sharpness::region` now returns the window `score_gray` scores (or
  `Region::Tiles`) and holds the `w < 3 || h < 3` error, so `score_rgb` and
  `score_gray` share the rule. `score_rgb` scores the window's luma at origin
  (`Window { x: 0, y: 0, ..window }`) with the window's width as the stride;
  `window_luma` reuses `candidate::luma` row by row, so the formula is not
  duplicated.
- `score_gray` is no longer used by the non-test code of `scan.rs`; its
  import moved into the test module.
- The real-file check (one release CLI run, one thread, a scratch
  subcommand, not committed) gave bit-identical scores on 11 files; see
  `luma-window.md`. All six ARW of the spot-check list were `eye_af=1`, so
  the plain AF `WINDOW` path's real-file evidence is the three X-series RAF
  files.

## Step 2: zero counts on a no-AF frame with no judged face

- The two unknowns were told apart in the caller, not in `other_faces`: on
  the no-AF path a decode failure and "no judged face" both reach
  `other_faces` as an unknown cue with no RGB, so the new
  `scan::counted_whole` gives `other_faces` an empty face list when
  `eyes::judged_face` picks none from the detection (zero candidates, zero
  counts) and the whole list otherwise (a failed decode with a candidate
  stays `None`). `whole_image_cue_rgb` is unchanged, since pass 2's
  `cue_and_gate` shares it.
- A candidate needs a box long side of at least `EYES_MIN_FACE` (60 px,
  `meshes_face`), so the unit test uses 80 px faces; with smaller ones the
  decided case would be zero counts under the old code too and prove
  nothing. The test asserts the face is a candidate first.
- With no candidate and no judged eye centers, `full_sharps` reads nothing
  and returns `others: Some(vec![])`, so the soft count is `0`, not `-`, on
  a file with a larger JPEG: `0 0 0` as before the candidates-floor change.
- No real-photo run was made (the plan did not require one).
- `CLAUDE.md`'s `extract_face_counts` clause names no unknown rule, and
  `allfaces_line`'s doc ("every count `-` when the check had none") still
  holds, so neither changed.

## Step 3: AF frames' candidates from 0.8 again

- The decision rule did not pick a winner: the size band dropped 1 of the 6
  non-faces and lost no real face, the 0.70 floor dropped 5 and lost 1.
  Trade-offs 2's fallback (0.80 on AF frames) was taken and plan.md was
  updated before the code. The plan's "0.70 drops 4 of the 6" was off by
  one: the ball (`_DSC1771`, 0.603) is under 0.70 too.
- `allfaces::candidates` now takes `floor` (as `gate_count` does), and
  `allfaces::candidate_floor(af)` holds the rule, so the scan picks it from
  `trusted_focus` once in `extract_face_counts_unless` and passes it to
  `other_faces`. The floor applies to an AF frame with no judged face too
  (Decisions only exempted a band there).
- The scratch dump kept per-candidate records in a thread-local filled in
  `other_faces` and printed after `full_sharps`, so each accepted
  candidate's full-size eye sharpness is on its line and the soft count
  could be predicted exactly. The patch applies to the final code; its
  outputs are in `D:\Photos\tests\2026-11-30-allfaces-candidates\`.
- Before / after matched the candidates-floor measurement's after / before
  exactly (364 / 63 / 117 and 351 / 63 / 113), and the confirming run
  matched the prediction on all 300 rows.
- README.md / README.ja.md and the closed-eyes mark paragraph of usage
  also named the 0.6 floor without the plan listing them; they were
  updated with the listed passages.

## Step 4: pass 3 from gate count 2 by default

- The accuracy check came first and did not trip the stop rule: of the 25
  frames at gate 2 to 4 whose closed count came from a non-judged face
  alone, 20 were true, 5 undecidable, none false (`nonmain-eyes.md`). The
  labels are the agent's; the user's review of the closed ones is pending.
- The 300 ARW were run once more anyway: Step 3's dump had no gate count
  and no pixels for the crops. The rerun's `CAND` / `JUDGED` values and
  counts matched `after.dump` row by row, so no reading changed. Adding the
  gate count to the dump (`af_gate_count` / `whole_gate_count` on the
  `JUDGED` line) spared a separate `handpic-cli features` run.
- The crops are cut in the dump itself (`dump_crop`, upright, bilinear,
  JPEG through `mozjpeg`), since the host's Python has no PIL; the blind
  crops were tiled four to a sheet with PowerShell's `System.Drawing` to
  label 140 faces in 35 views.
- No gate 1 frame of either set had a second judged face, so Trade-offs 9's
  option A leaves nothing out there; gate 0 AF frames can (3 frames with 2
  judged), but the app never runs pass 3 at gate 0.
- `groupMinFaces` is written only by `set_group_min_faces`, and the scan
  thread lists `allfaces_todo` after pass 2 whatever pass 1 and 2 did, so an
  already scanned folder gets pass 3 on its gate 2 to 4 rows at its next
  open. The new test `a_row_at_gate_2_never_checked_is_listed_at_the_default`
  holds the latter.
- The MCP tool descriptions name no default number, so `mcp.rs` did not
  change. `crates/app/src/group.rs`'s test reading `json!(2)` as 2 no longer
  tells a read value from the default; left as is (it tests `MIN`).
- The tests that held 5 as the default: `settings.rs`, `companion.rs`
  (`get_settings`, and `set_settings`' no-change case now at 2) and
  `uitest.rs` (the Culling field steps from 2 to 3).

## Deferred issues (todo candidates)

- Core: a presence floor might keep the real 0.6 to 0.8 faces on AF frames.
  Basis: Step 3's dump (`measurement.md`, "Not tried: the mesh's
  presence"): the 6 non-faces had presence logits of -6.7 to 6.7 and the
  undecidable face -8.5, while 4 of the 6 real faces were at 20.1 to 24.3.
  A floor of about 10 on the AF path's 0.6 to 0.8 candidates would have
  kept those 4 and dropped every non-face, but it is fitted on 13 faces of
  one folder; it needs a second AF folder before adoption and an
  `ALLFACES_VERSION` bump. Files: `crates/core/src/allfaces.rs`
  (`candidate_floor`, `candidates`, `measured`), `crates/core/src/scan.rs`
  (`other_faces`); the dump patch is `candidates-dump.patch` in this plan
  folder.
- Core: closed readings of blurred 60 to 120 px non-judged faces are
  undecidable as often as they are right. Basis: Step 4's
  `nonmain-eyes.md`: of the 40 non-judged faces read closed, 12 were
  undecidable (motion or depth-of-field blur on the ARW set, 10 of them 60
  to 80 px), and all 5 undecidable frames at gate 2 to 4 (and the 5 at gate
  5 or more) owe their mark to one such face. A floor for a candidate's
  closed reading (its full-size eye sharpness, already measured for
  `Faces with soft eyes`, or a larger size) might drop them; it needs the
  user's review of the closed labels first and an `ALLFACES_VERSION` bump.
  Files: `crates/core/src/allfaces.rs` (`measured`, `counts`),
  `crates/core/src/scan.rs` (`extract_face_counts_unless`); the dump patch
  is `nonmain-eyes-dump.patch` in this plan folder.
- Core: large faces with shut eyes read open just over `EYES_CLOSED_EAR`.
  Basis: Step 4's `nonmain-eyes.md`: two of the three closed faces found
  among the sampled open readings are the DNG set's largest non-judged
  faces (178 and 204 px, EAR 0.152 and 0.141 against the 0.137 cut). Three
  faces are not enough to move the cut; worth a look when the closed-eyes
  cut is next re-checked. Files: `crates/core/src/eyes.rs`
  (`EYES_CLOSED_EAR`).
- Review (user): the closed labels of Step 4's accuracy check. Basis:
  `nonmain-eyes.md` (the 26 faces read closed and labeled closed, and the 3
  labeled closed among the open readings, are the agent's labels). Open the
  sheets `D:\Photos\tests\2026-11-30-nonmain-eyes\sheets\s000.png` to
  `s034.png` (four blind crops each, numbered) and compare each with its
  row in `nonmain-eyes.md`'s table (the `Crop` column); `key.tsv` beside
  them maps the numbers to files. Needs the user's eye only, no build.
  If labels change, re-count the per-frame table (`analyze.py` there).
- Time of pass 3 at the new default is unmeasured. Basis: Step 4 (plan
  Trade-offs 10): on the 300-file `2026-11-07` slice pass 3 now runs on 252
  frames instead of 37, and on `2026-02-01` on 37 instead of 3; no timing
  was taken (shared host). It needs a run on an idle host with the user's
  go-ahead, beside the existing todo on the time cost of pass 3's 0.6
  floor. Files: `crates/app/src/group.rs` (`DEFAULT`),
  `docs/humans/performance.md`.
