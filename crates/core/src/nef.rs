//! Read a Nikon NEF into the `Arw` shape the scan, the index and the meta pane
//! already consume. A NEF is a plain TIFF, big-endian on older bodies and
//! little-endian on recent ones, read through the walker `sequence` uses.
//!
//! The embedded JPEGs are the SubIFDs with old-style JPEG compression: the
//! first is the full-size JpgFromRaw, and recent bodies add a later ~1620x1080
//! one, which is the preview. IFD0's own JPEG is a 160x120 thumbnail and the
//! MakerNote's `PreviewIFD` JPEG is at most 640 wide, so neither is used.
//!
//! The AF point comes from the MakerNote's `AFInfo2` on the Z bodies, from
//! a DSLR's live view (contrast-detect) AF and, on the DSLRs `nikonaf` holds
//! a point map for, from the viewfinder (phase-detect) points used, moved
//! into a crop mode's frame by the MakerNote's `CropHiSpeed` and `CropArea`.

use anyhow::{anyhow, Result};

use crate::arw::{Arw, Codec, Embedded, FocusFrame, FocusLocation, Shot};
use crate::exif::{self, integer, TYPE_SHORT};
use crate::nikonaf;
use crate::sequence::{Entry, Tiff};

const TAG_SUB_IFDS: u16 = 0x014a;
const TAG_COMPRESSION: u16 = 0x0103;
const TAG_JPEG_OFFSET: u16 = 0x0201;
const TAG_JPEG_LENGTH: u16 = 0x0202;
const COMPRESSION_OLD_JPEG: u32 = 6;
const TAG_MAKER_NOTE: u16 = 0x927c;
/// A Nikon MakerNote is `Nikon\0` plus four bytes, then a TIFF whose offsets
/// are relative to its own header.
const NIKON_HEADER: &[u8] = b"Nikon\0";
const NIKON_HEADER_LEN: usize = 10;
const TAG_AF_INFO2: u16 = 0x00b7;
/// `AFInfo2`'s `AFCoordinatesAvailable` byte (versions `03xx` and `04xx`): 1
/// when the AF area position is filled in.
const AF_COORDINATES_AVAILABLE: usize = 7;
/// `AFInfo2`'s `AFDetectionMethod` byte (versions `0100` and `0101`): 1 for
/// contrast detect (live view), which writes an AF area position, 0 for
/// phase detect (the viewfinder), which names grid points that `nikonaf`
/// places on the bodies it holds a map for. Any other body's viewfinder shot
/// has no AF point, as one whose `AFPointsUsed` is empty must.
const AF_DETECTION_METHOD: usize = 4;
/// `AFInfo2`'s `FocusPointSchema` byte (versions `0100` and `0101`).
const FOCUS_POINT_SCHEMA: usize = 6;
/// `AFInfo2`'s `AFPointsUsed` bit field (versions `0100` and `0101`).
const AF_POINTS_USED: usize = 8;
const PHASE_DETECT: u8 = 0;
/// `CropHiSpeed`, `int16u[7]`: mode, original width and height, cropped
/// width and height, then the crop's origin.
const TAG_CROP_HI_SPEED: u16 = 0x001b;
/// `CropArea`, `int16u[4]`: left, top, width and height of the crop the
/// embedded JPEGs hold.
const TAG_CROP_AREA: u16 = 0x0045;

/// Parse a NEF (or a prefix of one). A structure that points past `buf` is an
/// error, so a prefix too short to hold IFD0, the Exif IFD (when IFD0 points
/// to one) and the SubIFDs is never taken for a file without embedded JPEGs
/// or with fields silently gone missing. The individual Exif fields stay
/// lenient: an unreadable one is just `None`.
pub fn parse(buf: &[u8]) -> Result<Arw> {
    let tiff = Tiff::new(buf, 0, buf.len())?;
    let ifd0_at = tiff.u32(4)? as usize;
    let ifd0 = tiff.ifd_entries(ifd0_at)?;
    let mut shot = Shot::default();
    let (orientation, exif_ifd) = exif::read_ifd0(&tiff, &ifd0, &mut shot);
    if let Some(at) = exif_ifd {
        let entries = tiff.ifd_entries(at)?;
        // The next-IFD link ends the IFD, so the inline values are in `buf` too.
        tiff.u32(at + 2 + 12 * entries.len())?;
        exif::read_exif_ifd(&tiff, &entries, &mut shot);
        if let Some((focus, frame)) = af_point(buf, &tiff, &entries, shot.model.as_deref())? {
            shot.focus = Some(focus);
            shot.focus_frame = frame;
        }
    }

    let mut jpegs = Vec::new();
    for at in sub_ifds(&tiff, &ifd0)? {
        let entries = tiff.ifd_entries(at)?;
        // The next-IFD link ends the IFD, so the inline values are in `buf` too.
        tiff.u32(at + 2 + 12 * entries.len())?;
        jpegs.extend(jpeg(&tiff, &entries));
    }
    let full = jpegs.first().copied();
    let preview = if jpegs.len() > 1 {
        jpegs.last().copied()
    } else {
        full
    };

    Ok(Arw {
        preview,
        full,
        orientation,
        shot,
        hevc: false,
    })
}

