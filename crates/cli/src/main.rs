use anyhow::{anyhow, bail, Result};
use handpic_core::allfaces::FaceCounts;
use handpic_core::candidate;
use handpic_core::copy;
use handpic_core::decode::{apply_orientation, decode_rgb, decode_upright_near};
use handpic_core::eyes;
use handpic_core::faces;
use handpic_core::partial;
use handpic_core::pose;
use handpic_core::reader;
use handpic_core::scan;
use handpic_core::sharpness;
use handpic_core::xmp;
use handpic_core::Flag;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;
use std::time::Instant;

mod facechoice;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("info") => info(Path::new(&args[1])),
        Some("focusbox") => focusbox(Path::new(&args[1]), Path::new(&args[2])),
        Some("faces") => faces(Path::new(&args[1]), Path::new(&args[2])),
        Some("bench") => bench(&args[1..]),
        Some("crop") => crop(
            Path::new(&args[1]),
            Path::new(&args[2]),
            args.get(3).map(|s| s.parse()).transpose()?,
        ),
        Some("scan") => scan_dir(Path::new(&args[1]), args.get(2).map(|t| t.parse()).transpose()?),
        Some("detect") => {
            let mut inputs = &args[1..];
            let threads = match inputs.last().map(|t| t.parse::<usize>()) {
                Some(Ok(n)) => {
                    inputs = &inputs[..inputs.len() - 1];
                    Some(n)
                }
                _ => None,
            };
            if inputs.is_empty() {
                bail!("usage: handpic-cli detect <dir|file>... [threads]");
            }
            detect(&inputs.iter().map(PathBuf::from).collect::<Vec<_>>(), threads)
        }
        Some("eyecrops") => {
            let (out, inputs) = match args[1..].split_last() {
                Some((out, inputs)) if !inputs.is_empty() => (out, inputs),
                _ => bail!("usage: handpic-cli eyecrops <dir|file>... <out-dir>"),
            };
            eyecrops(
                &inputs.iter().map(PathBuf::from).collect::<Vec<_>>(),
                Path::new(out),
            )
        }
        Some("eyes") => {
            if args.len() < 2 {
                bail!("usage: handpic-cli eyes <dir|file>...");
            }
            eyes_cmd(&args[1..].iter().map(PathBuf::from).collect::<Vec<_>>())
        }
        Some("features") => {
            let mut dirs = &args[1..];
            let threads = match dirs.last().map(|t| t.parse::<usize>()) {
                Some(Ok(n)) => {
                    dirs = &dirs[..dirs.len() - 1];
                    Some(n)
                }
                _ => None,
            };
            if dirs.is_empty() {
                bail!("usage: handpic-cli features <dir>... [threads]");
            }
            features(&dirs.iter().map(PathBuf::from).collect::<Vec<_>>(), threads)
        }
        Some("allfaces") => {
            let mut inputs = &args[1..];
            let threads = match inputs.last().map(|t| t.parse::<usize>()) {
                Some(Ok(n)) => {
                    inputs = &inputs[..inputs.len() - 1];
                    n
                }
                _ => 1,
            };
            if inputs.is_empty() {
                bail!("usage: {ALLFACES_USAGE}");
            }
            allfaces(
                &inputs.iter().map(PathBuf::from).collect::<Vec<_>>(),
                threads,
            )
        }
        Some("check") => {
            let mut dirs = &args[1..];
            let threads = match dirs.last().map(|t| t.parse::<usize>()) {
                Some(Ok(n)) => {
                    dirs = &dirs[..dirs.len() - 1];
                    Some(n)
                }
                _ => None,
            };
            if dirs.is_empty() {
                bail!("usage: handpic-cli check <dir>... [threads]");
            }
            check(&dirs.iter().map(PathBuf::from).collect::<Vec<_>>(), threads)
        }
        Some("facechoice") => facechoice::run(&args[1..]),
        Some("previews") => previews(&parse_previews(&args[1..])?),
        Some("copybench") => match &args[1..] {
            [src, dst, rest @ ..] if rest.len() <= 2 => copybench(
                Path::new(src),
                Path::new(dst),
                rest.first().map(|s| s.parse()).transpose()?,
                rest.get(1).map(|s| s.parse()).transpose()?,
            ),
            _ => bail!("usage: {COPYBENCH_USAGE}"),
        },
        _ => bail!(
            "usage: handpic-cli <info|focusbox|faces|bench> <file.ARW> [out.png]\n       handpic-cli crop <file.ARW> <out.png> [size]\n       handpic-cli scan <dir> [threads]\n       handpic-cli detect <dir|file>... [threads]\n       handpic-cli eyecrops <dir|file>... <out-dir>\n       handpic-cli eyes <dir|file>...\n       handpic-cli features <dir>... [threads]\n       {ALLFACES_USAGE}\n       handpic-cli check <dir>... [threads]\n       {}\n       {PREVIEWS_USAGE}
       {COPYBENCH_USAGE}",
            facechoice::USAGE
        ),
    }
}

fn info(path: &Path) -> Result<()> {
    let a = reader::read_metadata(path)?;
    println!("orientation: {}", a.orientation);
    println!("preview: {:?}", a.preview);
    println!("full:    {:?}", a.full);
    println!(
        "capture_time: {}",
        a.shot.capture_time.as_deref().unwrap_or("-")
    );
    println!("subsec: {}", a.shot.subsec.as_deref().unwrap_or("-"));
    println!("lens: {}", a.shot.lens_model.as_deref().unwrap_or("-"));
    let rational = |r: Option<handpic_core::arw::Rational>| match r {
        Some(r) => format!("{}/{}", r.num, r.den),
        None => "-".into(),
    };
    println!("exposure: {}", rational(a.shot.exposure_time));
    println!("f_number: {}", rational(a.shot.f_number));
    match a.shot.estimated_f_number {
        Some(f) => println!("estimated f_number: {f}"),
        None => println!("estimated f_number: -"),
    }
    match a.shot.iso {
        Some(iso) => println!("iso: {iso}"),
        None => println!("iso: -"),
    }
    println!("focal_length: {}", rational(a.shot.focal_length));
    match a.shot.focus {
        Some(f) => println!("focus: {} {} {} {}", f.sensor_w, f.sensor_h, f.x, f.y),
        None => println!("focus: -"),
    }
    match a.shot.focus_mode {
        Some(m) => println!("focus mode: {m}"),
        None => println!("focus mode: -"),
    }
    Ok(())
}

fn draw_rect(rgb: &mut [u8], w: usize, h: usize, x0: i64, y0: i64, bw: i64, bh: i64) {
    let mut put = |x: i64, y: i64| {
        if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
            let i = (y as usize * w + x as usize) * 3;
            rgb[i] = 255;
            rgb[i + 1] = 0;
            rgb[i + 2] = 0;
        }
    };
    for t in 0..3 {
        for x in x0..x0 + bw {
            put(x, y0 + t);
            put(x, y0 + bh - t);
        }
        for y in y0..y0 + bh {
            put(x0 + t, y);
            put(x0 + bw - t, y);
        }
    }
}

fn focusbox(path: &Path, out: &Path) -> Result<()> {
    let (a, jpeg) = reader::read_preview(path)?;

    let t = Instant::now();
    let (rgb, w, h) = decode_rgb(&jpeg)?;
    println!("preview {w}x{h} decoded in {:?}", t.elapsed());

    let f = a
        .shot
        .focus
        .ok_or_else(|| anyhow!("no FocusLocation in {path:?}"))?;
    let (fw, fh, fx, fy) = (f.sensor_w, f.sensor_h, f.x, f.y);
    let (frame_w, frame_h) = a
        .shot
        .focus_frame
        .map_or((219, 219), |f| (f.width, f.height));
    println!("focus: sensor {fw}x{fh} at ({fx},{fy}) frame {frame_w}x{frame_h}");

    // FocusLocation is in unrotated sensor coordinates, so draw on the unrotated preview first.
    let sx = w as f64 / fw as f64;
    let sy = h as f64 / fh as f64;
    let bw = (frame_w as f64 * sx) as i64;
    let bh = (frame_h as f64 * sy) as i64;
    let mut rgb = rgb;
    draw_rect(
        &mut rgb,
        w,
        h,
        (fx as f64 * sx) as i64 - bw / 2,
        (fy as f64 * sy) as i64 - bh / 2,
        bw,
        bh,
    );

    // Rotate to display orientation, then write it out.
    let (rgb, w, h) = apply_orientation(&rgb, w, h, a.orientation);
    image::save_buffer(out, &rgb, w as u32, h as u32, image::ColorType::Rgb8)?;
    println!("wrote {out:?} ({w}x{h}, orientation {})", a.orientation);
    Ok(())
}

