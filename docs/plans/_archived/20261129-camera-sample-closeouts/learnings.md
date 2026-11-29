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

## Step 3

### Samples

- Searched on 2026-11-29, in the common rules' order.
  1. The host's sample library (`ARW/`, `CR3/`, `RAF/`), one `exiftool -n`
     pass per body (`FocusMode`, `AFAreaMode`, `Orientation`,
     `FocusLocation` / `FocusFrameSize` / `AFTracking`, the `AFInfo2`
     arrays, `FocusPixel`). It settled the α7CR, the EOS R6 and the X-T3.
  2. raw.pixls.us (`getrepository.php?set=all`): nine ILCE-9M3, nine
     ILCE-7CR, four GFX 100, two X-T3 and four EOS R6 rows, CC0. All the
     α9 III, α7CR, X-T3 and R6 ones are in the library; the two GFX 100
     files not in it (ids 3773, 3774) read `FocusMode` Manual in their
     exiv2 dumps. Nothing new.
  3. photographyblog.com: a plain request answers 403 (Cloudflare); the
     review page's HTML still lists 82 GFX 100 RAF links, but the ranged
     download of their heads for screening was refused in this session (it
     needed a browser User-Agent and Referer to pass the 403), so the 81
     GFX 100 RAFs not in the library and the 44 α7CR ARWs were not
     screened. Its α9 III page links no RAW (planning time).
  4. Other sources, α9 III and GFX 100:
     - GitHub issues (`gh search issues`) for `ILCE-9M3`, `a9 III`,
       `a9III`, `a9M3` in darktable, rawspeed, RawTherapee, LibRaw, Exiv2
       and dnglab, and repository-wide for `ILCE-9M3`: darktable 16523,
       16801 (a noise-profile tarball, no RAW), 18526 (AXR composite) and
       RawTherapee 7011 attach or link no α9 III RAW beyond raw.pixls.us.
     - discuss.pixls.us `search.json` for `ILCE-9M3`, `a9 III`, `a9iii`,
       `GFX 100 raf`, `GFX100 RAF`: no α9 III file; the GFX threads are
       about the GFX100S / GFX100 II.
     - dpreview sample galleries: 403 to a plain request; not read.
     - imaging-resource.com: no α9 III review or gallery (its search finds
       news only).
     - mirrorlesscomparison.com galleries: no α9 III, α7CR or GFX 100
       gallery (its X-T3 one is already in the library).
     - fotopolis.pl: "Sony a9 III i FE 300 mm f/2.8 GM OSS - zdjęcia
       przykładowe" and "Fujifilm GFX 100 - zdjęcia przykładowe" offer
       their camera JPEGs (36 and 40) for download, no RAW package, so
       nothing Handpic's ARW / RAF read can be checked on.
- Samples and terms used (each from the library's `MANIFEST-*.tsv`; none
  committed):
  - Public issue attachments, local verification only (Trade-offs 1):
    α7CR `ILCE-7CR_DSC06479.ARW` (drive link in darktable issue 17817);
    EOS R6 `Canon_EOS_R6_original.CR3`, `-2`, `-3` (RawTherapee issue
    6682).
  - photographyblog.com review downloads, local verification only: X-T3
    `fujifilm_x_t3_68`, `_70`, `_76`, `_77`, `_83`, `_91`; GFX 100
    `fujifilm_gfx_100_13`.
  - raw.pixls.us, CC0: the α9 III, α7CR, X-T3, GFX 100 and R6 rows above
    (all manual focus or no AF position).
- Missing: an α9 III autofocus sample (every one of the nine is `FocusMode`
  0 with the point at the center and the frame invalid); a GFX 100
  autofocus sample whose point is on the subject; any α7CR sample with
  `AFTracking` 1.

### Result per body

- α7CR: `DSC06479.ARW` (AF-C, M size, Orientation 8): `info` gives
  `exiftool`'s `FocusLocation` 4752x3168 at (3007, 1584), `focus mode` 3
  and a 728x548 frame; `focusbox` puts the frame on the in-focus
  persimmons and leaves, upright in portrait. `AFTracking` 0. Row: AF
  point and AF frame size `✓`, face tracking stays `–`. The two
  photographyblog files are DMF at the exact center: no evidence.
- α9 III: no qualifying sample; the row and the paragraph keep it
  unconfirmed.
- EOS R6: the three RawTherapee files (AI Servo, Face + Tracking): the
  focus and frame `info` / `focusbox` give equal the bounding box of
  `exiftool`'s `AFPointsInFocus` areas (1 point, 128x128 at (2298, 1978)
  on a windsurfer's helmet, landscape; 81 points, 1174x1202 at
  (2472, 1350) on a waterfall, Orientation 8; 27 points, 382x1202 at
  (3132, 1554) on the valley, Orientation 6). The raw.pixls.us and other
  library R6 files are manual focus (`ValidAFPoints` 0) and give none, as
  designed. Row: AF point and AF frame size `✓`.
- X-T3: `info` gives `exiftool`'s `FocusPixel` on all seven autofocus
  files in the 4416x2944 frame; `focusbox` lands on a face on `_68`, on
  the sunglasses of the portrait `_70` (Orientation 8) and on a face on
  `_76` (Wide/Tracking), and on the subject's arm on `_91` (Zone). Row: AF
  point `✓` (no frame size is read on RAF). `X-T3_poc.raf` (a LibRaw
  out-of-bounds PoC) gives the same `FocusPixel` but `focusbox` stops with
  `panic while decoding the JPEG`, caught: a crafted file, not evidence.
  The raw.pixls.us and mirrorlesscomparison files are manual focus.
- GFX 100: `fujifilm_gfx_100_13` (single point, Orientation 8): `info`
  equals `exiftool`'s `FocusPixel` (2841, 1501) and the rotation is right
  (the same transform as the X-T3 portrait), but the point sits on the
  blurred background between two faces, the sharp face about 560 px away:
  not on the subject, so not a confirmation. Row and paragraph keep it
  unconfirmed.
