# Parsing RAW metadata in `crates/core`

Read this before touching the TIFF / MakerNote parsing in
`crates/core/src/arw.rs`, which reads both ARW and DNG files, in either TIFF
byte order (IFD0, the SubIFDs, the ExifIFD, and the Sony, Leica and Sigma
MakerNotes), or in `crates/core/src/pentax.rs`, which reads the lens of a
Pentax, Samsung or Ricoh DNG (see
[Pentax / Ricoh](#pentax--ricoh-the-makernote-is-ifd0s-dngprivatedata-and-lensrec-names-the-lens-measured)), or in
`crates/core/src/nef.rs`, which reads Nikon NEF files (see [NEF](#nef)), or in
`crates/core/src/cr3.rs`, which reads Canon CR3 files (see [CR3](#cr3)), or in
`crates/core/src/raf.rs`, which reads Fujifilm RAF files (see [RAF](#raf)), or in
`crates/core/src/orf.rs`, which reads OM System / Olympus ORF files (see
[ORF](#orf)). It lists the
pitfalls this repository has already hit, each with the reason it happens.
`crates/core/src/reader.rs` only picks which bytes to read (and hands an HEVC
image to `crates/core/src/hevc.rs` to decode); no maker-specific parsing lives
there. For a new Sony MakerNote field, also read
[Sony MakerNote fields: verify each tag's type and model `Condition` in Sony.pm directly](#sony-makernote-fields-verify-each-tags-type-and-model-condition-in-sonypm-directly-hit).

No parser for a further RAW container is planned for now (user decision,
2026-11-26): the major formats are supported, and Pentax bodies can write
DNG, which `arw.rs` already reads. It is reconsidered on request.

The tags follow [`shared-crates.md`](./shared-crates.md): **Hit** broke something
here, **Measured** steered a design decision, **Inferred** comes from sources
or docs only.

## TIFF structure

### A single `SubIFDs` entry holds the IFD offset inline (Hit)

`SubIFDs` (0x014a) with `count == 1` carries the one SubIFD's offset in the
entry's value field; only with `count > 1` is the value an offset to an array
of IFD offsets. The `TAG_SUB_IFDS` branch of `parse` pushes the value itself
for `count == 1` and reads the array (range-checked) otherwise.

- Why: a LONG[1] fits in the entry's four value bytes, so TIFF stores it
  inline, like any value of four bytes or fewer.
- Testing: a synthetic-TIFF fixture with one SubIFD only exercises the inline
  path. Give it at least two SubIFDs (as `tiff_with_sub_ifds` in the tests
  does) to cover the array path.
- Source: [leica-dng-support learnings, Step 1](../plans/_archived/20260918-leica-dng-support/learnings.md#step-1).

### The shooting tags can sit in IFD0, with no ExifIFD (Measured)

TIFF/EP allows the Exif shooting tags in IFD0, and Android's `DngCreator`
writes them there with no ExifIFD (0x8769) at all: the HUAWEI ANE-LX1,
OnePlus A6003, Xiaomi M2010J19CG and Google Pixel 2 XL DNGs of raw.pixls.us
carry `ExposureTime` (0x829a) and `FNumber` (0x829d) as RATIONAL, `ISO`
(0x8827) as a SHORT count 1, `DateTimeOriginal` (0x9003) as ASCII 20 and
`FocalLength` (0x920a) as RATIONAL in IFD0. `exif` runs the same tag match
(`shooting`) over IFD0's entries first, then over the ExifIFD's, so an
ExifIFD value overrides IFD0's, and clears `estimated_f_number` after both
when an `FNumber` was found.

- The phones' exposure times are `n/1000000000` (2597000/1000000000 for
  exiftool's 1/385); the engine's `shutter` prints `1/<rounded>`.
- A DNG with an ExifIFD is unchanged in practice: on the listed DNG bodies'
  samples, the only shooting tag in IFD0 is the M10's and the M10-R's
  `DateTimeOriginal`, equal to their ExifIFD's.
- These four phones still fail with `no embedded preview` (their only image
  is the uncompressed raw); their error rows now carry the shooting
  settings.
- Tests: `reads_the_shooting_settings_out_of_ifd0_without_an_exif_ifd`,
  `an_exif_ifd_value_wins_over_ifd0s`.
- Source: the `docs/plans/20261128-camera-support-closeouts/` plan's Step 2.

### A count-1 `SHORT` entry's padding can be nonzero (Hit)

A `SHORT` with `count == 1` occupies the first two bytes of the entry's value
field (the low half of the decoded `u32` in a little-endian file; see the next
entry for big-endian); the other two bytes are padding, and some writers leave per-file
garbage there (SIGMA fp L DNGs do, on `Compression`, `PhotometricInterpretation`
and the like). `integer()` takes those two bytes through `inline_short` (it masks with
`& 0xFFFF` only for `II`; for `MM` it takes `value >> 16`).

- What broke: without the mask, `strip_jpeg` compared a padded `Compression`
  / `PhotometricInterpretation` against the JPEG / YCbCr values and rejected
  the strip JPEGs, so a SIGMA fp L DNG got the wrong full-size JPEG or no
  embedded JPEG at all.
- Rule: read any single `SHORT` / `LONG` through `integer()` rather than
  using the raw value field. The regression test
  `short_entries_ignore_the_padding_in_their_high_half` ORs garbage into the
  high half.
- Source: [tiff-short-padding learnings, Step 1](../plans/_archived/20260924-tiff-short-padding/learnings.md#step-1).

### `arw.rs` reads both byte orders, and `MM` inline values sit in the high bytes (Hit)

`arw::parse` opens the file through `sequence::Tiff::new(buf, 0, buf.len())`,
which accepts `II` and `MM` (magic 42), and reads every IFD entry, offset
value, `SubIFDs` array, RATIONAL, `SHORT[N]` and MakerNote IFD in the header's
order. The `Entry` value field is the four bytes decoded as a `u32` in that
order, so the values that ride inline need the order to pick their bytes:

- A count-1 `SHORT` is the first two bytes: `value & 0xFFFF` for `II`,
  `value >> 16` for `MM` (`inline_short`; orientation and `integer()` go
  through it).
- A count-1 `BYTE` is the first byte: the low byte for `II`, the top byte for
  `MM` (`inline_bytes(..)[0]`).
- An ASCII of four bytes or fewer is the value field's bytes in file order
  (`inline_bytes`), as is the Sigma `SHORT[2]` AF point.
- What broke: until this was in place, `parse` rejected anything but `II` with
  `not a little-endian TIFF/ARW`, so every big-endian DNG failed to open: the
  Pentax K-series and 645D, Samsung GX10 / GX20, Ricoh GR / GR II /
  GR DIGITAL 2 and 4 / GXR / GX200, Leica M (Typ 240) and M Monochrom
  (Typ 246), the iPhone 6s Plus through 17 Pro Max, the Canon EOS 350D DNG,
  the OpticFilm scanners and the Blackmagic Pocket Cinema Camera (52 `MM`
  files in the sample folder). Sony ARWs, Sigma and the newer Leica DNGs are
  `II`, so they read exactly as before.
- Testing: the `II` helpers (`tiff`, `ifd`, ...) stay little-endian; the `MM`
  tests use `crate::jpeg::tests::W(false)` or `ifd_be`, which writes nonzero
  padding after each inline `SHORT`.
- Source: [big-endian-dng learnings, Step 1](../plans/_archived/20261002-big-endian-dng/learnings.md#step-1).

### Older Sony ARW bodies carry no full-size JPEG, so `parse` falls back to the preview as `full` (Measured)

On the α9 II, α7R IV / IVA, α7C, α6400, α6600 and ZV-E10 the IFD chain holds
only IFD0 (the 1616x1080 preview, 1920x1080 on the ZV-E10, 1440x1080 on a 4:3
shot) and IFD1 (a 160x120 thumbnail); the SubIFD is the raw data. Recent
bodies add IFD2, the full-size JPEG. `arw::parse` picks the largest JPEG in
the chain and the SubIFDs, and when that one is smaller than the preview by
byte length (the thumbnail is a few KB against a 300-900 KB preview) it takes
the preview as `full` instead, so the 1:1 view (`zoom::read` in `crates/app`, through
`partial::decode_focus_crop`) crops the
preview, as on ORF. `Embedded` carries no pixel size, so the comparison is by
bytes. A preview-only file (no other JPEG) keeps `full` at `None`, and the DNG
strip branch is not affected.

- Rule: a Sony body without IFD2 is still listed in `docs/humans/cameras.md`;
  note there that its 1:1 view is the preview.
- Placement: keep the fallback inside the non-DNG `else` of the strip gate in
  `arw::parse`. Applied after the whole `let (preview, full)` expression, it
  also hits the DNG strip results, whose synthetic test lengths do not grow
  with the pixel size. That breaks `picks_dng_strip_jpegs_by_size_not_by_index`,
  `short_entries_ignore_the_padding_in_their_high_half` and
  `picks_dng_strip_jpegs_out_of_a_big_endian_sub_ifd_array`.
- Consumers: only `reader::read_full` (`Kind::Full`) and the CLI `info` /
  `bench` / `check` read `full`. `scan.rs` and `crates/engine/src/index.rs` do not,
  so this change needs no `EXTRACTOR_VERSION` bump.
- Source: [sony-arw-coverage learnings, Step 1](../plans/_archived/20260930-sony-arw-coverage/learnings.md#step-1-sony-arw-sample-verification),
  [sony-arw-preview-full learnings, Step 1](../plans/_archived/20261005-sony-arw-preview-full/learnings.md#step-1).

## MakerNotes

### The Sony MakerNote gate skips only a known non-Sony `Make` (Hit)

`maker_note_ifd` reads the MakerNote (0x927c) as a Sony IFD unless the note
lacks the `SONY` header **and** `Make` is present and does not start with
`SONY`. A missing `Make` still gets the Sony parse.

- Why: recent Sony bodies (Sony5) start the IFD right at the tag's offset
  with no header, so "parse only when the note starts with `SONY` or `Make`
  starts with `SONY`" broke the existing synthetic fixtures, whose
  headerless Sony5-style notes carry no `Make`. Reading another maker's note
  as a Sony IFD walks garbage, hence the gate.
- Testing: a synthetic non-Sony note must set `Make` (the tests use
  `Leica Camera AG`); without it the Sony parse reads the note's first bytes
  (`LE`) as an entry count and errors.
- A `Make` starting with `LEICA` (`is_leica`) is turned away before the gate
  looks at the note's bytes. The gate's `MakerNote out of range` check
  otherwise fails the bounded parse of an M (Typ 240) DNG, whose note lies
  tens of MB in, and sent every read of those files to the whole-file retry
  (see the next section but one).
- Source: [leica-dng-support learnings, Steps 1 and 3](../plans/_archived/20260918-leica-dng-support/learnings.md#step-1).

### Leica: `LEICA\0` header, an IFD at offset 8, `FocusDistance` in millimeters (Hit)

A Leica MakerNote is `LEICA\0` plus two bytes, then a plain IFD at note
offset 8 (`LEICA_HEADER_LEN`) in the container's byte order: the M10 / Q2
note (exiftool's `MakerNoteLeica9`) is `LEICA\0 02 00` and a little-endian
IFD in a little-endian DNG, while the M (Typ 240) / M Monochrom (Typ 246) note
(`MakerNoteLeica6` / `7`) is `LEICA\0 02 ff` and a big-endian IFD in a
big-endian DNG (`4c45 4943 4100 02ff 001f 0300 0007 ...` at the note start),
so `leica_note` reads it in the container's order, with no per-note
byte-order sniff. `leica_note` reads `FocusDistance`, tag 0x0304, a LONG
count 1 (value inline), taken as millimeters, and, from a `02 00` note only
(`LEICA_NOTE_VERSION_9`), `FNumber`, tag 0x035a (`TAG_LEICA_F_NUMBER`).

- The aperture comes from the ExifIFD first: `ApertureValue` (0x9202, APEX,
  RATIONAL) converts as `2^(AV/2)` into `estimated_f_number`, which `exif`
  clears when `FNumber` is present, so it is only used when `FNumber` is
  absent.
- The note's `FNumber` is the fallback when the ExifIFD has neither
  `FNumber` nor `ApertureValue`, the M10's case (its M10-R sample writes
  `ApertureValue` 5.6, the M10 sample neither). It is an SLONG count 1,
  inline, in thousandths (5600 on the M10, f/5.6, exiftool's Leica
  `FNumber`), stored as `estimated_f_number` (`f/5.6 (est.)`): an M body has
  no aperture coupling, so the value is the camera's guess. `arw::integer`
  takes only SHORT and LONG, so the SLONG is read on its own; a value of 0
  or less is ignored. The M11-P samples carry 1.0 there on M-mount lenses,
  which is why the note's value never overrides an Exif tag; a `02 00` body
  with neither Exif tag and a 1.0 in the note would show `f/1 (est.)` (none
  is known). Another note version (the M (Typ 240)'s `02 ff`, whose note has
  no 0x035a) gives no aperture, and `FarNote::take` reads none. Tests:
  `reads_the_m10_aperture_out_of_a_version_9_leica_note`,
  `the_leica_note_aperture_loses_to_the_aperture_value`,
  `another_leica_note_version_has_no_aperture`.
- Testing: a "non-Sony note is skipped" fixture needs a valid empty Leica IFD
  (`leica_note(&[])`). A `0xffff` entry count after the header, which the
  Sony-only parser used to ignore, is an out-of-range IFD error once the
  Leica parse reads it.
- Source: [leica-dng-support learnings, Step 3](../plans/_archived/20260918-leica-dng-support/learnings.md#step-3)
  (the exiftool comparison over the samples), and the
  `docs/plans/20261128-camera-support-closeouts/` plan's Step 2 (the M10's
  note `FNumber`).

### Leica M (Typ 240) / M Monochrom (Typ 246): the preview is in the MakerNote, past the prefix (Measured)

The four samples' strips hold only a 160x120 JPEG (IFD0, `Compression=7`);
the SubIFD is the raw data. Their MakerNote's tag 0x0300 (`PreviewImage`,
`TAG_LEICA_PREVIEW_IMAGE`) is a 1472x976 JPEG: UNDEFINED, the count its
length (275 to 515 KB, padded past the JPEG's EOI to a sector), the value its
**file** offset (the note at `0x159a000`, the JPEG at `0x159b000` in
MP006646). exiftool warns "Possibly incorrect maker notes offsets (fix by
-102?)", which does not apply to this tag. The JPEG is stored unrotated, like
the strip, with no Exif orientation of its own, so `Arw.orientation`
(IFD0's, 8 on MP006646) turns it. The note itself sits 21 to 48 MB into the
file, so the bounded prefix never holds it.

- Rule: `parse_noted` takes the note's JPEG as both `preview` and `full`
  only in the DNG strip branch when no strip reaches `PREVIEW_MIN_WIDTH`, and
  only when it is longer in bytes than the largest strip
  (`take_note_preview`): the note gives no pixel size, so the comparison is
  by bytes, as in the older Sony fallback above. A Leica DNG with a strip of
  at least 1600 px (M10, M11, Q, SL, CL, X) keeps its strips.
- Ranged read: when the note runs past the buffer, or its `PreviewImage` JPEG
  does (the fallback applies), `parse_noted` hands back a
  `FarNote` (offset, length, byte order, whether the fallback applies)
  instead of failing or taking it unchecked (a JPEG within the buffer is taken
  at once); `reader::parse_raw` reads the note's first
  `NOTE_HEAD_LIMIT` (4 KiB) bytes by range and `FarNote::take` finishes the
  parse from them: `FocusDistance` always (the whole-file read used to give
  it), the `PreviewImage` under the rule above unless it runs past the end
  of the file. The JPEG is then range-read like any other `Embedded`. A note
  that cannot be read leaves the strips.
- Before this, `maker_note_ifd`'s range check failed the bounded parse of
  these files, so every read of them was a whole-file read (23 to 48 MB),
  and still showed only the 160x120 JPEG. Now no read of them is.
- Index: `EXTRACTOR_VERSION` was not bumped, so rows indexed before keep
  their 160x120 thumbnails and pass-2 values until the file changes or
  `Clear Cache`.
- Source: [close-measured-todos learnings, Step 3](../plans/_archived/20261123-close-measured-todos/learnings.md#step-3).

### Sony `FocusFrameSize` is `UNDEFINED[6]` on real files (Hit)

ExifTool documents `FocusFrameSize` (0x2037) as `int16u[3]` (width, height,
validity), but real α7 V files store it as `UNDEFINED[6]`; exiftool only
reinterprets the bytes. The `focus_frame` match in `exif` remaps
`(TYPE_UNDEFINED, 6)` to `(TYPE_SHORT, 3)` before `shorts::<3>` and still
accepts a genuine `SHORT[3]`. A zero validity SHORT gives `None`.

- What broke: a reader accepting only `SHORT[3]` returned `None` on a real
  file, so the eye-AF frame was never used.
- Rule: check a tag's type on a real file, not only in ExifTool's table; the
  table can describe the decoded value rather than the stored type.
- Source: [sony-eye-af-window learnings, Step 1](../plans/_archived/20260922-sony-eye-af-window/learnings.md#step-1).

### Sony `FocusLocation` frame: crop and reduced RAW sizes need no per-body handling (Measured)

`FocusLocation` is in the frame of the file's own image, not always the sensor
frame. In crop modes (α7 IV APS-C, α7R V S35) it is already in the crop frame
and matches the full JPEG (4608x3072, 6240x4160). For reduced RAW sizes the
bodies differ. The α7 IV M / S keep 7008x4672 while the full JPEG is smaller.
The α7R V, α9 III and α7CR M / S write the reduced size. The aspect ratio
always matches the preview, and the consumers scale by `sensor_w` /
`sensor_h` against the JPEG, so both work: no parser change and no
`EXTRACTOR_VERSION` bump.

- Manual focus: `FocusMode` 0 with the point at the exact center and
  `FocusFrameSize` validity 0 is dropped by `trusted_focus`. The α9 III
  samples are all MF, so they prove nothing about its AF mapping. The α7CR
  is confirmed on one AF-C sample (`DSC06479.ARW`, from darktable issue
  17817, M size, Orientation 8): `FocusLocation` 4752x3168 at (3007, 1584)
  and `FocusFrameSize` 728x548 put the frame on the in-focus fruit; it
  records `AFTracking` 0.
- Sample limits: the raw.pixls.us Sony samples hold no `AFTracking` 1 (face
  tracking), but the local sample set has `AFTracking` 1 with a valid
  `FocusFrameSize` on the α7 IV, α7R V, α7S III, α6700 and ZV-E1, the frame
  on a face or eye except in two α6700 samples (an empty background, bread on
  a market stall). No face-tracking (`AFTracking` 1) sample holds a portrait
  frame; a portrait frame without face tracking is confirmed on the α7CR
  only. An `AFTracking` of 2 is lock-on AF, not face tracking.
- Source: [sony-arw-coverage learnings, Step 1](../plans/_archived/20260930-sony-arw-coverage/learnings.md#step-1-sony-arw-sample-verification).

### Sigma: inline values first, and `Make` differs by body (Hit)

`sigma_af_point` reads the Sigma BF's AF point, tag 0x0147, a `SHORT[2]`
that fits in the entry and so is read from the value field
(`value.to_le_bytes()`), never from `buf`.

- An entry whose value fits in the entry is inline, not an offset: with
  `count <= 4` the MakerNote tag's value field holds the note bytes
  themselves, so reading it as an offset lands anywhere (the test uses
  `0xffff_fff0`, past the buffer). And a note of `count <= header_len` has no
  room for an IFD after its header. So the size check comes before the
  offset / range check: `count <= SIGMA_HEADER_LEN` returns `None` first, and
  only a longer note whose range runs past the buffer bails. This is the
  same order `leica_note` uses with `LEICA_HEADER_LEN`. Test:
  `a_sigma_bf_maker_note_with_an_inline_value_is_none`.
- The same vendor writes `Make` differently by body: the BF writes `Sigma` /
  `Sigma BF`, the fp L `SIGMA` / `SIGMA fp L`. So the gate is a
  case-insensitive `SIGMA` prefix on `Make` plus an exact `Model` of
  `Sigma BF` (`SIGMA_BF_MODEL`).
- The point is on a 1000x667 grid (`SIGMA_BF_AF_GRID_W` / `_H`) in
  unrotated sensor coordinates, turned with the image like Sony's
  (Measured). On fotopolis.pl's `BF-RAW.zip` (firmware 1.00), `x/1000`,
  `y/667` lands on the focused eye of `BF_00005`, `BF_00008` and
  `BF_00041` and on the lamp of `BF_00100`, where `y/1000` lands beside
  them; on the portrait frames (`Orientation` 8: `BF_00005`, `00008`,
  `00023`, `00089`, `00100`) `x` reaches 776, past a 667-wide display
  frame, and the turned point lands on the subject. Manual focus is never
  checked: all 39 DNGs of that zip, the only public BF samples found on
  2026-11-29, write `FocusSetting` `AF`, so the point is read whatever
  `FocusSetting` holds.
- Source: [sigma-bf-af-point learnings, Step 1](../plans/_archived/20260924-sigma-bf-af-point/learnings.md#step-1)
  (the exiftool comparison and the grid check), and the
  `camera-sample-closeouts` plan's Step 6 learnings (the portrait and scale
  checks).

### Pentax / Ricoh: the MakerNote is IFD0's `DNGPrivateData`, and `LensRec` names the lens (Measured)

The Pentax and Ricoh GR DNGs write no Exif `LensModel` and no Exif IFD
MakerNote (0x927c). Their Pentax MakerNote is IFD0 tag 0xc634
(`DNGPrivateData`, BYTE, the count its length: 121 to 195 KB on the samples,
starting 0x302 to 0x3be into the file, so inside `HEAD_LIMIT`). Two headers,
each followed by the note's own byte order (`II` / `MM`, read from the
header, not the container's):

- `PENTAX \0` + order, the IFD at note offset 10 (ExifTool's
  `MakerNotePentax5`): K-1, K-1 Mark II, K-3 Mark III (and Monochrome),
  K-70, KP.
- `SAMSUNG\0` + order, laid out as `PENTAX \0` (the same `MakerNotePentax5`
  entry, `(PENTAX |SAMSUNG)\0` in `Exif.pm` 0xc634, the IFD at note offset
  10): Samsung GX10, GX20 (`MM`, the note at 0x316 on the samples).
- `RICOH\0` + order, the IFD at note offset 8 (`MakerNoteRicohPentax`):
  GR III, GR IIIx.

Offsets inside the note are relative to the note start (`Base => '$start -
10'` / `- 8` in `Exif.pm` and `MakerNotes.pm`), so `pentax::lens_name` walks
it with `Tiff::with_order(buf, note, note_end, ..)`. It reads only tag 0x003f
`LensRec` (BYTE, count 4, inline on every sample; count 2 to 4 accepted, as
older bodies write fewer), whose bytes 0 and 1 are the series and the model of
`Pentax.pm`'s `LensType`, looked up in `LENS_TYPES`, the whole
`%pentaxLensTypes` of `Pentax.pm` 3.63 (ExifTool 13.59) without its decimal
alternates (`3 23.1` and the like, other lenses sharing an id that ExifTool
tells apart only in its Composite `LensID`) and without its `OTHER`
fallbacks (series 4 read as 7, 7 as 8, 11 as 13). An id not in it gives no
lens. ExifTool's class names (`K or M Lens`, `A Series Lens`) are shown as it
shows them.

- The note fills `Shot.lens_model` only when the Exif IFD gave none.
- Range vs contents: a note whose header or IFD runs past the buffer while
  its declared range does too is an error (the reader's whole-file retry);
  a note wholly in the buffer that does not read gives no lens. The gate is
  the header bytes (another maker's `DNGPrivateData`, Adobe's `Adobe\0`, is
  skipped silently), and a count of 4 or less (Sony's `SR2Private` offset)
  is inline, never an offset. When the header itself lies past the buffer it
  is out of sight, so `Make` decides: only a `PENTAX` / `RICOH` make errors
  into the whole-file retry (all nine samples write `RICOH IMAGING COMPANY,
  LTD.`); any other maker's far private data gives no lens and keeps its
  bounded parse, instead of costing every read a whole-file read. A
  `SAMSUNG` make is left out of that gate on purpose, so a Galaxy phone DNG
  never pays for a whole-file read; the GX10 / GX20 notes start well inside
  `HEAD_LIMIT`.
- Checked against `exiftool -LensType` on the nine raw.pixls.us samples
  (K-1, K-1 Mark II x2, K-3 Mark III, K-3 Mark III Monochrome, K-70, KP,
  GR III, GR IIIx): every one matches. So do the Samsung GX10 `_G107701.DNG`
  and GX20 `_G205027.DNG` (raw.pixls.us, CC0; `LensType` `4 246` and
  `7 223`) and the GX20 `SG204732.DNG` of Exiv2 issue 1524 (`7 230`). Their
  full-size JPEG (3872x2592 and 4672x3104, SubIFD1) is the preview; the
  note's own JPEG is 23 to 29 KB.
- The note's own JPEG (0x0002 `PreviewImageSize`, 0x0003
  `PreviewImageLength`, 0x0004 `PreviewImageStart`, note-relative) is
  720x480 on all nine samples, under the 1600 px preview width (`PREVIEW_MIN_WIDTH`), so it could
  only make the thumbnail. It is not read: the thumbnail, the preview and
  the 1:1 view all come from the full-size JPEG, as on a RAF. Measured once
  on 2026-11-29 on a shared Windows host, pass 1 cost 44.5 ms per file on
  the nine samples (11.2 ms on nine ARWs), half the 89.7 ms per file
  accepted for RAF, and the preview decode 86.5 ms, the RAF's
  (`docs/humans/performance.md`, "Pentax and Ricoh DNG"). Revisit it only if
  pass 1 on these bodies goes clearly past the RAF figure; then fill a
  thumbnail tier from the note, adding the note's start to
  `PreviewImageStart` for a file offset.
- Source: camera-support-closeouts, Steps 1 and 3 (`docs/plans/20261128-camera-support-closeouts/`, under `_archived/` once it completes); the Samsung header, camera-sample-closeouts Step 2 (`docs/plans/20261129-camera-sample-closeouts/`).

### Sony MakerNote fields: verify each tag's type and model `Condition` in Sony.pm directly (Hit)

Don't infer a new Sony MakerNote tag's type or model gate from a
similarly-numbered or similarly-named tag; check ExifTool's `Sony.pm` for
that exact tag.

- Types vary per-tag even among neighbors: `AFAreaModeSetting` (0x201c) is
  BYTE, count 1, while 0x201a is a LONG. `RAWFileType` (0x2029),
  `MeteringMode2` (0x202c), `ExposureMode` (0xb041), `ReleaseMode` (0xb049),
  `SequenceNumber` (0xb04a) are SHORT; `DynamicRangeOptimizer` (0xb025) and
  `ImageStabilization` (0xb026) are LONG; `CreativeStyle` (0xb020) is ASCII,
  count 16, out of line.
- `ReleaseMode`, `SequenceNumber` and `ExposureMode` use 65535 as
  ExifTool's `RawConv` sentinel for "no value"; match it by having no
  formatting arm for that value, not by special-casing it.
- Unlike `FocusMode` / `AFTracking`, none of `AFAreaModeSetting`,
  `RAWFileType`, `MeteringMode2`, `ExposureMode`, `ReleaseMode`,
  `SequenceNumber`, `DynamicRangeOptimizer`, `ImageStabilization` or
  `CreativeStyle` carries a model `Condition` in Sony.pm, so no model gate
  is needed when formatting them — but check Sony.pm per-tag rather than
  assuming this applies to the next field you add.
- The formatting of these fields for display is
  `crates/engine/src/exif.rs`'s; the parsing itself (the Sony gate, the
  stored type of `FocusFrameSize`) is in the sections above.

Source: `docs/plans/_archived/20260925-sony-af-meta/learnings.md`, Steps 1
and 3.

## NEF

`crates/core/src/nef.rs` parses a Nikon NEF over `sequence::Tiff`, the
byte-order-aware walker, and reads IFD0 and the Exif IFD through the shared
crate-private `crates/core/src/exif.rs` (also used by `jpeg.rs`); unlike
`arw.rs`, it keeps its own Exif fields lenient (an unreadable one is `None`)
but errors on any IFD or SubIFD that runs past the buffer, so a short prefix
triggers the reader's whole-file retry instead of a file with no JPEGs. The
same range-vs-contents split applies to the MakerNote (0x927c) that
`af_point` reads: a declared range running past the buffer is an error too
(so a truncated prefix retries with the whole file instead of caching a
missing AF point), while a note fully inside the buffer whose contents are
malformed (a bad inner TIFF header, an unreadable IFD entry, ...) is lenient
and yields `None`.

### The preview is a SubIFD JPEG, not IFD0's or the MakerNote's (Measured)

The embedded JPEGs are the SubIFDs (0x014a) with `Compression = 6` and
`JPEGInterchangeFormat` / `JPEGInterchangeFormatLength` (0x0201 / 0x0202).
`parse` takes the first as `full` (the JpgFromRaw) and, when there are more,
the last as `preview`; with one, it is both.

- Measured on raw.pixls.us NEFs of 24 bodies (Z 9 back to D70): the first
  JPEG SubIFD is always the full-size JPEG, and every body since about the
  D800 / Df adds a later one of 1620x1080 (1632x1080 on the D800). The
  MakerNote `PreviewIFD` (0x0011) JPEG is only 640x424 (570x375 on older
  bodies), below `PREVIEW_MIN_WIDTH`, so it is not read at all.
- IFD0 of the Z 9, Z 8 and Z f carries its own 0x0201 / 0x0202: a 160x120
  thumbnail. Taking IFD0's JPEG as the preview, as `arw.rs` does for ARW,
  would show a thumbnail; only SubIFDs are searched.
- Size or byte count cannot tell the two JPEGs apart: the JPEG SubIFDs carry
  no `ImageWidth`, and a Z 6 sample's full JPEG (3024x2016) is smaller in
  bytes than its 1620x1080 preview. Hence the order rule.
- The Z bodies are little-endian; older ones (D90, D3, D7000, Df, D800) are
  big-endian.
- Every Nikon MakerNote offset is relative to the TIFF header at note offset
  10 (after `Nikon\0`, two version bytes and two more). `af_point` builds a
  second `Tiff::new(buf, note + 10, note_end)` for it; only `AFInfo2` and,
  for a crop mode, `CropHiSpeed` and `CropArea` are read (see below).

### `AFInfo2`: the offsets depend on the version, top-left origin (Measured)

`nef::af_point` reads MakerNote tag 0x00b7 `AFInfo2` (UNDEFINED, in the
note's own byte order) into `Shot.focus` and, when the area size is nonzero,
`Shot.focus_frame`. The fields are `int16u`: `AFImageWidth`, `AFImageHeight`,
`AFAreaXPosition`, `AFAreaYPosition`, `AFAreaWidth`, `AFAreaHeight`, starting
at byte 0x2a for versions `0300` / `0301`, at 0x3e for `0400` / `0401` /
`0402`, at 0x46 for the DSLRs' `0101` and at 0x10 for their `0100`
(ExifTool's `Nikon.pm` `AFInfo2V0300` / `AFInfo2V0400` / `AFInfo2V0101` /
`AFInfo2V0100`).

- The plan first assumed bytes 16-26 for the Z bodies; that is the
  `AFInfo2V0100` layout. Read the version's own table.
- On `03xx` / `04xx` the position is valid only when byte 7,
  `AFCoordinatesAvailable`, is 1. The raw.pixls.us Z 8 sample (`Z_8.NEF`), in
  auto-area AF that never locked, writes 0 and zeros, which gives `None`, as does a zero position or
  a zero `AFImage` size.
- On `0100` / `0101` byte 7 is not that flag. The position is valid only
  when byte 4, `AFDetectionMethod`, is 1 (contrast detect, the live view
  AF); the same zero checks and the crop handling below apply.
- Phase detect (`AFDetectionMethod` 0, the viewfinder AF) writes no
  position: byte 6 `FocusPointSchema` names the grid (1 51-point, 2
  11-point, 7 153-point; 3 39-point on `0100`), byte 8 `AFPointsUsed` is a
  bitmask over it (7, 2, 20 and 5 bytes; bit `j` of byte `i` is point
  `i * 8 + j + 1` in ExifTool's `%afPoints51` / `%afPoints153` /
  `%afPoints39` order) and 0x44 `PrimaryAFPoint` is the selected point,
  written even when focus failed (`D850_20220808_0020.NEF` has a primary
  point and no point used), so it is never read. ExifTool holds no pixel
  position for a grid point, and the same 153-point module covers different
  parts of an FX (D850) and a DX (D500) frame, so `crates/core/src/nikonaf.rs`
  holds a per-body map of point name to center, width and height in the
  body's full-size image (8256x5504 D850, 5568x3712 D500 and D7500,
  6000x4000 D5600), taken from the Lightroom plugin Focus Points
  (`musselwhizzle/Focus-Points`, Apache-2.0, `crates/core/LICENSE-focuspoints`;
  the D5600 uses its D5500 map, as the plugin does). `af_point` gives, on
  the D850, D500 (153-point), D7500 (51-point) and D5600 (39-point) when the
  IFD0 `Model` and the schema match, the box covering every point
  `AFPointsUsed` names: its center as the point and its size as the frame,
  in the map's frame, then the crop handling below. No point used, an index
  past the schema's last or a name the map does not hold (the 153-point
  maps hold only the 55 selectable points) gives `None`, as does every other
  body (the D5, which has no row in the cameras docs, and the 11-point D3400
  / D3500, which have no map). The D850's JpgFromRaw is 6192x4128, the
  map's frame scaled by 3/4; the consumers' scaling handles it.
- The maps were confirmed with `focusbox` on off-center AF-C samples, read
  on 2026-11-29 with `exiftool` 13.59 (0x0008 `AFPointsUsed`; a `0101` file
  in group or auto area also has a second `AFPointsUsed` at 0x001c, the
  points selected before focusing, which is not read): the D850 C11 on the
  groom (photographyblog `nikon_d850_02`, `_04`, `_05`, group area,
  portrait) and E12 on the bride's face (`_03`), and auto area's ten points
  around the fire ball swinger (discuss.pixls.us `_CTW6597`); the D500 A11
  on a heron's eye (Exiv2 issue 2193, `N5X0015`); the D7500 C7 on a football
  player's face mask (discuss.pixls.us topic 20322, portrait, single area),
  B6 on a gecko (Exiv2 issue 880) and auto area's points around a flamenco
  dancer (discuss.pixls.us `DSC_0603`); the D5600 D3 on a lit pegasus
  (darktable issue 18157, `working.NEF`, portrait) and auto area's points
  around a motocross rider (signatureedits.com `RAW_0833`). One D7500
  3D-tracking frame (`_DSC2182`) puts E4 on the spray beside the rider's
  shin, a point width off the subject: tracking, not the map, which the
  single-area C7 frame confirms. No DX crop of a D850 sample was found, so
  that path rests on the Z bodies' crop handling.
- `0101` was measured: every D850 (raw.pixls.us ids 1835-1842) and D500
  (2504-2518) sample is manual focus, phase detect, `AFPointsUsed` `(none)`,
  `PrimaryAFPoint` E9 or G11, and gives `None`; the D5 live view sample
  (2218, AF-S, `FocusPointSchema` 0) gives `5568x3712` at (3077, 2427) with a
  588x500 area, `exiftool`'s `AFImageWidth` / `Height` and `AFAreaXPosition`
  / `YPosition`, with `CropHiSpeed` uncropped. The other `0101` samples (D5
  1636, D7500 1531-1534, D3400, D3500) are phase detect on the center point;
  the D7500's give C6 at the center of its map.
- `0100` was measured on 17 live view samples (`AFDetectionMethod` 1,
  `FocusPointSchema` 0) from public sources, both byte orders: `info`
  gives `exiftool`'s `AFImageWidth` / `Height` and `AFAreaXPosition` /
  `YPosition` on every one, and `focusbox` puts the off-center points on the
  subject. Little-endian: the D5600 (raw.pixls.us `DSC_0027.NEF` /
  `DSC_0028.NEF`, 6000x4000 at (3368, 2000); darktable issue 18157's
  `DSC_1718.NEF` at (3056, 2408) and `broken.NEF` at (3000, 1584)), the D750
  (signatureedits.com, 6016x4016 at (2784, 2392), and a portrait at
  (3008, 2008)) and the D5300 (Exiv2 issue 621, 6000x4000 at (3000, 2000)).
  Big-endian: the D7000 (raw.pixls.us `NIK_3874` to `NIK_3877`, 4928x3264
  at (2816, 2336)), the D300S (raw.pixls.us `_DSC4612.NEF`, 4288x2848 at
  (2144, 1424)), the Coolpix A (raw.pixls.us `_DSC0010.NEF`, 4928x3264 at
  (2464, 1632)), the D3200 (signatureedits.com, portrait, 6016x4000 at
  (3080, 1941)), the D5100 (two signatureedits.com portraits, 4928x3264 at
  (3547, 1521) and (3406, 2136)) and the D610 (signatureedits.com,
  6016x4016 at (3008, 2008)). The raw.pixls.us exiv2 dumps of the
  big-endian bodies show `AFImageWidth` with its two bytes swapped (16403
  for 4928, 49168 for 4288): exiv2 reads the field little-endian, while
  `exiftool` and `nef.rs` read it in the note's byte order, so trust
  `exiftool` for these fields too.
- Check a `0101` file's position fields with `exiftool`, not with the exiv2
  dumps raw.pixls.us serves per file: exiv2 reads every `AFInfo2` with the
  `0100` layout (`AFImageWidth` at 0x10), so for a `0101` live view file such
  as the D5 sample it shows zeros where `exiftool` shows the position. The
  same dumps do show `ContrastDetectAF` (byte 4), so they are enough to rule
  a live view position out: every D850 / D500 dump reads `Off`.
- The position is the AF area's center in the unrotated image, origin at the
  top left, Y down, in the `AFImage` frame, which is the full image size
  (8256x5504 on the Z 9, 5568x3712 on the Z 30). Uncropped, it maps directly
  to `FocusLocation { sensor_w: AFImageWidth, sensor_h: AFImageHeight, x, y }`,
  and the consumers' scaling handles a reduced-size JpgFromRaw (the Z 6:
  6048x4024 frame, 3024x2016 JPEG, `CropHiSpeed` `11 6064 4040 6064 4040 0 0`).
- A crop mode (DX on an FX body, 1:1, 16:9) keeps the `AFImage` frame at the
  uncropped size while the JPEGs hold only the crop. `af_point` takes the
  crop from two more MakerNote tags: `CropHiSpeed` (0x001b, `int16u[7]`:
  mode, original width / height, cropped width / height, x, y) declares a
  crop when the cropped size is no larger on either side and smaller on one,
  and `CropArea` (0x0045, `int16u[4]`: left, top, width, height) gives its
  size, which equals the full JPEG's on every sample. When the crop is
  nonzero and smaller than the `AFImage` frame, the point is moved by the
  centered offset `((AFImageWidth - width) / 2, (AFImageHeight - height) / 2)`
  and the frame becomes `width` x `height`; the AF area size is not scaled,
  and a point outside the crop gives `None`. Any missing or unreadable crop
  tag leaves today's answer. The size of the JPEG is not the trigger: the
  uncropped Z 6 above holds a JPEG smaller than its frame.
- The offset form is backed by metadata: on every crop sample,
  `CropHiSpeed`'s origin plus the crop's `CropArea` left / top, minus the
  uncropped frame's `CropArea` left / top, equals `(AFImage - CropArea) / 2`
  ((1032, 688) Z6III DX, (1008, 0) Z6III 1:1, (0, 316) Z6III 16:9, (928, 0)
  Z50II 1:1, (0, 292) Z50II 16:9): the crop is the sensor's center,
  unscaled (on the Z 8 too: (1432, 956) DX, (1376, 0) 1:1). The table's
  samples all put the AF point at the center, where the centered offset and
  proportional scaling agree; one off-center crop sample decides for the
  offset and a Z 8 DX frame is consistent with it (see the list after the
  table). Measured on raw.pixls.us samples:

  | Body, mode | `AFImage` frame | `CropArea` w x h | AF position | Mapped |
  |---|---|---|---|---|
  | Z6III FX | 6048x4032 | 6048x4032 | (3023, 2016) | unchanged |
  | Z6III DX | 6048x4032 | 3984x2656 | (3023, 2016) | (1991, 1328) |
  | Z6III 1:1 | 6048x4032 | 4032x4032 | (3023, 2016) | (2015, 2016) |
  | Z6III 16:9 | 6048x4032 | 6048x3400 | (3023, 2016) | (3023, 1700) |
  | Z50II uncropped | 5568x3712 | 5568x3712 | (2789, 1868) | unchanged |
  | Z50II 1:1 | 5568x3712 | 3712x3712 | (2792, 1868) | (1864, 1868) |
  | Z50II 16:9 | 5568x3712 | 5568x3128 | (2789, 1865) | (2789, 1573) |
  | Z5II (1:1, DX, FX) | none | 4032x4032 / 3984x2656 / 6048x4032 | none | none |
- The centered offset is decided off-center by one sample: the position
  stays in the uncropped frame. On a Z 7II 1:1 frame (photographyblog's
  `nikon_z7_ii_32.jpg`, the camera JPEG of the crop, 5504x5504, Single
  point at (5428, 416) in 8256x5504; its NEF is not offered), the offset's
  (4052, 416) frames the crows on the treetop, while proportional scaling's
  (3619, 416) is empty sky. A Z 8 DX frame supports the offset but does not
  decide it alone: on it (darktable issue 18092's
  `DSC_1558.nef`, auto area at (3570, 1919)), `focusbox`'s (2138, 963) in
  5392x3592 lies on a sharp camellia beside the bird; proportional
  scaling's (2332, 1252) would straddle a leaf and the bird's back. The Z 8
  1:1 frame (darktable issue 17587's `DSC_4483.NEF`, (3869, 3043), a flat
  painting) agrees with both. The note's own `FocusPositionHorizontal` /
  `Vertical` grid indices (13, 6 on the DX frame) also follow the uncropped
  frame's grid.
- Checked on raw.pixls.us samples by drawing the point on the preview:
  off-center landscapes (the Z fc flower, the Z 6 eye at y 1160 of 4024, the
  Z 7II, the Z 9) and a portrait frame (Z 30, Orientation 8: the point lands
  on the subject after rotation). The Z 8 was checked the same way on FX
  frames from darktable issue 20841 (`DSC_0052`, a bird in flight at
  (3869, 1879); `DSC_0106`, the bridge behind a blurred parasol at
  (4646, 3625); 8256x5504, `info` equal to `exiftool`). Versions seen:
  `0300` Z 6, Z 50; `0301` Z 5, Z 6II, Z 7II, Z fc, Z 30; `0400` Z 8, Z 9;
  `0401` Z f, Z6III; `0402` Z50II, Z5II. All little-endian.

## CR3

`crates/core/src/cr3.rs` walks a Canon CR3's ISOBMFF boxes (big-endian sizes,
a 64-bit `largesize` after the type when the 32-bit size is 1) up to `mdat`,
and reads the two Exif TIFFs through `crates/core/src/exif.rs`: `CMT1`
(IFD0: `Make`, `Model`, `Orientation`) with `read_ifd0` and `CMT2` (whose
IFD0 *is* the Exif IFD) with `read_exif_ifd`, each over
`Tiff::new(buf, payload, box_end)`. Like `nef.rs`, it keeps the Exif fields
lenient but errors on any box that runs past the buffer or its parent.

### Where the JPEGs are (Measured)

- `preview`: the `PRVW` box inside the top-level `uuid`
  `eaf42b5e-1c98-4b88-b9fb-b7dc406e4d16`, after the 16 uuid bytes and 8
  more. Its payload is a 16-byte header (the data length is the big-endian
  u32 at 12) and then a 1620x1080 JPEG. Fallback: `THMB` in the Canon `uuid`
  (`85c0b687-820f-11e0-8111-f4ce462b6a48`, inside `moov`), 160x120, length
  at 8, data at 16; then `full`.
- `full`: the `trak` whose `stsd` sample entry (`CRAW`) carries a `JPEG`
  sub-box; the raw tracks carry `CMP1`. The sub-boxes start 82 bytes into the
  sample entry's payload. The size is `stsz`'s `sample_size` (or its first
  entry when that is 0) and the offset the first `co64` (or `stco`) entry.
  It is the full-resolution JPEG on every sample (8192x5464 on the R5).
- The Canon `CTBO` box lists the top-level offsets (index 2 is the preview
  `uuid`); it matched the walk on every sample and is not read.
- Measured on raw.pixls.us CR3s of 14 bodies (EOS R, RP, R3, R5, R5 Mark II,
  R6, R6 Mark II, R6 Mark III, R7, R8, R10, R50, R50 V, R100): `moov` ends by
  ~90 KB and the `PRVW` box by ~940 KB, so the 1 MiB `HEAD_LIMIT` prefix
  parses and slices the preview without a ranged read or a whole-file
  retry.

### `AFInfo2`: center origin, Y up, several points (Measured)

`cr3::af_point` reads `CMT3` (the Canon MakerNote as a little-endian TIFF,
whose IFD0 is the MakerNote IFD) tag 0x0026 `AFInfo2`, an `int16u` array
(ExifTool's `Canon.pm` `AFInfo2`): `AFInfoSize`, `AFAreaMode`,
`NumAFPoints` (n), `ValidAFPoints`, `CanonImageWidth` / `Height`,
`AFImageWidth` / `Height`, then four `int16s[n]` arrays (`AFAreaWidths`,
`AFAreaHeights`, `AFAreaXPositions`, `AFAreaYPositions`) and two bitmasks of
`ceil(n / 16)` words (`AFPointsInFocus`, `AFPointsSelected`).

- Positions are the area centers relative to the image center with **Y
  up**, as ExifTool notes for EOS models. PowerShots, which also write CR3,
  have Y down, so only a `Model` containing `EOS` is read. Settled on samples
  where the two directions land on different things: an R10 portrait
  (Orientation 8, y 640: Y up lands on the head, Y down on the blurred
  background), an R5 Mark II crop (y 818 of 3392: the tomato vs the plate)
  and an R6 Mark III (y 406: the windmill).
- `AFImage` equals `CanonImage` on every sample, which is the recorded image
  size (5088x3392 for the R5 Mark II APS-C crop), so it is the
  `FocusLocation` frame once the origin moves to the top left
  (`x = w / 2 + X`, `y = h / 2 - Y`).
- n is 143, 651 or 1053 by body, but in single-point modes only one point is
  valid. Zone and whole-area modes flag many points in focus (up to a few
  hundred), so the focus is the center of their bounding box and the frame
  its size, not the first point (the top-left corner of the cluster). With
  none in focus, a single selected point is used (the RP and R6 Mark III
  samples); several selected and none in focus (an area that never locked)
  gives `None`, as does manual focus (`ValidAFPoints` 0 on the raw.pixls.us
  R6 samples). Only indices below `ValidAFPoints` are read.
- The R6 itself is confirmed on three AI Servo Face + Tracking samples
  attached to RawTherapee issue 6682 (`original.CR3`, `original-2.CR3`,
  `original-3.CR3`; `original.CR3` landscape, `-2` Orientation 8, `-3`
  Orientation 6): the focus and frame equal the bounding box of ExifTool's
  `AFPointsInFocus` areas (one 128x128 point at (2298, 1978) on a windsurfer's
  helmet; 81 points, 1174x1202 at (2472, 1350), and 27 points, 382x1202 at
  (3132, 1554), on the scene's subject).
- Every sample writes 0x0026, not 0x003c `AFInfo3`.

### HDR PQ (HEIF) files carry HEVC, decoded by `hevc.rs` (Measured)

With HDR PQ on, the body writes HEVC instead of JPEG in `PRVW`, `THMB` and
the first track (whose sample entry carries `HEVC` / `hvcC` instead of
`JPEG`; on the local R8 and R5 Mark II samples its sub-boxes are `HEVC` and
`free`, and the other two tracks carry `CMP1` / `CDI1`). Every R8 sample and
two of the four R5 Mark II samples on raw.pixls.us are like this.

- The `PRVW` / `THMB` header's first byte is a version: 0 before a JPEG
  (`PRVW` length at 12, `THMB` length at 8), 1 before HEVC. A version-1
  header is `01 00 00 00 | 00 02 | u16 width | u16 height | ff ff | u32
  length` for both boxes (1620x1080 for `PRVW`, 320x214 for `THMB`), so the
  `THMB` length is at 12 there, not 8. The length spans every box after the
  header up to the end of the `PRVW` / `THMB` box.
- After the header come `CISZ` (20 bytes; the coded size), `hvcC` (a
  standard HEVCDecoderConfigurationRecord, `lengthSizeMinusOne` 3, whose
  arrays hold the VPS / SPS / PPS), `colr` (`nclx`: BT.2020 primaries, PQ
  transfer, BT.2020 NCL matrix, full range), `pixi` (3 channels of 10 bits),
  `IMGD` (a u32 total length, then 4-byte length-prefixed NAL units: four
  IDR slices for `PRVW`, one for `THMB`) and sometimes a trailing `free`.
- The stream is HEVC Main 4:2:2 10 (RExt), CTB 32, several slices, no
  conformance window: `PRVW` is coded 1664x1088 and `THMB` 320x320, so the
  decoded frame is cropped to the header's width and height (the excess is
  CTB padding on the right and bottom).
- `parse` takes a version-1 `PRVW` / `THMB` whole, header included, as an
  `Embedded` with `Codec::Hevc`; only the header must lie in the prefix.
  With no `JPEG` track, `full` is that HEVC `PRVW` (the full-size HEVC in
  the first track is a `GRID` of tiles and is not decoded), so `z` shows a
  crop of the 1620x1080 preview. `Arw::hevc` still marks an `HEVC` track
  with no `JPEG` one; the reader fails with `reader::HEVC_UNSUPPORTED` only
  when such a file has no `PRVW` / `THMB` it can read.
- `reader::Undecoded::decode`, the second half of every `read_preview` /
  `read_full` (whose read alone is `read_preview_undecoded` /
  `read_full_undecoded`), passes an HEVC `Embedded`'s bytes to
  `hevc::to_jpeg`, which builds an Annex B stream (the `hvcC` parameter sets,
  then the `IMGD` NAL units), decodes it with the pure-Rust `hpvcd` crate,
  tone-maps the frame to sRGB (full-range BT.2020 Y'CbCr to R'G'B', the
  ST 2084 PQ EOTF, 203 nits as 1.0, BT.2020 to BT.709 primaries, the roll-off
  `v / (1 + v / 4) * 1.25`, the sRGB OETF) and encodes a JPEG, so every
  consumer of the reader's bytes still gets a JPEG. The tone map ignores the
  VUI and always assumes this Canon format.
- The HEVC `PRVW` box ends at 941 KB on the R8 sample and 562 KB on the
  R5 Mark II, inside the 1 MiB `HEAD_LIMIT` prefix. In release, `read_full`
  on them takes ~90-125 ms (the `hpvcd` decode 65-110 ms, the tone map ~7 ms
  over rayon, the JPEG ~17 ms with libjpeg's fastest settings; mozjpeg's
  defaults took ~200 ms), and one `handpic-cli scan` extraction ~150 ms more
  than a JPEG CR3 on one thread.
- `hpvcd` did not panic on 60 randomly corrupted or truncated `PRVW` streams
  (it returned a frame every time), so `hevc::to_jpeg` does not wrap the
  decode in `catch_unwind`; revisit that only if a panic is ever seen. The
  crate declares `rust-version = 1.93` (edition 2024) and has no system
  dependencies, so a toolchain older than 1.93 cannot build the workspace.

## RAF

`crates/core/src/raf.rs` reads a Fujifilm RAF's fixed header and then the one
embedded JPEG it points at; the file's Exif is that JPEG's APP1 segment, read
by `jpeg::read_exif` (the path `jpeg::parse` uses, but an error when the
buffer holds no complete Exif segment), and the AF point from the Fujifilm
MakerNote in that segment (see below). The RAF directory, the FujiIFD and the
sensor data are not read.

### Header words and the JPEG (Measured)

All header words are big-endian `int32u` (ExifTool's `FujiFilm.pm`
`ProcessRAF` / `RAFHeader`): `0x00` the magic `FUJIFILMCCD-RAW ` and a
version (`0201` on every sample), `0x1c` the model name, `0x48` / `0x4c` the
M-RAW header offset / length (0 unless multi-image), `0x54` / `0x58` the
embedded JPEG's offset / length, `0x5c` / `0x60` the RAF directory (tags
`0x100` `RawImageFullSize`, `0x111` `RawImageCroppedSize`, height first).

- `parse` errors on a zero offset or length, on an offset with bit `0x8000`
  set (ExifTool rejects those too), and on an offset past the buffer.
  `preview` and `full` are both that JPEG: no sample carries a second one
  (no MPF segment either).
- Measured on raw.pixls.us RAFs of 22 bodies (2018 X-T3 to 2025 X-T30 III,
  GFX 100 to GFX100RF): the JPEG always starts at `0x94`, is 4416x2944 on the
  X bodies and 4000x3000 on the GFX bodies whatever the sensor (26 to 102 MP)
  or the crop, and is 1.3 to 5.5 MiB, so it never fits the 1 MiB prefix and
  every open costs one ranged read. Its Exif segment ends at byte 65,600, so
  `read_metadata` always parses from the prefix.
- The JPEG is 2.5 to 2.7 times the ARW preview's long edge. `scan`
  thumbnails every file, a RAF included, with `thumbnail_jpeg_near` towards
  404 px; the fixed 2/8 scale RAW previews took before gave a RAF 1000 to
  1104 px and ~110 KB thumbnails.
- The Exif carries `Make` `FUJIFILM`, `Orientation` (6 and 8 on the X-H2 and
  X100VI portrait samples) and `SubSecTimeOriginal` only on bodies from about
  2023 (GFX100 II, X100VI, X-T50, X-M5, X-E5, X-T30 III, GFX100RF and
  GFX100S II; not the X-H2, X-H2S, X-S20 or X-T5).
- The 4416x2944 / 4000x3000 sizes above hold for the 2018-and-later bodies
  only. The older CC0 raw.pixls.us bodies (57 bodies in the sweep, every
  file parsed from the 1 MiB prefix with preview and full decode `ok`,
  `0x48` = 0) embed a smaller JPEG: 1920x1280 on most X bodies, 2048x1536
  on the small-sensor X compacts (X10, X20, X30, XF1, XQ1, XQ2, X-S1, the
  EXR bridges), 2176x1448 on the FinePix X100, 1280x960 to 1600x1200 on
  the FinePix S-series and 1344x960 to 1440x960 on the S2/S3/S5 Pro and
  GX680. The X-T30 (4416x2944) and GFX 50S / 50R (4000x3000) match the
  newer sizes. Do not assume "1920x1280 or smaller" for the older
  bodies. `FocusPixel` is still in the JPEG's own frame (a centered point
  is half its size, e.g. 1024,768 on 2048x1536), so `sensor_w` /
  `sensor_h` stay the JPEG's size. The FinePix S2 Pro, S5 Pro and the DBP
  for GX680 write no `FocusPixel` at all, which is just no AF point; the
  X-A2, X-E3, X100F, XF10 and GFX 50S CC0 samples do write one but are
  `FocusMode` 1, so it is dropped. The Exif `Model` of many older FinePix
  bodies carries trailing spaces (e.g. `FinePix S5000 `); the shared
  reader (`exif::read_ifd0`) trims them from `Make` and `Model`, so do not
  add a second trim. Per-body table:
  `docs/plans/_archived/20260930-raf-older-bodies/learnings.md`.

### The prefix / truncation rule (Measured)

The JPEG normally runs past a 1 MiB prefix, so a JPEG that ends past the
buffer is not an error; only its Exif segment has to be there. When the
buffer ends before the Exif segment does (or before the JPEG's segment walk
reaches it), `parse` errors so the reader retries with the whole file; a JPEG
wholly inside the buffer without Exif is orientation 1 and a default `Shot`,
as in `jpeg::parse`.

### The Fujifilm MakerNote (Measured)

Exif IFD tag 0x927c of the embedded JPEG: `FUJIFILM` (8 bytes), then a
little-endian `int32u` offset of its IFD relative to the note start; every
offset in the note is relative to the note start and little-endian, with no
TIFF header (ExifTool's `MakerNotes.pm` `MakerNoteFujiFilm`), so `raf.rs`
walks it with `sequence::Tiff::with_order(.., true)` based at the note start,
whatever the Exif TIFF's own byte order. The note lies inside the Exif
segment, so once `read_exif` found that segment whole, nothing in the note
can be past the buffer: a malformed note is just no AF point, never an error.

- `0x1023 FocusPixel` (`int16u[2]`, x then y) is the AF point in the frame
  of the embedded JPEG (`PixelXDimension` x `PixelYDimension` of the same
  Exif IFD, equal to the JPEG's size on every sample), unrotated, origin top
  left. `raf.rs` stores that frame as `sensor_w` / `sensor_h`, so the
  consumers scale it like any other `FocusLocation`. Drawn on the samples:
  off-center points land on the subject on the X-E5, X-S20, X-T50, X-Pro3,
  X100V, GFX100S II and X-T3 (photographyblog's `fujifilm_x_t3_68`, `_70` in
  Orientation 8 and `_76` on a face, `_91` in Zone AF on a subject's arm),
  and on the in-focus flowers of the shallow-depth X-H2
  portrait (Orientation 6); the X100VI portraits (Orientation 8) agree. A
  centered point is (2207..2208, 1472) on 4416x2944 and (1999..2001,
  1499..1501) on 4000x3000, the JPEG's center, not the sensor's. Crop modes
  (the X-M5 "1.25x", the X-T5 "16:9" names) still write a 3:2 JPEG and use
  its frame. An older X-E3 writes a 1920x1280 JPEG and a `FocusPixel` in that
  frame (961, 775 centered).
- `0x1021 FocusMode` (`int16u`): 0 auto, 1 manual. Manual-focus frames still
  write a `FocusPixel` (the raw.pixls.us X-T3, X-T5 "16:9" and GFX 100
  samples), so `FocusMode` 1 yields no AF point. The GFX 100 stays
  unconfirmed: its one autofocus sample (photographyblog's
  `fujifilm_gfx_100_13`, Orientation 8, single point) puts the point on the
  blurred background between two faces. The value is not put in
  `Shot.focus_mode`, whose meaning is Sony's.
- No frame size is read: per ExifTool, `0x102d FocusSettings` holds the AF
  area's point / zone size as bit fields, not pixels, so `focus_frame` stays
  `None`.

## ORF

`crates/core/src/orf.rs` reads an OM System / Olympus ORF: IFD0 and the Exif
IFD through `exif::read_ifd0` / `read_exif_ifd`, then the preview and the AF
point from the Olympus MakerNote's CameraSettings sub-IFD. Nothing else in
the note is read.

### The `IIRO` header (Measured)

An ORF is a TIFF whose magic is 0x4f52 (`IIRO` little-endian, `MMOR`
big-endian) instead of 42; some old bodies (the SP-350, the C5050Z) write
0x5352 `RS`. `sequence::Tiff::new` rejects both, so `parse` opens the file
with `Tiff::new_with_magic(.., &[0x4f52, 0x5352])` and rejects 42. Every
raw.pixls.us ORF checked, from the E-1 (2003) to the OM-5 Mark II (2025), is
`IIRO` except those two.
Olympus pads IFD0's `Make` and `Model` with spaces (`"OM-1            "`);
the shared reader (`exif::read_ifd0`) trims them, so `parse` does not.
ORF bodies write a correct IFD0 `Orientation`: the XZ-10 (6) and the E-30 (8)
previews come out upright once rotated per the tag, so no per-body handling
is needed. No raw.pixls.us sample of a current OM / Olympus body is portrait
(only the XZ-10, the E-30 and the C5050Z are not 1), so those two older
bodies are the only portrait check.
raw.pixls.us answers `/data/...` with a 301 to `/download/...`, so fetch
samples with `curl -L` or the file comes back empty; ranged requests do not
work, but `curl -L ... | head -c 4096` reads a header cheaply.

### Three MakerNote headers, note-relative or absolute offsets (Measured)

Exif IFD 0x927c opens with `OLYMPUS\0` + `II` / `MM` + a 2-byte version
(IFD at note + 12; Olympus bodies write version `03 00`) or with
`OM SYSTEM\0\0\0` + `II` / `MM` + version (IFD at note + 16; the OM Digital
Solutions bodies write `04 00`). There is no TIFF header in the note, and
every offset in it (the sub-IFD pointers, `PreviewImageStart`) is relative to
the **note start**, not the file's TIFF header (ExifTool's `Olympus.pm`
`Base => '$start - 12'` / `'$start - 16'`). The byte order is the note's own
`II` / `MM`, so `parse` builds the note walker with `Tiff::with_order`. A note
with none of the three headers gives no preview and no error. The sub-IFDs
(0x2010 Equipment, 0x2020 CameraSettings, 0x2040, 0x2050) are type 13 (IFD)
count 1 with the offset inline on every body with these two headers.

The 2003-2006 Four Thirds bodies (E-1, E-300, E-330, E-400, E-500) and the
older compacts write a third header: `OLYMP\0` + a 2-byte version (`02 00` on
the DSLRs), IFD at note + 8. It has no byte order of its own (the note follows
the file's), and every offset in it is **absolute**, relative to the file's
TIFF header like IFD0's (ExifTool's `Olympus.pm`: `Start => '$valuePtr + 8'`
and no `Base`). So `parse` walks it with a base-0 walker in the file's byte
order and takes `PreviewImageStart` as is. Its 0x2020 CameraSettings is type 7
(`undefined`), count 384 on the E-300: the sub-IFD is written inline at the
entry's value offset, which `parse` accepts as it does a type 13 / 4 pointer.

### The preview is the only JPEG, and it lives inside the note (Measured)

CameraSettings 0x0100 `PreviewImageValid`, 0x0101 `PreviewImageStart`
(note-relative, or absolute in an `OLYMP\0` note), 0x0102
`PreviewImageLength`: a 3200x2400 JPEG on every body surveyed with the two
newer headers (14 bodies, 2008 E-30 to 2025 OM-5 Mark II), 1600x1200 on the
E-300, E-330, E-400 and E-500 and 1280x960 on the E-1. IFD0 has no 0x0201 and
its strips are the raw data, and a scan for SOI + SOF finds no other JPEG at
least 1000 px wide (the old bodies' other JPEG is the 160x120 thumbnail), so
`full` is the same JPEG and the 1:1 view is limited to the preview. The
`OLYMP\0` compacts (C5050Z to C8080WZ, E-10, E-20, the SP-series; versions
`01 00` / `02 01`) have no 0x2020 at all, only the 160x120 thumbnail, so they
have no preview and fail with `no embedded preview`.

### The AF point: `AFTargetInfo` and `AFPointSelected` (Measured)

`orf::parse` reads the AF point from the same CameraSettings IFD, in the
unrotated sensor frame with a top-left origin, like Sony's `FocusLocation`:

- **0x030a `AFTargetInfo`** (the OM Digital Solutions bodies; ExifTool's
  `Olympus::AFTargetInfo`): ten `int16u` written as 20 `undefined` bytes
  at a note-relative offset: `AFFrameSize` (640 480 on every sample), then
  `AFFocusArea` and `AFSelectedArea`, each x, y, width, height from the top
  left. The focus area's center is `Shot.focus` in a 640x480
  `sensor_w` / `sensor_h`, its size `Shot.focus_frame`. A zero focus area
  gives no point and no fallback: the manual focus samples (`FocusProcess`
  0) and the OM-1 frames `_OM17127`, `_OM17131`, `_OM17133` (`FocusProcess`
  0, AF not confirmed) leave it zero while `AFSelectedArea` (the user's AF
  target, or the zone) and, on the latter three, `AFPointSelected` are still
  filled in; `_OM17127`'s `AFPointSelected` lands on the deer's back, not
  its head. The tag's presence decides: an OM body with a zero focus area
  does not fall back to `AFPointSelected`.
- **0x0305 `AFPointSelected`** (the Olympus bodies, read only when
  `AFTargetInfo` is absent): five `rational64s`, the first undefined
  (0/0), then x, y, x, y as fractions of the frame. The denominators are the
  grid the camera measured in (640 and 480 on the E-M5 to the E-P7, 510 on
  the E-420, E-450, E-5, E-600, E-P2, E-P3, E-PL1, E-PL2, E-PL3 and E-PM1,
  200 on the E-P3's `_25`), so the point is stored as
  `sensor_w` / `sensor_h` = the denominators and `x` / `y` = the
  numerators, with no frame size. A manual focus shot writes 0/0 throughout
  (undefined), which gives no point, as does a negative or out-of-frame
  numerator, a denominator over `u16` or a point at (0, 0).

On every OM sample with a nonzero focus area (the OM-1 `_OM171xx` series,
OM-5, OM-5 Mark II, the OM `PEN` and the TG-7), `AFPointSelected` equals the
focus area's center within one unit of the 640x480 grid (the TG-7 files are
one unit off), so the two tags agree.
Olympus `FocusMode` (0x0301) does not gate manual focus as read by
`exiftool -n` (the OM-1 C-AF series reads `10 84`); the gate is the zero or
undefined value itself, and `FocusProcess` (0x0302) is not read.

Checked with `handpic-cli info` against `exiftool -n` on every ORF of the
host sample library (2026-11-29), and with `focusbox`:

- `AFTargetInfo`, landscape: OM-1 `_OM17126` and `_OM17132` (the deer's eye
  and head, off-center both ways), OM-5 `PA100050` (the chef's face),
  OM-5 Mark II `P6150104` (`x` 119 of 640, the in-focus card). Portrait:
  the OM `PEN` `P9020086` (`Orientation` 6) lands on the parked car, where
  the display-frame reading would put it on the wall behind; `P9020148`
  (`Orientation` 8, a zone AF street scene) settles neither reading. The
  portrait reading of `AFTargetInfo` rests on that one sample and on its
  agreement with `AFPointSelected`, whose portrait reading is confirmed
  below; no off-center portrait from an OM-1 or OM-5 was found.
- `AFPointSelected`, landscape: E-PL9 `_38` (`x` 0.88, the right-hand
  person), E-P7 `P8162689` (`y` 0.64, the flowers below the center),
  E-M5 Mark III `_02` (the face). Portrait: E-M1 Mark II `_34`
  (`Orientation` 8, `x` 0.77, the face at the top), E-M10 Mark III `_55`
  (`Orientation` 8, the face at the top left) and E-PL7 `_10`
  (`Orientation` 6, the face).

### The note is longer than the prefix (Measured)

The note holds the preview, so it is 1.45 to 1.82 MB long and runs past the
1 MiB `HEAD_LIMIT` on every body surveyed but the XZ-10 (whose 146 KB note
ends before its preview starts); the preview ends between 0.97 and 1.29 MB,
past the prefix on 9 of the 14 bodies. So, unlike `nef::af_point`, `parse` does
not demand the whole note in the buffer: the walker's end is
`min(note start + count, buf.len())`, and only the header, the main IFD and
the CameraSettings IFD (all within ~12 KB of the file start) must fit. When
the buffer cuts one of them, `parse` errors so the reader retries with the
whole file; a note wholly in the buffer that still does not read gives no
preview. The preview may lie past the declared note too (the XZ-10's does)
and is range-read like any other. The `OLYMP\0` notes are about 3 KB and hold
no preview; their previews lie after them and end below 450 KB, inside the
prefix.

## Related

- The detector that consumes these AF points runs on the upright preview and
  maps its results back to stored coordinates; see
  [Feed an upright image, map detections back to stored coordinates](./tract-onnx-inference.md#feed-an-upright-image-map-detections-back-to-stored-coordinates-hit).