/// Print the face the focus cue judges, and draw the searched region (the
/// crop around the AF point, or nothing for the whole image), the AF point
/// and the faces found with their eyes on the upright preview.
fn faces(path: &Path, out: &Path) -> Result<()> {
    let (a, jpeg) = reader::read_preview(path)?;
    let focus = sharpness::trusted_focus(&a.shot);
    // The first call builds the model; time a second one too.
    let t = Instant::now();
    let d = faces::detect_around(&jpeg, a.orientation, focus)?;
    let first = t.elapsed();
    let t = Instant::now();
    faces::detect_around(&jpeg, a.orientation, focus)?;
    let (w, h) = (d.width, d.height);
    println!(
        "preview {w}x{h}: {} face(s), decode + detection {:?} (first call {first:?})",
        d.faces.len(),
        t.elapsed()
    );
    let cue = candidate::focus_cue(&jpeg, a.orientation, focus)?;
    let (mut rgb, _, _) = decode_rgb(&jpeg)?;
    if let Some(f) = cue.face {
        println!(
            "nearest face ({:.0},{:.0}) {:.0}x{:.0}",
            f.x, f.y, f.width, f.height
        );
    }
    if let Some((px, py)) = d.point {
        println!("AF point ({px},{py})");
        let r = sharpness::window_at(w, h, px, py, faces::CATCH_CROP);
        draw_rect(
            &mut rgb,
            w,
            h,
            r.x as i64,
            r.y as i64,
            r.width as i64 - 1,
            r.height as i64 - 1,
        );
        draw_rect(&mut rgb, w, h, px as i64 - 10, py as i64 - 10, 20, 20);
    }
    for f in &d.faces {
        println!(
            "face ({:.0},{:.0}) {:.0}x{:.0} score {:.2} eyes ({:.0},{:.0}) ({:.0},{:.0})",
            f.x,
            f.y,
            f.width,
            f.height,
            f.score,
            f.left_eye.0,
            f.left_eye.1,
            f.right_eye.0,
            f.right_eye.1
        );
        draw_rect(
            &mut rgb,
            w,
            h,
            f.x as i64,
            f.y as i64,
            f.width as i64,
            f.height as i64,
        );
        for (x, y) in [f.left_eye, f.right_eye] {
            draw_rect(&mut rgb, w, h, x as i64 - 4, y as i64 - 4, 8, 8);
        }
    }
    let (rgb, w, h) = faces::upright_rgb(&rgb, w, h, a.orientation);
    image::save_buffer(out, &rgb, w as u32, h as u32, image::ColorType::Rgb8)?;
    println!("wrote {out:?} ({w}x{h}, orientation {})", a.orientation);
    Ok(())
}

const CROP_SIZE: usize = 512;

/// The mean, median, p95 and max of a non-empty list of times.
fn summary(mut ms: Vec<f64>) -> (f64, f64, f64, f64) {
    ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = ms.len();
    (
        ms.iter().sum::<f64>() / n as f64,
        ms[n / 2],
        ms[((n as f64 * 0.95) as usize).min(n - 1)],
        ms[n - 1],
    )
}

fn stats(label: &str, ms: Vec<f64>) {
    let n = ms.len();
    let (mean, median, p95, max) = summary(ms);
    println!(
        "{label:<28} n={n:<4} mean {mean:6.1}ms  median {median:6.1}ms  p95 {p95:6.1}ms  max {max:6.1}ms"
    );
}

fn bench(paths: &[String]) -> Result<()> {
    let mut t_preview = Vec::new();
    let mut t_full = Vec::new();
    let mut t_crop = Vec::new();
    let mut t_faces = Vec::new();
    let mut t_whole = Vec::new();
    let mut t_eyes = Vec::new();

    for p in paths {
        let path = Path::new(p);
        if !scan::is_raw_file(path) {
            bail!("{p}: not a RAW file (bench times .ARW / .CR3 / .DNG / .NEF / .ORF / .RAF only)");
        }
        let a = reader::read_metadata(path)?;

        if a.preview.is_some() {
            let (_, jpeg) = reader::read_preview(path)?;
            let t = Instant::now();
            let (rgb, w, h) = decode_rgb(&jpeg)?;
            t_preview.push(t.elapsed().as_secs_f64() * 1000.0);

            // YuNet is trained on upright faces, so orient before detecting.
            let (rgb, w, h) = apply_orientation(&rgb, w, h, a.orientation);

            if t_faces.is_empty() {
                // Build the model outside the timing.
                faces::detect(&rgb, w, h)?;
                faces::detect_whole(&rgb, w, h)?;
            }
            let t = Instant::now();
            faces::detect(&rgb, w, h)?;
            t_faces.push(t.elapsed().as_secs_f64() * 1000.0);
            let t = Instant::now();
            let found = faces::detect_whole(&rgb, w, h)?;
            t_whole.push(t.elapsed().as_secs_f64() * 1000.0);

            if let Some(face) = found.first() {
                if t_eyes.is_empty() {
                    eyes::ear_of(&rgb, w, h, face)?;
                }
                let t = Instant::now();
                eyes::ear_of(&rgb, w, h, face)?;
                t_eyes.push(t.elapsed().as_secs_f64() * 1000.0);
            }
        }

        if a.full.is_some() {
            let (a, jpeg) = reader::read_full(path)?;
            let t = Instant::now();
            decode_rgb(&jpeg)?;
            t_full.push(t.elapsed().as_secs_f64() * 1000.0);

            // The center fallback the app uses when there is no FocusLocation.
            let t = Instant::now();
            partial::decode_focus_crop(&jpeg, a.shot.focus, CROP_SIZE, CROP_SIZE)?;
            t_crop.push(t.elapsed().as_secs_f64() * 1000.0);
        }
    }

    println!();
    if !t_preview.is_empty() {
        stats("1. preview decode", t_preview);
    }
    if !t_full.is_empty() {
        stats("2. JpgFromRaw full decode", t_full);
    }
    if !t_crop.is_empty() {
        stats("3. partial decode 512px", t_crop);
    }
    if !t_faces.is_empty() {
        stats("4. face detection", t_faces);
    }
    if !t_whole.is_empty() {
        stats("5. whole-image detection", t_whole);
    }
    if !t_eyes.is_empty() {
        stats("6. eye state (per face)", t_eyes);
    }
    Ok(())
}

const COPYBENCH_USAGE: &str = "handpic-cli copybench <src-dir> <dst-dir> [chunk-mib] [buffers]";

/// Copy every RAW / JPEG under `src` flat into `dst` through the import's
/// copy pipeline and print the throughput.
fn copybench(
    src: &Path,
    dst: &Path,
    chunk_mib: Option<usize>,
    buffers: Option<usize>,
) -> Result<()> {
    let defaults = copy::Options::default();
    let options = copy::Options {
        chunk: chunk_mib.map_or(defaults.chunk, |m| m << 20),
        buffers: buffers.unwrap_or(defaults.buffers),
    };
    let mut paths = Vec::new();
    let mut failures = Vec::new();
    collect(src, &mut paths, &mut failures);
    for (path, e) in &failures {
        eprintln!("{}: {e}", path.display());
    }
    paths.sort();
    std::fs::create_dir_all(dst)?;
    let jobs: Vec<copy::Job> = paths
        .iter()
        .filter_map(|p| {
            Some(copy::Job {
                src: p.clone(),
                dst: dst.join(p.file_name()?),
            })
        })
        .collect();
    let summary = copy::copy_files_with(&jobs, options, &AtomicBool::new(false), |_| {});
    let mut copied = 0;
    for (job, outcome) in jobs.iter().zip(&summary.results) {
        match outcome {
            copy::Outcome::Copied(_) => copied += 1,
            copy::Outcome::Failed(e) => eprintln!("{}: {e}", job.src.display()),
            copy::Outcome::NotRun => {}
        }
    }
    let secs = summary.elapsed.as_secs_f64();
    println!(
        "chunk {} MiB, {} buffers: {copied} / {} files, {} bytes, {secs:.2} s, {:.1} MB/s",
        options.chunk >> 20,
        options.buffers,
        jobs.len(),
        summary.bytes,
        summary.bytes as f64 / 1e6 / secs.max(1e-9)
    );
    Ok(())
}

