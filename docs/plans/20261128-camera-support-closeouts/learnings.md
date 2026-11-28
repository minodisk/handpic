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

## Deferred issues (todo candidates)

- Samsung GX10 / GX20 DNGs: ExifTool reads a `SAMSUNG\0` `DNGPrivateData`
  with the same `Pentax::Main` table (`Exif.pm` 0xc634, `(PENTAX |SAMSUNG)\0`).
  Step 1 reads only `PENTAX \0` and `RICOH\0`, as planned; no Samsung sample
  was checked. Basis: Step 1 implementation, `Exif.pm` of ExifTool 13.59.
  Files: `crates/core/src/pentax.rs`.
