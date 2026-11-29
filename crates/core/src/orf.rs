//! Read an OM System / Olympus ORF into the `Arw` shape the scan, the index
//! and the meta pane already consume. An ORF is a TIFF whose header carries
//! the magic `RO` (or `RS` on old bodies) instead of 42; IFD0 and the Exif IFD
//! are read as in any TIFF.
//!
//! The only embedded JPEG is the preview inside the Olympus MakerNote
//! (3200x2400, or 1600x1200 / 1280x960 on the 2003-2006 Four Thirds bodies),
//! located by its CameraSettings sub-IFD. IFD0 has no JPEG of its own (the old
//! bodies' IFD1 holds only a 160x120 thumbnail) and its strips are the raw
//! data, so the preview is also `full`: the 1:1 view is limited to it.
//!
//! The MakerNote opens with `OLYMPUS\0` or `OM SYSTEM\0\0\0`, then its own
//! byte order and a version, and no TIFF header; every offset in it is
//! relative to the note start. The old bodies' note opens with `OLYMP\0` and a
//! version instead: it follows the file's byte order, its offsets are
//! absolute, and its CameraSettings IFD is written inline as `undefined`
//! bytes. The `OLYMP\0` compacts have no CameraSettings, so no preview. The
//! note may hold the preview, so it runs past the bounded prefix `reader`
//! reads; only its front (the IFDs) must be in `buf`.
//!
//! The AF point comes from CameraSettings too: on the OM System bodies,
//! `AFTargetInfo` (0x030a), whose `AFFocusArea` is a box in the unrotated
//! `AFFrameSize` frame (640x480) from a top-left origin, its center the point
//! and its size the frame; on the Olympus bodies, the first point of
//! `AFPointSelected` (0x0305), signed rationals whose denominators are the
//! frame (640x480, or 510 or 200 on older bodies). Both were confirmed on
//! samples (see `docs/agents/raw-metadata-parsing.md`). A zero focus area (no
//! focus confirmed, or manual focus) or an undefined point gives none.

use anyhow::{bail, Result};

use crate::arw::{Arw, Codec, Embedded, FocusFrame, FocusLocation, Shot};
use crate::exif::{self, integer, TYPE_LONG, TYPE_SHORT, TYPE_SRATIONAL};
use crate::sequence::{Entry, Tiff};

/// The TIFF magic of an ORF: `RO`, and `RS` on some old bodies.
const MAGIC: &[u16] = &[0x4f52, 0x5352];
const TAG_MAKER_NOTE: u16 = 0x927c;
const OLYMPUS_HEADER: &[u8] = b"OLYMPUS\0";
const OLYMP_HEADER: &[u8] = b"OLYMP\0";
const OM_SYSTEM_HEADER: &[u8] = b"OM SYSTEM\0\0\0";
const TAG_CAMERA_SETTINGS: u16 = 0x2020;
const TYPE_UNDEFINED: u16 = 7;
const TYPE_IFD: u16 = 13;
const TAG_PREVIEW_VALID: u16 = 0x0100;
const TAG_PREVIEW_START: u16 = 0x0101;
const TAG_PREVIEW_LENGTH: u16 = 0x0102;
const TAG_AF_POINT_SELECTED: u16 = 0x0305;
const TAG_AF_TARGET_INFO: u16 = 0x030a;