/// Extract a whole folder in parallel, with no database: the folder scan
/// throughput benchmark.
fn scan_dir(dir: &Path, threads: Option<usize>) -> Result<()> {
    let threads =
        threads.unwrap_or_else(|| std::thread::available_parallelism().map_or(4, |n| n.get()));
    if threads == 0 {
        bail!("threads must be at least 1");
    }
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| handpic_core::scan::is_raw_file(p))
        .collect();
    paths.sort();
    if paths.is_empty() {
        bail!("no RAW files in {dir:?}");
    }

    let start = Instant::now();
    // Per-file cost is the gap between two completions on the same worker, so
    // each worker's previous completion is kept alongside the totals.
    let last = Mutex::new(vec![start; threads]);
    let acc = Mutex::new((Vec::<f64>::new(), 0usize, 0usize));
    scan::extract_all(
        &paths,
        threads,
        scan::Priority::Normal,
        &scan::ScanFocus::default(),
        |_, r| {
            let now = Instant::now();
            let ms = {
                let mut last = last.lock().unwrap();
                let w = rayon::current_thread_index().unwrap_or(0);
                let ms = now.duration_since(last[w]).as_secs_f64() * 1000.0;
                last[w] = now;
                ms
            };
            let mut acc = acc.lock().unwrap();
            acc.0.push(ms);
            match r {
                Ok(e) => acc.1 += e.thumbnail.len(),
                Err(_) => acc.2 += 1,
            }
        },
        &AtomicBool::new(false),
    )
    .map_err(|e| anyhow!(e))?;
    let total = start.elapsed();

    let (mut ms, bytes, errors) = acc.into_inner().unwrap();
    ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = paths.len();
    println!(
        "{n} files, {threads} threads, {errors} errors: {:.2}s total, {:.0} files/s",
        total.as_secs_f64(),
        n as f64 / total.as_secs_f64()
    );
    println!(
        "per file on a worker: mean {:.1}ms  p95 {:.1}ms",
        ms.iter().sum::<f64>() / ms.len() as f64,
        ms[((ms.len() as f64 * 0.95) as usize).min(ms.len() - 1)]
    );
    println!(
        "thumbnails: {bytes} bytes total, {} bytes mean",
        bytes / n.max(1)
    );
    Ok(())
}

/// The header of `features`, the column names of `features_line`.
const FEATURES_HEADER: &str = "folder\tfile\tcapture_time\tsubsec\txmp\tdop\tsharpness\tcue_side\taf\tjudged_side\tear\teyes_open\tyaw\tpitch\troll\teye_offset\tedge_gap\tgate\tanalysis_ms\teyes_ms\teye_af\teye_mid";

/// Dump every feature of every RAW file of the given folders (not recursive,
/// each folder's sorted) on a pool of `threads` threads: `FEATURES_HEADER`,
/// then one tab-separated `features_line` per file, on stdout; the totals go
/// to stderr so stdout stays one table.
///
/// The columns: the folder's name, the file name, the Exif `capture_time`
/// and `subsec`; the XMP and `.dop` flags (`Pick` / `Reject` / `None`, `-`
/// when there is no sidecar, `err` when it is unreadable); from
/// `scan::extract_analysis`, what the scan stores: `sharpness` and the cue
/// face's box side (the longer of width and height) in preview pixels; from the path `ondemand::read_eyes` takes: `af` / `noaf`
/// (a trusted AF point), the judged face's box side, the EAR of its more
/// closed eye, the eyes-open probability (`1 -` the closed one), `yaw`,
/// `pitch` and `roll` in degrees; from the analysis again, the cue mesh's
/// `eye_offset` and `edge_gap` and the all-faces `gate` count; then the ms of the analysis and of the eyes
/// path; then, untimed, `eye_af` (`1` when `sharpness::eye_af_frame` gives a
/// frame, the face-tracked frames whose stored `sharpness` is the AF frame's
/// window, else `0`) and `eye_mid`, the sharpness of the window between the
/// eyes of the cue's face (`-` without one or under
/// `sharpness::FACE_CONFIDENCE`). A missing value is `-`; a failed analysis
/// or eyes path is `err` in its columns.
fn features(dirs: &[PathBuf], threads: Option<usize>) -> Result<()> {
    let threads =
        threads.unwrap_or_else(|| std::thread::available_parallelism().map_or(4, |n| n.get()));
    if threads == 0 {
        bail!("threads must be at least 1");
    }
    let paths = raw_paths(dirs)?;
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()?;
    // Build the models outside the timing.
    let probe = faces::Face {
        x: 0.0,
        y: 0.0,
        width: 1.0,
        height: 1.0,
        score: 1.0,
        left_eye: (0.0, 0.0),
        right_eye: (0.0, 0.0),
        nose: (0.0, 0.0),
        mouth_left: (0.0, 0.0),
        mouth_right: (0.0, 0.0),
    };
    faces::detect(&[0; 3], 1, 1)?;
    faces::detect_whole(&[0; 3], 1, 1)?;
    faces::detect_whole(&[0; 6], 1, 2)?;
    faces::detect_gate(&[0; 3], 1, 1)?;
    faces::detect_gate(&[0; 6], 1, 2)?;
    eyes::ear_of(&[0; 3], 1, 1, &probe)?;

    let start = Instant::now();
    let lines: Vec<(String, bool)> = pool.install(|| {
        use rayon::prelude::*;
        paths
            .par_iter()
            .map(|p| {
                let t = Instant::now();
                let analysis = scan::extract_analysis(p);
                let analysis_ms = t.elapsed().as_secs_f64() * 1000.0;
                let t = Instant::now();
                let eyes = eyes_features(p).map_err(|e| format!("{e:#}"));
                let eyes_ms = t.elapsed().as_secs_f64() * 1000.0;
                let mid = eye_mid_features(p, analysis.as_ref().ok().and_then(|a| a.cue.face))
                    .map_err(|e| format!("{e:#}"));
                let failed = analysis.is_err() || eyes.is_err() || mid.is_err();
                let folder = p
                    .parent()
                    .and_then(Path::file_name)
                    .unwrap_or_default()
                    .to_string_lossy();
                let name = p.file_name().unwrap_or_default().to_string_lossy();
                let line = features_line(
                    &folder,
                    &name,
                    &flag_column(&xmp::sidecar_path(p), xmp::read_flag),
                    &flag_column(
                        &handpic_core::dop::sidecar_path(p),
                        handpic_core::dop::read_flag,
                    ),
                    &analysis,
                    analysis_ms,
                    &eyes,
                    eyes_ms,
                    &mid,
                );
                (line, failed)
            })
            .collect()
    });
    let total = start.elapsed();
    println!("{FEATURES_HEADER}");
    let mut errors = 0;
    for (line, failed) in &lines {
        println!("{line}");
        errors += *failed as usize;
    }
    eprintln!(
        "{} files in {} folder(s), {threads} threads, {errors} with an error: {:.2}s total",
        paths.len(),
        dirs.len(),
        total.as_secs_f64()
    );
    Ok(())
}

const PREVIEWS_USAGE: &str = "handpic-cli previews <out-dir> <dir|file>... --near <px> [threads]";
/// The JPEG quality `previews` re-encodes at.
const PREVIEWS_QUALITY: u8 = 92;

/// `previews`' arguments: the output folder, the inputs, the long edge of
/// the DCT scale and the thread count.
#[derive(Debug, PartialEq)]
struct PreviewsArgs {
    out: PathBuf,
    inputs: Vec<PathBuf>,
    near: usize,
    threads: usize,
}

fn parse_previews(args: &[String]) -> Result<PreviewsArgs> {
    let mut near = None;
    let mut rest = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--near" => {
                near = Some(
                    it.next()
                        .ok_or(anyhow!("--near needs a long edge"))?
                        .parse::<usize>()?,
                )
            }
            _ => rest.push(a.as_str()),
        }
    }
    let threads = match rest.last().map(|t| t.parse::<usize>()) {
        Some(Ok(n)) if rest.len() > 2 => {
            rest.pop();
            n
        }
        _ => 1,
    };
    if threads == 0 {
        bail!("threads must be at least 1");
    }
    let (Some(near), [out, inputs @ ..]) = (near, rest.as_slice()) else {
        bail!("usage: {PREVIEWS_USAGE}");
    };
    if inputs.is_empty() || near == 0 {
        bail!("usage: {PREVIEWS_USAGE}");
    }
    Ok(PreviewsArgs {
        out: PathBuf::from(out),
        inputs: inputs.iter().map(PathBuf::from).collect(),
        near,
        threads,
    })
}

