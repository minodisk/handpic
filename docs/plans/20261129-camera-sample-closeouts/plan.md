<plan-guide>
When you start executing this plan, record the in-flight plan path in auto memory (`MEMORY.md`).
After every step's PR is merged, the `develop` skill's wrap-up phase (normally a chore PR, or the same PR as the implementation in single-PR mode) does the archive move and removes the auto memory entry.

Update this file as you go if problems or design changes come up.
Record additional important information (investigation results, design details) in separate files in this folder.
Record what you learn during implementation, and notable events (CI failures, review feedback, plan changes, user intervention), in `learnings.md` as they happen.
After finishing a step, continue to the next without asking the user.
lychee (`mise run lint`) resolves a relative link in `docs/plans/**` from the linking file's own directory, so write links relative to the plan folder (e.g. `../../humans/usage.md`) and put an example path that is not a real link target in backticks.
A plan folder moves under `_archived/` when it completes, so link another plan only at its archived path (`../_archived/<folder>/...`) or link a stable non-plan path, and name a plan still in flight as a backticked path. After rebasing onto a main where plan folders moved, re-run the link check (`mise run ci:local` runs lychee when the branch changed Markdown; `mise run lint` always does).

<pr-rules>
- Include the plan.md update (marking the step done + the Progress entry) in the implementation PR
- Include `Plan: [path]` and `Step: [number]` in the PR description
</pr-rules>
</plan-guide>

# Close the camera todo items that wait for a public sample

## Purpose

Five items of `todo.md` wait for a sample file nobody had: the M-RAW RAF,
the Sony α9 III / α7CR AF point and face tracking, the off-center AF point
of a Nikon crop mode, the luma-reuse ranking on non-Sony AF bursts, and the
remaining checkboxes of "widen camera support from public sample RAW files".
The user's rule for this plan: search again for public samples; where one is
found whose terms allow downloading it and using it for testing, verify and
implement; where none is found, give up and delete the item (or the
checkbox). When the plan is done, every one of those entries is either
verified, with the result in the guide or the cameras docs, or deleted with
its search record in the PR that deleted it.

Target entries, by heading in `todo.md`:

- `### Core: M-RAW RAF files are unverified`
- `### Docs: Sony AF point and face tracking are unconfirmed for lack of samples`
- `### Core: Nikon crop-mode AF point offset is verified only on centered points`
- `### Core: the luma-reuse score's ranking on non-Sony AF bursts is unchecked`
- `### Core: widen camera support from public sample RAW files`: Tier 1,
  Tier 2, Samsung GX10 / GX20, Nikon `AFInfo2` `0100`, Sigma BF

No other todo item is in scope.

## Decisions

Taken on 2026-11-29 before Step 1, each the recommended option of
"Trade-offs and risks":

- Trade-offs 1: files with no explicit license (review-site downloads,
  files attached to or linked from public bug reports, public repositories
  without a license) count for local verification only: read on the host,
  cited by source, never committed.
- Trade-offs 2: the host library `D:\photos\samples` is read in place,
  read-only; only new downloads go to the session scratchpad.
- Trade-offs 3: Step 8 follows option A (the Focus Points plugin's
  Apache-2.0 point maps, verified on the samples, in-policy bodies only).
- Trade-offs 4: Step 2 adds the `SAMSUNG\0` header only if a sample opens,
  and no table row either way.
- Trade-offs 5: no new cameras-table rows for the D5600, D7500 or D5.

## Common rules for every step

