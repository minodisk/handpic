# Learnings

## Step 1

### Samples

- Searched on 2026-11-29. The search stopped at source 1 of the common
  rules, the host's sample library (`NEF/`, 478 files): one `exiftool -T`
  pass over it (`AFInfo2Version`, `AFDetectionMethod`, `ContrastDetectAF`,
  `FocusPointSchema`, the four `AFImage` / `AFArea` position fields,
  `ExifByteOrder`) found 17 `0100` contrast-detect files, already holding
  the D7000 and D300S raw.pixls.us files the plan meant to download. No
  new download, no other source read.
- Samples and terms (each from the library's `MANIFEST-*.tsv`):
  - raw.pixls.us, CC0: D5600 `DSC_0027.NEF`, `DSC_0028.NEF`; D7000
    `NIK_3874` to `NIK_3877` (the plan's ids 958-961); D300S
    `_DSC4612.NEF`; Coolpix A `_DSC0010.NEF`.
  - signatureedits.com free RAW photos (free for personal and commercial
    use per its license terms page): D750 `ASP4949` and the
    `alisalahphotographie` portrait; D3200 `DSC0026`; D5100 `DSC_0118`,
    `DSC_0178`; D610 `PHL_1433`.
  - Public issue attachments, local verification only (Trade-offs 1):
    D5600 `DSC_1718.NEF` and `broken.NEF` (darktable issue 18157); D5300
    `DSC_0003.NEF` (Exiv2 issue 621).
- Missing: nothing for this item. Every other `0100` file in the library
  (D3, D3S, D4, D4S, D300, D600, D610, D700, D7100, D7200, D750, D800,
  D810, D90, Df, D3000-D5600) is phase detect and gives no position.

### Result

- `handpic-cli info` (local release build of `crates/cli`) gave exactly
  `exiftool`'s `AFImageWidth` / `AFImageHeight` / `AFAreaXPosition` /
  `AFAreaYPosition` on all 17, little-endian (D5600, D750, D5300) and
  big-endian (D7000, D300S, Coolpix A, D3200, D5100, D610) alike.
- `focusbox` on the eight off-center or rotated ones (D7000 `NIK_3876`, D750
  `ASP4949`, D5100 `DSC_0118` and `DSC_0178`, D3200 `DSC0026`, D5600
  `DSC_1718`, `broken`, `DSC_0027`) put the box on the subject: the D7000's
  sharp post base, the D5100's head, the D3200's chin, the D750's groom,
  the D5600's lit tower and column (`DSC_0027`, a street scene with no
  single subject, frames the mid-distance road by the car). The portrait
  files (orientation 8) land correctly too.
- Byte-order note settled: `exiftool` reads 4928 / 4288 on the big-endian
  D7000 / D300S files, as `nef.rs` does (the note's byte order). The
  swapped 16403 / 49168 of the raw.pixls.us exiv2 dumps are exiv2 reading
  the field little-endian. No file under `crates/` changed, no
  `EXTRACTOR_VERSION` bump.
- `docs/agents/raw-metadata-parsing.md` now names the samples and values;
  the `todo.md` checkbox is removed.

## Step 2

### Samples

- Searched on 2026-11-29. The search stopped at source 1 of the common
  rules, the host's sample library (`DNG/`): its manifests already hold the
  two raw.pixls.us files the plan named and the issue attachment. No new
  download, no other source read.
- Samples and terms (each from the library's `MANIFEST-*.tsv`):
  - raw.pixls.us, CC0: GX10 `GX10__G107701.DNG` (`_G107701.DNG`, id 1165)
    and GX20 `GX20__G205027.DNG` (`_G205027.DNG`, id 1537).
  - Public issue attachment, local verification only (Trade-offs 1): GX20
    `SAMSUNG_GX20_SG204732.DNG` (Exiv2 issue 1524).
- Missing: nothing for this item.

### Result

- All three open in Handpic. Before the change, `handpic-cli info` (local
  release build of `crates/cli`) gave a preview and a full-size JPEG
  (SubIFD1, 3872x2592 on the GX10 and 4672x3104 on the GX20, 1.0 to
  1.3 MB) but `lens: -`. The 23 to 29 KB `PreviewImageLength` the plan
  feared is the note's own small JPEG, not the one Handpic takes.
- The note: `SAMSUNG\0`, then `MM`, the IFD at note offset 10, offsets
  relative to the note start, at file offset 0x316 on all three. ExifTool
  reads it through the same `MakerNotePentax5` entry as `PENTAX \0`
  (`Exif.pm` 0xc634, `Start => '$valuePtr + 10'`, `Base => '$start - 10'`),
  so `pentax.rs` takes it on the `PENTAX \0` path.
- After the change, `info` gives `exiftool -LensType` on all three:
  `Samsung/Schneider D-XENON 18-55mm F3.5-5.6` (`4 246`),
  `Samsung/Schneider D-XENON 18-55mm F3.5-5.6 II` (`7 223`), `Tamron AF
  17-50mm F2.8 XR Di-II LD (Model A16)` (`7 230`). `handpic-cli check` on a
  scratch copy of the three: `dng: 3 ok, 0 failed`.
- A synthetic-byte test covers a `SAMSUNG\0` note in both byte orders;
  `EXTRACTOR_VERSION` 17 -> 18; the guide's Pentax / Ricoh section names
  the third header; the `todo.md` checkbox is removed. No cameras-table row
  (Trade-offs 4: the bodies predate the policy's cutoff).
- The far-header gate (a `make` of PENTAX or RICOH errors into the
  whole-file retry when the header lies past the buffer) was left without
  `SAMSUNG`: that make also covers the Galaxy phone DNGs, which would then
  pay for a whole-file read, and the GX notes sit at 0x316.
- Tripped up: a `python3 -` with no heredoc waited on stdin and was moved
  to the background by the harness; use the Edit tool for edits holding
  `\0`.