/// Write every RAW file's preview, decoded at the DCT scale nearest
/// `--near` and turned upright (`decode::decode_upright_near`), as a JPEG to
/// `<out-dir>/<folder>/<stem>.jpg`, `<folder>` being the RAW file's folder
/// name, and a `list.tsv` of `path\tjpeg\twidth\theight`.
fn previews(a: &PreviewsArgs) -> Result<()> {
    let paths = raw_paths(&a.inputs)?;
    let target = |p: &Path| {
        let folder = p
            .parent()
            .and_then(|d| d.file_name())
            .unwrap_or_default()
            .to_os_string();
        a.out.join(folder).join(format!(
            "{}.jpg",
            p.file_stem().unwrap_or_default().to_string_lossy()
        ))
    };
    let mut seen = std::collections::HashSet::new();
    for p in &paths {
        if !seen.insert(target(p)) {
            bail!(
                "{}: another input has the same folder and file name",
                p.display()
            );
        }
    }
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(a.threads)
        .build()?;
    let start = Instant::now();
    let results: Vec<Result<(PathBuf, usize, usize)>> = pool.install(|| {
        use rayon::prelude::*;
        paths
            .par_iter()
            .map(|p| {
                let (meta, jpeg) = reader::read_preview(p)?;
                let up = decode_upright_near(&jpeg, meta.orientation, a.near)?;
                let mut bytes = Vec::new();
                image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, PREVIEWS_QUALITY)
                    .encode(
                        &up.rgb,
                        up.width as u32,
                        up.height as u32,
                        image::ExtendedColorType::Rgb8,
                    )?;
                let out = target(p);
                std::fs::create_dir_all(out.parent().unwrap_or(&a.out))?;
                std::fs::write(&out, bytes)?;
                Ok((out, up.width, up.height))
            })
            .collect()
    });
    let mut list = String::new();
    let mut failed = 0;
    for (p, r) in paths.iter().zip(results) {
        match r {
            Ok((out, w, h)) => {
                list.push_str(&format!("{}\t{}\t{w}\t{h}\n", p.display(), out.display()))
            }
            Err(e) => {
                failed += 1;
                eprintln!("{}: {e:#}", p.display());
            }
        }
    }
    std::fs::create_dir_all(&a.out)?;
    std::fs::write(a.out.join("list.tsv"), list)?;
    eprintln!(
        "{} files near {} px, {} threads, {failed} failed: {:.2}s total",
        paths.len(),
        a.near,
        a.threads,
        start.elapsed().as_secs_f64()
    );
    if failed > 0 {
        bail!("{failed} file(s) failed");
    }
    Ok(())
}

/// The flag column of one sidecar: `-` when it does not exist, `err` when it
/// cannot be read or parsed, else the flag.
fn flag_column(path: &Path, read: fn(&[u8]) -> Result<Flag, String>) -> String {
    match std::fs::read(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => "-".into(),
        Err(_) => "err".into(),
        Ok(bytes) => read(&bytes).map_or("err".into(), |f| format!("{f:?}")),
    }
}

/// What the eyes path of one file found, for `features_line`.
struct EyesFeatures {
    capture_time: Option<String>,
    subsec: Option<String>,
    af: bool,
    /// The judged face's box side in preview pixels; `None` without one.
    side: Option<f32>,
    ear: Option<f64>,
    /// The eyes-open probability; `None` when `judge_mesh` gave nothing.
    open: Option<f64>,
    pose: Option<pose::Pose>,
}

/// The eyes judgment of one file, step for step as the app's `read_eyes`:
/// with a trusted AF point one full-size decode for the detection around it
/// and the crop, else `decode_whole` and `detect_whole_upright` then a
/// full-size decode; `judged_face`, then `judge_mesh` on the upright face.
fn eyes_features(path: &Path) -> Result<EyesFeatures> {
    let (a, jpeg) = reader::read_preview(path)?;
    let focus = sharpness::trusted_focus(&a.shot);
    let mut out = EyesFeatures {
        capture_time: a.shot.capture_time.clone(),
        subsec: a.shot.subsec.clone(),
        af: focus.is_some(),
        side: None,
        ear: None,
        open: None,
        pose: None,
    };
    let (found, full) = if focus.is_some() {
        let (rgb, w, h) = decode_rgb(&jpeg)?;
        let found = faces::detect_around_rgb(&rgb, w, h, a.orientation, focus)?;
        (found, Some((rgb, w, h)))
    } else {
        let whole = faces::decode_whole(&jpeg, a.orientation)?;
        (faces::detect_whole_upright(&whole, a.orientation)?, None)
    };
    let Some(&stored) = eyes::judged_face(&found.faces, found.point) else {
        return Ok(out);
    };
    out.side = Some(stored.width.max(stored.height));
    let (rgb, w, h) = match full {
        Some(full) => full,
        None => decode_rgb(&jpeg)?,
    };
    let (upright, uw, uh) = faces::upright_rgb(&rgb, w, h, a.orientation);
    let face = faces::face_to_upright(stored, a.orientation, w, h);
    if let Some(j) = eyes::judge_mesh(&upright, uw, uh, &face) {
        out.ear = eyes::more_closed_ear(&j.points);
        out.open = Some(1.0 - j.eyes.probability);
        out.pose = j.pose;
    }
    Ok(out)
}

/// What `features` reads for its untimed `eye_af` and `eye_mid` columns.
struct EyeMid {
    eye_af: bool,
    sharpness: Option<f64>,
}

/// Whether `path` is a face-tracked frame, and the eye-midpoint window's
/// sharpness of `face` (the cue's, in stored preview pixels) when it is
/// confident enough for `score_preview` to take that window.
fn eye_mid_features(path: &Path, face: Option<faces::Face>) -> Result<EyeMid> {
    let (a, jpeg) = reader::read_preview(path)?;
    let sharpness = match face.filter(|f| f.score >= sharpness::FACE_CONFIDENCE) {
        Some(f) => Some(sharpness::score_preview(&jpeg, None, None, &[f])?),
        None => None,
    };
    Ok(EyeMid {
        eye_af: sharpness::eye_af_frame(&a.shot).is_some(),
        sharpness,
    })
}

/// One tab-separated record of `features` (the columns are on `features`).
#[allow(clippy::too_many_arguments)]
fn features_line(
    folder: &str,
    name: &str,
    xmp_flag: &str,
    dop_flag: &str,
    analysis: &Result<scan::Analysis, String>,
    analysis_ms: f64,
    eyes: &Result<EyesFeatures, String>,
    eyes_ms: f64,
    mid: &Result<EyeMid, String>,
) -> String {
    let opt =
        |v: Option<f64>, digits: usize| v.map_or("-".to_string(), |v| format!("{v:.digits$}"));
    let text = |v: &Option<String>| v.clone().unwrap_or_else(|| "-".into());
    let (analysis, mesh) = match analysis {
        Ok(a) => (
            [
                opt(a.sharpness, 4),
                opt(a.cue.face.map(|f| f.width.max(f.height) as f64), 1),
            ]
            .join("\t"),
            [
                opt(a.cue.eye_offset, 4),
                opt(a.cue.edge_gap, 4),
                a.gate_count.map_or("-".to_string(), |n| n.to_string()),
            ]
            .join("\t"),
        ),
        Err(_) => (["err"; 2].join("\t"), ["err"; 3].join("\t")),
    };
    let (time, eyes) = match eyes {
        Ok(e) => (
            [text(&e.capture_time), text(&e.subsec)].join("\t"),
            [
                (if e.af { "af" } else { "noaf" }).to_string(),
                opt(e.side.map(f64::from), 1),
                opt(e.ear, 4),
                opt(e.open, 4),
                opt(e.pose.map(|p| p.yaw), 1),
                opt(e.pose.map(|p| p.pitch), 1),
                opt(e.pose.map(|p| p.roll), 1),
            ]
            .join("\t"),
        ),
        Err(_) => (["err"; 2].join("\t"), ["err"; 7].join("\t")),
    };
    let mid = match mid {
        Ok(m) => [
            (if m.eye_af { "1" } else { "0" }).to_string(),
            opt(m.sharpness, 4),
        ]
        .join("\t"),
        Err(_) => ["err"; 2].join("\t"),
    };
    format!("{folder}\t{name}\t{time}\t{xmp_flag}\t{dop_flag}\t{analysis}\t{eyes}\t{mesh}\t{analysis_ms:.1}\t{eyes_ms:.1}\t{mid}")
}

const ALLFACES_USAGE: &str = "handpic-cli allfaces <dir|file>... [threads]";

/// The header of `allfaces`, the column names of `allfaces_line`.
const ALLFACES_HEADER: &str = "folder\tfile\tjudged\tclosed\tsoft\tms";