/// Parse an ORF (or a prefix of one). As in `nef::parse`, IFD0 or the Exif IFD
/// cut by the end of `buf` is an error, and so is a MakerNote whose header or
/// IFDs up to the CameraSettings one are cut, so the reader retries with the
/// whole file instead of taking the prefix for a file without a preview. The
/// preview itself may lie past `buf`. The individual Exif fields stay lenient.
pub fn parse(buf: &[u8]) -> Result<Arw> {
    let tiff = Tiff::new_with_magic(buf, 0, buf.len(), MAGIC)?;
    let ifd0_at = tiff.u32(4)? as usize;
    let ifd0 = tiff.ifd_entries(ifd0_at)?;
    let mut shot = Shot::default();
    let (orientation, exif_ifd) = exif::read_ifd0(&tiff, &ifd0, &mut shot);
    let mut preview = None;
    if let Some(at) = exif_ifd {
        let entries = tiff.ifd_entries(at)?;
        // The next-IFD link ends the IFD, so the inline values are in `buf` too.
        tiff.u32(at + 2 + 12 * entries.len())?;
        exif::read_exif_ifd(&tiff, &entries, &mut shot);
        if let Some(e) = entries.iter().find(|e| e.tag == TAG_MAKER_NOTE) {
            let at = tiff.u32(e.value_field)? as usize;
            let note = read_note(buf, &buf[..2] == b"II", e.count as usize, at)?;
            preview = note.preview;
            if let Some((focus, frame)) = note.af {
                shot.focus = Some(focus);
                shot.focus_frame = frame;
            }
        }
    }

    Ok(Arw {
        preview,
        full: preview,
        orientation,
        shot,
        hevc: false,
    })
}

/// The AF point and, when the note gives an area, its frame.
type Af = (FocusLocation, Option<FocusFrame>);

/// The preview's start (relative to the note's base) and length.
type Span = (usize, usize);

/// What CameraSettings gives: the preview and the AF point.
#[derive(Default)]
struct Note {
    preview: Option<Embedded>,
    af: Option<Af>,
}

/// The preview and the AF point of the MakerNote of `len` bytes at `at` in a
/// file of the given byte order. A note with none of the headers, or one that
/// is wholly in `buf` but unreadable, has neither; a note cut by the end of
/// `buf` before its CameraSettings IFD ends is an error.
fn read_note(buf: &[u8], file_little_endian: bool, len: usize, at: usize) -> Result<Note> {
    let cut = at.saturating_add(len) > buf.len();
    let end = at.saturating_add(len).min(buf.len());
    if at > end {
        bail!("Olympus MakerNote out of range");
    }
    let Some((ifd, little_endian, absolute)) = header(&buf[at..end], file_little_endian) else {
        if cut && end - at < OM_SYSTEM_HEADER.len() + 4 {
            bail!("Olympus MakerNote header out of range");
        }
        return Ok(Note::default());
    };
    let base = if absolute { 0 } else { at };
    let note = Tiff::with_order(buf, base, end, little_endian)?;
    match camera_settings(&note, at - base + ifd) {
        Err(e) if cut => Err(e),
        Err(_) => Ok(Note::default()),
        Ok((preview, af)) => Ok(Note {
            preview: preview.map(|(start, length)| Embedded {
                offset: base + start,
                length,
                codec: Codec::Jpeg,
            }),
            af,
        }),
    }
}

/// The note-relative offset of the note's IFD, the note's byte order, and
/// whether its offsets are absolute (the old `OLYMP\0` note, which follows the
/// file's byte order) rather than note-relative.
fn header(note: &[u8], file_little_endian: bool) -> Option<(usize, bool, bool)> {
    if note.starts_with(OLYMP_HEADER) {
        note.get(6..8)?;
        return Some((8, file_little_endian, true));
    }
    let (order, ifd) = if note.starts_with(OLYMPUS_HEADER) {
        (note.get(8..10)?, 12)
    } else if note.starts_with(OM_SYSTEM_HEADER) {
        (note.get(12..14)?, 16)
    } else {
        return None;
    };
    match order {
        b"II" => Some((ifd, true, false)),
        b"MM" => Some((ifd, false, false)),
        _ => None,
    }
}

