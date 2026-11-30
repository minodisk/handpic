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