/// The SubIFD offsets. A single one rides in the entry itself; more are an
/// array at the offset the entry carries.
fn sub_ifds(tiff: &Tiff, ifd0: &[Entry]) -> Result<Vec<usize>> {
    let Some(e) = ifd0.iter().find(|e| e.tag == TAG_SUB_IFDS) else {
        return Ok(Vec::new());
    };
    if e.count == 1 {
        return Ok(vec![tiff.u32(e.value_field)? as usize]);
    }
    let array = tiff.u32(e.value_field)? as usize;
    (0..e.count as usize)
        .map(|i| Ok(tiff.u32(array + i * 4)? as usize))
        .collect()
}

/// The AF area of the MakerNote's `AFInfo2`, as written by the Z bodies
/// (versions `03xx` and `04xx`) and by the DSLRs' contrast-detect AF
/// (versions `0100` and `0101`): its center and size in the `AFImage` frame,
/// which is the unrotated image with the origin at the top left. A DSLR's
/// phase-detect AF (versions `0100` and `0101`) names grid points instead,
/// which `phase_detect_area` places on the bodies `model` names a map for.
/// `None` when the body wrote no position (auto-area before a focus lock, a
/// phase-detect AF with no point used or on a body without a map).
///
/// A crop mode (DX on an FX body, 1:1, 16:9) keeps the `AFImage` frame at the
/// uncropped size while the JPEGs hold the sensor's center, unscaled, so the
/// point is moved into the crop by the centered offset and the frame becomes
/// the crop's size; a point outside the crop is no AF point.
fn af_point(
    buf: &[u8],
    tiff: &Tiff,
    exif: &[Entry],
    model: Option<&str>,
) -> Result<Option<(FocusLocation, Option<FocusFrame>)>> {
    let Some(e) = exif.iter().find(|e| e.tag == TAG_MAKER_NOTE) else {
        return Ok(None);
    };
    let len = e.count as usize;
    if len <= NIKON_HEADER_LEN {
        return Ok(None);
    }
    let Ok(at) = tiff.u32(e.value_field) else {
        return Ok(None);
    };
    let at = at as usize;
    // The MakerNote's declared length running past `buf` (including the
    // header itself, when `buf` is a prefix too short to hold it) is an
    // error, not a note to silently skip: the header can be a Nikon one that
    // is simply cut off, and treating a cut-off note as "no AF point" would
    // let the reader cache that miss under the current `EXTRACTOR_VERSION`
    // instead of retrying with the whole file.
    let end = at
        .checked_add(len)
        .filter(|&end| end <= buf.len())
        .ok_or_else(|| anyhow!("Nikon MakerNote out of range"))?;
    if &buf[at..at + NIKON_HEADER.len()] != NIKON_HEADER {
        return Ok(None);
    }
    let Ok(note) = Tiff::new(buf, at + NIKON_HEADER_LEN, end) else {
        return Ok(None);
    };
    let Ok(entries) = note.u32(4).and_then(|ifd0| note.ifd_entries(ifd0 as usize)) else {
        return Ok(None);
    };
    let Some(e) = entries.iter().find(|e| e.tag == TAG_AF_INFO2) else {
        return Ok(None);
    };
    let Ok(info) = note.u32(e.value_field) else {
        return Ok(None);
    };
    let info = info as usize;
    let Ok(version) = note.bytes(info, 4) else {
        return Ok(None);
    };
    let (base, flag) = match version {
        b"0100" => (0x10, AF_DETECTION_METHOD),
        b"0101" => (0x46, AF_DETECTION_METHOD),
        b"0300" | b"0301" => (0x2a, AF_COORDINATES_AVAILABLE),
        b"0400" | b"0401" | b"0402" => (0x3e, AF_COORDINATES_AVAILABLE),
        _ => return Ok(None),
    };
    let Ok(&[available]) = note.bytes(info + flag, 1) else {
        return Ok(None);
    };
    let (focus, frame) = if flag == AF_DETECTION_METHOD && available == PHASE_DETECT {
        let Some((focus, frame)) =
            model.and_then(|model| phase_detect_area(&note, info, e.count as usize, model))
        else {
            return Ok(None);
        };
        (focus, Some(frame))
    } else {
        if (e.count as usize) < base + 12 || available != 1 {
            return Ok(None);
        }
        let v = |i: usize| note.u16(info + base + 2 * i).ok();
        let (Some(sensor_w), Some(sensor_h), Some(x), Some(y)) = (v(0), v(1), v(2), v(3)) else {
            return Ok(None);
        };
        if sensor_w == 0 || sensor_h == 0 || (x == 0 && y == 0) {
            return Ok(None);
        }
        let frame = v(4)
            .zip(v(5))
            .filter(|&(w, h)| w > 0 && h > 0)
            .map(|(width, height)| FocusFrame { width, height });
        (
            FocusLocation {
                sensor_w,
                sensor_h,
                x,
                y,
            },
            frame,
        )
    };
    let FocusLocation {
        mut sensor_w,
        mut sensor_h,
        mut x,
        mut y,
    } = focus;
    if let Some((crop_w, crop_h)) = crop(&note, &entries).filter(|&(w, h)| {
        w > 0 && h > 0 && w <= sensor_w && h <= sensor_h && (w < sensor_w || h < sensor_h)
    }) {
        let (dx, dy) = ((sensor_w - crop_w) / 2, (sensor_h - crop_h) / 2);
        if x < dx || y < dy || x - dx >= crop_w || y - dy >= crop_h {
            return Ok(None);
        }
        (sensor_w, sensor_h, x, y) = (crop_w, crop_h, x - dx, y - dy);
    }
    Ok(Some((
        FocusLocation {
            sensor_w,
            sensor_h,
            x,
            y,
        },
        frame,
    )))
}