- No file under `crates/` changed. `todo.md`: the Sony section is deleted
  and the Tier 2 checkbox lost its EOS R6 and X-T3 / GFX 100 clauses.
- Tripped up: a `### ` substring search for the next todo heading also
  matched `#### Background`; search for `\n### `.
- Local checks: `mise run fmt` ran; `mise run ci:local` was refused by the
  session's permission check (the user's rule leaves checks to the PR's
  GitHub Actions), so the link check of this docs-only change rests on the
  PR's checks.

## Step 4

### Samples

- Searched on 2026-11-29, in the common rules' order.
  1. The host's sample library (`NEF/`): one `exiftool -n -T` pass over
     every NEF (`AFInfo2Version`, `AFCoordinatesAvailable`, the `AFImage` /
     `AFArea` fields, `CropHiSpeed`) found the seven Z 8 files the plan
     names and, among crop-mode files with a position, only the two Z 8
     ones off-center (the Z6III, Z50II and Z 7II crop files are centered).
     `NIKON_Z_8_DSC_7688.NEF` (darktable issue 15625) holds no embedded
     JPEG (`no embedded preview`), so `focusbox` cannot draw it; `info`
     still matches.
  2. raw.pixls.us: its Z 8 rows are in the library (`Z_8.NEF`,
     `AFCoordinatesAvailable` 0). Nothing new.
  3. photographyblog.com (plain `curl`, no special headers, answered this
     session): `nikon_z8_review/sample_images` links 88 NEFs, of which only
     `_01` to `_33` exist (`_34` to `_88` answer 404); their first 256 KB
     (the MakerNote ends at about 230 KB) and the camera JPEG heads of
     `_34` to `_88` are all FX (`CropHiSpeed` 11) single-point AF-S. Then
     the JPEG heads (first 128 KB, where the MakerNote sits) of the Z 9 (48),
     Z6III (45), Z f (56), Z50II (40), Z5II (29), Z 7II (32), Z 6II (35),
     Z fc (28) and Z 30 (41) pages: one crop with an off-center point,
     `nikon_z7_ii_32.jpg` (Z 7II, `0301`, 1:1, `CropHiSpeed`
     `17 8288 5520 5520 5520 1384 0`, Single point at (5428, 416) in
     8256x5504). Its NEF is not offered (the page links `.nef` only up to
     `_17`; `_32.nef` answers 404), so the full camera JPEG (20 MB,
     5504x5504, the crop) was downloaded into its own scratch folder and the
     two candidate boxes drawn on it with a PowerShell `System.Drawing`
     script (no PIL on the host). Older Z pages (Z 7, Z 6, Z 50, Z 5) were
     not screened: the question was settled.
- Samples and terms used (none committed):
  - Public issue attachments or links, local verification only
    (Trade-offs 1): Z 8 `DSC_0052`, `_0061`, `_0083`, `_0106` (drive link in
    darktable issue 20841), `DSC_7688` (issue 15625), `DSC_1558.nef`
    (issue 18092), `DSC_4483.NEF` (issue 17587).
  - photographyblog.com review downloads, local verification only: Z 7II
    `nikon_z7_ii_32.jpg`; the screened heads above.
- Missing: an off-center crop NEF the CLI can draw directly (the Z 7II
  evidence is the camera JPEG, which carries the same MakerNote).

### Result

- Z 8, FX: `info` (local release build of `crates/cli`) gives `exiftool`'s
  `AFImageWidth` / `Height` 8256x5504 and `AFAreaXPosition` / `YPosition`
  on all seven; the 291x323 area is the frame. `focusbox` puts the box on
  the bird in flight (`DSC_0052`), on the in-focus bridge and bus behind a
  blurred parasol (`DSC_0106`) and on the mid-distance scene of the two
  night street views (`_0061`, `_0083`). Row: AF point and AF frame size
  `✓` in both cameras docs; the "unconfirmed" sentence now covers the Z5II
  alone.
- Crop mapping: the centered offset holds off-center, no code change, no
  `EXTRACTOR_VERSION` bump.
  - Z 7II 1:1 (`nikon_z7_ii_32.jpg`): the offset's (4052, 416) frames the
    crows on the treetop; proportional scaling's (3619, 416) is empty sky
    beside one crow. The deciding sample.
  - Z 8 DX (`DSC_1558.nef`, auto area, bird detection, AF-C): `info` /
    `focusbox` give (2138, 963) in 5392x3592 with a 452x454 frame, on a
    sharp camellia beside the bird; proportional scaling's (2332, 1252)
    would straddle a leaf and the bird's back. Consistent with the offset,
    not decisive alone.
  - Z 8 1:1 (`DSC_4483.NEF`, a flat dot painting): (2493, 3043) in
    5504x5504; both mappings land on the painting (86 px apart).
  - The metadata agrees: on the Z 8, `CropHiSpeed`'s origin plus the crop's
    `CropArea` left / top minus the FX file's (12, 8) is (1432, 956) DX and
    (1376, 0) 1:1, the centered offset; the camera's
    `FocusPositionHorizontal` / `Vertical` grid indices follow the FX grid
    in the crop files too.
- The guide's `AFInfo2` section names the samples; `todo.md`'s crop-mode
  section is deleted and the Tier 2 checkbox lost its Z 8 clause.
- Tripped up: photographyblog's `.nef` links can answer 404 though the
  page lists them (Z 8 `_34` to `_88`), and a page can offer fewer NEFs than
  JPEGs (Z 7II: none past `_17`); screen the frame's JPEG instead, the
  camera's own file with the same MakerNote.
- Local checks: `mise run fmt` ran; `mise run ci:local` was refused by the
  session's permission check, as in Step 3, so the link check of this
  docs-only change rests on the PR's GitHub checks.

## Step 5

### Samples

