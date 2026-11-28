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

## Deferred issues (todo candidates)

- Samsung GX10 / GX20 DNGs: ExifTool reads a `SAMSUNG\0` `DNGPrivateData`
  with the same `Pentax::Main` table (`Exif.pm` 0xc634, `(PENTAX |SAMSUNG)\0`).
  Step 1 reads only `PENTAX \0` and `RICOH\0`, as planned; no Samsung sample
  was checked. Basis: Step 1 implementation, `Exif.pm` of ExifTool 13.59.
  Files: `crates/core/src/pentax.rs`.