- **Search first, in this order**, and stop at the first source that
  settles the item:
  1. The host's sample library `D:\photos\samples` (`ARW`, `NEF`, `CR3`,
     `RAF`, `ORF`, `DNG`; each file's source URL and terms are in its
     `MANIFEST-*.tsv`). Read it in place, read-only; never write there.
  2. raw.pixls.us (index:
     `https://raw.pixls.us/json/getrepository.php?set=all`; files:
     `https://raw.pixls.us/getfile.php/<id>/nice/<name>`; each row also
     links an exiv2 dump, which is enough to screen a file before
     downloading it).
  3. photographyblog.com `reviews/<body>_review/sample_images` (RAW links
     are in the page's HTML; an unknown slug answers 200 with no links).
  4. Other review sites and public sources: dpreview sample galleries,
     imaging-resource, fotopolis.pl, mirrorlesscomparison.com,
     signatureedits.com free RAW photos, discuss.pixls.us (its
     `search.json?q=...` works without a browser), and files attached to
     public issues of darktable, RawTherapee, LibRaw, Exiv2 and dnglab.
     Wikimedia Commons does not accept camera RAW uploads, so it can only
     point at a photographer, not hold a sample.
- **Terms, per source.** Only a file whose terms allow downloading it and
  using it for testing counts. No sample file is ever committed, whatever
  its license; tests use synthetic bytes as `crates/core/src/arw.rs` does.

  | Source | Terms | Use |
  |---|---|---|
  | raw.pixls.us | CC0 | Local verification |
  | signatureedits.com free RAW photos | Free for personal and commercial use per its license page (as the manifest records) | Local verification |
  | photographyblog.com, fotopolis.pl, mirrorlesscomparison.com | Offered as a public download with the review; copyright the site, no explicit license | Local verification only |
  | Files attached to a public issue, or linked from one | Shared by the reporter so developers can reproduce a bug; no explicit license | Local verification only (see Trade-offs 1) |
  | A public GitHub repository without a license | No license | Local verification only (see Trade-offs 1) |
  | dpreview, imaging-resource and any other site | Not read at planning time | Read the page's terms before downloading and quote them in the PR body; skip the source if they do not allow a download for evaluation |

- **Samples are untrusted data.** A new download goes into its own new,
  empty directory under the session scratchpad (`samples/<body>/`), never
  into the repository; scripts live elsewhere; `exiftool` and the CLI get
  the sample path as an argument and run from another directory; Python
  that reads a sample runs with `-I`.
- **Screen before downloading.** A review site's full-size JPEG carries the
  same MakerNote as its RAW, so read the JPEG (or the exiv2 dump) with
  `exiftool` first and download only the RAW files that qualify. At most
  six RAW files per body.
- **Checks.** `exiftool` (13.59 at planning time; re-read every value on the
  file, do not trust the tables below) against `handpic-cli info`, and
  `handpic-cli focusbox <file> <out.png>` for "the point lands on the
  subject". That last check is run by the agent on the Windows host: a shell
  command writes the PNG and the agent reads the image; it needs a local
  release build of `crates/cli` alone and the sample file. No workspace
  build, no load test, no measurement loop: the host is shared (`CLAUDE.md`).
- **PR body.** Every PR has a "Samples" section: where it searched (sites,
  queries, date), what was missing, the terms of each source it used, and
  one line per item or checkbox with either the verified result or the
  deletion.
- **`todo.md`.** Each step's PR edits `todo.md` for its own entries, in
  both outcomes. In `### Core: widen camera support from public sample RAW files`
  a step removes its checkbox, or its clause of the Tier 2 checkbox; the
  step that removes the last clause removes that checkbox, and the step that
  removes the section's last checkbox removes the whole section.
- `docs/humans/cameras.md` and `docs/humans/cameras.ja.md` change together;
  change only the rows and sentences the step touches.
- `EXTRACTOR_VERSION` (`crates/engine/src/index.rs`, 17 at planning time) is
  bumped to the next free number above main's whenever a step changes what
  pass 1 stores, with a sentence in its doc comment
  (`docs/agents/shared-crates.md`, "Bump `EXTRACTOR_VERSION`..."). A
  re-extracted row is written with `faces_extractor = 0`, so pass 2 re-scores
  it and `FACES_VERSION` stays
  (`../_archived/20261128-nikon-crop-af-point/learnings.md`).
- A check that fails and needs more than a small fix is not squeezed into
  the step: record it in `learnings.md` and add a step to this plan.

## Steps

- [x] Step 1: Confirm the Nikon `AFInfo2` `0100` live view position on samples
  - Done when:
    - `handpic-cli info` gives the `AFImageWidth` / `AFImageHeight` /
      `AFAreaXPosition` / `AFAreaYPosition` that `exiftool` reports on the
      `0100` live view samples below, and `focusbox` shows the off-center
      points on the subject.
    - If a body's values differ (see the byte-order note), `nef.rs` is
      fixed, a synthetic-byte test covers the case and `EXTRACTOR_VERSION`
      is bumped; if they agree, no file under `crates/` changes.
    - `docs/agents/raw-metadata-parsing.md` no longer says `0100`'s offsets
      are "unconfirmed by a sample"; it names the samples and the values.
    - The `Nikon AFInfo2 0100's live view position` checkbox is gone from
      `todo.md`.
    - `mise run ci:local` passes where the session runs local checks, and
      the PR's GitHub checks pass.
  - Implementation approach (as far as it is known; omit if unknown):
    - Samples found at planning time (`AFDetectionMethod` 1,
      `FocusPointSchema` 0):

      | Sample | Source | Frame and position |
      |---|---|---|
      | D5600 `DSC_0027.NEF`, `DSC_0028.NEF` | raw.pixls.us ids 1415, 1416 (CC0); copies in the library | 6000x4000 at (3368, 2000) |
      | D750 `D750_tag_signatureeditsco_ASP4949.NEF` | signatureedits.com (library) | 6016x4016 at (2784, 2392) |
      | D750 `D750_tag_alisalahphotographie-...` | signatureedits.com (library) | portrait, 6016x4016 at (3008, 2008) |
      | D5600 `NIKON_D5600_DSC_1718.NEF`, `NIKON_D5600_broken.NEF` | issue attachments (library) | 6000x4000 at (3056, 2408) and (3000, 1584) |
      | D7000 | raw.pixls.us ids 958-961 (CC0) | see below |
      | D300S | raw.pixls.us id 3049 (CC0) | see below |

    - Byte-order note: the exiv2 dumps of the D7000 and D300S samples show
      `AFImageWidth` 16403 and 49168, which are 4928 and 4288 (the bodies'
      widths) with the two bytes swapped, while the D5600 dump reads 6000
      as is. Either exiv2 or the `0100` read uses the wrong byte order on
      those two bodies. Download one D7000 and the D300S file, read them
      with `exiftool`, and compare `info`. ExifTool's `AFInfo2V0100` table
      (`Nikon.pm`) is the reference for what it does.
    - `nef::af_point` reads `0100` at 0x10 gated on `AFDetectionMethod`
      (`crates/core/src/nef.rs`); the crop handling is shared with the
      other versions.
    - The D750, D7000 and D300S are outside the support policy (released
      before 2016); they serve as evidence for the layout only.

- [x] Step 2: Read the lens name of Samsung GX10 / GX20 DNGs, or drop the checkbox
  - Done when (both outcomes):
    - The two samples were opened with `handpic-cli check` and `info`, and
      the result is in the PR body and `learnings.md`.
    - The `Samsung GX10 / GX20 DNGs` checkbox is gone from `todo.md`.
    - `mise run ci:local` passes where the session runs local checks, and
      the PR's GitHub checks pass.
  - Done when, if a sample opens in Handpic (it has a preview Handpic
    takes):
    - `reader::read_metadata` gives a `lens_model` equal to
      `exiftool -LensType` on both, a synthetic-byte test covers a
      `SAMSUNG\0` note, `EXTRACTOR_VERSION` is bumped and the guide's
      Pentax / Ricoh section names the third header.
  - Done when, if neither opens: no file under `crates/` changes; the PR
    body says why (no embedded preview Handpic can use).
  - Implementation approach (as far as it is known; omit if unknown):
    - Samples: raw.pixls.us ids 1165 (GX10, `_G107701.DNG`) and 1537 (GX20,
      `_G205027.DNG`), CC0; copies in the library, plus
      `SAMSUNG_GX20_SG204732.DNG` from an issue attachment. `exiftool -n`
      at planning time: `LensType` `4 246`, `7 223`, `7 230`;
      `PreviewImageLength` 29180, 23277, 25096 bytes, so the preview is
      probably far under the preview width floor.
    - ExifTool handles `SAMSUNG\0` in the same `DNGPrivateData` condition
      as `PENTAX \0` (`Exif.pm` 0xc634). Read the header length, IFD start
      and offset base from `MakerNotes.pm`, not by analogy with the two
      headers `crates/core/src/pentax.rs` reads today.
    - No row is added to the cameras table in either outcome: the GX10
      (2006) and GX20 (2008) are before the policy's cutoff.

- [x] Step 3: Confirm the AF point on samples of the Sony α9 III and α7CR, the Canon EOS R6 and the Fujifilm X-T3 and GFX 100
  - Done when, per body:
    - With a qualifying sample: `info` matches `exiftool`, `focusbox` shows
      the point on the subject, the body's row in both cameras docs turns
      `✓` for what the sample showed (AF point; AF frame size where one is
      recorded; face tracking only when a sample records `AFTracking` 1
      with a valid frame), and the paragraph that calls the body
      unconfirmed is corrected in both files.
    - Without one: the row and the paragraph stay, and the PR body records
      the search.
  - Done when, for the step:
    - `### Docs: Sony AF point and face tracking are unconfirmed for lack of samples`
      is deleted from `todo.md`, and the Tier 2 checkbox loses its EOS R6
      clause and its X-T3 / GFX 100 clause.
    - `docs/agents/raw-metadata-parsing.md`'s sample-limit lines for these
      bodies (the α9 III / α7CR line in the Sony `FocusLocation` section,
      the X-T3 / GFX 100 mentions in the RAF section) say what was
      confirmed.
    - No file under `crates/` changes.
    - `mise run ci:local` passes where the session runs local checks, and
      the PR's GitHub checks pass.
  - Implementation approach (as far as it is known; omit if unknown):
    - Candidates in the library (`exiftool -n`, planning time):

      | Body | File | Values |
      |---|---|---|
      | α7CR | `ILCE-7CR_DSC06479.ARW` (drive link from darktable issue 17817) | `FocusMode` 3 (AF-C), `Orientation` 8, `FocusLocation` 4752x3168 at (3007, 1584), `FocusFrameSize` 728x548, `AFTracking` 0 |
      | α7CR | `ILCE-7CR_sony_a7c_r_30.arw`, `_31.arw` (photographyblog) | DMF, point at the exact center: no evidence |
      | α9 III | nine `ILCE-9M3_DSC001xx.ARW` | all `FocusMode` 0: no evidence |
      | EOS R6 | `Canon_EOS_R6_original.CR3` (RawTherapee issue 6682) | one point in focus at (-438, -154), landscape |
      | EOS R6 | `Canon_EOS_R6_original-2.CR3`, `-3.CR3` | `Orientation` 8 and 6, several points |
      | X-T3 | `X-T3_fujifilm_x_t3_68`, `_70`, `_76`, `_77`, `_83`, `_91.raf` (photographyblog), `X-T3_poc.raf` | `FocusMode` 0; `FocusPixel` (1281, 1008), (3376, 1628, `Orientation` 8), (2984, 757), (2980, 1472), (3135, 1472), (3444, 1781), (3598, 2090) |
      | GFX 100 | `GFX_100_fujifilm_gfx_100_13.raf` (photographyblog) | `FocusMode` 0, `Orientation` 8, `FocusPixel` (2841, 1501) |

    - More on photographyblog: 46 ARWs on `sony_a7c_r_review/sample_images`,
      55 CR3s on `canon_eos_r6_review/sample_images`, 82 RAFs on
      `fujifilm_gfx_100_review/sample_images`. Its α9 III page links no RAW
      file, so the α9 III needs another source (rule 4 of the search
      order); it is the body most likely to end without a sample.
    - The todo asks for an AF-C sample of a person. The AF point and AF
      frame size turn `✓` on any subject the point lands on; say in the
      docs what the sample showed. A person matters only for face tracking.
    - The cameras-doc sentences to correct: the Canon / Nikon paragraph
      (EOS R6 "unconfirmed"), the Fujifilm paragraph (X-T3, GFX 100) and
      the Sony paragraph (α9 III, α7CR), in `cameras.md` and the matching
      one-line paragraphs of `cameras.ja.md`.

- [x] Step 4: Confirm the Nikon Z 8 AF position and the crop-mode mapping on off-center points
  - Done when:
    - On the Z 8 samples, `info` matches `exiftool` and `focusbox` shows
      the point on the subject; the Z 8 row turns `✓` for AF point and AF
      frame size in both cameras docs and the "Nikon Z 8 ... unconfirmed"
      sentence is corrected in both.
    - On the two crop-mode samples whose AF point is off-center, `focusbox`
      shows whether the centered-offset mapping of `nef::af_point` puts the
      point on the subject. If it does, the guide's `AFInfo2` section says
      the mapping is confirmed off-center and names the samples. If
      proportional scaling (or another mapping) fits instead, `nef.rs` is
      switched, its tests are updated, `EXTRACTOR_VERSION` is bumped and
      the guide is corrected.
    - `### Core: Nikon crop-mode AF point offset is verified only on centered points`
      is deleted from `todo.md` and the Tier 2 checkbox loses its Z 8
      clause.
    - `mise run ci:local` passes where the session runs local checks, and
      the PR's GitHub checks pass.
  - Implementation approach (as far as it is known; omit if unknown):
    - Z 8 samples in the library, all `AFInfo2` `0400`,
      `AFCoordinatesAvailable` 1, frame 8256x5504, `Orientation` 1:

      | File | `CropHiSpeed` | AF position |
      |---|---|---|
      | `NIKON_Z_8_DSC_0052.NEF` | FX | (3869, 1879) |
      | `NIKON_Z_8_DSC_0061.NEF` | FX | (4387, 2170) |
      | `NIKON_Z_8_DSC_0083.NEF` | FX | (4646, 2752) |
      | `NIKON_Z_8_DSC_0106.NEF` | FX | (4646, 3625) |
      | `NIKON_Z_8_DSC_7688.NEF` | FX | (2833, 3043) |
      | `NIKON_Z_8_DSC_1558.nef` (darktable issue 18092) | DX: `2 8280 5520 5408 3608 1436 956` | (3570, 1919) |
      | `NIKON_Z_8_DSC_4483.NEF` (darktable issue 17587) | 1:1: `17 8280 5520 5520 5520 1380 0` | (3869, 3043) |

    - The two crop files are the evidence the crop item asks for: with the
      point well off the center, the centered offset and proportional
      scaling give visibly different places. Compute both for each file and
      compare them with the subject in the `focusbox` image.
    - If the scene of a crop file does not show which place is the subject,
      screen the 88 NEFs of photographyblog's `nikon_z8_review/sample_images`
      (and other Z-body pages) for a `CropHiSpeed` crop with an off-center
      point. If none settles it, the crop item is deleted with that record.
    - `NIKON_Z_7_2_my8o6a.nef` is a DX crop with a centered point: no
      evidence.

- [x] Step 5: Verify the Tier 1 DNG bodies and list the ones that work
  - Done when:
    - For each body below with a sample, `handpic-cli check` passes and
      `info` matches `exiftool` on the meta pane's fields; each working
      body has a row in both cameras docs (same row text in both), with the
      sub-second column as the sample recorded it.
    - A body whose sample fails, or whose largest embedded JPEG is too small
      to serve as the preview, gets no row; the PR body says what failed.
    - The Pentax KF and the Ricoh GR IV were searched for (a DNG, not a
      PEF, for the KF); with a sample they are verified like the rest,
      without one the PR body records the search.
    - The Tier 1 checkbox is gone from `todo.md`.
    - No file under `crates/` changes (a parsing failure becomes a new
      step).
    - `mise run ci:local` passes where the session runs local checks, and
      the PR's GitHub checks pass.
  - Implementation approach (as far as it is known; omit if unknown):
    - Samples in the library: Leica M11 (`LEICA_M11_leica_m11_34.dng`),
      Leica Q3 (`LEICA_Q3_20260126_0151.DNG`, `Orientation` 8), Leica Q3 43
      (three), Leica SL3 (nine, eight portrait), Leica SL3-S (three), and
      ProRAW or DNG from the iPhone 13, 13 Pro, 13 Pro Max, 15 Pro, 16 Pro,
      16 Pro Max and 17 Pro Max. More on photographyblog: 29 DNGs for the
      Q3, 188 links for the SL3.
    - Skip software-written DNGs (`iPhone_15_Pro_IMG_5535.linearRGB.lossy.DNG`
      and the like): the row is about what the camera writes.
      `iPhone_16_Pro_Max_UTWY1533.DNG` showed no preview length at planning
      time; expect `no embedded preview` there.
    - Insert the rows next to the existing Leica and Apple rows. The DNG
      paragraph ("The Leica, Pentax, Ricoh, Apple, Google and Samsung
      bodies above write DNG...") already covers them; correct it only if a
      sample contradicts it (for example a recorded AF point).

- [x] Step 6: Check the Sigma BF AF point's three open assumptions
  - Done when, per assumption (portrait orientation, the 1000x667 scale,
    manual focus):
    - Confirmed on a sample: the `SIGMA_BF_AF_GRID_W` doc comment in
      `crates/core/src/arw.rs` and the guide's Sigma section say so and
      name the samples.
    - Contradicted: `arw.rs` is fixed with a synthetic-byte test and
      `EXTRACTOR_VERSION` is bumped.
    - No sample: the PR body records the search and the doc comment keeps
      the assumption, marked as never checked.
  - Done when, for the step:
    - The Sigma BF checkbox is gone from `todo.md`.
    - `mise run ci:local` passes where the session runs local checks, and
      the PR's GitHub checks pass.
  - Implementation approach (as far as it is known; omit if unknown):
    - Samples in the library, from fotopolis.pl's `BF-RAW.zip`:
      `Sigma_BF_BF_00008.DNG`, `BF_00089`, `BF_00127` (`Orientation` 8) and
      `BF_00041` (`Orientation` 1); all write `FocusSetting` `AF`. The zip
      holds more files than these four; list it before downloading any.
    - Portrait: the point is read as unrotated sensor coordinates and
      turned with the image, like Sony's. On the three portrait files,
      `focusbox` shows whether it lands on the subject; if the BF writes
      the point in the display frame instead, the mark is visibly off.
    - Manual focus: needs a file whose `FocusSetting` is not `AF`. If one
      exists, record its spelling and what tag 0x0147 holds; whether to
      drop the point then follows the Sony rule (`trusted_focus`).
    - The open points are listed in
      `../_archived/20260924-sigma-bf-af-point/plan.md`, "Trade-offs and
      risks".

- [x] Step 7: Read the AF point of OM System and Olympus ORF files
  - Done when:
    - `orf::parse` fills `Shot.focus`, and `Shot.focus_frame` when the note
      gives an area, from CameraSettings 0x030a `AFTargetInfo` on the OM
      bodies and 0x0305 `AFPointSelected` on the Olympus bodies; all-zero
      or undefined values give no AF point.
    - The origin and orientation are confirmed by `focusbox` on at least
      one off-center landscape and one portrait sample for each of the two
      tags; a tag that cannot be confirmed is not read, and the PR body
      says so.
    - Synthetic-byte tests cover both tags, a portrait frame, zero and
      undefined values and a note too short for the fields.
    - `EXTRACTOR_VERSION` is bumped.
    - In both cameras docs, the rows of the bodies whose sample landed on
      the subject turn `✓`, and the paragraph "Handpic does not read the AF
      point yet" is rewritten.
    - The guide's ORF section records the frame, origin and orientation as
      measured; `CLAUDE.md`'s layout names the AF read of `orf.rs`; any
      other doc that says ORF has no AF point (`README.md`, `README.ja.md`,
      `docs/humans/raw-formats.md` and its pair: grep) is corrected.
    - The Tier 2 checkbox loses its ORF clause.
    - `mise run ci:local` passes where the session runs local checks, and
      the PR's GitHub checks pass.
  - Implementation approach (as far as it is known; omit if unknown):
    - The design is Step 4 of
      `../_archived/20260930-olympus-orf/plan.md`, skipped then for lack of
      an off-center sample: `AFFrameSize` as `sensor_w` / `sensor_h`, the
      center of `AFFocusArea` when nonzero, else of `AFSelectedArea`, the
      area as the frame; `AFPointSelected` as fractions of a fixed frame.
    - Samples in the library (`exiftool -n`):

      | Tag | Kind | Files |
      |---|---|---|
      | `AFTargetInfo` | landscape, off-center | `OM-1__OM17123.ORF` to `_OM17138.ORF` (for example focus area `198 227 24 18`, `426 194 12 10`, `137 239 70 98` in 640x480), `OM-5_PA100050.ORF` (`115 181 128 96`), `OM-5MarkII_P6150104.ORF` (`104 225 30 30`) |
      | `AFTargetInfo` | portrait | `OM-5MarkII_P6150056.ORF`, `_P6150088.ORF` (`Orientation` 6, but centered): an off-center portrait is still needed, see below |
      | `AFPointSelected` | landscape, off-center | `E-M5MarkIII_PB240241.ORF` (0.43, 0.29), `E-M1MarkII_..._27.orf` (0.50, 0.37), `PEN-F_olympus_pen_f_65.orf` (0.41, 0.34) |
      | `AFPointSelected` | portrait, off-center | `E-M1MarkII_..._34.orf` (0.77, 0.54), `_07`, `_82`, `E-M5MarkIII_B1.ORF` (0.43, 0.50), all `Orientation` 8 |

    - For an off-center portrait from an OM body, screen the 99 ORFs of
      photographyblog's `om_system_om_1_review/sample_images` by their
      JPEGs.
    - Things the samples show that the code has to decide, on the samples:
      - On several OM-1 frames `AFFocusArea` is zero while `AFSelectedArea`
        and `AFPointSelected` are not (`_OM17127`, `_OM17131`, `_OM17133`):
        probably "no focus confirmed". Compare with the image before
        choosing the fallback.
      - On `_OM17134` and `_OM17137` the focus area is a small box inside a
        larger selected area: the focus area is the candidate.
      - The OM bodies also write `AFPointSelected`; where both exist, check
        that they agree before choosing one.
      - Olympus `FocusMode` cannot gate manual focus as read by
        `exiftool -n`: the OM-1 C-AF series reads `10 84`. Read ExifTool's
        `Olympus.pm` for the bit meaning before using it, or do not gate.
    - Offsets in the note are note-relative (absolute in an `OLYMP\0`
      note); reuse the walker `orf.rs` already has. The note is longer than
      the prefix on most bodies, so keep the guide's range-vs-contents rule.
    - A wrong origin scores the wrong part of the frame in pass 2, which is
      worse than no AF point: read only what a sample confirmed.

- [x] Step 8: Place a Nikon DSLR's phase-detect AF point in the frame, or drop the clause
  - Done when (option A of Trade-offs 3, decided):
    - `nef::af_point` maps the points `AFPointsUsed` names to a position
      for the bodies below, through a per-body point map, and gives the
      area covering them as the frame; an empty `AFPointsUsed` still gives
      no AF point.
    - `focusbox` shows the mapped point on the subject on the off-center
      samples of each body covered; a body whose samples do not confirm its
      map is left out.
    - Synthetic-byte tests cover each schema read, several points used,
      an index outside the map and `AFPointsUsed` empty.
    - The source and license of the maps are noted next to the table and in
      the notices the packages ship, as that source's license requires.
    - `EXTRACTOR_VERSION` is bumped; the guide's `AFInfo2` section, the
      D850 / D500 paragraph and rows of both cameras docs and `CLAUDE.md`'s
      layout say what is read.
    - The Tier 2 checkbox loses its DSLR clause; the PR body records which
      schemas and bodies had no map or no sample and were dropped.
    - `mise run ci:local` passes where the session runs local checks, and
      the PR's GitHub checks pass.
  - Done when (option B, only if no body's map is confirmed by its
    samples): no file under `crates/` changes; the Tier 2 checkbox loses
    its DSLR clause; the PR body records what was tried and why no map
    held.
  - Implementation approach (as far as it is known; omit if unknown):
    - The blocker named in the todo, an off-center autofocus sample, no
      longer holds. Off-center phase-detect samples in the library:

      | Body, schema | File | `PrimaryAFPoint` / `AFPointsUsed` |
      |---|---|---|
      | D850, 153-point | `D850_nikon_d850_02.nef`, `_04`, `_05` (photographyblog, AF-C, portrait) | 19, bit set |
      | D500, 153-point | `NIKON_D500_20220130_N5X0015.nef` (Exiv2 issue 2193, AF-C) | 23, bit set |
      | D5, 153-point | `D5_nikon_d5_01.nef`, `_02.nef` (photographyblog, AF-C) | 46 and 77, bit set |
      | D7500, 51-point | `D7500__DSC2182.NEF` (AF-C) | 15, bit set |
      | D5600, 39-point | `NIKON_D5600_working.NEF` (portrait) | 33, bit set |
      | D7200, D750, D810, D4S (51-point, before the policy cutoff) | library and raw.pixls.us ids 832-836, 2029-2036, 2220-2227 | evidence for the 51-point index order only |

    - What is still missing is the geometry: ExifTool names a point (E9,
      C6) but holds no pixel position, and the same module covers different
      parts of an FX and a DX frame. A source exists: the Lightroom "Focus
      Points" plugin (`musselwhizzle/Focus-Points`, Apache-2.0) ships
      per-body maps of point name to center, width and height in the
      body's image frame (`focus_points/nikon/nikon d850.txt`, `d500`,
      `d5`, `d7500`, `d7200`, `d750`, `d5500`, with `NikonDuplicates.lua`
      mapping the D5600 to the D5500's). Confirm its license file before
      taking anything.
    - The index-to-name tables are ExifTool's (`%afPoints153`,
      `%afPoints51`, `%afPoints39` in `Nikon.pm`); the version decides
      where `AFPointsUsed` sits (`AFInfo2V0100` / `AFInfo2V0101`).
    - Use `AFPointsUsed`, never `PrimaryAFPoint` alone: it is written even
      when focus failed (`D850_20220808_0020.NEF` has a primary point and
      no point used).
    - Cover only in-policy bodies with a map and a sample: D850, D500,
      D7500, D5600 (the D5 has samples and a map but no row in the cameras
      docs). The 11-point bodies (D3400, D3500) have no map in that source:
      their part of the clause is dropped with the record.
    - A viewfinder shot in AF-S may be focused and recomposed, so prefer
      the AF-C samples as evidence.
    - A DX crop on an FX body goes through the existing `CropHiSpeed` /
      `CropArea` handling; check one if a sample exists.

- [x] Step 9: Search for an M-RAW RAF and for non-Sony AF bursts; verify what is found, delete the rest
  - Done when, M-RAW:
    - With a sample (`exiftool` prints `FileType` `RAF (M-RAW)`):
      `handpic-cli check` and `info` show the preview, the full-size JPEG
      and the EXIF rows read like a single-image RAF's; the guide's RAF
      section says so and names the sample; a failure is fixed in
      `raf.rs` with a synthetic-byte test and an `EXTRACTOR_VERSION` bump.
    - Without one: the PR body records the search.
    - Either way `### Core: M-RAW RAF files are unverified` is deleted from
      `todo.md`.
  - Done when, bursts:
    - With a burst (three or more consecutive frames of one non-Sony body,
      each with a trusted AF point): the measurement subcommand of
      `lumascore.patch` is applied locally, not committed, and run once per
      burst with `burst_spearman.py one`; the within-burst Spearman and the
      top-frame share are in `docs/agents/shared-crates.md`, replacing "the
      other makes' AF bursts were not checked". If the ranking breaks, that
      is recorded and a step is added to restrict the reuse by make.
    - Without one: the PR body records the search and the sentence in
      `shared-crates.md` stays.
    - Either way
      `### Core: the luma-reuse score's ranking on non-Sony AF bursts is unchecked`
      is deleted from `todo.md`.
  - Done when, for the step: `mise run ci:local` passes where the session
    runs local checks, and the PR's GitHub checks pass.
  - Implementation approach (as far as it is known; omit if unknown):
    - An M-RAW RAF is what Fujifilm's HDR drive mode writes (X-T4, X-T5 and
      their contemporaries): three exposures in one file. ExifTool's
      `FujiFilm.pm`: header word `0x40` is 1, `0x48` / `0x4c` are the
      M-RAW header's offset and length (0x11c on its samples), and the
      header starts with `FUJIFILMM-RAW  `.
    - None exists in the library (words `0x40` to `0x4f` are zero on all
      298 RAFs) or on raw.pixls.us. Leads: discuss.pixls.us topic 45856
      ("Feature request: Fujifilm HDR RAF support", no file attached), the
      fujix-forum thread it links ("X-T4 HDR mode: how to use all three
      exposure data in raw") and solentsystems.com's `hdrextract` page.
      Search terms: "HDR RAF", "HDR drive mode RAF", "three exposures RAF".
    - No non-Sony AF burst exists in the library: no run of three frames
      within 2 s among the NEF, CR3, RAF and ORF files (the nearest is five
      EOS R5 Mark II frames 2 s apart; the `_OM171xx` series is not a
      burst). Review galleries rarely publish consecutive frames; look for
      AF tracking tests that offer their RAW sequence.
    - The measurement and its commands are in
      `../_archived/20261128-af-luma-reuse/luma-reuse.md`; the files
      (`lumascore.patch`, `burst_spearman.py`) are in that folder.

## Trade-offs and risks

1. **Sources with no explicit license (decided: counted for local
   verification).** A file attached to a public bug report, a file in a
   public repository without a license and a review site's download carry
   no license; the library's manifests record them as "test use only". The
   plan counts them for local verification: the file is read on the host,
   its source is cited, nothing is committed. The alternative is to count
   only an explicit license (CC0, the Signature Edits terms). Then the Z 8
   position and the crop-mode check lose their two crop files (darktable
   issues 18092 and 17587) and rest on photographyblog alone, where a
   crop-mode file may not exist, so the crop item would probably be
   deleted; the α7CR loses its only AF-C file, the EOS R6 its three files,
   and the D500 its 153-point sample.
2. **The host library (decided: read in place).** The caller's constraint
   names the session scratchpad for downloads and does not mention
   `D:\photos\samples`. The plan reads the library in place, read-only, as
   earlier plans did, and puts only new downloads in the scratchpad. The
   alternative, downloading every sample again, costs several GB on a
   shared host and can fail where a link has died.
3. **Step 8: the DSLR grid (decided: A).** Option A takes the point maps of
   the Focus Points plugin and verifies them on the samples. It puts an AF
   mark and pass 2's sharpness window on viewfinder shots of the D850,
   D500, D7500 and D5600, from a third party's geometry checked on one to
   three points per body; a wrong map scores the wrong part of the frame,
   which is worse than no AF point. Option B deletes the clause: the
   samples exist, but ExifTool has no geometry and a third-party map is
   declined. In both, the 11-point bodies end deleted.
4. **Step 2: the Samsung bodies (decided: header only if a file opens).**
   They are before the policy cutoff and their previews are probably too
   small to open. The plan adds the header only if a file opens, and no
   table row. The alternatives: add the header regardless (the lens name
   would then show only on error rows), or delete the checkbox without
   looking, as out of policy.
5. **Table rows for DSLR bodies (decided: none added).** The D5600, D7500
   and D5 have no row in the cameras docs. Steps 1 and 8 confirm their AF
   read but do not add rows, since a row also claims the preview and the
   EXIF were verified.
6. **Step 3: a sample that is not a person.** The Sony todo asks for an
   AF-C sample of a person. The one α7CR candidate may show something else;
   the plan turns AF point and AF frame size `✓` on any subject the point
   lands on and leaves face tracking `–` unless a sample records it.
7. **Step 9: a broken ranking grows the scope.** If a burst turns up and
   the luma ranking does not hold, restricting the reuse by make is code
   and a `FACES_VERSION` bump; the plan records the result and adds a step
   rather than doing it in the search step.
8. **Download volume.** Review-site RAW files are 30 to 130 MB each. The
   cap of six per body, after screening the JPEGs, bounds it; a body whose
   six files do not qualify ends as "no sample".
9. **Nine steps.** More than the usual seven, because the request asks for
   a step per item with a sample. Steps 3, 5 and 9 already group entries of
   the same kind.
10. **`EXTRACTOR_VERSION` bumps.** Steps 7 and 8 bump, Steps 1, 2, 4 and 6
    only on a fix. Each bump re-extracts every indexed folder on its next
    open.
11. **Samples can change or disappear.** Every value in this plan was read
    on 2026-11-29 with exiftool 13.59; re-read it on the file.
12. **`todo.md` and the cameras docs change often.** On a conflict keep the
    other session's lines and re-apply this step's.

## Progress

- (2026-11-29) Step 1 complete
- (2026-11-29) Step 2 complete
- (2026-11-29) Step 3 complete
- (2026-11-29) Step 4 complete
- (2026-11-29) Step 5 complete
- (2026-11-29) Step 6 complete
- (2026-11-29) Step 7 complete
- (2026-11-29) Step 8 complete
- (2026-11-29) Step 9 complete