/// Run the all-faces check (`scan::extract_face_counts`) on every RAW file
/// given or in the folders given, on a pool of `threads` threads (one unless
/// given, so the per-file times are not inflated by contention), the models
/// built outside the timing: `ALLFACES_HEADER`, then one `allfaces_line` per
/// file on stdout; the totals and the mean, median, p95 and max ms per file
/// on stderr.
fn allfaces(inputs: &[PathBuf], threads: usize) -> Result<()> {
    if threads == 0 {
        bail!("threads must be at least 1");
    }
    let paths = raw_paths(inputs)?;
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()?;
    let probe = faces::Face {
        x: 0.0,
        y: 0.0,
        width: 1.0,
        height: 1.0,
        score: 1.0,
        left_eye: (0.0, 0.0),
        right_eye: (0.0, 0.0),
        nose: (0.0, 0.0),
        mouth_left: (0.0, 0.0),
        mouth_right: (0.0, 0.0),
    };
    faces::detect(&[0; 3], 1, 1)?;
    faces::detect_whole(&[0; 3], 1, 1)?;
    faces::detect_whole(&[0; 6], 1, 2)?;
    eyes::mesh_of(&[0; 3], 1, 1, 1, &probe);

    let start = Instant::now();
    let results: Vec<(Result<Option<FaceCounts>, String>, f64)> = pool.install(|| {
        use rayon::prelude::*;
        paths
            .par_iter()
            .map(|p| {
                let t = Instant::now();
                let counts = scan::extract_face_counts(p);
                (counts, t.elapsed().as_secs_f64() * 1000.0)
            })
            .collect()
    });
    let total = start.elapsed();
    println!("{ALLFACES_HEADER}");
    let mut errors = 0;
    for (p, (counts, ms)) in paths.iter().zip(&results) {
        let folder = p
            .parent()
            .and_then(Path::file_name)
            .unwrap_or_default()
            .to_string_lossy();
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        println!("{}", allfaces_line(&folder, &name, counts, *ms));
        errors += counts.is_err() as usize;
    }
    eprintln!(
        "{} files, {threads} threads, {errors} with an error: {:.2}s total",
        paths.len(),
        total.as_secs_f64()
    );
    if !results.is_empty() {
        let (mean, median, p95, max) = summary(results.iter().map(|(_, ms)| *ms).collect());
        eprintln!("mean {mean:.1}ms  median {median:.1}ms  p95 {p95:.1}ms  max {max:.1}ms");
    }
    Ok(())
}

/// One tab-separated record of `allfaces`: the folder's and the file's
/// names, the faces judged, closed and soft (`-` when unknown, every count
/// `-` when the check had none, `err` on a read failure) and the ms.
fn allfaces_line(
    folder: &str,
    name: &str,
    counts: &Result<Option<FaceCounts>, String>,
    ms: f64,
) -> String {
    let counts = match counts {
        Ok(Some(c)) => [
            c.judged.to_string(),
            c.closed.to_string(),
            c.soft.map_or("-".to_string(), |n| n.to_string()),
        ]
        .join("\t"),
        Ok(None) => ["-"; 3].join("\t"),
        Err(_) => ["err"; 3].join("\t"),
    };
    format!("{folder}\t{name}\t{counts}\t{ms:.1}")
}

/// One file of `detect`: the path taken, the faces and the times in ms.
struct Detected {
    crop: bool,
    faces: Vec<faces::Face>,
    decode: f64,
    detection: f64,
}

/// Run the second pass's face detection (`detect_around` with
/// `trusted_focus`, so each file takes the crop or whole-image path the scan
/// gives it) on every RAW file given or in the folders given, one line per
/// file, then the totals. One thread unless `threads` says otherwise, so the
/// per-file times are not inflated by contention.
fn detect(inputs: &[PathBuf], threads: Option<usize>) -> Result<()> {
    let threads = threads.unwrap_or(1);
    if threads == 0 {
        bail!("threads must be at least 1");
    }
    let paths = raw_paths(inputs)?;
    // Build the models outside the timing.
    faces::detect(&[0; 3], 1, 1)?;
    faces::detect_whole(&[0; 3], 1, 1)?;
    faces::detect_whole(&[0; 6], 1, 2)?;
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()?;

    let start = Instant::now();
    let results: Vec<Result<Detected>> = pool.install(|| {
        use rayon::prelude::*;
        paths
            .par_iter()
            .map(|p| {
                let (a, jpeg) = reader::read_preview(p)?;
                let focus = sharpness::trusted_focus(&a.shot);
                let (d, decode, detection) = if focus.is_some() {
                    let t = Instant::now();
                    let (rgb, w, h) = decode_rgb(&jpeg)?;
                    let decode = t.elapsed().as_secs_f64() * 1000.0;
                    let t = Instant::now();
                    let d = faces::detect_around_rgb(&rgb, w, h, a.orientation, focus)?;
                    (d, decode, t.elapsed().as_secs_f64() * 1000.0)
                } else {
                    let t = Instant::now();
                    let image = faces::decode_whole(&jpeg, a.orientation)?;
                    let decode = t.elapsed().as_secs_f64() * 1000.0;
                    let t = Instant::now();
                    let d = faces::detect_whole_upright(&image, a.orientation)?;
                    (d, decode, t.elapsed().as_secs_f64() * 1000.0)
                };
                Ok(Detected {
                    crop: focus.is_some(),
                    faces: d.faces,
                    decode,
                    detection,
                })
            })
            .collect()
    });
    let total = start.elapsed();

    let (mut errors, mut faced, mut found) = (0, 0, 0);
    let (mut t_decode, mut t_detect) = (Vec::new(), Vec::new());
    for (path, r) in paths.iter().zip(results) {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        match r {
            Ok(Detected {
                crop,
                faces,
                decode,
                detection,
            }) => {
                println!("{}", detect_line(&name, crop, &faces, decode, detection));
                faced += !faces.is_empty() as usize;
                found += faces.len();
                t_decode.push(decode);
                t_detect.push(detection);
            }
            Err(e) => {
                errors += 1;
                println!("{name}  error: {e:#}");
            }
        }
    }
    println!(
        "{} files, {threads} threads, {errors} errors: {:.2}s total",
        paths.len(),
        total.as_secs_f64()
    );
    println!("{faced} with at least one face, {found} faces");
    if !t_detect.is_empty() {
        stats("decode", t_decode);
        stats("detection", t_detect);
    }
    Ok(())
}

/// The RAW files given and those in the folders given, each folder's sorted.
fn raw_paths(inputs: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut paths: Vec<PathBuf> = Vec::new();
    for input in inputs {
        if input.is_dir() {
            let mut found: Vec<PathBuf> = std::fs::read_dir(input)?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| scan::is_raw_file(p))
                .collect();
            if found.is_empty() {
                bail!("no RAW files in {input:?}");
            }
            found.sort();
            paths.extend(found);
        } else if scan::is_raw_file(input) {
            paths.push(input.clone());
        } else {
            bail!("{input:?}: not a folder or a RAW file");
        }
    }
    Ok(paths)
}

/// Run the second pass's face detection (as `detect` does) on every RAW file
/// given or in the folders given and, for every face, write the face crop
/// and the crop of each eye (`eyes::face_square`, `eye_squares`) cut
/// from the full-size upright preview to `out` as PNGs, and one
/// `eyecrops_line` per face to `out/index.txt`.
fn eyecrops(inputs: &[PathBuf], out: &Path) -> Result<()> {
    let paths = raw_paths(inputs)?;
    // The crops are named by file stem, so two inputs sharing one would
    // overwrite each other's PNGs and share an index line.
    let mut stems = std::collections::HashSet::new();
    for p in &paths {
        let stem = p
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        if !stems.insert(stem) {
            bail!("{p:?}: another input has the same file stem; the crops would collide");
        }
    }
    std::fs::create_dir_all(out)?;
    let start = Instant::now();
    let results: Vec<Result<Vec<String>>> = {
        use rayon::prelude::*;
        paths
            .par_iter()
            .map(|p| {
                let (a, jpeg) = reader::read_preview(p)?;
                let focus = sharpness::trusted_focus(&a.shot);
                let d = faces::detect_around(&jpeg, a.orientation, focus)?;
                let nearest = d.point.and_then(|pt| candidate::nearest_face(&d.faces, pt));
                let (rgb, w, h) = decode_rgb(&jpeg)?;
                let (upright, uw, uh) = faces::upright_rgb(&rgb, w, h, a.orientation);
                let name = p.file_name().unwrap_or_default().to_string_lossy();
                let stem = p.file_stem().unwrap_or_default().to_string_lossy();
                let mut lines = Vec::new();
                for (i, f) in d.faces.iter().enumerate() {
                    let face = faces::face_to_upright(*f, a.orientation, w, h);
                    let [left, right] = eye_squares(&face);
                    for (suffix, (center, side)) in [
                        ("face", eyes::face_square(&face)),
                        ("l", left),
                        ("r", right),
                    ] {
                        let (sub, win) = faces::crop_rgb(&upright, uw, uh, center, side);
                        image::save_buffer(
                            out.join(format!("{stem}-{i}-{suffix}.png")),
                            &sub,
                            win.width as u32,
                            win.height as u32,
                            image::ColorType::Rgb8,
                        )?;
                    }
                    lines.push(eyecrops_line(
                        &name,
                        i,
                        focus.is_some(),
                        &face,
                        left.1,
                        nearest == Some(f),
                    ));
                }
                Ok(lines)
            })
            .collect()
    };
    let mut index = String::new();
    let (mut errors, mut found) = (0, 0);
    for (path, r) in paths.iter().zip(results) {
        match r {
            Ok(lines) => {
                found += lines.len();
                for line in lines {
                    index.push_str(&line);
                    index.push('\n');
                }
            }
            Err(e) => {
                errors += 1;
                println!("{}  error: {e:#}", path.display());
            }
        }
    }
    std::fs::write(out.join("index.txt"), index)?;
    println!(
        "{} files, {errors} errors, {found} faces: {:.2}s total",
        paths.len(),
        start.elapsed().as_secs_f64()
    );
    Ok(())
}