- Searched on 2026-11-29, in the common rules' order.
  1. The host's sample library (`DNG/`): one camera-written DNG or more for
     every Leica and Apple body the plan names. Each file's source and
     terms are in its `MANIFEST-*.tsv`. The Pentax and Ricoh files there
     are all older bodies (no KF, no GR IV).
  2. raw.pixls.us (`getrepository.php?set=all`, re-read this session): the
     Pentax KF row is one PEF (id 6664, `IMGP0063.PEF`), no DNG; Ricoh
     stops at the GR IIIx; Leica at the M10-R / SL2 / Q2; Apple at the
     iPhone 12 Pro. Nothing new.
  3. photographyblog.com: `pentax_kf_review` and `ricoh_gr_iv_review`
     (also `ricoh_gr_iv_hdf_review`, `ricoh_gr_iv_monochrome_review`) and
     the `previews/` / `news/` slugs tried answer an empty page or 404: no
     review, no sample gallery. (A plain request now needs `-L`; the
     `sample_images` URL redirects to `#sample_images`.)
  4. Other sources:
     - discuss.pixls.us `search.json` for `GR IV`, `GRIV`, `GR IV dng`,
       `Ricoh GR4`, `Pentax KF`, `KF dng`, `KF pentax raw`: no file.
     - GitHub issues (`gh search issues`) for `"GR IV"`, `"Ricoh GR IV"`,
       `"GR4" ricoh`, `"Pentax KF"` repository-wide and for `GR IV`,
       `GRIV`, `Pentax KF` in darktable, rawspeed, LibRaw, Exiv2, dnglab and
       RawTherapee: no GR IV or KF DNG. exiftool issue 322 (`PentaxModelID`
       of the KF) shows a KF JPEG; Focus-Points issue 421 has no file. Only
       GR IV Monochrome DNGs turned up (RapidRAW issues 2214 / 2294 and
       884, Google Drive links; darktable issue 20744), a different body.
     - imaging-resource.com: the Pentax KF has a preview page, no gallery;
       no GR IV review.
     - dpreview sample galleries: 403 to a plain request; not read.
     - fotopolis.pl: news items only for both, no test with a RAW package.
     - mirrorlesscomparison.com: no GR IV or KF gallery.
     - Ricoh Imaging's own pages (`gr-4/gallery/`, `kf/ex/`): JPEG only.
- Samples and terms used (each from the library's `MANIFEST-*.tsv`; none
  committed):
  - photographyblog.com review downloads, local verification only: Leica
    M11 `leica_m11_34`; Q3 43 `leica_q3_43_39`, `_41`, `_42`; SL3
    `leica_sl3_01`, `_02`, `_03`, `_04`, `_05`, `_08`, `_09`, `_12`, `_92`.
  - fotopolis.pl RAW zip, local verification only: SL3-S `L1010709`,
    `L1010721`, `L1010722`.
  - Public issue attachments or links, local verification only
    (Trade-offs 1): Leica Q3 `20260126_0151` (darktable issue 20230);
    iPhone 13 `IMG_6359` (darktable issue 19464); iPhone 13 Pro
    `2022-07-06_21.19.05` (LibRaw issue 482); iPhone 15 Pro
    `ProRaw_dark_thumbnail` (immich discussion 12605); iPhone 16 Pro
    `IMG_1345` and iPhone 16 Pro Max `UTWY1533` (darktable issue 18791);
    iPhone 17 Pro Max `IMG_0104` (LibRaw issue 723).
  - discuss.pixls.us PlayRaw, CC BY-SA 4.0: iPhone 13 Pro Max `IMG_1901`.
- Missing: any Pentax KF DNG and any Ricoh GR IV DNG.
- Skipped as software-written: `iPhone_15_Pro_IMG_5535.linearRGB.lossy.DNG`.

### Result per body

- `handpic-cli check` (local release build of `crates/cli`) on a scratch
  copy of the 24 files: `dng: 23 ok, 1 failed`, the failure the iPhone 16
  Pro Max's `no embedded preview`.