/// The area covering the viewfinder points `AFPointsUsed` names, in the
/// full-size JPEG's frame, on a body `nikonaf` holds a map for. `len` is the
/// `AFInfo2` entry's length.
fn phase_detect_area(
    note: &Tiff,
    info: usize,
    len: usize,
    model: &str,
) -> Option<(FocusLocation, FocusFrame)> {
    let &[schema] = note.bytes(info + FOCUS_POINT_SCHEMA, 1).ok()? else {
        return None;
    };
    let n = nikonaf::used_len(model, schema)?;
    if len < AF_POINTS_USED + n {
        return None;
    }
    let used = note.bytes(info + AF_POINTS_USED, n).ok()?;
    nikonaf::area(model, schema, used)
}

/// The crop's width and height, when `CropHiSpeed` declares one (the cropped
/// size no larger than the original on either side and smaller on one) and
/// `CropArea` is readable. An uncropped body can still hold a JpgFromRaw
/// smaller than the `AFImage` frame, which this leaves alone.
fn crop(note: &Tiff, entries: &[Entry]) -> Option<(u16, u16)> {
    let hi = shorts(note, entries, TAG_CROP_HI_SPEED, 7)?;
    let (ow, oh, cw, ch) = (hi[1], hi[2], hi[3], hi[4]);
    if cw > ow || ch > oh || (cw == ow && ch == oh) {
        return None;
    }
    let area = shorts(note, entries, TAG_CROP_AREA, 4)?;
    Some((area[2], area[3]))
}

/// The `n` SHORT values of `tag`, which sit at the offset the entry carries
/// (`n` above 2).
fn shorts(note: &Tiff, entries: &[Entry], tag: u16, n: usize) -> Option<Vec<u16>> {
    let e = entries.iter().find(|e| e.tag == tag)?;
    if e.typ != TYPE_SHORT || e.count as usize != n {
        return None;
    }
    let at = note.u32(e.value_field).ok()? as usize;
    (0..n).map(|i| note.u16(at + 2 * i).ok()).collect()
}