/// CameraSettings' `PreviewImageStart` (relative to `note`'s base) and
/// `PreviewImageLength`, unless `PreviewImageValid` says there is none, and
/// its AF point.
fn camera_settings(note: &Tiff, ifd: usize) -> Result<(Option<Span>, Option<Af>)> {
    let main = note.ifd_entries(ifd)?;
    note.u32(ifd + 2 + 12 * main.len())?;
    let Some(e) = main.iter().find(|e| e.tag == TAG_CAMERA_SETTINGS) else {
        return Ok((None, None));
    };
    // Old bodies write the sub-IFD inline as `undefined` bytes, at the value
    // offset like any value longer than 4 bytes.
    let inline = e.typ == TYPE_UNDEFINED && e.count > 4;
    if !inline && (!matches!(e.typ, TYPE_IFD | TYPE_LONG) || e.count != 1) {
        return Ok((None, None));
    }
    let at = note.u32(e.value_field)? as usize;
    let entries = note.ifd_entries(at)?;
    note.u32(at + 2 + 12 * entries.len())?;
    let find = |tag| entries.iter().find(|e| e.tag == tag);
    let int = |tag| find(tag).and_then(|e| integer(note, e));
    let af = match find(TAG_AF_TARGET_INFO) {
        Some(e) => af_target_info(note, e).map(|(focus, frame)| (focus, Some(frame))),
        None => find(TAG_AF_POINT_SELECTED)
            .and_then(|e| af_point_selected(note, e))
            .map(|focus| (focus, None)),
    };
    let preview = match (int(TAG_PREVIEW_START), int(TAG_PREVIEW_LENGTH)) {
        _ if int(TAG_PREVIEW_VALID).is_some_and(|v| v != 1) => None,
        (Some(start), Some(length)) if length > 0 => Some((start as usize, length as usize)),
        _ => None,
    };
    Ok((preview, af))
}

/// `AFTargetInfo`: `AFFrameSize` (width, height), then `AFFocusArea` (x, y,
/// width, height from the top left), then `AFSelectedArea`, ten `int16u`
/// written as 20 `undefined` bytes. The focus area's center is the point and
/// its size the frame. A zero area gives none: the OM bodies leave it so on
/// a manual focus shot and when focus was not confirmed, `AFSelectedArea`
/// (the user's target) and `AFPointSelected` still filled in.
fn af_target_info(note: &Tiff, e: &Entry) -> Option<(FocusLocation, FocusFrame)> {
    let len = match e.typ {
        TYPE_UNDEFINED => e.count,
        TYPE_SHORT => e.count.checked_mul(2)?,
        _ => return None,
    };
    if len < 12 {
        return None;
    }
    let at = note.u32(e.value_field).ok()? as usize;
    let v = |i: usize| note.u16(at + 2 * i).ok();
    let (sensor_w, sensor_h) = (v(0)?, v(1)?);
    let (x, y, w, h) = (v(2)?, v(3)?, v(4)?, v(5)?);
    let (cx, cy) = (x.checked_add(w / 2)?, y.checked_add(h / 2)?);
    if sensor_w == 0 || sensor_h == 0 || w == 0 || h == 0 || cx > sensor_w || cy > sensor_h {
        return None;
    }
    Some((
        FocusLocation {
            sensor_w,
            sensor_h,
            x: cx,
            y: cy,
        },
        FocusFrame {
            width: w,
            height: h,
        },
    ))
}