- `handpic-cli info` against `exiftool` (orientation, capture time,
  sub-second, lens, exposure, f-number, ISO, focal length): equal on every
  file. Exposure and f-number are given as unreduced rationals (`10/150`
  for 1/15). The M11 writes no Exif `FNumber` (only the Leica note's `1`)
  and no sub-second; `info` gives the `ApertureValue` estimate, as on the
  M11-P. No file records an AF point.
- Preview and full-size JPEG Handpic takes: Leica M11 2112x1408 and
  9504x6320; Q3, Q3 43, SL3 1620x1080 and 9520x6336; SL3-S 1620x1080 and
  6000x4000; iPhone 13, 13 Pro, 13 Pro Max, 17 Pro Max the one 4032x3024
  JPEG; iPhone 16 Pro the one 8064x6048 JPEG. All above the 1280 px floor.
- Rows added to both cameras docs, same text: Leica M11 (sub-second `–`),
  Q3 43, Q3, SL3, SL3-S, Apple iPhone 17 Pro Max, 16 Pro, 13 Pro Max,
  13 Pro, 13 (sub-second `✓`). The DNG paragraph still holds (no AF point,
  frame or face tracking recorded), so it is unchanged.
- No row:
  - iPhone 16 Pro Max: `no embedded preview` (no JPEG preview besides IFD0's
    raw image), as the plan expected.
  - iPhone 15 Pro: its one camera-written candidate opens (4032x3024
    preview) but holds no Exif IFD at all (no capture time, lens or
    exposure, in `exiftool` too), so the EXIF read cannot be confirmed;
    the file was likely stripped on its way into the immich discussion.
  - Pentax KF, Ricoh GR IV: no DNG sample found (above).
- No file under `crates/` changed. `todo.md`: the Tier 1 checkbox is
  removed.
- Local checks: `mise run fmt` ran; `mise run ci:local` was refused by the
  session's permission check, as in Steps 3 and 4, so the link check of
  this docs-only change rests on the PR's GitHub checks.

## Step 6

### Samples

- Searched on 2026-11-29, every source of the common rules, since source 1
  held only `FocusSetting` `AF` files and manual focus needed another:
  - Source 1, the host library (`DNG/`): `Sigma_BF_BF_00008`, `_00041`,
    `_00089`, `_00127`, all `AF` / `AF-S`.
  - fotopolis.pl's `BF-RAW.zip` (1.44 GB, the library's source): listed by
    HTTP range requests on its central directory (39 DNGs, 2 JPGs) and
    screened without downloading the RAWs, by inflating the first 256 KB
    of each entry (IFD0, Exif and the Sigma note) and reading it with
    `exiftool`. All 39: firmware `Ver1.00.33FC`, `AFMode` `AF-S`,
    `FocusSetting` `AF`, `DriveMode` `SINGLE`, 35 mm or 50 mm Contemporary.
    Many share a point (`659 314` on 12 files, `758 393` on 10, `339 462`
    on 6, `686 277` on 5), as a fixed single point would.
  - Downloaded (4, CRC checked) into the scratchpad: `BF_00005`, `BF_00023`,
    `BF_00100` (portrait, distinct points) and `BF_00185` (landscape,
    `x` 188).
  - raw.pixls.us index: Sigma fp, fp L, sd Quattro and X3F bodies; no BF.
  - photographyblog.com `sigma_bf_review/sample_images`: 403 to curl, and
    WebFetch returned an empty page; not read.
  - dpreview (review and sample galleries): 403; not read.
    imaging-resource `cameras/sigma/bf/`: 404. mirrorlesscomparison.com
    search: no BF page. signatureedits.com free RAW photos: no Sigma.
    fotopolis.pl search: the news item and the one test with `BF-RAW.zip`.
  - discuss.pixls.us `search.json` (`"sigma bf"`, `sigma bf dng`): the
    "New Camera: Sigma BF" thread (JPEG uploads only), no DNG.
  - GitHub issue search (`sigma BF`) in darktable, rawspeed, RawTherapee,
    LibRaw, Exiv2, dnglab: only rawspeed PR 780 (`cameras.xml`), no sample.
- Terms: fotopolis.pl, offered as a public RAW zip download with the
  article, no explicit license; local verification only (Trade-offs 1).
  None committed.
- Missing: any BF file with a `FocusSetting` other than `AF` (manual
  focus), and any file from a firmware other than 1.00.

### Result per assumption

- 1000x667 scale: confirmed. `handpic-cli info` gives `exiftool -u
  -Sigma_0x0147` on all 8 files. `focusbox` read as `x/1000`, `y/667`
  lands on the focused eye of `BF_00005`, `BF_00008`, `BF_00041`, on the
  lamp of `BF_00100`, on the in-focus label and rosemary of `BF_00023`, on
  the face of `BF_00089` and on the person of `BF_00185`; `y/1000` would put
  it on the hair, the ear or the curtain beside them. `BF_00127`'s shared
  `659 314` lands on the chin and bow tie, just under the face (a fixed
  point, recomposed).
- Portrait: confirmed as unrotated sensor coordinates turned with the
  image. `BF_00005` (`776 226`), `BF_00008` (`686 277`) and `BF_00100`
  (`713 217`) have an `x` past 667, so the point cannot be in a 667-wide
  display frame; turned for `Orientation` 8 it lands on the subject on all
  five portrait files. No code change, no `EXTRACTOR_VERSION` bump.
- Manual focus: no sample. The doc comment and the guide say it was never
  checked and that the point is read whatever `FocusSetting` holds.
- `arw.rs`'s `SIGMA_BF_AF_GRID_W` doc comment and the guide's Sigma section
  name the samples; the `todo.md` checkbox is removed.
- Screening a big zip without downloading it: read the end-of-central-
  directory with one range request, then each entry's local header plus
  the first 256 KB and inflate it with `zlib.decompressobj(-15)`; the
  Sigma note sits a few KB into a BF DNG.
- Local checks: `mise run fmt` ran clean; `mise run ci:local` was refused
  by the session's permission check, as in Steps 3 to 5. The `arw.rs`
  change is a doc comment only, so the link check and the core crate's
  clippy and tests rest on the PR's GitHub checks.

## Step 7

### Samples

- Searched on 2026-11-29, in the common rules' order:
  - Source 1, the host library (`ORF/`, 166 ORFs): every file read with
    `exiftool -n` (`AFFrameSize`, `AFFocusArea`, `AFSelectedArea`,
    `AFPointSelected`, `FocusMode`, `FocusProcess`, `Orientation`). It held
    off-center landscape samples of both tags and off-center portrait
    samples of `AFPointSelected`, but no off-center OM portrait with an
    OM-1 or OM-5 subject that decides the frame.
  - raw.pixls.us index (`getrepository.php?set=all`): its OM System rows
    (OM-1, OM-1 Mark II, OM-3, OM-5, TG-7) are the library's copies, all
    manual focus or centered, all landscape.
  - photographyblog.com `om_system_om_1_review/sample_images`: `curl`
    answers 403; WebFetch read the page and listed its 99 ORF links, but
    `img.photographyblog.com` answers 403 to a ranged `curl` as well, so
    none was screened (not worked around).
  - discuss.pixls.us `search.json` (`OM-1 ORF`, `OM-5 ORF`, `OM-1 play raw`,
    `OM-5 play raw`, `OM System play raw`, `OM-1 portrait`, `OM-1 Mark II
    play raw`, `OM-3 play raw`, `OM-1 bird`, `OM System ORF`, `OM-1 Mark II
    ORF`, `OM-3 ORF`): 47 topics; three first posts attach an ORF (topics
    40982 `PC170001.ORF`, OM-5; 47547 `2501_Tag-09-Schnee_00028.ORF`, OM-1;
    54140 `20250608_Walk-Vancouver-Dock.ORF`, OM-5; Play Raw, CC BY-SA
    4.0). Their first 256 KB (in a new scratchpad folder) read as
    `Orientation` 1 in all three, so none is a portrait; not downloaded
    further.