fn jpeg(tiff: &Tiff, entries: &[Entry]) -> Option<Embedded> {
    let int = |tag| {
        entries
            .iter()
            .find(|e| e.tag == tag)
            .and_then(|e| integer(tiff, e))
    };
    if int(TAG_COMPRESSION)? != COMPRESSION_OLD_JPEG {
        return None;
    }
    let length = int(TAG_JPEG_LENGTH)? as usize;
    (length > 0).then_some(Embedded {
        offset: int(TAG_JPEG_OFFSET)? as usize,
        length,
        codec: Codec::Jpeg,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::arw::Rational;
    use crate::exif::*;
    use crate::jpeg::tests::{Field, W};

    const TAG_NEW_SUBFILE_TYPE: u16 = 0x00fe;
    const COMPRESSION_NEF: u16 = 34713;
    const TYPE_UNDEFINED: u16 = 7;

    /// An `AFInfo2` of `version` with the AF image size, the area center and
    /// the area size at `base`, and `AFCoordinatesAvailable` (`AFDetectionMethod`
    /// for `01xx`) set to `available`.
    pub(crate) fn af_info2(w: &W, version: &[u8; 4], available: u8, values: [u16; 6]) -> Field {
        let base = match &version[..2] {
            b"01" if version[3] == b'0' => 0x10,
            b"01" => 0x46,
            b"04" => 0x3e,
            _ => 0x2a,
        };
        let mut v = vec![0u8; base + 12 + 8];
        v[..4].copy_from_slice(version);
        if version[1] == b'1' {
            v[AF_DETECTION_METHOD] = available;
        } else {
            v[AF_DETECTION_METHOD] = 2;
            v[AF_COORDINATES_AVAILABLE] = available;
        }
        for (i, x) in values.iter().enumerate() {
            v[base + 2 * i..base + 2 * i + 2].copy_from_slice(&w.u16(*x));
        }
        (TAG_AF_INFO2, TYPE_UNDEFINED, v.len() as u32, v)
    }

    fn shorts_field(w: &W, tag: u16, values: &[u16]) -> Field {
        let v = values.iter().flat_map(|x| w.u16(*x)).collect();
        (tag, TYPE_SHORT, values.len() as u32, v)
    }

    /// A `CropHiSpeed` from the original size to the cropped one.
    fn crop_hi_speed(w: &W, original: (u16, u16), cropped: (u16, u16)) -> Field {
        let values = [1, original.0, original.1, cropped.0, cropped.1, 0, 0];
        shorts_field(w, TAG_CROP_HI_SPEED, &values)
    }

    /// A `CropArea` of `width` x `height`.
    fn crop_area(w: &W, width: u16, height: u16) -> Field {
        shorts_field(w, TAG_CROP_AREA, &[8, 8, width, height])
    }

    /// A Nikon MakerNote: the header, then a TIFF in `w`'s byte order holding
    /// `fields` in its IFD0.
    pub(crate) fn maker_note(w: &W, fields: &[Field]) -> Field {
        let mut v = NIKON_HEADER.to_vec();
        v.extend_from_slice(&[0x02, 0x10, 0, 0]);
        v.extend_from_slice(&w.tiff(fields, &[]));
        (TAG_MAKER_NOTE, TYPE_UNDEFINED, v.len() as u32, v)
    }

    fn af(file: &W, note: &W, fields: &[Field]) -> Shot {
        let buf = nef(
            file,
            &[file.short(TAG_ORIENTATION, 8)],
            &[maker_note(note, fields)],
            &[jpeg_sub(file, 1000, 900)],
        );
        parse(&buf).unwrap().shot
    }

    /// One IFD whose values all fit in their entries, with no next IFD.
    fn ifd(w: &W, fields: &[Field]) -> Vec<u8> {
        let mut out = w.u16(fields.len() as u16).to_vec();
        for (tag, typ, count, bytes) in fields {
            assert!(bytes.len() <= 4);
            out.extend_from_slice(&w.u16(*tag));
            out.extend_from_slice(&w.u16(*typ));
            out.extend_from_slice(&w.u32(*count));
            let mut inline = bytes.clone();
            inline.resize(4, 0);
            out.extend_from_slice(&inline);
        }
        out.extend_from_slice(&w.u32(0));
        out
    }

    /// A NEF-shaped TIFF: IFD0 plus a SubIFDs entry, the Exif IFD, then the
    /// SubIFDs themselves.
    pub(crate) fn nef(w: &W, ifd0: &[Field], exif: &[Field], subs: &[Vec<Field>]) -> Vec<u8> {
        let build = |at: usize| {
            let mut offsets = Vec::new();
            let mut next = at;
            for sub in subs {
                offsets.extend_from_slice(&w.u32(next as u32));
                next += 2 + 12 * sub.len() + 4;
            }
            let mut fields = ifd0.to_vec();
            fields.push((TAG_SUB_IFDS, TYPE_LONG, subs.len() as u32, offsets));
            w.tiff(&fields, exif)
        };
        let mut out = build(0);
        out = build(out.len());
        for sub in subs {
            out.extend_from_slice(&ifd(w, sub));
        }
        out
    }

    pub(crate) fn jpeg_sub(w: &W, offset: usize, length: usize) -> Vec<Field> {
        vec![
            w.long(TAG_NEW_SUBFILE_TYPE, 1),
            w.short(TAG_COMPRESSION, COMPRESSION_OLD_JPEG as u16),
            w.long(TAG_JPEG_OFFSET, offset as u32),
            w.long(TAG_JPEG_LENGTH, length as u32),
        ]
    }

    fn raw_sub(w: &W) -> Vec<Field> {
        vec![
            w.long(TAG_NEW_SUBFILE_TYPE, 0),
            w.short(TAG_COMPRESSION, COMPRESSION_NEF),
        ]
    }

    fn at(e: Option<Embedded>) -> Option<(usize, usize)> {
        e.map(|e| (e.offset, e.length))
    }

    #[test]
    fn the_first_jpeg_sub_ifd_is_full_and_a_later_one_the_preview() {
        for le in [true, false] {
            let w = W(le);
            let thumbnail = [w.long(TAG_JPEG_OFFSET, 3000), w.long(TAG_JPEG_LENGTH, 100)];
            let subs = [
                jpeg_sub(&w, 1000, 900),
                raw_sub(&w),
                jpeg_sub(&w, 2000, 500),
            ];
            let a = parse(&nef(&w, &thumbnail, &[], &subs)).unwrap();
            assert_eq!(at(a.full), Some((1000, 900)), "le {le}");
            assert_eq!(at(a.preview), Some((2000, 500)), "le {le}");
        }
    }

    #[test]
    fn a_lone_jpeg_sub_ifd_is_both_preview_and_full() {
        for le in [true, false] {
            let w = W(le);
            for subs in [
                vec![jpeg_sub(&w, 1000, 900)],
                vec![jpeg_sub(&w, 1000, 900), raw_sub(&w)],
            ] {
                let a = parse(&nef(&w, &[], &[], &subs)).unwrap();
                assert_eq!(at(a.full), Some((1000, 900)), "le {le}");
                assert_eq!(at(a.preview), Some((1000, 900)), "le {le}");
            }
        }
    }

    #[test]
    fn ifd0_s_thumbnail_is_never_the_preview() {
        let w = W(false);
        let thumbnail = [
            w.short(TAG_COMPRESSION, COMPRESSION_OLD_JPEG as u16),
            w.long(TAG_JPEG_OFFSET, 3000),
            w.long(TAG_JPEG_LENGTH, 100),
        ];
        let a = parse(&nef(&w, &thumbnail, &[], &[raw_sub(&w)])).unwrap();
        assert!(a.preview.is_none() && a.full.is_none());
    }

    #[test]
    fn reads_the_ifd0_and_exif_fields() {
        for le in [true, false] {
            let w = W(le);
            let buf = nef(
                &w,
                &[
                    w.ascii(TAG_MAKE, "NIKON CORPORATION"),
                    w.ascii(TAG_MODEL, "NIKON Z 9"),
                    w.short(TAG_ORIENTATION, 8),
                ],
                &[
                    w.ascii(TAG_DATE_TIME_ORIGINAL, "2022:02:05 13:48:11"),
                    w.ascii(TAG_SUB_SEC_TIME_ORIGINAL, "45"),
                    w.rational(TAG_F_NUMBER, 900, 100),
                    w.short(TAG_ISO, 64),
                ],
                &[jpeg_sub(&w, 1000, 900)],
            );
            let a = parse(&buf).unwrap();
            let s = &a.shot;
            assert_eq!(a.orientation, 8, "le {le}");
            assert_eq!(s.make.as_deref(), Some("NIKON CORPORATION"));
            assert_eq!(s.model.as_deref(), Some("NIKON Z 9"));
            assert_eq!(s.capture_time.as_deref(), Some("2022:02:05 13:48:11"));
            assert_eq!(s.subsec.as_deref(), Some("45"));
            assert_eq!(s.f_number, Some(Rational { num: 900, den: 100 }));
            assert_eq!(s.iso, Some(64));
            assert!(s.focus.is_none() && s.focus_frame.is_none());
        }
    }

    #[test]
    fn reads_the_af_area_of_a_z_body_s_af_info2() {
        for (file, note) in [(true, true), (true, false), (false, false)] {
            let (file, note) = (W(file), W(note));
            for version in [b"0300", b"0301", b"0400", b"0401", b"0402"] {
                let values = [5568, 3712, 3776, 1741, 552, 540];
                let s = af(&file, &note, &[af_info2(&note, version, 1, values)]);
                assert_eq!(
                    s.focus,
                    Some(FocusLocation {
                        sensor_w: 5568,
                        sensor_h: 3712,
                        x: 3776,
                        y: 1741,
                    }),
                    "{version:?} le {}/{}",
                    file.0,
                    note.0
                );
                assert_eq!(
                    s.focus_frame,
                    Some(FocusFrame {
                        width: 552,
                        height: 540,
                    })
                );
            }
        }
    }

    #[test]
    fn reads_the_contrast_detect_af_area_of_a_dslr_s_af_info2() {
        for (file, note) in [(true, true), (true, false), (false, false)] {
            let (file, note) = (W(file), W(note));
            for version in [b"0100", b"0101"] {
                let values = [5568, 3712, 3077, 2427, 588, 500];
                let s = af(&file, &note, &[af_info2(&note, version, 1, values)]);
                assert_eq!(
                    s.focus,
                    Some(FocusLocation {
                        sensor_w: 5568,
                        sensor_h: 3712,
                        x: 3077,
                        y: 2427,
                    }),
                    "{version:?} le {}/{}",
                    file.0,
                    note.0
                );
                assert_eq!(
                    s.focus_frame,
                    Some(FocusFrame {
                        width: 588,
                        height: 500,
                    })
                );
            }
        }
    }

    /// A phase-detect `AFInfo2` of `version` in `schema` whose `AFPointsUsed`
    /// sets the bits of the 1-based point indices `points`.
    fn phase_info2(w: &W, version: &[u8; 4], schema: u8, points: &[usize]) -> Field {
        let (tag, typ, count, mut v) = af_info2(w, version, 0, [0; 6]);
        v[5] = 1;
        v[FOCUS_POINT_SCHEMA] = schema;
        for &p in points {
            v[AF_POINTS_USED + (p - 1) / 8] |= 1 << ((p - 1) % 8);
        }
        (tag, typ, count, v)
    }

    fn phase_af(file: &W, note: &W, model: &str, fields: &[Field]) -> Shot {
        let buf = nef(
            file,
            &[file.ascii(TAG_MODEL, model), file.short(TAG_ORIENTATION, 8)],
            &[maker_note(note, fields)],
            &[jpeg_sub(file, 1000, 900)],
        );
        parse(&buf).unwrap().shot
    }

    fn located(sensor: (u16, u16), at: (u16, u16), size: (u16, u16)) -> Shot {
        Shot {
            focus: Some(FocusLocation {
                sensor_w: sensor.0,
                sensor_h: sensor.1,
                x: at.0,
                y: at.1,
            }),
            focus_frame: Some(FocusFrame {
                width: size.0,
                height: size.1,
            }),
            ..Shot::default()
        }
    }

    #[test]
    fn places_the_phase_detect_point_used_of_each_mapped_body() {
        for (file, note) in [(true, true), (true, false), (false, false)] {
            let (file, note) = (W(file), W(note));
            for (model, version, schema, point, want) in [
                // A11 of the 153-point schema.
                (
                    "NIKON D850",
                    b"0101",
                    7,
                    23,
                    located((8256, 5504), (4554, 1928), (157, 152)),
                ),
                (
                    "NIKON D500",
                    b"0101",
                    7,
                    23,
                    located((5568, 3712), (3224, 1006), (170, 170)),
                ),
                // E4 of the 51-point schema.
                (
                    "NIKON D7500",
                    b"0101",
                    1,
                    15,
                    located((5568, 3712), (2398, 2588), (304, 242)),
                ),
                // D3 of the 39-point schema.
                (
                    "NIKON D5600",
                    b"0100",
                    3,
                    33,
                    located((6000, 4000), (1915, 2470), (250, 250)),
                ),
            ] {
                let s = phase_af(
                    &file,
                    &note,
                    model,
                    &[phase_info2(&note, version, schema, &[point])],
                );
                assert_eq!(
                    (s.focus, s.focus_frame),
                    (want.focus, want.focus_frame),
                    "{model} le {}/{}",
                    file.0,
                    note.0
                );
            }
        }
    }

    #[test]
    fn several_points_used_give_the_area_covering_them() {
        let w = W(true);
        // E9 and C11.
        let s = phase_af(
            &w,
            &w,
            "NIKON D850",
            &[phase_info2(&w, b"0101", 7, &[1, 21])],
        );
        let want = located((8256, 5504), (4341, 2546), (583, 564));
        assert_eq!((s.focus, s.focus_frame), (want.focus, want.focus_frame));
    }

    #[test]
    fn a_phase_detect_point_moves_into_a_crop() {
        let w = W(false);
        let s = phase_af(
            &w,
            &w,
            "NIKON D850",
            &[
                crop_hi_speed(&w, (8288, 5520), (5520, 3680)),
                crop_area(&w, 5504, 3664),
                phase_info2(&w, b"0101", 7, &[1]),
            ],
        );
        let want = located((5504, 3664), (2752, 1832), (157, 152));
        assert_eq!((s.focus, s.focus_frame), (want.focus, want.focus_frame));
    }

    #[test]
    fn a_phase_detect_af_info2_without_a_mapped_point_gives_no_af_point() {
        let w = W(true);
        for (model, version, schema, points) in [
            // Nothing used.
            ("NIKON D850", b"0101", 7, vec![]),
            ("NIKON D5600", b"0100", 3, vec![]),
            // B2, a 153-point index the 55-point map does not hold, alone
            // and next to a mapped one.
            ("NIKON D850", b"0101", 7, vec![139]),
            ("NIKON D500", b"0101", 7, vec![1, 139]),
            // Past the schema's last index.
            ("NIKON D850", b"0101", 7, vec![154]),
            ("NIKON D7500", b"0101", 1, vec![52]),
            ("NIKON D5600", b"0100", 3, vec![1, 40]),
            // A body or a schema without a map.
            ("NIKON D5", b"0101", 7, vec![1]),
            ("NIKON D3400", b"0101", 2, vec![1]),
            ("NIKON D850", b"0101", 1, vec![1]),
            ("NIKON D7500", b"0101", 7, vec![1]),
        ] {
            let s = phase_af(&w, &w, model, &[phase_info2(&w, version, schema, &points)]);
            assert!(
                s.focus.is_none() && s.focus_frame.is_none(),
                "{model} {points:?}"
            );
        }

        let s = af(&w, &w, &[phase_info2(&w, b"0101", 7, &[1])]);
        assert!(s.focus.is_none(), "no Model");

        let mut short = phase_info2(&w, b"0101", 7, &[1]);
        short.3.truncate(AF_POINTS_USED + 19);
        short.2 = short.3.len() as u32;
        let s = phase_af(&w, &w, "NIKON D850", &[short]);
        assert!(s.focus.is_none(), "a short AFInfo2");
    }

    #[test]
    fn an_af_area_without_a_size_has_no_frame() {
        let w = W(true);
        let s = af(
            &w,
            &w,
            &[af_info2(&w, b"0301", 1, [6048, 4024, 3024, 1160, 0, 0])],
        );
        assert!(s.focus.is_some());
        assert!(s.focus_frame.is_none());
    }

    #[test]
    fn an_af_info2_without_a_position_gives_no_af_point() {
        let w = W(true);
        let values = [8256, 5504, 4905, 2461, 291, 323];
        for fields in [
            vec![af_info2(&w, b"0400", 0, values)],
            vec![af_info2(&w, b"0301", 1, [8256, 5504, 0, 0, 291, 323])],
            vec![af_info2(&w, b"0301", 1, [0, 0, 4905, 2461, 291, 323])],
            vec![af_info2(&w, b"0101", 0, values)],
            vec![af_info2(&w, b"0100", 0, values)],
            vec![af_info2(&w, b"0101", 1, [5568, 3712, 0, 0, 588, 500])],
            vec![af_info2(&w, b"0200", 1, values)],
            vec![w.short(TAG_ORIENTATION, 1)],
        ] {
            let s = af(&w, &w, &fields);
            assert!(s.focus.is_none() && s.focus_frame.is_none());
        }

        for (version, base) in [(b"0301", 0x2a), (b"0100", 0x10), (b"0101", 0x46)] {
            let mut short = af_info2(&w, version, 1, values);
            short.3.truncate(base + 10);
            short.2 = short.3.len() as u32;
            assert!(
                af(&w, &w, &[short]).focus.is_none(),
                "a short {version:?} AFInfo2"
            );
        }

        let (tag, typ, _, mut v) = maker_note(&w, &[af_info2(&w, b"0301", 1, values)]);
        v[..6].copy_from_slice(b"Other\0");
        let buf = nef(
            &w,
            &[],
            &[(tag, typ, v.len() as u32, v)],
            &[jpeg_sub(&w, 1000, 900)],
        );
        assert!(
            parse(&buf).unwrap().shot.focus.is_none(),
            "not a Nikon note"
        );
    }

    #[test]
    fn a_maker_note_with_a_bad_inner_tiff_header_has_no_af_point() {
        let w = W(true);
        let (tag, typ, count, mut v) = maker_note(&w, &[af_info2(&w, b"0301", 1, values())]);
        // Corrupt the inner TIFF's byte order marker, right after the
        // `Nikon\0` header and its four following bytes, so the note is
        // fully inside `buf` but `Tiff::new` fails to construct it.
        v[NIKON_HEADER_LEN] = b'X';
        v[NIKON_HEADER_LEN + 1] = b'X';
        let buf = nef(&w, &[], &[(tag, typ, count, v)], &[jpeg_sub(&w, 1000, 900)]);
        let a = parse(&buf).unwrap();
        assert!(a.shot.focus.is_none() && a.shot.focus_frame.is_none());
        assert_eq!(at(a.full), Some((1000, 900)));
        assert_eq!(at(a.preview), Some((1000, 900)));
    }

    #[test]
    fn a_crop_mode_moves_the_af_point_into_the_crop() {
        for (file, note) in [(true, true), (true, false), (false, false)] {
            let (file, note) = (W(file), W(note));
            let s = af(
                &file,
                &note,
                &[
                    crop_hi_speed(&note, (6064, 4040), (3984, 2656)),
                    crop_area(&note, 3984, 2656),
                    af_info2(&note, b"0401", 1, [6048, 4032, 4000, 1000, 300, 200]),
                ],
            );
            assert_eq!(
                s.focus,
                Some(FocusLocation {
                    sensor_w: 3984,
                    sensor_h: 2656,
                    x: 2968,
                    y: 312,
                }),
                "le {}/{}",
                file.0,
                note.0
            );
            assert_eq!(
                s.focus_frame,
                Some(FocusFrame {
                    width: 300,
                    height: 200,
                })
            );
        }
    }

    #[test]
    fn a_point_outside_the_crop_gives_no_af_point() {
        let w = W(false);
        for (x, y) in [(1031, 2016), (3023, 687), (5016, 2016), (3023, 3344)] {
            let s = af(
                &w,
                &w,
                &[
                    crop_hi_speed(&w, (6064, 4040), (3984, 2656)),
                    crop_area(&w, 3984, 2656),
                    af_info2(&w, b"0401", 1, [6048, 4032, x, y, 300, 200]),
                ],
            );
            assert!(s.focus.is_none() && s.focus_frame.is_none(), "({x}, {y})");
        }
    }

    #[test]
    fn an_uncropped_or_unreadable_crop_leaves_the_frame() {
        let w = W(true);
        let values = [6048, 4024, 1512, 580, 300, 200];
        let unchanged = Some(FocusLocation {
            sensor_w: 6048,
            sensor_h: 4024,
            x: 1512,
            y: 580,
        });
        let mut wrong_type = crop_area(&w, 3984, 2656);
        wrong_type.1 = TYPE_LONG;
        for crop in [
            vec![crop_hi_speed(&w, (6064, 4040), (6064, 4040))],
            vec![
                crop_hi_speed(&w, (6064, 4040), (6064, 4040)),
                crop_area(&w, 3024, 2016),
            ],
            vec![crop_hi_speed(&w, (6064, 4040), (3984, 2656))],
            vec![crop_hi_speed(&w, (6064, 4040), (3984, 2656)), wrong_type],
            vec![
                crop_hi_speed(&w, (6064, 4040), (3984, 2656)),
                shorts_field(&w, TAG_CROP_AREA, &[0, 0, 3984]),
            ],
            vec![
                crop_hi_speed(&w, (6064, 4040), (3984, 2656)),
                crop_area(&w, 0, 0),
            ],
        ] {
            let mut fields = crop;
            fields.push(af_info2(&w, b"0301", 1, values));
            let s = af(&w, &w, &fields);
            assert_eq!(s.focus, unchanged);
            assert!(s.focus_frame.is_some());
        }
    }

    fn values() -> [u16; 6] {
        [5568, 3712, 3776, 1741, 552, 540]
    }

    #[test]
    fn a_structure_past_the_buffer_is_an_error() {
        let w = W(false);
        let subs = [
            jpeg_sub(&w, 1000, 900),
            raw_sub(&w),
            jpeg_sub(&w, 2000, 500),
        ];
        let buf = nef(&w, &[], &[], &subs);
        assert!(parse(&buf[..buf.len() - 4]).is_err(), "a cut SubIFD");
        assert!(parse(&buf[..20]).is_err(), "a cut IFD0");

        let mut far = buf.clone();
        far[4..8].copy_from_slice(&w.u32(0xFFFF));
        assert!(parse(&far).is_err(), "IFD0 past the end");

        let one = nef(&w, &[], &[], &[jpeg_sub(&w, 1000, 900)]);
        let pointer = one.len() - (2 + 12 * 4 + 4);
        let entry = one
            .windows(4)
            .position(|b| b == w.u32(pointer as u32))
            .unwrap();
        let mut far = one.clone();
        far[entry..entry + 4].copy_from_slice(&w.u32(0xFFFF));
        assert!(parse(&far).is_err(), "a SubIFD past the end");

        let with_exif = nef(
            &w,
            &[],
            &[w.ascii(TAG_DATE_TIME_ORIGINAL, "2022:02:05 13:48:11")],
            &subs,
        );
        let mut prefix = w.u16(TAG_EXIF_IFD).to_vec();
        prefix.extend_from_slice(&w.u16(TYPE_LONG));
        prefix.extend_from_slice(&w.u32(1));
        let exif_entry = with_exif
            .windows(prefix.len())
            .position(|b| b == prefix)
            .unwrap();
        let mut far = with_exif.clone();
        far[exif_entry + 8..exif_entry + 12].copy_from_slice(&w.u32(0xFFFF));
        assert!(parse(&far).is_err(), "the Exif IFD past the end");

        assert!(parse(b"not a tiff").is_err());
    }
}