/// Judge the eyes of the face every RAW file given or in the folders given
/// would be judged on, one thread, one `eyes_line` per file, then the
/// totals: the face nearest the AF point on the scan's detection
/// (`detect_around` with `trusted_focus`), else the largest face at or above
/// `sharpness::FACE_CONFIDENCE`, cut from the full-size upright preview.
/// The EAR and the head pose are printed below `eyes::EYES_MIN_FACE` too,
/// so the labeled set's AUC can be taken over every labeled face.
fn eyes_cmd(inputs: &[PathBuf]) -> Result<()> {
    let paths = raw_paths(inputs)?;
    let probe = faces::Face {
        x: 0.0,
        y: 0.0,
        width: 1.0,
        height: 1.0,
        score: 1.0,
        left_eye: (0.0, 0.0),
        right_eye: (0.0, 0.0),
        nose: (0.0, 0.0),
        mouth_left: (0.0, 0.0),
        mouth_right: (0.0, 0.0),
    };
    // Build the models outside the timing.
    faces::detect(&[0; 3], 1, 1)?;
    faces::detect_whole(&[0; 3], 1, 1)?;
    faces::detect_whole(&[0; 6], 1, 2)?;
    let t = Instant::now();
    eyes::ear_of(&[0; 3], 1, 1, &probe)?;
    println!(
        "first model call (plan build and one run): {:.1}ms",
        t.elapsed().as_secs_f64() * 1000.0
    );
    let start = Instant::now();
    let (mut errors, mut judged) = (0, 0);
    let mut t_model = Vec::new();
    for path in &paths {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let r = judge_file(path);
        match r {
            Ok(Some(Judged {
                crop,
                face,
                ear,
                pose,
                presence,
                model,
            })) => {
                println!(
                    "{}",
                    eyes_line(&name, crop, &face, ear, pose, presence, model)
                );
                judged += 1;
                t_model.push(model);
            }
            Ok(None) => println!("{name}  no face"),
            Err(e) => {
                errors += 1;
                println!("{name}  error: {e:#}");
            }
        }
    }
    println!(
        "{} files, {errors} errors, {judged} faces judged: {:.2}s total",
        paths.len(),
        start.elapsed().as_secs_f64()
    );
    if !t_model.is_empty() {
        stats("eye state model (per face)", t_model);
    }
    Ok(())
}

/// The face `eyes` judged in one file, upright, its EAR, its head pose, the
/// mesh's presence logit and the model time.
struct Judged {
    crop: bool,
    face: faces::Face,
    ear: Option<f64>,
    pose: Option<pose::Pose>,
    presence: Option<f32>,
    model: f64,
}

/// `eyes` on one file; `None` when it has no face to judge.
fn judge_file(path: &Path) -> Result<Option<Judged>> {
    let (a, jpeg) = reader::read_preview(path)?;
    let focus = sharpness::trusted_focus(&a.shot);
    let d = faces::detect_around(&jpeg, a.orientation, focus)?;
    let Some(stored) = eyes::judged_face(&d.faces, d.point).copied() else {
        return Ok(None);
    };
    let (rgb, w, h) = decode_rgb(&jpeg)?;
    let (upright, uw, uh) = faces::upright_rgb(&rgb, w, h, a.orientation);
    let face = faces::face_to_upright(stored, a.orientation, w, h);
    let t = Instant::now();
    let fit = eyes::landmarks_of(&upright, uw, uh, &face)?;
    let model = t.elapsed().as_secs_f64() * 1000.0;
    Ok(Some(Judged {
        crop: focus.is_some(),
        face,
        ear: fit.as_ref().and_then(|f| eyes::more_closed_ear(&f.points)),
        pose: fit
            .as_ref()
            .and_then(|f| pose::head_pose(&f.points, uw, uh)),
        presence: fit.map(|f| f.presence),
        model,
    }))
}

/// One file of `eyes`: the path taken, the judged face's box side (the
/// longer of width and height) in preview pixels, the EAR of its more closed
/// eye, the closed probability and the state (`unknown` below
/// `eyes::EYES_MIN_FACE`, without an EAR, or when the presence logit turns
/// the mesh down: `eyes::mesh_trusted`, `eyes::presence_judges_eyes`), the
/// presence logit (`-` without a mesh), the head pose in degrees (`-`
/// without one), and the model time. The EAR and the pose are printed raw.
fn eyes_line(
    name: &str,
    crop: bool,
    face: &faces::Face,
    ear: Option<f64>,
    pose: Option<pose::Pose>,
    presence: Option<f32>,
    model: f64,
) -> String {
    let side = face.width.max(face.height);
    let believed =
        presence.is_some_and(|p| eyes::mesh_trusted(face, p) && eyes::presence_judges_eyes(p));
    let judged = ear
        .filter(|_| side >= eyes::EYES_MIN_FACE && believed)
        .map(eyes::Eyes::from_ear);
    format!(
        "{name}  {}  {side:.0}px  ear {}  {}  presence {}  {}  model {model:.1}ms",
        if crop { "crop" } else { "whole" },
        ear.map_or("-".into(), |e| format!("{e:.4}")),
        match judged {
            Some(e) => format!(
                "{:.2} {}",
                e.probability,
                match e.state {
                    eyes::EyeState::Open => "open",
                    eyes::EyeState::Closed => "closed",
                }
            ),
            None => "- unknown".into(),
        },
        presence.map_or("-".into(), |p| format!("{p:.1}")),
        match pose {
            Some(p) => format!("yaw {:.1}  pitch {:.1}  roll {:.1}", p.yaw, p.pitch, p.roll),
            None => "yaw -  pitch -  roll -".into(),
        }
    )
}

/// Side of an eye crop as a fraction of the distance between the two eye
/// points: about 1.8 times the eye's corner-to-corner width, the box Open
/// Model Zoo's eye-state demo cuts.
const EYE_CROP: f32 = 0.8;
/// The smallest eye crop side, in pixels.
const EYE_CROP_MIN: usize = 16;

/// The center and side of the square crop of each eye of an upright `face`
/// (left of the image, then right): centered on the eye point, `EYE_CROP`
/// times the inter-ocular distance, at least `EYE_CROP_MIN`.
fn eye_squares(face: &faces::Face) -> [((usize, usize), usize); 2] {
    let (l, r) = (face.left_eye, face.right_eye);
    let distance = ((r.0 - l.0).powi(2) + (r.1 - l.1).powi(2)).sqrt();
    let side = ((distance * EYE_CROP).round() as usize).max(EYE_CROP_MIN);
    let center = |(x, y): (f32, f32)| (x.round() as usize, y.round() as usize);
    [(center(l), side), (center(r), side)]
}

/// One face of `eyecrops`, on the upright preview: the file, the face
/// number (the `{stem}-{n}-*.png` crops), the path taken, the box side (the
/// longer of width and height) in preview pixels, the score, the eye points,
/// the eye crop side, and whether it is the face nearest the AF point.
fn eyecrops_line(
    name: &str,
    n: usize,
    crop: bool,
    face: &faces::Face,
    eye_side: usize,
    nearest: bool,
) -> String {
    format!(
        "{name}  {n}  {}  {:.0}px  {:.2}  eyes ({:.0},{:.0}) ({:.0},{:.0})  eye crop {eye_side}px{}",
        if crop { "crop" } else { "whole" },
        face.width.max(face.height),
        face.score,
        face.left_eye.0,
        face.left_eye.1,
        face.right_eye.0,
        face.right_eye.1,
        if nearest { "  nearest" } else { "" }
    )
}