- Terms: the library files keep their manifest terms (raw.pixls.us CC0;
  photographyblog.com and issue attachments local verification only, per
  Trade-offs 1). None committed. Only the three Play Raw heads were
  downloaded.
- Missing: an off-center portrait from an OM-1 / OM-5 / OM-5 Mark II with a
  subject that decides between the sensor and the display frame.

### Result per tag

- What the samples show about the values:
  - `AFTargetInfo` is 20 `undefined` bytes (ten `int16u`) at a
    note-relative offset: `AFFrameSize` 640 480 on every OM sample, then
    `AFFocusArea` and `AFSelectedArea`.
  - `AFPointSelected` is five `rational64s` whose denominators are the
    grid: 640 / 480 on the E-M5 to the E-P7 and the OM bodies, 510 on the
    E-420, E-450, E-5, E-600, E-P2, E-P3, E-PL1, E-PL2, E-PL3, E-PM1, 200
    on E-P3 `_25`. Reading the numerators with the denominators as
    `sensor_w` / `sensor_h` keeps the grid exact.
  - On every OM sample with a nonzero focus area, `AFPointSelected` equals
    the focus area's center on the 640x480 grid, within one unit (the TG-7
    files are one unit off; all 31 files).
  - Manual focus (`FocusProcess` 0, `FocusMode` `10 16`): `AFFocusArea`
    zero, `AFPointSelected` 0/0 (undefined), `AFSelectedArea` still set.
    OM-1 `_OM17127`, `_OM17131`, `_OM17133` (`FocusProcess` 0 with C-AF):
    focus area zero, `AFPointSelected` set; on `_OM17127` that point (put
    into a patched scratch copy's focus area to draw it) lands on the
    deer's back, not its head. Decision: a zero focus area gives no AF
    point and no fallback to `AFPointSelected` or `AFSelectedArea`.
  - `FocusMode` is not a manual focus gate (`10 84` on the OM-1 C-AF
    series, `10 81` on AF shots of the PEN-F); `FocusProcess` would be,
    but the zero / undefined values already gate, so it is not read.
- `handpic-cli info` gives the expected point on every library ORF (166):
  `AFTargetInfo`'s focus area center, or `AFPointSelected`'s fractions, no
  point where either is zero or undefined.
- `AFTargetInfo`, `focusbox`:
  - Landscape, confirmed: OM-1 `_OM17126` (the deer's eye; `x` 210 of 640,
    a mirrored `x` would be on its body), `_OM17132` (the deer's head,
    `x` 432), OM-5 `PA100050` (the chef's face, `x` 179), OM-5 Mark II
    `P6150104` (`x` 119, the in-focus card).
  - Portrait: the OM `PEN` `P9020086` (`Orientation` 6, focus area center
    (320, 207)): the sensor-frame reading lands on the parked red car
    (crisp door handle in a 1:1 crop); the display-frame reading, built
    by patching a scratch copy's focus area, lands on the graffiti wall
    behind it. `P9020148` (`Orientation` 8, a zone-AF street scene) puts
    the sensor reading on the platform by the train and the display
    reading on a walking woman; neither is clearly the subject, so it
    settles nothing. The portrait reading of `AFTargetInfo` therefore rests
    on `P9020086` (a 7% offset) and on the two tags agreeing within a unit,
    with `AFPointSelected`'s portrait reading confirmed. Judged confirmed,
    and said so with that basis in the guide; if the reviewer wants a
    stronger portrait sample, see the deferred item.
- `AFPointSelected`, `focusbox`:
  - Landscape, confirmed: E-PL9 `_38` (`x` 0.88, the right-hand person; a
    mirrored `x` would be the left-hand one), E-P7 `P8162689` (`y` 0.64, the
    flowers below the center; a mirrored `y` would be sky), E-M5 Mark III
    `_02` (the face).
  - Portrait, confirmed: E-M1 Mark II `_34` (`Orientation` 8, sensor `x`
    0.77 turned to the top: the face; mirrored, the chest), E-M10 Mark III
    `_55` (`Orientation` 8, the face at the top left) and E-PL7 `_10`
    (`Orientation` 6, between the eyes).
  - Not deciding: E-M5 Mark III `PB240241` (a color chart), PEN-F `_65`
    (a wall), E-M1X `P3240916` (a seascape), E-M10 Mark IV `PA040002` (a
    landscape), E-P3 `_25` (a street scene).
- Cameras docs: AF point `✓` for the OM-1, OM-5, OM-5 Mark II (AF frame
  size `✓` too), E-M1 Mark II, E-M5 Mark III and PEN E-P7; the OM-1 Mark
  II, OM-3 and E-M1 Mark III samples used no AF, and the E-M1X, E-M10
  Mark IV and PEN-F samples decide nothing, so those rows stay `–`.
- `EXTRACTOR_VERSION` 18 -> 19. `focusbox` draws a point with no frame at
  219x219 in its own units, a third of the 640-wide grid (and wider than
  E-P3 `_25`'s 200), so the box is large; only its center was used.
- Local checks: `mise run fmt` ran; `mise run ci:local` was refused by the
  session's permission check, as in Steps 3 to 6. Run by hand instead:
  `cargo clippy -p handpic-core --all-targets -- -D warnings` (it first
  flagged `type_complexity` on `camera_settings`'s return type, fixed
  with a `Span` alias) and `cargo test -p handpic-core --lib` (434
  passed). The engine's one-line `EXTRACTOR_VERSION` change and the link
  check rest on the PR's GitHub checks.

## Step 8

### Samples

- Searched on 2026-11-29, in the common rules' order:
  - Source 1, the host library (`NEF/`): `exiftool -a` over every D850,
    D500, D5, D7500 and D5600 file (`AFInfo2Version`, `FocusPointSchema`,
    `AFAreaMode`, `PrimaryAFPoint`, both `AFPointsUsed`, `AFPointsSelected`,
    `AFPointsInFocus`, `FocusMode`, `Orientation`, `CropHiSpeed`). Off-center
    phase-detect points used: D850 `nikon_d850_02`, `_04`, `_05` (C11), `_03`
    (E12, all photographyblog, AF-C group area, portrait) and `_CTW6597`
    (discuss.pixls.us Play Raw, auto area, ten points); D500 `N5X0015`
    (Exiv2 issue 2193, AF-C, A11); D7500 `0040` (Exiv2 issue 880, AF-C
    group area, B6), `_DSC2182` (discuss.pixls.us, AF-C 3D-tracking, E4)
    and `DSC_0603` (discuss.pixls.us, auto area); D5600 `working.NEF`
    (darktable issue 18157, D3) and signatureedits.com `RAW_0833` (auto
    area). Every D850 / D500 / D5 file is FX or DX uncropped
    (`CropHiSpeed` 11 / 12): no crop-mode phase-detect sample.
  - raw.pixls.us index: its D850, D500, D7500 and D5600 rows are the
    library's copies (manual focus or the center point) plus a D850 medium
    raw and D500 medium / small raws, none described as a crop; not
    downloaded.
  - photographyblog.com `nikon_d7500_review/sample_images`: `curl` answers
    403 (as in Step 7); not worked around.
  - discuss.pixls.us `search.json` (`D7500`, `D7500 NEF`, `D7500 play raw`):
    two first posts attach a NEF; their first 512 KB (in a new scratchpad
    folder) read as a D7000 (topic 45689) and a D7500 in AF-C single area
    on C7, portrait (topic 20322, "High ISO Edit Challenge", CC BY-NC-SA),
    which was downloaded whole (one RAW, 27.6 MB).
- Terms: the library files keep their manifest terms (photographyblog.com
  and issue attachments local verification only, per Trade-offs 1;
  discuss.pixls.us Play Raws CC BY-SA 4.0 or CC BY-NC-SA 4.0;
  signatureedits.com free for personal and commercial use). The topic 20322
  file is CC BY-NC-SA, used for local verification only. None committed.
- Missing: a crop-mode (DX on the D850) phase-detect sample, and any map for
  the 11-point bodies (D3400, D3500).

### Source and license of the maps

- The Lightroom plugin Focus Points, `musselwhizzle/Focus-Points`, cloned
  at commit `117feb997f5d6531cdfe6b55f0cbafab09093ffb` into a new
  scratchpad folder. Its root `LICENSE` is the Apache License 2.0 with the
  appendix's "Copyright 2016 Whizzbang Inc"; the Lua files carry "Original
  work © Whizzbang Inc, ongoing maintenance © 2026 Karsten Gieselmann"; the
  map files name the submitter (capricorn8). No NOTICE file at the root
  (only ImageMagick's under `bin/`), so Apache-2.0 4(d) asks nothing more;
  4(a) and 4(c) are met by shipping the license text with the attribution
  and the provenance in `crates/core/LICENSE-focuspoints`, added to
  `tools/package/notices.sh`, `README.md` / `README.ja.md` and
  `docs/agents/app.md`; 4(b) by the file's "Modification" note (the lines
  rewritten as Rust tuples, no value changed).
- Files taken: `focus_points/nikon/nikon d850.txt`, `nikon d500.txt`,
  `nikon d7500.txt`, `nikon d5500.txt` (the plugin's `NikonDuplicates.lua`
  maps the D5600 to it). The 153-point maps hold only the 55 selectable
  points (odd rows, columns 1, 3, 4, 6, 7, 9, 11, 12, 14, 15, 17); the
  51- and 39-point maps hold every point. Frames: 8256x5504 (D850; its
  JpgFromRaw is 6192x4128, the same field scaled by 3/4), 5568x3712 (D500,
  D7500), 6000x4000 (D5600).
- The index-to-name order is ExifTool's `%afPoints153` / `%afPoints51` /
  `%afPoints39` (`Nikon.pm` of exiftool 13.59), generated by a script from
  the hash literals, not typed; the map tuples were generated the same way
  from the plugin's files.
- The plugin itself reads `AFPointsSelected` / `AFPointsInFocus` on `0101`
  bodies depending on the area mode; the plan's rule (`AFPointsUsed` at
  0x08 only) was kept. On a `0101` file in group or auto area ExifTool also
  prints a second `AFPointsUsed` from 0x1c (the points selected before
  focusing); `exiftool -T` shows that one, so read the 0x08 value with
  `-a -G1 -H`.

### Result per body

- D850 (153-point, `0101`): kept. C11 lands on the groom's chin in `_02`
  and on his shirt below the face in `_04` / `_05` (the same point, the
  couple recomposed), E12 on the bride's mouth in `_03`, and auto area's
  ten points give a 4303x1665 box around the fire ball swinger in
  `_CTW6597`. Center E9 on `_01`, `_22`, `_37`; no point on the manual and
  failed frames (`D850.NEF`, `_07`, `_CTW0159`, `20220808_0020`).
- D500 (153-point, `0101`): kept. A11 lands on the heron's eye in
  `N5X0015`; the photographyblog frames use the center E9.
- D7500 (51-point, `0101`): kept. C7 lands on the football player's face
  mask (topic 20322, single area), B6 on the gecko (`0040`, group area),
  and auto area's box covers the flamenco dancer (`DSC_0603`). The
  3D-tracking frame `_DSC2182` puts E4 on the spray beside the kite
  surfer's shin, about a point width off her; read as the tracking's
  position, since the single-area frame confirms the map. The raw.pixls.us
  frames give the center C6.
- D5600 (39-point, `0100`, the D5500 map): kept. D3 lands on the lit
  pegasus in `working.NEF`, auto area's box covers the motocross rider in
  `RAW_0833`, and the two `0792` / `0793` frames give the center C6.
- Dropped: the D5 (map and samples, but no cameras-docs row, Trade-offs
  5; it gives no point); the 11-point D3400 / D3500 (no map); every other
  DSLR (no map taken, and before the policy cutoff).

### Implementation notes

- `nef::af_point` takes the IFD0 `Model`; on `0100` / `0101` with
  `AFDetectionMethod` 0 it calls `phase_detect_area`, which reads
  `FocusPointSchema` and the schema's `AFPointsUsed` bytes and asks
  `nikonaf::area` for the box covering every point used. A point the map
  does not hold, an index past the schema's names, no point, or a body /
  schema pair without a map gives `None`. The crop handling is shared with
  the position path (a synthetic test moves a D850 E9 into a DX crop).
- `EXTRACTOR_VERSION` 19 -> 20. The cameras docs' D850 and D500 rows gain
  AF point and AF frame size `✓` (the frame is the map's point box); no
  row added for the D7500 or D5600 (Trade-offs 5).
- `todo.md`: removing the Tier 2 checkbox's DSLR clause left it with no
  open clause, and it was the section's last checkbox, so the whole
  `### Core: widen camera support from public sample RAW files` section
  went, per the common rules.
- A stray bare `python -` in a compound command hung on stdin (CLAUDE.md
  says to run Python through `mise x --`); the process was found by its
  start time and killed, and the edits redone with the Edit tool.
- Local checks: `mise run fmt` ran; `mise run ci:local` was refused by the
  session's permission check, as in Steps 3 to 7. Run by hand instead:
  `cargo clippy -p handpic-core --all-targets -- -D warnings` (clean) and
  `cargo test -p handpic-core --lib` (440 passed). The engine's one-line
  `EXTRACTOR_VERSION` change and the link check rest on the PR's GitHub
  checks.

## Step 9

### Samples: M-RAW RAF

- Searched on 2026-11-29, in the plan's order; no M-RAW RAF found that its
  terms let this project download and test with.
- Host library, `D:\photos\samples\RAF` (298 RAFs): `exiftool -FileType`
  prints `RAF` on every one, never `RAF (M-RAW)`.
- raw.pixls.us (`getrepository.php?set=all`, fetched that day): its
  Fujifilm rows are per-body bit depth and compression modes only; no row
  names an HDR or multi-image mode. The only "HDR" rows are HDRMerge DNGs.
- discuss.pixls.us `search.json`, queries `HDR RAF`, `M-RAW`,
  `fujifilm HDR drive`, `three exposures RAF`, `HDR mode raf`: the one
  relevant topic is 45856 ("Feature request: Fujifilm HDR RAF support"),
  read whole: X-T5 HDR files are described, none attached or linked.
- The two leads topic 45856 links: the fujix-forum thread
  `threads/x-t4-hdr-mode-how-to-use-all-three-exposure-data-in-raw.105799`
  answers a non-browser client with a 307 to a `tollbit.` pay-per-crawl
  host, so it was not read; solentsystems.com's `hdrextract` page (the
  `www.` host's certificate does not cover it; the bare host answers) is
  an in-browser tool with no sample file.
- GitHub issue search, terms `HDR RAF`, `M-RAW`, `HDR drive mode fuji`,
  `fujifilm HDR`, `X-T4 HDR`, `X-T5 HDR`, `RAF HDR`, `raf "HDR mode"`,
  `multi-RAW fujifilm`, across GitHub and per repository (darktable,
  rawspeed, LibRaw, RawTherapee, Exiv2, dnglab, HDRMerge, exiftool): no
  issue offering an M-RAW file. Code search for `FUJIFILMM-RAW` finds only
  copies of ExifTool's `FujiFilm.pm` and a Rust port of it. ExifTool's
  `Changes` credits its M-RAW support (12.70, 2023) to private samples.
- `federicocunico/fujifilm_hdr_extractor` (MIT), a merger of X-T5 HDR RAFs:
  its tests read samples from a git-ignored `data/` folder; the repository
  holds only a feature-match fixture, no RAF; no issues.
- `martin-marek/hdr-plus-swift` issue 26 links X-T20 "RAF HDR" files on
  mega.nz, but their owner limited them to "developing and testing HDR
  Plus (code in this repository)": excluded by the terms rule (and an
  X-T20 writes no M-RAW).
- photographyblog.com: the review pages read (WebFetch) list their RAFs,
  but `img.photographyblog.com` answers 403 to a non-browser client, as in
  Steps 3 and 7, so no RAF there could be screened. dpreview's sample
  galleries state only "Reproduction ... without specific written
  permission is prohibited", so the source was skipped (common rules,
  terms table).
- Result: `### Core: M-RAW RAF files are unverified` deleted from
  `todo.md`; `raf.rs` and the guide's RAF section unchanged.

### Samples: non-Sony AF bursts

- A burst here: three or more consecutive frames of one non-Sony body,
  each gap at most `BURST_GAP_MS` (1000 ms, `crates/app/src/burst.rs`),
  each with a trusted AF point.
- Host library: one `exiftool -fast2` pass over `NEF`, `CR3`, `RAF`, `ORF`
  and `DNG` (1596 files) by model and `DateTimeOriginal` +
  `SubSecTimeOriginal`. The only runs of three are the same capture
  converted several times (EOS R6 CR3 + DNGs, 5D Mark III DNG variants,
  Sigma fp, SHIELD Tablet HDR+ frames, no AF point) and the EOS R5 Mark II
  `072A8595` to `_8597` at 1.78 s gaps. No burst.
- fotopolis.pl, the library's 14 non-Sony zips (`CANON-V-RAW`,
  `CANON_R7_RAW`, `Canon-R1-RAW`, `Canon_EOS_R10_RAW`,
  `Canon_EOS_R5_II_RAW`, `EOS_R8_RAW`, `Fujifilm-X-E5-RAW`, `OM5II-RAW`,
  `OM5_RAW`, `OM_System_PEN_RAW`, `RF-85-1-4RAW`, `X-T30iii-RAW`,
  `Z5-II-RAW`, `Z50II_RAW`): each zip's central directory read by HTTP
  range requests (a script in the scratchpad, not the zip), runs of three
  RAW entries within 2 s of DOS time listed. The R7 `0I1A75xx`, R5 II
  `ISO/0N6A147x`, R10 `IMG_046x` and Z50II `DSC_007x` runs grow in size
  frame by frame: ISO series, a few seconds apart. The first 1 MB of the
  R10 `IMG_0557` / `_0559` / `_0561` and R1 `0D3A2189` to `_2198` /
  `_1792` / `_1794` entries, inflated into new scratchpad folders and read
  by `exiftool`: Single-frame shooting with 0.8 to 2.5 s gaps, and the
  R1's one Continuous High+ pair (`0D3A1792`, `_1794`, 0.33 s) has only
  two frames in the zip. No burst. Their OM-1, Z9, Z8, R3 and R6 Mark II
  articles link no RAW zip.
