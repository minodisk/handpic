# Learnings

## Step 1

- The usage guides already held every fact the README's Key features carried
  except two: hpvcd (a crates.io dependency with no license file in the
  repository) and the MediaPipe model's conversion from TFLite to ONNX. Both
  went into the README's License list rather than the usage guides, so the
  usage guides did not change.
- `README.ja.md` and the usage guides' Japanese files are not wrapped, so the
  "about 4 lines" limit is measured on `README.md`; the Japanese items mirror
  the English sentences, one item per line.
- The checklist of removed facts for the PR body is in `removed-facts.md`.
- A long single-quoted heredoc holding Japanese text and apostrophes failed in
  Git Bash (`unexpected EOF while looking for matching '`); writing the file
  with the Write tool avoided it.
