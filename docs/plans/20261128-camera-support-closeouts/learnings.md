# Learnings: camera-support-closeouts

## Step 1

- The `PENTAX \0` note is the 8-byte header, then `II` / `MM`, then the IFD
  at note offset 10 (no two extra bytes; the K-1 note starts
  `50 45 4e 54 41 58 20 00 49 49 79 00`, the `79 00` being the entry
  count). A first synthetic fixture padded two bytes after the order and the
  test failed; check the dump before writing the fixture.
- The table was taken from the installed ExifTool 13.59
  (`exiftool_files/lib/Image/ExifTool/Pentax.pm`, `$VERSION = '3.63'`):
  265 integer ids, all single-quoted with no escapes or non-ASCII, plus 45
  decimal alternates left out. A test checks the slice is strictly sorted for
  the binary search.
- `LensRec` is read as the value field's bytes through
  `Tiff::bytes(entry.value_field, 2)` (`sequence::Tiff::ifd_entries`), which
  are in file order, so no byte-order handling is needed for the two bytes.
- A count of 4 or less is treated as inline and skipped first: Sony ARWs
  carry 0xc634 too (`SR2Private`, a LONG count 1 holding an offset).
- Checked with a local release build of `crates/cli` (`handpic-cli info`
  now prints `lens:`): all nine samples equal `exiftool -LensType`, and the
  M10, Q2, SL2, iPhone 12 Pro samples keep their Exif `LensModel`.
- Writing Markdown through a quoted heredoc into a Python string left real
  NUL bytes where `\0` was meant (and `sed 's/\x00/\0/'` keeps them, since
  `\0` in a sed replacement is the match). Replace bytes in Python
  (`b'\x5c\x30'`) and check with `grep -c -P '\x00'`.
- The guide's new section cites the plan as a backticked path, since the
  plan folder moves under `_archived/` when it completes.

## Step 2

- The M10's note FNumber is tag 0x035a, type 9 (SLONG) count 1, inline,
  5600 (`exiftool -v3` shows `int32s[1]` at note 0x18f6). `arw::integer`
  takes only SHORT and LONG, so `leica_note` reads it with its own type
  check. `leica_focus_distance` became `leica_note`, which returns both
  values from one walk of the note; the version gate is the note's bytes 6
  and 7 (`02 00`).
- The four phone DNGs: every shooting tag is in IFD0, none in an ExifIFD
  (they have none). On every other DNG sample the only shooting tag in IFD0
  is `DateTimeOriginal` on the M10 and the M10-R, equal to their ExifIFD's
  (`exiftool -IFD0:DateTimeOriginal -ExifIFD:DateTimeOriginal`), so the IFD0
  pass cannot change what those files read.
- Checked with a local release build of `crates/cli` (`handpic-cli info`
  now also prints the exposure, the f-number, the estimated f-number, the
  ISO and the focal length): the M10 gives `estimated f_number: 5.6`, the
  M10-R keeps 5.5789... from its `ApertureValue` (shown `f/5.6 (est.)`), the
  four phones give exiftool's values (2597000/1000000000 = 1/385,
  470196/1000000000 = 1/2127 and so on). Every line the earlier build
  printed for the 38 DNG samples is unchanged except the four phones'
  `capture_time`, now filled.
- The early return in `exif` for a file without an ExifIFD needs the
  `f_number` / `estimated_f_number` cleanup too, since IFD0 can now fill
  both.
- One release build (incremental, 10 s) was enough; the baseline was the
  Step 1 build still in `target/release`.

- `mise run ci:local` was refused by the session's permission classifier,
  so the local checks were `cargo test -p handpic-core --lib arw::` (47
  passed) and `cargo clippy -p handpic-core -p handpic-cli --all-targets
  -- -D warnings` (clean); the engine change is the `EXTRACTOR_VERSION`
  constant and its doc comment, and the Markdown link check is left to the
  PR's GitHub checks.

## Step 3

- Measured once each on 2026-11-29 on Windows 11 (i7-13700), shared with
  other sessions, one run per figure, release build of `crates/cli` alone
  (incremental, 7 s), one thread, warm (the files had just been copied into
  the run folders under the session scratchpad):
  - Nine Pentax / Ricoh DNGs (K-1, K-1 Mark II x2, K-3 Mark III, K-3 Mark
    III Monochrome, K-70, KP, GR III, GR IIIx; no pixel shift file):
    `handpic-cli scan <dir> 1` 44.5 ms per file mean, 59.6 ms p95, thumbnails
    15.9 KB mean; `handpic-cli bench` preview decode 86.5 ms mean, 77.5 ms
    median, 113.8 ms p95.
  - Nine Sony ARWs (alpha 1 II, 6300, 6400 x2, 6400A, 7 IV, 7 V x3, previews
    1616x1080 or 1440x1080), copied from another session's scratchpad
    rather than downloaded: pass 1 11.2 ms mean, 16.7 ms p95, thumbnails
    18.2 KB mean; preview decode 7.2 ms mean, 6.5 ms median, 11.0 ms p95.