- discuss.pixls.us, queries `burst raw files`, `burst sequence NEF`,
  `burst CR3`, `burst RAF`, `pro capture ORF`, `AF tracking raw sequence`,
  `continuous shooting raw`: Play Raw topics post one frame (32250
  kingfisher RAF, 35905 woodchopping NEF); 26219 links a PowerShot G5 X
  Mark II RAW burst roll (one CR3 holding the frames, split only by a
  third-party tool, a compact outside the cameras docs), so not counted.
- GitHub issue search, `burst RAF samples`, `ProCapture ORF`,
  `burst NEF sequence`: nothing. burst.photo's gallery (hdr-plus-swift)
  offers no RAW download and shows Sony and Nexus bursts only.
- Result: no burst, so `lumascore.patch` was not applied and nothing was
  measured; the "other makes' AF bursts were not checked" sentence of
  `docs/agents/shared-crates.md` stays.
  `### Core: the luma-reuse score's ranking on non-Sony AF bursts is unchecked`
  deleted from `todo.md`.

### Notes

- No file under `crates/` or `docs/agents/` changed; only `todo.md` and
  this plan folder.
- The GitHub search API's 30-per-minute limit was hit once mid-search;
  the remaining queries ran after its reset.
- Local checks: `mise run fmt` ran; `mise run ci:local` was refused by the
  session's permission check, as in Steps 3 to 8. Run by hand instead:
  `lychee --offline --include-fragments` on the three changed Markdown
  files (no error). The full link check rests on the PR's GitHub checks.

