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