/// One file of `detect`: the path taken, the faces (box side, the longer of
/// width and height, in stored preview pixels, and score) and the times.
fn detect_line(
    name: &str,
    crop: bool,
    faces: &[faces::Face],
    decode: f64,
    detection: f64,
) -> String {
    let boxes: Vec<String> = faces
        .iter()
        .map(|f| format!("{:.0}px {:.2}", f.width.max(f.height), f.score))
        .collect();
    format!(
        "{name}  {}  {} face(s){}{}  decode {decode:.1}ms  detection {detection:.1}ms",
        if crop { "crop" } else { "whole" },
        faces.len(),
        if boxes.is_empty() { "" } else { ": " },
        boxes.join(", ")
    )
}

/// Run every RAW and JPEG file under one or more folders, recursively,
/// through what the app's thumbnail, preview and 1:1 views call, print each
/// failed stage and a per-extension summary, and fail when any file did.
fn check(dirs: &[PathBuf], threads: Option<usize>) -> Result<()> {
    let threads =
        threads.unwrap_or_else(|| std::thread::available_parallelism().map_or(4, |n| n.get()));
    if threads == 0 {
        bail!("threads must be at least 1");
    }
    let mut paths = Vec::new();
    let mut failures = Vec::new();
    let mut folders = 0;
    for dir in dirs {
        if !dir.is_dir() {
            bail!("not a folder: {dir:?}");
        }
        folders += collect(dir, &mut paths, &mut failures);
    }
    paths.sort();
    let unlisted = failures.len();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()?;

    let start = Instant::now();
    let results: Vec<Vec<(&str, String)>> = pool.install(|| {
        use rayon::prelude::*;
        paths.par_iter().map(|p| check_file(p)).collect()
    });
    let total = start.elapsed();

    for (path, errors) in paths.iter().zip(&results) {
        for (stage, e) in errors {
            failures.push((path.clone(), format!("{stage}: {e}")));
        }
    }
    failures.sort_by(|a, b| a.0.cmp(&b.0));
    for (path, e) in &failures {
        println!("{}  {e}", path.display());
    }
    let tallies = tally(
        paths
            .iter()
            .zip(&results)
            .map(|(p, errors)| (p.as_path(), !errors.is_empty())),
    );
    for (ext, (ok, failed)) in &tallies {
        println!("{ext}: {ok} ok, {failed} failed");
    }
    let failed = tallies.values().map(|(_, f)| f).sum::<usize>() + unlisted;
    println!(
        "{} files in {folders} folder(s), {threads} threads, {failed} failed: {:.2}s total",
        paths.len(),
        total.as_secs_f64()
    );
    if failed > 0 {
        bail!("{failed} file(s) failed");
    }
    Ok(())
}

/// Add the RAW and JPEG files under `dir` to `paths`, recursively, and each
/// folder that cannot be listed to `failures`; return the folders listed.
fn collect(dir: &Path, paths: &mut Vec<PathBuf>, failures: &mut Vec<(PathBuf, String)>) -> usize {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) => {
            failures.push((dir.to_path_buf(), format!("list: {e}")));
            return 0;
        }
    };
    let mut folders = 1;
    for entry in entries {
        let (path, is_dir) = match entry.and_then(|e| Ok((e.path(), e.file_type()?.is_dir()))) {
            Ok(v) => v,
            Err(e) => {
                failures.push((dir.to_path_buf(), format!("list: {e}")));
                continue;
            }
        };
        // `file_type` does not follow links, so a symlink or junction loop cannot recurse.
        if is_dir {
            folders += collect(&path, paths, failures);
        } else if scan::is_raw_file(&path) || scan::is_jpeg_file(&path) {
            paths.push(path);
        }
    }
    folders
}

/// The first error of each stage the app runs on `path`.
fn check_file(path: &Path) -> Vec<(&'static str, String)> {
    let mut errors = Vec::new();
    if let Err(e) = scan::extract(path) {
        errors.push(("scan", e.message));
    }
    if let Err(e) = reader::read_preview(path).and_then(|(_, jpeg)| decode_rgb(&jpeg)) {
        errors.push(("preview", format!("{e:#}")));
    }
    let full = reader::read_metadata(path).and_then(|a| {
        if a.full.is_none() {
            return Ok(());
        }
        let (a, jpeg) = reader::read_full(path)?;
        partial::decode_focus_crop(&jpeg, a.shot.focus, CROP_SIZE, CROP_SIZE).map(|_| ())
    });
    if let Err(e) = full {
        errors.push(("full", format!("{e:#}")));
    }
    errors
}

/// The (ok, failed) counts of `(path, failed)` pairs per lower-cased extension.
fn tally<'a>(
    files: impl Iterator<Item = (&'a Path, bool)>,
) -> std::collections::BTreeMap<String, (usize, usize)> {
    let mut counts = std::collections::BTreeMap::new();
    for (path, failed) in files {
        let ext = path
            .extension()
            .map_or(String::new(), |e| e.to_string_lossy().to_lowercase());
        let c: &mut (usize, usize) = counts.entry(ext).or_default();
        if failed {
            c.1 += 1;
        } else {
            c.0 += 1;
        }
    }
    counts
}

