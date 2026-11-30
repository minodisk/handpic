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