/// `AFPointSelected`: five signed rationals, the first undefined, then the
/// point's x and y as fractions of the unrotated frame from the top left
/// (then the same point again). The denominators are the grid the camera
/// measures in, so they stand as the sensor size. A zero denominator
/// (undefined, as on a manual focus shot) or a point at (0, 0) gives none.
fn af_point_selected(note: &Tiff, e: &Entry) -> Option<FocusLocation> {
    if e.typ != TYPE_SRATIONAL || e.count < 3 {
        return None;
    }
    let at = note.u32(e.value_field).ok()? as usize;
    let fraction = |i: usize| {
        let num = note.u32(at + 8 * i).ok()? as i32;
        let den = note.u32(at + 8 * i + 4).ok()? as i32;
        let den = u16::try_from(den).ok().filter(|&d| d > 0)?;
        let num = u16::try_from(num).ok().filter(|&n| n <= den)?;
        Some((num, den))
    };
    let ((x, sensor_w), (y, sensor_h)) = (fraction(1)?, fraction(2)?);
    (x > 0 || y > 0).then_some(FocusLocation {
        sensor_w,
        sensor_h,
        x,
        y,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::arw::Rational;
    use crate::exif::*;
    use crate::jpeg::tests::{Field, W};

    /// An ORF-shaped TIFF: `W::tiff` with the ORF magic in place of 42.
    pub(crate) fn orf(w: &W, ifd0: &[Field], exif: &[Field]) -> Vec<u8> {
        let mut out = w.tiff(ifd0, exif);
        out[2..4].copy_from_slice(&w.u16(0x4f52));
        out
    }

    /// An Olympus (`om` false) or OM System MakerNote in `w`'s byte order
    /// whose IFD points at a CameraSettings IFD holding `camera`, `pad`
    /// bytes after the IFD; values longer than 4 bytes follow the
    /// CameraSettings IFD, at note-relative offsets.
    pub(crate) fn maker_note(w: &W, om: bool, pad: usize, camera: &[Field]) -> Field {
        let mut v = if om {
            OM_SYSTEM_HEADER.to_vec()
        } else {
            OLYMPUS_HEADER.to_vec()
        };
        v.extend_from_slice(if w.0 { b"II" } else { b"MM" });
        v.extend_from_slice(if om { b"\x04\x00" } else { b"\x03\x00" });
        let cs_at = v.len() + 2 + 12 + 4 + pad;
        v.extend_from_slice(&w.u16(1));
        v.extend_from_slice(&w.u16(TAG_CAMERA_SETTINGS));
        v.extend_from_slice(&w.u16(TYPE_IFD));
        v.extend_from_slice(&w.u32(1));
        v.extend_from_slice(&w.u32(cs_at as u32));
        v.extend_from_slice(&w.u32(0));
        v.resize(cs_at, 0);
        v.extend_from_slice(&w.u16(camera.len() as u16));
        let data_at = cs_at + 2 + 12 * camera.len() + 4;
        let mut data = Vec::new();
        for (tag, typ, count, bytes) in camera {
            v.extend_from_slice(&w.u16(*tag));
            v.extend_from_slice(&w.u16(*typ));
            v.extend_from_slice(&w.u32(*count));
            if bytes.len() <= 4 {
                let mut inline = bytes.clone();
                inline.resize(4, 0);
                v.extend_from_slice(&inline);
            } else {
                v.extend_from_slice(&w.u32((data_at + data.len()) as u32));
                data.extend_from_slice(bytes);
            }
        }
        v.extend_from_slice(&w.u32(0));
        v.extend_from_slice(&data);
        (TAG_MAKER_NOTE, TYPE_UNDEFINED, v.len() as u32, v)
    }

    pub(crate) fn preview_fields(w: &W, start: u32, length: u32) -> Vec<Field> {
        vec![
            w.long(TAG_PREVIEW_VALID, 1),
            w.long(TAG_PREVIEW_START, start),
            w.long(TAG_PREVIEW_LENGTH, length),
        ]
    }

    /// An old `OLYMP` MakerNote in `w`'s (the file's) byte order, to sit at
    /// `at` in the file, whose IFD points at a CameraSettings IFD holding
    /// `camera` with absolute offsets: written inline as `undefined` bytes
    /// (`inline`) or behind a type 13 pointer.
    fn old_maker_note(w: &W, at: usize, inline: bool, camera: &[Field]) -> Field {
        let cs = maker_note(w, false, 0, camera).3.split_off(12 + 2 + 12 + 4);
        let mut v = OLYMP_HEADER.to_vec();
        v.extend_from_slice(b"\x02\x00");
        let cs_at = at + v.len() + 2 + 12 + 4;
        v.extend_from_slice(&w.u16(1));
        v.extend_from_slice(&w.u16(TAG_CAMERA_SETTINGS));
        if inline {
            v.extend_from_slice(&w.u16(TYPE_UNDEFINED));
            v.extend_from_slice(&w.u32(cs.len() as u32));
        } else {
            v.extend_from_slice(&w.u16(TYPE_IFD));
            v.extend_from_slice(&w.u32(1));
        }
        v.extend_from_slice(&w.u32(cs_at as u32));
        v.extend_from_slice(&w.u32(0));
        v.extend_from_slice(&cs);
        (TAG_MAKER_NOTE, TYPE_UNDEFINED, v.len() as u32, v)
    }

    /// An ORF whose only Exif field is an old MakerNote holding `camera`,
    /// built twice so the note's absolute offsets match where it lands.
    fn old_orf(w: &W, inline: bool, camera: &[Field]) -> Vec<u8> {
        let build = |at| orf(w, &[], &[old_maker_note(w, at, inline, camera)]);
        build(note_at(&build(0)))
    }

    /// Where the MakerNote starts in `file`.
    pub(crate) fn note_at(file: &[u8]) -> usize {
        file.windows(OLYMP_HEADER.len())
            .position(|b| [OLYMP_HEADER, &OLYMPUS_HEADER[..6], &OM_SYSTEM_HEADER[..6]].contains(&b))
            .unwrap()
    }

    fn at(e: Option<Embedded>) -> Option<(usize, usize)> {
        e.map(|e| (e.offset, e.length))
    }

    #[test]
    fn the_preview_is_found_relative_to_the_note_start() {
        for file_le in [true, false] {
            for note_le in [true, false] {
                for om in [true, false] {
                    let (file, note) = (W(file_le), W(note_le));
                    let buf = orf(
                        &file,
                        &[file.short(TAG_ORIENTATION, 1)],
                        &[maker_note(&note, om, 0, &preview_fields(&note, 5000, 1234))],
                    );
                    let a = parse(&buf).unwrap();
                    let expected = Some((note_at(&buf) + 5000, 1234));
                    assert_eq!(at(a.preview), expected, "{file_le} {note_le} {om}");
                    assert_eq!(at(a.full), expected);
                }
            }
        }
    }

    #[test]
    fn the_old_note_preview_is_found_at_its_absolute_offset() {
        for le in [true, false] {
            for inline in [true, false] {
                let w = W(le);
                let buf = old_orf(&w, inline, &preview_fields(&w, 5000, 1234));
                assert!(note_at(&buf) > 0);
                let a = parse(&buf).unwrap();
                assert_eq!(at(a.preview), Some((5000, 1234)), "{le} {inline}");
                assert_eq!(at(a.full), Some((5000, 1234)));
            }
        }
    }

    #[test]
    fn an_old_note_with_preview_image_valid_0_has_no_preview() {
        let w = W(true);
        let mut camera = preview_fields(&w, 5000, 1234);
        camera[0] = w.long(TAG_PREVIEW_VALID, 0);
        let a = parse(&old_orf(&w, true, &camera)).unwrap();
        assert!(a.preview.is_none() && a.full.is_none());
    }

    #[test]
    fn an_old_note_cut_before_its_camera_settings_ifd_ends_is_an_error() {
        let w = W(false);
        let buf = old_orf(&w, true, &preview_fields(&w, 5000, 1234));
        for cut in [buf.len() - 1, buf.len() - 20, note_at(&buf) + 12] {
            assert!(parse(&buf[..cut]).is_err(), "cut at {cut}");
        }
    }

    #[test]
    fn preview_image_valid_decides_whether_there_is_a_preview() {
        let w = W(true);
        let read = |camera: &[Field]| {
            let buf = orf(&w, &[], &[maker_note(&w, true, 0, camera)]);
            at(parse(&buf).unwrap().preview).map(|(_, length)| length)
        };
        assert_eq!(read(&preview_fields(&w, 5000, 1234)), Some(1234));
        let mut invalid = preview_fields(&w, 5000, 1234);
        invalid[0] = w.long(TAG_PREVIEW_VALID, 0);
        assert_eq!(read(&invalid), None);
        assert_eq!(read(&preview_fields(&w, 5000, 1234)[1..]), Some(1234));
        assert_eq!(read(&preview_fields(&w, 5000, 0)), None);
        assert_eq!(read(&preview_fields(&w, 5000, 1234)[..2]), None);
    }

    #[test]
    fn a_note_with_neither_header_has_no_preview() {
        let w = W(true);
        let (tag, typ, count, mut v) = maker_note(&w, false, 0, &preview_fields(&w, 5000, 1234));
        v[..8].copy_from_slice(b"SONY DSC");
        let buf = orf(&w, &[w.short(TAG_ORIENTATION, 6)], &[(tag, typ, count, v)]);
        let a = parse(&buf).unwrap();
        assert!(a.preview.is_none() && a.full.is_none());
        assert_eq!(a.orientation, 6);
    }

    #[test]
    fn a_note_cut_after_the_camera_settings_ifd_still_gives_the_preview() {
        let w = W(true);
        let camera = preview_fields(&w, 5000, 1234);
        let buf = orf(&w, &[], &[maker_note(&w, true, 64, &camera)]);
        let cs_end = buf.len();
        let mut long = buf.clone();
        long.resize(cs_end + 4096, 0);
        // Grow the declared note length past the buffer, as on every body:
        // the count of the Exif IFD's only entry, after IFD0's one entry.
        let count_at = 8 + (2 + 12 + 4) + 2 + 4;
        assert_eq!(
            long[count_at..count_at + 4],
            w.u32((cs_end - note_at(&buf)) as u32)
        );
        long[count_at..count_at + 4].copy_from_slice(&w.u32(1_500_000));
        let a = parse(&long[..cs_end]).unwrap();
        assert_eq!(at(a.preview), Some((note_at(&buf) + 5000, 1234)));

        let cs_at = cs_end - (2 + 12 * camera.len() + 4);
        for cut in [
            cs_end - 1,
            cs_at + 10,
            cs_at,
            note_at(&buf) + 20,
            note_at(&buf) + 4,
        ] {
            assert!(parse(&long[..cut]).is_err(), "cut at {cut}");
        }
    }

    #[test]
    fn reads_the_ifd0_and_exif_fields() {
        for le in [true, false] {
            let w = W(le);
            let buf = orf(
                &w,
                &[
                    w.ascii(TAG_MAKE, "OM Digital Solutions   "),
                    w.ascii(TAG_MODEL, "OM-1            "),
                    w.short(TAG_ORIENTATION, 8),
                ],
                &[
                    w.ascii(TAG_DATE_TIME_ORIGINAL, "2022:03:05 15:47:24"),
                    w.ascii(TAG_SUB_SEC_TIME_ORIGINAL, "12"),
                    w.rational(TAG_F_NUMBER, 28, 10),
                    w.rational(TAG_EXPOSURE_TIME, 1, 320),
                    w.short(TAG_ISO, 200),
                    maker_note(&w, true, 0, &preview_fields(&w, 5000, 1234)),
                ],
            );
            let a = parse(&buf).unwrap();
            let s = &a.shot;
            assert_eq!(a.orientation, 8, "le {le}");
            assert_eq!(s.make.as_deref(), Some("OM Digital Solutions"));
            assert_eq!(s.model.as_deref(), Some("OM-1"));
            assert_eq!(s.capture_time.as_deref(), Some("2022:03:05 15:47:24"));
            assert_eq!(s.subsec.as_deref(), Some("12"));
            assert_eq!(s.f_number, Some(Rational { num: 28, den: 10 }));
            assert_eq!(s.exposure_time, Some(Rational { num: 1, den: 320 }));
            assert_eq!(s.iso, Some(200));
            assert!(s.focus.is_none());
            assert!(a.preview.is_some());
        }
    }

    /// `AFTargetInfo`: the frame, the focus area and a selected area.
    fn af_target_info_field(w: &W, frame: [u16; 2], focus: [u16; 4]) -> Field {
        let v: Vec<u8> = frame
            .iter()
            .chain(&focus)
            .chain(&[199, 177, 144, 126])
            .flat_map(|&x| w.u16(x))
            .collect();
        (TAG_AF_TARGET_INFO, TYPE_UNDEFINED, v.len() as u32, v)
    }

    /// `AFPointSelected`: an undefined value, then the point twice, as
    /// (numerator, denominator) pairs.
    fn af_point_selected_field(w: &W, x: (i32, i32), y: (i32, i32)) -> Field {
        let v: Vec<u8> = [(0, 0), x, y, x, y]
            .iter()
            .flat_map(|&(n, d)| [w.u32(n as u32), w.u32(d as u32)])
            .flatten()
            .collect();
        (TAG_AF_POINT_SELECTED, TYPE_SRATIONAL, 5, v)
    }

    fn af_of(w: &W, orientation: u16, camera: &[Field]) -> (Shot, u16) {
        let mut fields = preview_fields(w, 5000, 1234);
        fields.extend_from_slice(camera);
        let buf = orf(
            w,
            &[w.short(TAG_ORIENTATION, orientation)],
            &[maker_note(w, true, 0, &fields)],
        );
        let a = parse(&buf).unwrap();
        assert!(a.preview.is_some());
        (a.shot, a.orientation)
    }

    fn focus(sensor_w: u16, sensor_h: u16, x: u16, y: u16) -> FocusLocation {
        FocusLocation {
            sensor_w,
            sensor_h,
            x,
            y,
        }
    }

    #[test]
    fn af_target_info_gives_the_focus_area_center_and_size() {
        for le in [true, false] {
            let w = W(le);
            // OM-1 `_OM17126`: focus area 198 227 24 18 in 640x480.
            let (shot, _) = af_of(
                &w,
                1,
                &[af_target_info_field(&w, [640, 480], [198, 227, 24, 18])],
            );
            assert_eq!(shot.focus, Some(focus(640, 480, 210, 236)), "le {le}");
            assert_eq!(
                shot.focus_frame,
                Some(FocusFrame {
                    width: 24,
                    height: 18
                })
            );
        }
    }

    #[test]
    fn a_portrait_frame_keeps_the_unrotated_coordinates() {
        let w = W(true);
        // PEN `P9020086` (`Orientation` 6): focus area 297 191 47 33.
        let (shot, orientation) = af_of(
            &w,
            6,
            &[af_target_info_field(&w, [640, 480], [297, 191, 47, 33])],
        );
        assert_eq!(orientation, 6);
        assert_eq!(shot.focus, Some(focus(640, 480, 320, 207)));
        // E-M1 Mark II `_34` (`Orientation` 8): 493/640, 261/480.
        let (shot, orientation) = af_of(
            &w,
            8,
            &[af_point_selected_field(&w, (493, 640), (261, 480))],
        );
        assert_eq!(orientation, 8);
        assert_eq!(shot.focus, Some(focus(640, 480, 493, 261)));
        assert_eq!(shot.focus_frame, None);
    }

    #[test]
    fn a_zero_focus_area_gives_no_af_point() {
        let w = W(true);
        // OM-1 `_OM17127`: no focus confirmed, `AFPointSelected` still set,
        // which the OM bodies' zero focus area overrides.
        let (shot, _) = af_of(
            &w,
            1,
            &[
                af_point_selected_field(&w, (485, 640), (364, 480)),
                af_target_info_field(&w, [640, 480], [0, 0, 0, 0]),
            ],
        );
        assert!(shot.focus.is_none() && shot.focus_frame.is_none());
        for area in [[100, 100, 0, 18], [100, 100, 24, 0], [630, 100, 24, 18]] {
            let (shot, _) = af_of(&w, 1, &[af_target_info_field(&w, [640, 480], area)]);
            assert!(shot.focus.is_none(), "{area:?}");
        }
        // A zero frame would divide by zero in the mark.
        let (shot, _) = af_of(&w, 1, &[af_target_info_field(&w, [0, 0], [0, 0, 1, 1])]);
        assert!(shot.focus.is_none());
    }

    #[test]
    fn af_point_selected_gives_the_point_in_its_denominators() {
        for le in [true, false] {
            let w = W(le);
            // E-PL9 `_38`: 563/640, 201/480.
            let (shot, _) = af_of(
                &w,
                1,
                &[af_point_selected_field(&w, (563, 640), (201, 480))],
            );
            assert_eq!(shot.focus, Some(focus(640, 480, 563, 201)), "le {le}");
            assert_eq!(shot.focus_frame, None);
            // E-P3 `_25`: 154/200, 96/200.
            let (shot, _) = af_of(&w, 8, &[af_point_selected_field(&w, (154, 200), (96, 200))]);
            assert_eq!(shot.focus, Some(focus(200, 200, 154, 96)));
        }
    }

    #[test]
    fn an_undefined_or_zero_af_point_selected_gives_no_af_point() {
        let w = W(false);
        for (x, y) in [
            ((0, 0), (0, 0)),
            ((0, 640), (0, 480)),
            ((320, 0), (240, 480)),
            ((-1, 640), (240, 480)),
            ((641, 640), (240, 480)),
            ((320, 70000), (240, 480)),
        ] {
            let (shot, _) = af_of(&w, 1, &[af_point_selected_field(&w, x, y)]);
            assert!(shot.focus.is_none(), "{x:?} {y:?}");
        }
    }

    #[test]
    fn af_fields_too_short_give_no_af_point() {
        let w = W(true);
        let (tag, typ, _, mut v) = af_target_info_field(&w, [640, 480], [198, 227, 24, 18]);
        v.truncate(10);
        let (shot, _) = af_of(&w, 1, &[(tag, typ, v.len() as u32, v)]);
        assert!(shot.focus.is_none());

        let (tag, typ, _, mut v) = af_point_selected_field(&w, (320, 640), (240, 480));
        v.truncate(16);
        let (shot, _) = af_of(&w, 1, &[(tag, typ, 2, v)]);
        assert!(shot.focus.is_none());

        // A count that runs past the end of the note.
        let field = af_point_selected_field(&w, (320, 640), (240, 480));
        let note = maker_note(&w, true, 0, &[field]);
        let mut buf = orf(&w, &[], &[note]);
        buf.truncate(buf.len() - 24);
        let count_at = 8 + (2 + 12 + 4) + 2 + 4;
        let len = u32::from_le_bytes(buf[count_at..count_at + 4].try_into().unwrap());
        buf[count_at..count_at + 4].copy_from_slice(&w.u32(len - 24));
        assert!(parse(&buf).unwrap().shot.focus.is_none());
    }

    #[test]
    fn a_structure_past_the_buffer_is_an_error() {
        let w = W(false);
        let buf = orf(
            &w,
            &[w.short(TAG_ORIENTATION, 1)],
            &[w.ascii(TAG_DATE_TIME_ORIGINAL, "2022:03:05 15:47:24")],
        );
        assert!(parse(&buf).unwrap().preview.is_none());
        assert!(parse(&buf[..20]).is_err(), "a cut IFD0");
        assert!(
            parse(&buf[..8 + 2 + 12 * 2 + 4 + 10]).is_err(),
            "a cut Exif IFD"
        );
        assert!(parse(&w.tiff(&[], &[])).is_err(), "magic 42");
        assert!(parse(b"not a tiff").is_err());
    }
}