## Deferred issues (todo candidates)

- GFX 100 AF point unconfirmed: photographyblog's
  `fujifilm_gfx_100_review` lists 82 RAFs, of which only `_13` is in the
  host library, and its point lies off the subject. Screening the other 81
  by their first 128 KB (the RAF's Exif) needs a request past the site's
  403 for non-browser clients, which this session was refused. With the
  user's approval of that access (or a manual download), screen them for
  `FocusMode` 0 and an off-center `FocusPixel`, check with `handpic-cli
  info` / `focusbox`, and turn the GFX 100 row's AF point `✓` in
  `docs/humans/cameras.md` / `cameras.ja.md` and the RAF section of
  `docs/agents/raw-metadata-parsing.md`. Basis: Step 3 of this plan.
- α7CR face tracking: the 44 α7CR ARWs on photographyblog's
  `sony_a7c_r_review/sample_images` not in the library were not screened
  for `AFTracking` 1 for the same reason. Same files as above plus
  `docs/humans/cameras.md` (the α7CR row's Face tracking). Basis: Step 3.
- Ricoh GR IV Monochrome row: Step 5's search for a GR IV DNG found none,
  but GR IV Monochrome DNGs are linked from public issues (RapidRAW issue
  2214's Google Drive set, `R0003604.DNG`; RapidRAW issue 884's Drive
  folder; darktable issue 20744). That body is outside Step 5's list.
  Verify one with `handpic-cli check` / `info` against `exiftool` and, if
  it works, add a `Ricoh GR IV Monochrome` row to
  `docs/humans/cameras.md` and `docs/humans/cameras.ja.md`. Local
  verification only (Trade-offs 1). Basis: Step 5's sample search.
- OM `AFTargetInfo` portrait on an OM-1 / OM-5: Step 7 read the tag with
  its portrait frame resting on one OM `PEN` sample (`P9020086`, a 7%
  offset) and on its agreement with `AFPointSelected`. photographyblog's
  `om_system_om_1_review/sample_images` lists 99 ORFs (and other OM bodies'
  pages more), but `img.photographyblog.com` answers 403 to non-browser
  clients, so none was screened. With the user's approval of that access
  (or a manual download), screen them for `Orientation` 6 / 8 with an
  off-center `AFFocusArea`, check with `handpic-cli focusbox`, and record
  the result in the ORF section of `docs/agents/raw-metadata-parsing.md`
  (or fix `crates/core/src/orf.rs` if it contradicts). Basis: Step 7.
- `handpic-cli focusbox` draws a point without a frame at a fixed 219x219 in
  the point's own units, which on ORF's 640x480 (or 200x200) grid is a third
  of the frame or more. Scaling the default to the grid would make the
  check images clearer. Files: `crates/cli/src/main.rs` (`focusbox`).
  Basis: Step 7.
- Nikon DSLR crop-mode phase-detect AF point unverified: Step 8 places a
  D850 viewfinder point through the existing `CropHiSpeed` / `CropArea`
  handling (a synthetic test covers it), but no D850 DX-crop sample with a
  phase-detect point was found in the library or on raw.pixls.us. With one
  (`CropHiSpeed` not 11, an `AFPointsUsed` off center), check
  `handpic-cli focusbox` and record it in the `AFInfo2` section of
  `docs/agents/raw-metadata-parsing.md` (or fix `crates/core/src/nef.rs`).
  Basis: Step 8. Files: `crates/core/src/nef.rs`, `crates/core/src/nikonaf.rs`.