- Decision: no code. Pass 1 at 44.5 ms per file is half the 89.7 ms RAF
  figure the plan takes as the line, clearly inside it rather than near it,
  and the preview decode equals the RAF's 90.6 ms. The MakerNote's 720x480
  JPEG (`exiftool -PreviewImageSize` on all nine) could only have sped up the
  thumbnail; the page turn and pass 2 still need the full JPEG. Recorded in
  `docs/humans/performance.md` (and `.ja.md`), "Pentax and Ricoh DNG", and in
  the guide's Pentax / Ricoh section.
- Caveat: the ARW folder ran almost three times faster than on 2026-11-23
  (11.2 ms against 31.2 ms), so the host was quieter than for the RAF run;
  the DNG's 4.0x ARW ratio is above the RAF's 2.9x of that busier day. The
  decision follows the plan's absolute line, not the ratio.
- `handpic-cli bench` times the preview decode only, not the read, and also
  runs face detection on every file; its other rows were not recorded.

## Step 4

- The D5 live view sample (id 2218, 30 MB) writes `AFInfo2` `0101`, 84
  bytes, little-endian: byte 4 `AFDetectionMethod` 1, byte 6
  `FocusPointSchema` 0, `AFPointsUsed` and `PrimaryAFPoint` `(none)`, and at
  0x46 `c0 15 80 0e 05 0c 7b 09 4c 02 f4 01` = 5568, 3712, 3077, 2427, 588,
  500. `handpic-cli info` gives `focus: 5568 3712 3077 2427`, `exiftool`'s
  `AFImageWidth` / `AFImageHeight` / `AFAreaXPosition` / `AFAreaYPosition`.
  `CropHiSpeed` is `FX Uncropped` and `CropArea` 5568x3712, so the crop step
  leaves it.
- `0101` keeps two `ContrastDetectAFInFocus` bytes (0x1c and 0x52); on the D5
  sample the first is 0 and the second 1. Neither is read: the Z bodies'
  read takes the position without an in-focus check either.
- Only one D850 (1835) and one D500 (2518) NEF were downloaded; both give
  `focus: -`. The rest (D850 1836-1842, D500 2504-2516) were covered by the
  exiv2 dumps raw.pixls.us serves per file, already in the scratchpad: every
  one reads `ContrastDetectAF Off`, which is byte 4 = 0, the byte the code
  gates on, so they cannot get a point either.
- exiv2 reads every `AFInfo2` with the `0100` layout (`AFImageWidth` at
  0x10), so its dumps show zeros for the D5 live view sample's position;
  check the `0101` fields with `exiftool`, not those dumps.
- `0100` is read at 0x10 from ExifTool's table (Phil Harvey's notes, D90 /
  D5000) with the same `AFDetectionMethod` gate. No `0100` sample was
  checked: none of the scratchpad's Nikon dumps is a `0100` body, and finding
  a live view one would mean downloading blindly.
- The tests' `af_info2` helper now picks the base and the flag byte by
  version; the existing "no position" list held a `0101` with the flag 1,
  which now reads, so it became a phase-detect (flag 0) case.
- One incremental release build of `crates/cli` (7 s).

## Deferred issues (todo candidates)

- Samsung GX10 / GX20 DNGs: ExifTool reads a `SAMSUNG\0` `DNGPrivateData`
  with the same `Pentax::Main` table (`Exif.pm` 0xc634, `(PENTAX |SAMSUNG)\0`).
  Step 1 reads only `PENTAX \0` and `RICOH\0`, as planned; no Samsung sample
  was checked. Basis: Step 1 implementation, `Exif.pm` of ExifTool 13.59.
  Files: `crates/core/src/pentax.rs`.
- Nikon `AFInfo2` `0100`'s live view position (offsets 0x10 to 0x1a) is read
  from ExifTool's table without a sample: no `0100` contrast-detect NEF was
  checked against `exiftool`. A live view sample from a `0100` body (D750,
  D7200, D5600, D610 and the like) would confirm it. Basis: Step 4
  implementation. Files: `crates/core/src/nef.rs`,
  `docs/agents/raw-metadata-parsing.md`.