/// Write out the partial decode so it can be checked by eye.
fn crop(path: &Path, out: &Path, size: Option<usize>) -> Result<()> {
    let size = size.unwrap_or(CROP_SIZE);
    let t = Instant::now();
    let (a, jpeg) = reader::read_full(path)?;
    println!(
        "read JpgFromRaw ({} bytes) in {:?}",
        jpeg.len(),
        t.elapsed()
    );

    let t = Instant::now();
    let c = partial::decode_focus_crop(&jpeg, a.shot.focus, size, size)?;
    println!(
        "crop {}x{} at ({},{}) point ({},{}) in {:?}",
        c.crop.width,
        c.crop.height,
        c.crop.x,
        c.crop.y,
        c.point_x,
        c.point_y,
        t.elapsed()
    );

    let rgb: Vec<u8> = c
        .crop
        .pixels
        .chunks_exact(4)
        .flat_map(|p| p[..3].to_vec())
        .collect();
    let (rgb, w, h) = apply_orientation(&rgb, c.crop.width, c.crop.height, a.orientation);
    image::save_buffer(out, &rgb, w as u32, h as u32, image::ColorType::Rgb8)?;
    println!("wrote {out:?} ({w}x{h})");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previews_takes_the_out_dir_inputs_near_and_threads() {
        let args = |s: &str| s.split(' ').map(String::from).collect::<Vec<_>>();
        assert_eq!(
            parse_previews(&args("out a b --near 640 8")).unwrap(),
            PreviewsArgs {
                out: PathBuf::from("out"),
                inputs: vec![PathBuf::from("a"), PathBuf::from("b")],
                near: 640,
                threads: 8,
            }
        );
        let one = parse_previews(&args("--near 800 out a")).unwrap();
        assert_eq!((one.inputs.len(), one.near, one.threads), (1, 800, 1));
        // With only the out dir and one input, a numeric last argument is the input.
        assert_eq!(
            parse_previews(&args("out 8 --near 640")).unwrap().inputs,
            vec![PathBuf::from("8")]
        );
        for bad in [
            "out a",
            "out --near 640",
            "out a --near",
            "out a --near x",
            "out a b --near 640 0",
            "out a --near 0",
        ] {
            assert!(parse_previews(&args(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn summary_takes_mean_median_p95_and_max() {
        let ms: Vec<f64> = (1..=20).rev().map(f64::from).collect();
        assert_eq!(summary(ms), (10.5, 11.0, 20.0, 20.0));
        assert_eq!(summary(vec![4.0]), (4.0, 4.0, 4.0, 4.0));
        let ms: Vec<f64> = (1..=100).map(f64::from).collect();
        assert_eq!(summary(ms), (50.5, 51.0, 96.0, 100.0));
    }

    #[test]
    fn detect_line_lists_the_path_faces_and_times() {
        let face = |side: f32, score: f32| faces::Face {
            x: 0.0,
            y: 0.0,
            width: side,
            height: side * 1.2,
            score,
            left_eye: (0.0, 0.0),
            right_eye: (0.0, 0.0),
            nose: (0.0, 0.0),
            mouth_left: (0.0, 0.0),
            mouth_right: (0.0, 0.0),
        };
        assert_eq!(
            detect_line("a.DNG", false, &[], 41.26, 15.04),
            "a.DNG  whole  0 face(s)  decode 41.3ms  detection 15.0ms"
        );
        assert_eq!(
            detect_line(
                "b.ARW",
                true,
                &[face(50.0, 0.912), face(40.0, 0.6)],
                30.0,
                9.94
            ),
            "b.ARW  crop  2 face(s): 60px 0.91, 48px 0.60  decode 30.0ms  detection 9.9ms"
        );
    }

    fn upright() -> faces::Face {
        faces::Face {
            x: 10.0,
            y: 20.0,
            width: 30.0,
            height: 40.0,
            score: 0.9,
            left_eye: (15.0, 25.0),
            right_eye: (35.0, 26.0),
            nose: (0.0, 0.0),
            mouth_left: (0.0, 0.0),
            mouth_right: (0.0, 0.0),
        }
    }

    #[test]
    fn eye_squares_follow_the_inter_ocular_distance() {
        let mut f = upright();
        f.left_eye = (100.0, 50.0);
        f.right_eye = (160.0, 50.0);
        assert_eq!(eye_squares(&f), [((100, 50), 48), ((160, 50), 48)]);
        f.right_eye = (130.0, 90.0);
        assert_eq!(eye_squares(&f)[1], ((130, 90), 40));
        f.right_eye = (110.0, 50.4);
        assert_eq!(
            eye_squares(&f),
            [((100, 50), EYE_CROP_MIN), ((110, 50), EYE_CROP_MIN)]
        );
    }

    #[test]
    fn eyes_line_lists_the_face_its_ear_and_the_judgment() {
        let face = faces::Face {
            width: 80.4,
            height: 96.6,
            ..upright()
        };
        assert_eq!(
            eyes_line("a.ARW", true, &face, Some(0.05), None, Some(18.26), 49.04),
            "a.ARW  crop  97px  ear 0.0500  0.93 closed  presence 18.3  yaw -  pitch -  roll -  model 49.0ms"
        );
        let pose = pose::Pose {
            yaw: 12.34,
            pitch: -5.06,
            roll: 0.0,
        };
        assert_eq!(
            eyes_line("b.DNG", false, &face, Some(0.3), Some(pose), Some(-12.0), 50.0),
            "b.DNG  whole  97px  ear 0.3000  0.01 open  presence -12.0  yaw 12.3  pitch -5.1  roll 0.0  model 50.0ms"
        );
        assert_eq!(
            eyes_line("e.DNG", false, &face, Some(0.3), Some(pose), Some(-12.5), 50.0),
            "e.DNG  whole  97px  ear 0.3000  - unknown  presence -12.5  yaw 12.3  pitch -5.1  roll 0.0  model 50.0ms"
        );
        let side = faces::Face {
            right_eye: (25.0, 25.0),
            ..face
        };
        assert_eq!(
            eyes_line("f.ARW", true, &side, Some(0.3), None, Some(-0.5), 50.0),
            "f.ARW  crop  97px  ear 0.3000  - unknown  presence -0.5  yaw -  pitch -  roll -  model 50.0ms"
        );
        let small = faces::Face {
            width: 40.0,
            height: 50.0,
            ..upright()
        };
        assert_eq!(
            eyes_line("c.ARW", true, &small, Some(0.05), Some(pose), Some(20.0), 48.0),
            "c.ARW  crop  50px  ear 0.0500  - unknown  presence 20.0  yaw 12.3  pitch -5.1  roll 0.0  model 48.0ms"
        );
        assert_eq!(
            eyes_line("d.ARW", true, &face, None, None, None, 48.0),
            "d.ARW  crop  97px  ear -  - unknown  presence -  yaw -  pitch -  roll -  model 48.0ms"
        );
    }

    #[test]
    fn features_line_lists_every_column_with_dashes_for_missing_values() {
        let face = faces::Face {
            width: 80.4,
            height: 96.6,
            ..upright()
        };
        let analysis = Ok(scan::Analysis {
            cue: candidate::Cue {
                face: Some(face),
                eye_offset: Some(0.04567),
                edge_gap: Some(0.25),
                ..candidate::Cue::default()
            },
            sharpness: Some(123.45678),
            full_eye_sharp: None,
            gate_count: Some(3),
        });
        let eyes = Ok(EyesFeatures {
            capture_time: Some("2026:09:19 10:11:12".into()),
            subsec: Some("345".into()),
            af: true,
            side: Some(96.6),
            ear: Some(0.21234),
            open: Some(0.98765),
            pose: Some(pose::Pose {
                yaw: -12.34,
                pitch: 4.06,
                roll: 0.0,
            }),
        });
        assert_eq!(
            features_line(
                "2026-09-19",
                "a.ARW",
                "Pick",
                "Pick",
                &analysis,
                40.04,
                &eyes,
                85.06,
                &Ok(EyeMid {
                    eye_af: true,
                    sharpness: Some(98.76543),
                }),
            ),
            "2026-09-19\ta.ARW\t2026:09:19 10:11:12\t345\tPick\tPick\t123.4568\t96.6\taf\t96.6\t0.2123\t0.9877\t-12.3\t4.1\t0.0\t0.0457\t0.2500\t3\t40.0\t85.1\t1\t98.7654"
        );
        let unknown = Ok(scan::Analysis::default());
        let no_face = Ok(EyesFeatures {
            capture_time: Some("2026:05:22 08:00:00".into()),
            subsec: None,
            af: false,
            side: None,
            ear: None,
            open: None,
            pose: None,
        });
        let line = features_line(
            "2026-05-22",
            "b.DNG",
            "-",
            "None",
            &unknown,
            30.0,
            &no_face,
            50.0,
            &Ok(EyeMid {
                eye_af: false,
                sharpness: None,
            }),
        );
        assert_eq!(
            line,
            "2026-05-22\tb.DNG\t2026:05:22 08:00:00\t-\t-\tNone\t-\t-\tnoaf\t-\t-\t-\t-\t-\t-\t-\t-\t-\t30.0\t50.0\t0\t-"
        );
        assert_eq!(
            line.split('\t').count(),
            FEATURES_HEADER.split('\t').count()
        );
        let failed = features_line(
            "x",
            "c.ARW",
            "err",
            "-",
            &Err("bad".into()),
            1.0,
            &Err("bad".into()),
            2.0,
            &Err("bad".into()),
        );
        assert_eq!(
            failed,
            "x\tc.ARW\terr\terr\terr\t-\terr\terr\terr\terr\terr\terr\terr\terr\terr\terr\terr\terr\t1.0\t2.0\terr\terr"
        );
    }

    #[test]
    fn allfaces_line_lists_the_counts_with_dashes_for_unknown_ones() {
        let counts = |soft| {
            Ok(Some(FaceCounts {
                judged: 4,
                closed: 1,
                soft,
            }))
        };
        assert_eq!(
            allfaces_line("2026-11-07", "a.ARW", &counts(Some(2)), 180.04),
            "2026-11-07\ta.ARW\t4\t1\t2\t180.0"
        );
        assert_eq!(
            allfaces_line("d", "b.ARW", &counts(None), 1.0),
            "d\tb.ARW\t4\t1\t-\t1.0"
        );
        assert_eq!(
            allfaces_line("d", "c.ARW", &Ok(None), 1.0),
            "d\tc.ARW\t-\t-\t-\t1.0"
        );
        let failed = allfaces_line("d", "e.ARW", &Err("bad".into()), 1.0);
        assert_eq!(failed, "d\te.ARW\terr\terr\terr\t1.0");
        assert_eq!(
            failed.split('\t').count(),
            ALLFACES_HEADER.split('\t').count()
        );
    }

    #[test]
    fn eyecrops_line_lists_the_face_and_its_eyes() {
        let face = faces::Face {
            x: 10.0,
            y: 20.0,
            width: 80.4,
            height: 96.6,
            score: 0.876,
            left_eye: (30.2, 50.0),
            right_eye: (70.0, 51.6),
            nose: (0.0, 0.0),
            mouth_left: (0.0, 0.0),
            mouth_right: (0.0, 0.0),
        };
        assert_eq!(
            eyecrops_line("a.ARW", 0, true, &face, 32, true),
            "a.ARW  0  crop  97px  0.88  eyes (30,50) (70,52)  eye crop 32px  nearest"
        );
        assert_eq!(
            eyecrops_line("b.DNG", 2, false, &face, 16, false),
            "b.DNG  2  whole  97px  0.88  eyes (30,50) (70,52)  eye crop 16px"
        );
    }

    #[test]
    fn tally_counts_per_lower_cased_extension() {
        let files = [
            ("a/1.CR3", false),
            ("a/2.cr3", true),
            ("b/3.cr3", false),
            ("b/4.JPG", false),
            ("b/5.arw", true),
        ];
        let counts = tally(files.iter().map(|&(p, f)| (Path::new(p), f)));
        assert_eq!(counts.len(), 3);
        assert_eq!(counts["cr3"], (2, 1));
        assert_eq!(counts["jpg"], (1, 0));
        assert_eq!(counts["arw"], (0, 1));
    }
}
