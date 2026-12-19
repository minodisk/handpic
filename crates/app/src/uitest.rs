//! The main view on GPUI's test platform: `Ui`, which opens it as `main`
//! does over a temporary index and settings store, and the UI tests.

use std::{
    fs,
    io::Write,
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock, mpsc},
    thread,
    time::{Duration, Instant},
};

use gpui_kit::{Context, Entity, TestAppContext, VisualTestContext, point, px};
use handpic_core::{Flag, scan::Priority};
use handpic_engine::store::Store;
use tempfile::TempDir;

use crate::{
    Handpic,
    args::Args,
    entries_of, file_name,
    filter::Orientation,
    fitted_name, menu,
    meta::Shown,
    open_index, open_library, open_main,
    panewidths::PaneWidths,
    progress,
    scan::{Priorities, Running},
    settings, trash, viewonly,
};

/// How long `wait_until` waits on the app's own threads before failing.
const WAIT: Duration = Duration::from_secs(10);

/// How long one harness phase may run before the watchdog aborts the test
/// process: a normal phase takes seconds and every wait the harness owns is
/// bounded by `WAIT`, so a phase past this hung inside a GPUI call or on a
/// lock, which would otherwise hold the CI job to its own limit.
const PHASE_MAX: Duration = Duration::from_secs(60);

/// The `log` records of every test in the process, each stamped with the
/// time since the first `Ui` opened, which a timed-out `wait_until` prints
/// for its own folder: no logger is installed under `cargo test` otherwise.
struct TestLog {
    started: Instant,
    lines: Mutex<Vec<String>>,
}

impl log::Log for TestLog {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::Level::Info
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            let line = format!(
                "{:>8.3}s [{}][{}] {}",
                self.started.elapsed().as_secs_f64(),
                record.target(),
                record.level(),
                record.args()
            );
            self.lines
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(line);
        }
    }

    fn flush(&self) {}
}

static LOG: OnceLock<TestLog> = OnceLock::new();

fn install_log() {
    let log = LOG.get_or_init(|| TestLog {
        started: Instant::now(),
        lines: Mutex::new(Vec::new()),
    });
    if log::set_logger(log).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
}

/// The logged lines that name `dir`, a temporary folder's unique name.
fn log_lines(dir: &str) -> String {
    LOG.get().map_or_else(String::new, |log| {
        log.lines
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .filter(|line| line.contains(dir))
            .map(|line| format!("\n  {line}"))
            .collect()
    })
}

/// The harness phase under way: its label and when it started.
struct Phase {
    label: String,
    started: Instant,
}

/// The watchdog's first line, the phase that ran past `limit`.
fn watchdog_report(label: &str, elapsed: Duration, limit: Duration) -> String {
    format!(
        "UI test watchdog: phase `{label}` has run for {:.1}s, over {:.1}s; aborting\n",
        elapsed.as_secs_f64(),
        limit.as_secs_f64()
    )
}

/// A thread that hands `on_fire` the report once the phase set last has run
/// past its limit, and ends when the watchdog is dropped.
struct Watchdog {
    phase: Arc<Mutex<Phase>>,
    /// Dropped with the watchdog, which disconnects the thread's wait.
    _stop: mpsc::Sender<()>,
}

impl Watchdog {
    fn start(label: &str, limit: Duration, on_fire: impl FnOnce(String) + Send + 'static) -> Self {
        let phase = Arc::new(Mutex::new(Phase {
            label: label.to_owned(),
            started: Instant::now(),
        }));
        let (stop, stopped) = mpsc::channel::<()>();
        let watched = phase.clone();
        thread::spawn(move || {
            loop {
                let (label, elapsed) = {
                    let phase = watched.lock().unwrap_or_else(|e| e.into_inner());
                    (phase.label.clone(), phase.started.elapsed())
                };
                if elapsed >= limit {
                    on_fire(watchdog_report(&label, elapsed, limit));
                    return;
                }
                match stopped.recv_timeout(limit - elapsed) {
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    _ => return,
                }
            }
        });
        Self { phase, _stop: stop }
    }

    fn set(&self, label: impl Into<String>) {
        *self.phase.lock().unwrap_or_else(|e| e.into_inner()) = Phase {
            label: label.into(),
            started: Instant::now(),
        };
    }
}

/// Writes the report to stderr, which libtest does not capture and an abort
/// does not lose, the phase first so it is out even if the hung thread holds
/// `LOG`, then `dir`'s log lines, and aborts.
fn abort_with(report: String, dir: &str) {
    let mut stderr = std::io::stderr();
    let _ = stderr.write_all(report.as_bytes());
    let _ = stderr.flush();
    let _ = stderr.write_all(format!("log:{}\n", log_lines(dir)).as_bytes());
    let _ = stderr.flush();
    std::process::abort();
}

pub struct Ui {
    pub cx: VisualTestContext,
    /// Taken at the drop, so the view goes with the app.
    view: Option<Entity<Handpic>>,
    /// The view's scan, cancelled when the `Ui` drops while panicking.
    scan: Running,
    /// The quit handlers' stops and drains that timed out, asserted empty
    /// after the quit.
    quit_timeouts: Arc<Mutex<Vec<&'static str>>>,
    /// Taken at the drop, which removes it once the app's threads let go.
    dir: Option<TempDir>,
    /// Last, so it still watches while `cx` drops after `Drop::drop`.
    watchdog: Watchdog,
}

impl Ui {
    /// The main window over a new index, library and settings store in a
    /// temporary folder, with no folder open.
    pub fn open() -> Self {
        Self::open_with(Args::default())
    }

    /// `open`, under the command line's `args`.
    pub fn open_with(args: Args) -> Self {
        install_log();
        let dir = tempfile::tempdir().unwrap();
        let name = dir
            .path()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let watchdog = Watchdog::start("TestAppContext::single", PHASE_MAX, move |report| {
            abort_with(report, &name)
        });
        let cx = TestAppContext::single();
        // The view's scan, watchers and writers are threads of their own, so
        // the scheduler may park while they work.
        cx.executor().allow_parking();
        watchdog.set("opening the index, the library and the settings");
        let index = open_index(Some(dir.path().join("index.sqlite")));
        let library = open_library(Some(dir.path().join("library.sqlite")));
        assert!(library.is_some(), "the test library did not open");
        let settings = settings::load(Some(dir.path().join("settings.sqlite")), None);
        watchdog.set("open_main");
        let (window, view) = cx
            .update(|cx| open_main(args, index, library, settings, None, cx))
            .unwrap();
        let mut cx = VisualTestContext::from_window(window, &cx);
        watchdog.set("setting the scan priorities");
        // Pass 2 at the app's lowest priority starves past `WAIT` behind the
        // other tests running in parallel, on every OS.
        let (scan, quit_timeouts) = view.update(&mut cx, |view, _| {
            view.scan_priorities = Priorities {
                extract: Priority::Normal,
                faces: Priority::Normal,
                allfaces: Priority::Normal,
            };
            (view.scan.clone(), view.quit_timeouts.clone())
        });
        watchdog.set("the open's run_until_parked");
        cx.run_until_parked();
        watchdog.set("test body, after the open");
        Self {
            cx,
            view: Some(view),
            scan,
            quit_timeouts,
            dir: Some(dir),
            watchdog,
        }
    }

    pub fn read<R>(&self, read: impl FnOnce(&Handpic) -> R) -> R {
        self.view
            .as_ref()
            .unwrap()
            .read_with(&self.cx, |view, _| read(view))
    }

    pub fn update<R>(
        &mut self,
        update: impl FnOnce(&mut Handpic, &mut Context<Handpic>) -> R,
    ) -> R {
        self.watchdog.set("update");
        let view = self.view.clone().unwrap();
        let result = view.update(&mut self.cx, update);
        self.cx.run_until_parked();
        self.watchdog.set("test body, after update");
        result
    }

    pub fn dir(&self) -> &Path {
        self.dir.as_ref().unwrap().path()
    }

    /// Writes `files` (name, Orientation tag) as generated DNGs into a
    /// `photos` folder, opens it as a click in the tree does and waits for the
    /// listing, both scan passes and the current file's preview.
    pub fn open_folder(&mut self, files: &[(&str, u16)]) -> PathBuf {
        self.open_folder_named("photos", files)
    }

    /// `open_folder`, into a folder named `name`.
    pub fn open_folder_named(&mut self, name: &str, files: &[(&str, u16)]) -> PathBuf {
        let folder = self.dir().join(name);
        fs::create_dir(&folder).unwrap();
        for (name, orientation) in files {
            fs::write(folder.join(name), dng(*orientation)).unwrap();
        }
        let path = folder.to_string_lossy().into_owned();
        self.update(|view, cx| view.open_from_tree(path, cx).detach());
        self.wait_idle("the folder's listing, scan and preview", files.len());
        folder
    }

    /// Waits until `listed` files are listed, the view is idle (no listing,
    /// scan or run) and the current file's preview is on screen.
    pub fn wait_idle(&mut self, what: &str, listed: usize) {
        self.wait_until(what, |view| {
            view.dir.is_some()
                && view.all.len() == listed
                && view.status_of().idle()
                && view.screen.as_ref().map(|s| &s.path) == view.current_path().as_ref()
        });
    }

    /// The current file's name.
    pub fn current(&self) -> String {
        self.read(|view| file_name(&view.files[view.pager.current()]))
    }

    /// The shown files' names, in the strip's order.
    pub fn names(&self) -> Vec<String> {
        self.read(|view| view.files.iter().map(|p| file_name(p)).collect())
    }

    /// Runs the test platform's work until `done` holds for the view,
    /// letting the app's own threads, which the platform does not run, catch
    /// up in real time; fails the test after `WAIT`.
    pub fn wait_until(&mut self, what: &str, done: impl Fn(&Handpic) -> bool) {
        self.watchdog.set(format!("waiting for {what}"));
        let started = Instant::now();
        loop {
            self.cx.run_until_parked();
            if self.read(&done) {
                self.watchdog
                    .set(format!("test body, after waiting for {what}"));
                return;
            }
            if started.elapsed() >= WAIT {
                let state = self.read(|view| {
                    let s = view.status_of();
                    format!(
                        "dir {:?}, listed {}, listing {}, scan {:?}, running {}, opening {:?}, screen {:?}, current {:?}",
                        view.dir,
                        view.all.len(),
                        s.listing,
                        s.scan,
                        s.running,
                        s.opening,
                        view.screen.as_ref().map(|s| &s.path),
                        view.current_path(),
                    )
                });
                let name = self
                    .dir()
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                panic!(
                    "timed out waiting for {what}: {state}; log:{}",
                    log_lines(&name)
                );
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
}

/// A baseline JPEG of `width` x `height`, a gradient.
fn jpeg(width: usize, height: usize) -> Vec<u8> {
    let rgb: Vec<u8> = (0..width * height)
        .flat_map(|i| [(i % width * 4) as u8, (i / width * 4) as u8, 128])
        .collect();
    let mut c = mozjpeg::Compress::new(mozjpeg::ColorSpace::JCS_RGB);
    c.set_size(width, height);
    let mut c = c.start_compress(Vec::new()).unwrap();
    c.write_scanlines(&rgb).unwrap();
    c.finish().unwrap()
}

/// The smallest DNG the reader takes: a little-endian TIFF whose IFD0 holds
/// the Orientation tag and an embedded preview JPEG, and no raw data.
fn dng(orientation: u16) -> Vec<u8> {
    let preview = jpeg(64, 48);
    let entries: [(u16, u16, u32); 3] = [
        (0x0112, 3, u32::from(orientation)),
        (0x0201, 4, 8 + 2 + 3 * 12 + 4),
        (0x0202, 4, preview.len() as u32),
    ];
    let mut buf = b"II".to_vec();
    buf.extend_from_slice(&42u16.to_le_bytes());
    buf.extend_from_slice(&8u32.to_le_bytes());
    buf.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    for (tag, kind, value) in entries {
        buf.extend_from_slice(&tag.to_le_bytes());
        buf.extend_from_slice(&kind.to_le_bytes());
        buf.extend_from_slice(&1u32.to_le_bytes());
        buf.extend_from_slice(&value.to_le_bytes());
    }
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&preview);
    buf
}

/// Removes `dir`, retrying while the app's threads, which end only once
/// their senders are dropped, still hold its SQLite files open.
fn remove_within(dir: &Path, wait: Duration) -> bool {
    let started = Instant::now();
    loop {
        if fs::remove_dir_all(dir).is_ok() || !dir.exists() {
            return true;
        }
        if started.elapsed() > wait {
            return false;
        }
        thread::sleep(Duration::from_millis(10));
    }
}

impl Drop for Ui {
    /// Quits as the app does, running the quit handlers' drains, then
    /// removes the temporary folder.
    fn drop(&mut self) {
        self.view.take();
        if thread::panicking() {
            self.scan.cancel();
            self.watchdog.set("dropping the test context");
            return;
        }
        self.watchdog.set("quitting");
        self.cx.cx.quit();
        let timeouts = self.quit_timeouts.lock().unwrap().clone();
        assert!(timeouts.is_empty(), "the quit timed out on {timeouts:?}");
        self.watchdog.set("removing the temporary folder");
        let dir = self.dir.take().unwrap().keep();
        assert!(
            remove_within(&dir, WAIT),
            "{} is still held after the quit",
            dir.display()
        );
        self.watchdog.set("dropping the test context");
    }
}

#[test]
fn the_watchdog_reports_a_phase_past_its_limit() {
    let (sender, reports) = mpsc::channel();
    let _watchdog = Watchdog::start("a stuck phase", Duration::from_millis(20), move |report| {
        sender.send(report).unwrap()
    });
    let report = reports.recv_timeout(Duration::from_secs(10)).unwrap();
    assert!(report.contains("phase `a stuck phase`"), "{report}");
}

#[test]
fn a_watchdog_dropped_before_its_limit_does_not_fire() {
    let (sender, reports) = mpsc::channel::<String>();
    let watchdog = Watchdog::start("a phase", PHASE_MAX, move |report| {
        sender.send(report).unwrap()
    });
    drop(watchdog);
    assert_eq!(
        reports.recv_timeout(Duration::from_secs(10)),
        Err(mpsc::RecvTimeoutError::Disconnected)
    );
}

#[test]
fn opens_with_no_folder() {
    let mut ui = Ui::open();
    ui.wait_until("the index eviction", |view| view.eviction.is_finished());
    ui.read(|view| {
        assert!(view.index.is_ok());
        assert!(view.dir.is_none());
        assert!(view.files.is_empty());
        assert_eq!(view.status.as_ref(), "no folder");
    });
    let quads = ui.cx.update(|window, _| window.painted_quads());
    assert!(!quads.is_empty());
    let dir = ui.dir().to_path_buf();
    drop(ui);
    assert!(!dir.exists());
}

#[test]
fn opening_a_folder_lists_its_files() {
    let mut ui = Ui::open();
    ui.open_folder(&[("c.dng", 1), ("a.dng", 1), ("b.dng", 1)]);
    assert_eq!(ui.names(), ["a.dng", "b.dng", "c.dng"]);
    assert_eq!(ui.current(), "a.dng");
    ui.read(|view| {
        assert!(!view.view_only);
        assert_eq!(view.view_only_badge(), None);
        assert_eq!(view.status().as_ref(), "");
        assert_eq!(view.failed, 0);
        let cells = view.strip_cells();
        let names: Vec<&str> = cells.iter().map(|c| c.name.as_ref()).collect();
        assert_eq!(names, ["a.dng", "b.dng", "c.dng"]);
        let current: Vec<bool> = cells.iter().map(|c| c.current).collect();
        assert_eq!(current, [true, false, false]);
    });
}

#[test]
fn a_jpeg_folder_shows_the_view_only_badge_and_reports_its_note() {
    let mut ui = Ui::open();
    let folder = ui.dir().join("jpegs");
    fs::create_dir(&folder).unwrap();
    for name in ["a.jpg", "b.jpg"] {
        fs::write(folder.join(name), jpeg(64, 48)).unwrap();
    }
    let path = folder.to_string_lossy().into_owned();
    ui.update(|view, cx| view.open_from_tree(path, cx).detach());
    ui.wait_idle("the JPEG folder's listing, scan and preview", 2);
    ui.read(|view| {
        assert!(view.view_only);
        assert_eq!(view.view_only_badge(), Some(viewonly::VIEW_ONLY_NOTE));
        assert!(
            view.status_of()
                .notes
                .contains(&viewonly::VIEW_ONLY_NOTE.to_owned())
        );
    });
}

/// The view at one notify, as the meta pane sees it: the open folder, the
/// shown file's name, whether the pane's lookup found `Facts`, and whether
/// the file now at `stale`, an index of the previous folder, has `Facts`.
struct MetaSample {
    dir: Option<String>,
    shown: Option<String>,
    facts: bool,
    stale_has_facts: bool,
}

fn shown_name(view: &Handpic) -> Option<String> {
    view.shown.as_ref().map(|(_, shown)| match shown {
        Shown::Read(meta) => meta.name.clone(),
        Shown::Failed { name, .. } => name.clone(),
    })
}

#[test]
fn the_meta_pane_shows_no_index_rows_of_the_previous_file_across_a_folder_open() {
    let mut ui = Ui::open();
    // Opened and scanned first, so its files have `Facts` at the later open.
    let second = ui.open_folder_named("second", &[("b1.dng", 1), ("b2.dng", 1)]);
    let second_dir = ui.read(|view| view.dir.clone());
    ui.open_folder_named("first", &[("a1.dng", 1), ("a2.dng", 1)]);
    let stale = ui.read(|view| {
        assert_eq!(shown_name(view).as_deref(), Some("a1.dng"));
        assert!(view.shown_facts().is_some());
        view.shown.as_ref().and_then(|(at, _)| *at).unwrap()
    });
    // The listing and the preview may both land in one `run_until_parked`,
    // so the state between them is sampled on every notify.
    let samples = Arc::new(Mutex::new(Vec::new()));
    let sink = samples.clone();
    ui.update(|_, cx| {
        cx.observe_self(move |view, _| {
            let stale_has_facts = view
                .files
                .get(stale)
                .is_some_and(|p| view.facts.contains_key(p.to_string_lossy().as_ref()));
            sink.lock().unwrap().push(MetaSample {
                dir: view.dir.clone(),
                shown: shown_name(view),
                facts: view.shown_facts().is_some(),
                stale_has_facts,
            });
        })
        .detach()
    });
    let path = second.to_string_lossy().into_owned();
    ui.update(|view, cx| view.open_from_tree(path, cx).detach());
    ui.wait_idle("the second folder's listing, scan and preview", 2);
    {
        let samples = samples.lock().unwrap();
        let between: Vec<&MetaSample> = samples
            .iter()
            .filter(|s| s.dir == second_dir && s.shown.as_deref() == Some("a1.dng"))
            .collect();
        assert!(
            !between.is_empty(),
            "no notify between the second folder's listing and its first preview"
        );
        for sample in between {
            assert!(
                sample.stale_has_facts,
                "the second folder's file at the stale index has no Facts"
            );
            assert!(
                !sample.facts,
                "the pane looked up Facts for a1.dng in the second folder"
            );
        }
    }
    ui.read(|view| {
        assert_eq!(shown_name(view).as_deref(), Some("b1.dng"));
        let current = view.current_path().unwrap();
        let own = view.facts.get(&current).unwrap();
        assert!(view.shown_facts().is_some_and(|f| std::ptr::eq(f, own)));
    });
}

#[test]
fn the_paging_keys_move_through_the_keymap_and_wrap() {
    let mut ui = Ui::open();
    ui.open_folder(&[("a.dng", 1), ("b.dng", 1), ("c.dng", 1)]);
    ui.cx.simulate_keystrokes("right");
    assert_eq!(ui.current(), "b.dng");
    ui.cx.simulate_keystrokes("right right");
    assert_eq!(ui.current(), "a.dng");
    ui.cx.simulate_keystrokes("left");
    assert_eq!(ui.current(), "c.dng");
    let current = ui.read(|view| {
        view.strip_cells()
            .iter()
            .map(|c| c.current)
            .collect::<Vec<_>>()
    });
    assert_eq!(current, [false, false, true]);
    ui.wait_idle("the last file's preview", 3);
}

#[test]
fn a_judgment_key_judges_the_current_file_in_the_view_the_index_and_the_strip() {
    let mut ui = Ui::open();
    let folder = ui.open_folder(&[("a.dng", 1), ("b.dng", 1)]);
    ui.cx.simulate_keystrokes("3");
    let (rating, marks, dir) = ui.read(|view| {
        let path = view.files[0].to_string_lossy().into_owned();
        (
            view.judgments.get(&path).and_then(|s| s.rating),
            view.strip_cells()[0].marks,
            view.dir.clone().unwrap(),
        )
    });
    assert_eq!(rating, Some(3));
    assert_eq!((marks.stars, marks.flag), (3, Flag::None));
    ui.wait_until("the rating's index row", |view| {
        let reader = view.reader.as_ref().unwrap();
        entries_of(reader, &dir).is_some_and(|(judgments, _, _)| {
            judgments
                .iter()
                .any(|(path, state)| path.ends_with("a.dng") && state.rating == Some(3))
        })
    });
    ui.wait_until("the rating's sidecar", |_| folder.join("a.xmp").exists());
    ui.wait_idle("the current file's preview", 2);
}

#[test]
fn the_last_judged_key_lands_after_the_last_judged_file() {
    let mut ui = Ui::open();
    ui.open_folder(&[
        ("a.dng", 1),
        ("b.dng", 1),
        ("c.dng", 1),
        ("d.dng", 1),
        ("e.dng", 1),
    ]);
    ui.cx.simulate_keystrokes("end l");
    assert_eq!(ui.current(), "a.dng");
    ui.cx.simulate_keystrokes("3");
    assert_eq!(ui.current(), "b.dng");
    ui.cx.simulate_keystrokes("right p");
    assert_eq!(ui.current(), "d.dng");
    ui.cx.simulate_keystrokes("end l");
    assert_eq!(ui.current(), "d.dng");
    ui.wait_idle("the landed file's preview", 5);
}

#[test]
fn a_filter_choice_narrows_the_files_and_lands_on_the_anchor() {
    let mut ui = Ui::open();
    ui.open_folder(&[("a.dng", 1), ("b.dng", 6), ("c.dng", 1), ("d.dng", 8)]);
    ui.cx.simulate_keystrokes("right");
    assert_eq!(ui.current(), "b.dng");
    ui.update(|view, cx| {
        view.apply_menu(
            vec![menu::Action::Toggle(menu::Toggle::Orientation(
                Orientation::Landscape,
            ))],
            cx,
        )
    });
    assert_eq!(ui.names(), ["a.dng", "c.dng"]);
    assert_eq!(ui.current(), "c.dng");
    let cells = ui.read(|view| view.strip_cells().len());
    assert_eq!(cells, 2);
    ui.wait_idle("the anchor's preview", 4);
}

#[test]
fn the_settings_modal_drops_the_paging_keys_until_escape_closes_it() {
    let mut ui = Ui::open();
    ui.open_folder(&[("a.dng", 1), ("b.dng", 1)]);
    let open = if cfg!(target_os = "macos") {
        "cmd-,"
    } else {
        "ctrl-,"
    };
    let settings = ui.read(|view| view.settings_view.clone());
    let is_open = |ui: &Ui| settings.read_with(&ui.cx, |settings, _| settings.is_open());
    let before = ui.cx.update(|window, _| window.painted_quads().len());
    ui.cx.simulate_keystrokes(open);
    assert!(is_open(&ui));
    let after = ui.cx.update(|window, _| window.painted_quads().len());
    assert!(
        after > before,
        "the modal drew nothing: {before} -> {after} quads"
    );
    ui.cx.simulate_keystrokes("right");
    assert_eq!(ui.current(), "a.dng");
    ui.cx.simulate_keystrokes("escape");
    assert!(!is_open(&ui));
    ui.cx.simulate_keystrokes("right");
    assert_eq!(ui.current(), "b.dng");
    ui.wait_idle("the next file's preview", 2);
}

#[test]
fn the_settings_layer_lies_under_the_title_bar_and_fills_the_rest() {
    let mut ui = Ui::open();
    ui.open_folder(&[("a.dng", 1)]);
    let open = if cfg!(target_os = "macos") {
        "cmd-,"
    } else {
        "ctrl-,"
    };
    let settings = ui.read(|view| view.settings_view.clone());
    ui.cx.simulate_keystrokes(open);
    assert!(settings.read_with(&ui.cx, |settings, _| settings.is_open()));
    let bounds = ui
        .cx
        .debug_bounds("settings-box")
        .expect("the settings box is not drawn");
    let (viewport, pad) = ui.cx.update(|window, _| {
        (
            window.viewport_size(),
            gpui_kit::component::window_paddings(window),
        )
    });
    assert_eq!(bounds.origin.x, pad.left);
    assert_eq!(
        bounds.origin.y,
        pad.top + gpui_kit::component::TITLE_BAR_HEIGHT
    );
    assert_eq!(bounds.right(), viewport.width - pad.right);
    assert_eq!(bounds.bottom(), viewport.height - pad.bottom);
    ui.cx.simulate_click(
        gpui_kit::point(viewport.width / 2., pad.top + px(10.)),
        gpui_kit::Modifiers::default(),
    );
    assert!(settings.read_with(&ui.cx, |settings, _| settings.is_open()));
}

#[test]
fn the_no_folder_message_wraps_inside_a_narrow_preview_and_still_opens_the_picker() {
    // The test text system gives every glyph the same synthetic width, which
    // puts this message between the narrow preview's 208 px content box and
    // the default window's preview, so it is one line only when wide.
    let mut ui = Ui::open();
    let wide = ui
        .cx
        .debug_bounds("empty-text")
        .expect("the no-folder message is not drawn");
    ui.update(|view, _| {
        view.pane_widths = PaneWidths {
            left: 480.,
            right: 480.,
        }
    });
    let height = ui.cx.update(|window, _| window.viewport_size().height);
    ui.cx.simulate_resize(gpui_kit::size(px(1200.), height));
    ui.cx.run_until_parked();
    let pad = ui
        .cx
        .update(|window, _| gpui_kit::component::window_paddings(window));
    let bounds = ui
        .cx
        .debug_bounds("empty-text")
        .expect("the no-folder message is not drawn");
    assert!(bounds.origin.x >= pad.left + px(480. + 16.), "{bounds:?}");
    assert!(bounds.right() <= pad.left + px(720. - 16.), "{bounds:?}");
    assert!(bounds.size.height > wide.size.height, "{bounds:?} {wide:?}");
    assert!(!ui.cx.did_prompt_for_paths());
    ui.cx
        .simulate_click(bounds.center(), gpui_kit::Modifiers::default());
    assert!(ui.cx.did_prompt_for_paths());
}

#[test]
fn the_title_bar_lies_above_the_trash_dialog_and_keeps_its_focus() {
    let mut ui = Ui::open();
    ui.open_folder(&[("a.dng", 1), ("b.dng", 1)]);
    ui.update(|view, cx| {
        let paths = [view.files[0].to_string_lossy().into_owned()];
        view.confirm_trash(&paths, crate::trash::Mode::Trash, cx);
        assert!(view.trash.busy());
    });
    ui.cx.run_until_parked();
    let run = ui.read(|view| view.trash_buttons[0].clone());
    let focused = |ui: &mut Ui| ui.cx.update(|window, _| run.is_focused(window));
    assert!(focused(&mut ui), "the dialog's run button has no focus");
    let (viewport, pad) = ui.cx.update(|window, _| {
        (
            window.viewport_size(),
            gpui_kit::component::window_paddings(window),
        )
    });
    ui.cx.simulate_click(
        gpui_kit::point(viewport.width / 2., pad.top + px(10.)),
        gpui_kit::Modifiers::default(),
    );
    ui.read(|view| {
        assert_eq!(view.bar_presses, 1, "the press did not reach the bar");
        assert!(view.trash.busy());
    });
    assert!(focused(&mut ui), "a press on the bar moved the focus");
    ui.cx.simulate_click(
        gpui_kit::point(pad.left + px(5.), viewport.height - pad.bottom - px(5.)),
        gpui_kit::Modifiers::default(),
    );
    ui.read(|view| {
        assert_eq!(view.bar_presses, 1);
        assert!(view.trash.busy());
    });
    assert!(focused(&mut ui), "a press on the backdrop moved the focus");
}

#[test]
fn the_settings_do_not_open_under_the_cache_confirmation() {
    let mut ui = Ui::open();
    ui.open_folder(&[("a.dng", 1)]);
    ui.update(|view, cx| {
        view.press_clear(cx);
        assert!(view.clear.asking());
    });
    ui.cx.run_until_parked();
    let view = ui.view.clone().unwrap();
    view.update_in(&mut ui.cx, |view, window, cx| {
        view.open_settings(window, cx)
    });
    let settings = ui.read(|view| view.settings_view.clone());
    assert!(!settings.read_with(&ui.cx, |settings, _| settings.is_open()));
}

#[test]
fn the_settings_key_opens_the_settings_from_the_tree_but_not_from_a_rename() {
    let mut ui = Ui::open();
    let folder = ui.open_folder(&[("a.dng", 1), ("b.dng", 1)]);
    let open = if cfg!(target_os = "macos") {
        "cmd-,"
    } else {
        "ctrl-,"
    };
    let settings = ui.read(|view| view.settings_view.clone());
    let is_open = |ui: &Ui| settings.read_with(&ui.cx, |settings, _| settings.is_open());
    ui.update(|view, cx| view.set_tree_keys(true, cx));
    ui.cx.simulate_keystrokes(open);
    assert!(is_open(&ui));
    ui.cx.simulate_keystrokes("escape");
    assert!(!is_open(&ui));
    ui.read(|view| assert!(view.tree_keys));

    let path = folder.to_string_lossy().into_owned();
    let view = ui.view.clone().unwrap();
    view.update_in(&mut ui.cx, |view, window, cx| {
        if !view.tree_rows.iter().any(|row| row.path == path) {
            view.tree_rows.push(crate::tree::Row {
                depth: 0,
                path: path.clone(),
                name: "photos".into(),
                expanded: false,
                expandable: false,
                raw_count: None,
                failed: None,
                label: None,
            });
        }
        view.start_rename(path, None, window, cx);
        assert!(view.rename_owns_keys());
    });
    ui.cx.run_until_parked();
    ui.cx.simulate_keystrokes(open);
    assert!(!is_open(&ui));
}

#[test]
fn a_step_up_on_the_group_threshold_field_applies_it() {
    let mut ui = Ui::open();
    let open = if cfg!(target_os = "macos") {
        "cmd-,"
    } else {
        "ctrl-,"
    };
    let settings = ui.read(|view| view.settings_view.clone());
    let changes = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let _subscription = ui.cx.update(|_, cx| {
        let changes = changes.clone();
        cx.subscribe(
            &settings,
            move |_, change: &crate::settingsview::Change, _| {
                changes.borrow_mut().push(change.clone());
            },
        )
    });
    ui.cx.simulate_keystrokes(open);
    assert!(settings.read_with(&ui.cx, |settings, _| settings.is_open()));
    assert_eq!(ui.read(|view| view.settings.group_min_faces), 2);
    let page = ui
        .cx
        .debug_bounds("settings-box")
        .expect("the settings box is not drawn");
    // The sidebar's pages are not drawn with a selector: press down its
    // left side until the Culling page, the field's, is shown.
    let mut y = page.top() + px(8.);
    while ui.cx.debug_bounds("group-field").is_none() {
        assert!(y < page.bottom(), "the Culling page never showed");
        ui.cx.simulate_click(
            gpui_kit::point(page.left() + px(80.), y),
            gpui_kit::Modifiers::default(),
        );
        ui.cx.run_until_parked();
        y += px(6.);
    }
    let field = ui.cx.debug_bounds("group-field").unwrap();
    // The increment button is the right end of the 120 px field.
    ui.cx.simulate_click(
        gpui_kit::point(field.left() + px(110.), field.center().y),
        gpui_kit::Modifiers::default(),
    );
    ui.cx.run_until_parked();
    assert_eq!(
        *changes.borrow(),
        [crate::settingsview::Change::GroupMinFaces(3)]
    );
    assert_eq!(ui.read(|view| view.settings.group_min_faces), 3);
}

#[test]
fn a_wrap_choice_on_the_culling_page_applies_and_persists_it() {
    let mut ui = Ui::open();
    ui.open_folder(&[("a.dng", 1), ("b.dng", 1)]);
    let open = if cfg!(target_os = "macos") {
        "cmd-,"
    } else {
        "ctrl-,"
    };
    ui.cx.simulate_keystrokes(open);
    let page = ui
        .cx
        .debug_bounds("settings-box")
        .expect("the settings box is not drawn");
    let mut y = page.top() + px(8.);
    while ui.cx.debug_bounds("wrap-never").is_none() {
        assert!(y < page.bottom(), "the Culling page never showed");
        ui.cx.simulate_click(
            gpui_kit::point(page.left() + px(80.), y),
            gpui_kit::Modifiers::default(),
        );
        ui.cx.run_until_parked();
        y += px(6.);
    }
    let radio = ui.cx.debug_bounds("wrap-never").unwrap();
    ui.cx.simulate_click(
        gpui_kit::point(radio.left() + px(6.), radio.center().y),
        gpui_kit::Modifiers::default(),
    );
    ui.cx.run_until_parked();
    assert_eq!(
        ui.read(|view| view.settings.wrap_at_ends),
        crate::wrap::Mode::Never
    );
    assert!(ui.read(|view| view.settings.writes.drain(settings::DRAIN_TIMEOUT)));
    let store = Store::open(&ui.dir().join("settings.sqlite"), Default::default).unwrap();
    assert_eq!(
        store.values().unwrap().get("wrapAtEnds"),
        Some(&serde_json::json!("never"))
    );
    let settings = ui.read(|view| view.settings_view.clone());
    ui.cx.simulate_keystrokes("escape");
    ui.cx.run_until_parked();
    assert!(!settings.read_with(&ui.cx, |settings, _| settings.is_open()));
    // At the first file a press of `left` no longer wraps.
    assert_eq!(ui.current(), "a.dng");
    ui.cx.simulate_keystrokes("left");
    assert_eq!(ui.current(), "a.dng");
    ui.cx.simulate_keystrokes("right right");
    assert_eq!(ui.current(), "b.dng");
    ui.wait_idle("the last file's preview", 2);
}

/// Flips the MCP page's server switch as a click does.
fn flip_mcp(ui: &mut Ui) {
    let settings = ui.read(|view| view.settings_view.clone());
    settings.update(&mut ui.cx, |view, cx| view.flip_mcp_enabled(cx));
    ui.cx.run_until_parked();
}

/// The stored `mcpEnabled`, once the view's writes are in.
fn stored_mcp_enabled(ui: &Ui) -> Option<serde_json::Value> {
    assert!(ui.read(|view| view.settings.writes.drain(settings::DRAIN_TIMEOUT)));
    let store = Store::open(&ui.dir().join("settings.sqlite"), Default::default).unwrap();
    store.values().unwrap().get("mcpEnabled").cloned()
}

#[test]
fn the_mcp_switch_starts_and_stops_the_server_and_is_stored() {
    let mut ui = Ui::open_with(Args {
        mcp_port: Some(0),
        ..Args::default()
    });
    assert!(ui.read(|view| view.mcp_state.is_none()));
    flip_mcp(&mut ui);
    ui.wait_until("the server's start", |view| {
        view.mcp_state
            .as_ref()
            .is_some_and(|state| state.enabled && state.error.is_none())
    });
    let port = ui.read(|view| view.mcp_state.as_ref().unwrap().port);
    assert_ne!(port, 0);
    assert!(TcpStream::connect(("127.0.0.1", port)).is_ok());
    assert_eq!(stored_mcp_enabled(&ui), Some(true.into()));
    flip_mcp(&mut ui);
    ui.wait_until("the server's stop", |view| {
        view.mcp_state.as_ref().is_some_and(|state| !state.enabled)
    });
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
    assert_eq!(stored_mcp_enabled(&ui), Some(false.into()));
}

#[test]
fn a_port_in_use_leaves_the_switch_on_with_the_bind_error() {
    let held = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = held.local_addr().unwrap().port();
    let mut ui = Ui::open_with(Args {
        mcp_port: Some(port),
        ..Args::default()
    });
    flip_mcp(&mut ui);
    ui.wait_until("the failed start", |view| {
        view.mcp_state
            .as_ref()
            .is_some_and(|state| state.error.is_some())
    });
    ui.read(|view| {
        assert!(view.settings.mcp_enabled);
        let state = view.mcp_state.as_ref().unwrap();
        assert!(state.enabled);
        assert!(
            crate::settingsmodal::mcp_status(true, Some(state))
                .starts_with("The server could not start: could not listen on 127.0.0.1:")
        );
    });
    assert_eq!(stored_mcp_enabled(&ui), Some(true.into()));
    drop(held);
}

#[test]
fn a_folder_rename_in_flight_starts_no_prefetch() {
    let mut ui = Ui::open();
    let folder = ui.open_folder(&[("a.dng", 1), ("b.dng", 1), ("c.dng", 1)]);
    let started = ui.update(|view, cx| {
        view.clear_ring(cx);
        view.request_prefetch(cx);
        view.prefetch.as_ref().unwrap().still_wanted()
    });
    assert!(started, "an emptied ring starts no read with no rename");
    ui.wait_until("the prefetch's end", |view| {
        !view.prefetch.as_ref().unwrap().still_wanted()
    });
    let path = folder.to_string_lossy().into_owned();
    let started = ui.update(|view, cx| {
        view.clear_ring(cx);
        view.request_rename(path, "renamed".into(), cx);
        assert!(view.renaming());
        view.request_prefetch(cx);
        view.prefetch.as_ref().unwrap().still_wanted()
    });
    assert!(!started);
    let renamed = ui.dir().join("renamed");
    ui.wait_until("the rename's reopen", |view| {
        view.dir
            .as_ref()
            .is_some_and(|dir| dir.ends_with("renamed"))
    });
    ui.wait_idle("the renamed folder's preview", 3);
    assert!(renamed.exists());
}

#[test]
fn a_rename_held_over_the_listing_runs_once_the_canceled_scan_ends_and_the_ring_fills_again() {
    let mut ui = Ui::open();
    let folder = ui.dir().join("photos");
    fs::create_dir(&folder).unwrap();
    for name in ["a.dng", "b.dng", "c.dng"] {
        fs::write(folder.join(name), dng(1)).unwrap();
    }
    let path = folder.to_string_lossy().into_owned();
    let held = ui.update(|view, cx| {
        view.open_from_tree(path.clone(), cx).detach();
        view.request_rename(path, "renamed".into(), cx);
        view.gate.waiting()
    });
    assert_eq!(held, Some(crate::rename::LABEL));
    let renamed = ui.dir().join("renamed");
    ui.wait_until("the held rename's reopen", |view| {
        !view.renaming()
            && view
                .dir
                .as_ref()
                .is_some_and(|dir| dir.ends_with("renamed"))
    });
    assert!(renamed.exists());
    assert!(!folder.exists());
    ui.read(|view| assert_eq!(view.step_note, None));
    ui.wait_idle("the renamed folder's preview", 3);
    assert_eq!(ui.current(), "a.dng");
    ui.wait_until("the ring's neighbour", |view| {
        let next = view.files[1].to_string_lossy();
        view.prefetch.as_ref().unwrap().holds(&next)
    });
}

/// The scan's reads wait while `pause` is held, longer than `WAIT` in all
/// over these files, so only a canceled scan lets the rename run within it.
#[test]
fn a_held_rename_cancels_the_scan_and_the_renamed_folder_scans_the_rest() {
    let mut ui = Ui::open();
    let folder = ui.dir().join("photos");
    fs::create_dir(&folder).unwrap();
    let names: Vec<String> = (0..24).map(|i| format!("{i:02}.dng")).collect();
    for name in &names {
        fs::write(folder.join(name), dng(1)).unwrap();
    }
    let path = folder.to_string_lossy().into_owned();
    let pause = ui.read(|view| view.slots.pause());
    ui.update(|view, cx| view.open_from_tree(path.clone(), cx).detach());
    ui.wait_until("the scan under way", |view| {
        view.scan_status.pass().is_some()
    });
    let held = ui.update(|view, cx| {
        view.request_rename(path, "renamed".into(), cx);
        view.gate.waiting()
    });
    assert_eq!(held, Some(crate::rename::LABEL));
    ui.wait_until("the held rename's reopen", |view| {
        !view.renaming()
            && view
                .dir
                .as_ref()
                .is_some_and(|dir| dir.ends_with("renamed"))
    });
    assert!(ui.dir().join("renamed").exists());
    assert!(!folder.exists());
    drop(pause);
    ui.wait_idle("the renamed folder's scan", names.len());
    ui.read(|view| {
        for file in &view.all {
            let facts = view.facts.get(file).expect("the file's facts");
            assert!(facts.sharpness.is_some(), "no pass 2 value for {file}");
        }
    });
}

#[test]
fn the_task_list_holds_the_scan_beside_a_held_rename_and_empties_at_the_end() {
    let mut ui = Ui::open();
    assert!(ui.read(|view| view.tasks().is_empty()));
    let folder = ui.dir().join("photos");
    fs::create_dir(&folder).unwrap();
    for name in ["a.dng", "b.dng", "c.dng"] {
        fs::write(folder.join(name), dng(1)).unwrap();
    }
    let path = folder.to_string_lossy().into_owned();
    // The scan's reads wait while this pause is held, so its task is there to
    // be seen however fast the machine is.
    let pause = ui.read(|view| view.slots.pause());
    ui.update(|view, cx| view.open_from_tree(path.clone(), cx).detach());
    ui.wait_until("the scan's counted task", |view| {
        view.scan_status.pass().is_some()
            && view
                .tasks()
                .first()
                .is_some_and(|task| task.kind == progress::Kind::Scan)
    });
    // The rename cancels the scan, whose task stays listed until the scan's
    // thread has ended, so both are seen within the one update.
    let (tasks, pass) = ui.update(|view, cx| {
        view.request_rename(path, "renamed".into(), cx);
        (view.tasks(), view.scan_status.pass().unwrap())
    });
    let waiting = progress::Task {
        kind: progress::Kind::Folder,
        label: crate::rename::LABEL.to_owned(),
        amount: progress::Amount::Unknown,
        tip: format!("{}: waiting for the scan to finish", crate::rename::LABEL),
        cancel: false,
        waiting: true,
    };
    assert_eq!(tasks.len(), 2);
    assert_eq!(tasks[1], waiting);
    let progress::Amount::Counted { done, total } = tasks[0].amount else {
        panic!("the scan is counted: {:?}", tasks[0]);
    };
    assert_eq!((pass.1, pass.2), (done, total));
    assert_eq!(tasks[0].tip, format!("{} {done}/{total}", pass.0));
    ui.wait_until("the held rename's reopen", |view| {
        !view.renaming()
            && view
                .dir
                .as_ref()
                .is_some_and(|dir| dir.ends_with("renamed"))
    });
    drop(pause);
    ui.wait_idle("the renamed folder's preview", 3);
    assert!(ui.read(|view| view.tasks().is_empty()));
}

#[test]
fn a_press_on_the_scans_indicator_opens_the_task_popover_and_escape_closes_it() {
    let mut ui = Ui::open();
    let folder = ui.dir().join("photos");
    fs::create_dir(&folder).unwrap();
    for name in ["a.dng", "b.dng"] {
        fs::write(folder.join(name), dng(1)).unwrap();
    }
    let path = folder.to_string_lossy().into_owned();
    // Held so the scan's task stays listed while the popover is looked at.
    let pause = ui.read(|view| view.slots.pause());
    ui.update(|view, cx| view.open_from_tree(path, cx).detach());
    ui.wait_until("the scan's task", |view| {
        view.tasks()
            .first()
            .is_some_and(|task| task.kind == progress::Kind::Scan)
    });
    let at = point(px(10.), px(10.));
    assert!(ui.update(|view, cx| {
        view.task_pressed(at, cx);
        view.task_popover.is_open()
    }));
    ui.cx.simulate_keystrokes("escape");
    assert!(ui.read(|view| !view.task_popover.is_open()));
    let reopened = ui.update(|view, cx| {
        view.task_pressed(at, cx);
        let open = view.task_popover.is_open();
        view.task_pressed(at, cx);
        (open, view.task_popover.is_open())
    });
    assert_eq!(reopened, (true, false));
    drop(pause);
}

#[test]
fn a_dismissed_failure_leaves_the_popover_and_get_status() {
    let mut ui = Ui::open();
    let errors = ui.update(|view, cx| {
        view.tree_note = Some("could not list /gone".into());
        view.write_errors.push(
            trash::Origin::Other,
            "/photos/a.arw".into(),
            "store failed".into(),
        );
        view.write_errors.push(
            trash::Origin::Trash,
            "/photos/b.arw".into(),
            "could not delete: z".into(),
        );
        cx.notify();
        view.status_of().errors
    });
    assert_eq!(
        errors,
        [
            "could not list /gone",
            "a.arw: store failed",
            "b.arw: could not delete: z"
        ]
    );
    let failures = ui.read(|view| view.failures());
    assert_eq!(failures[1].source, progress::Source::Write(0));
    let errors = ui.update(|view, cx| {
        view.dismiss_failure(Some(failures[1].clone()), cx);
        view.status_of().errors
    });
    assert_eq!(
        errors,
        ["could not list /gone", "b.arw: could not delete: z"]
    );
    let errors = ui.update(|view, cx| {
        view.dismiss_failure(
            Some(progress::Failure {
                source: progress::Source::Tree,
                text: String::new(),
            }),
            cx,
        );
        view.status_of().errors
    });
    assert_eq!(errors, ["b.arw: could not delete: z"]);
    let (errors, failures) = ui.update(|view, cx| {
        view.dismiss_failure(None, cx);
        (view.status_of().errors, view.failures())
    });
    assert!(errors.is_empty() && failures.is_empty());
}

#[test]
fn a_refused_folder_rename_fills_the_ring_again() {
    let mut ui = Ui::open();
    let folder = ui.open_folder(&[("a.dng", 1), ("b.dng", 1), ("c.dng", 1)]);
    fs::create_dir(ui.dir().join("taken")).unwrap();
    let path = folder.to_string_lossy().into_owned();
    let started = ui.update(|view, cx| {
        view.clear_ring(cx);
        view.request_rename(path, "taken".into(), cx);
        assert!(view.renaming());
        view.request_prefetch(cx);
        view.prefetch.as_ref().unwrap().still_wanted()
    });
    assert!(!started);
    ui.wait_until("the refused rename's end", |view| !view.renaming());
    ui.read(|view| {
        let note = view.step_note.clone().expect("the refusal's step note");
        assert!(view.status_of().notes.contains(&note));
    });
    ui.wait_until("the ring's neighbour", |view| {
        let next = view.files[1].to_string_lossy();
        view.prefetch.as_ref().unwrap().holds(&next)
    });
}

#[test]
fn a_rename_of_another_folder_does_not_hold_the_prefetch() {
    let mut ui = Ui::open();
    ui.open_folder(&[("a.dng", 1), ("b.dng", 1), ("c.dng", 1)]);
    let other = ui.dir().join("other");
    fs::create_dir(&other).unwrap();
    let path = other.to_string_lossy().into_owned();
    ui.update(|view, cx| {
        view.request_rename(path, "elsewhere".into(), cx);
        assert!(!view.renaming());
    });
}

#[test]
fn a_strip_name_wider_than_its_cell_is_shortened_in_the_middle() {
    let mut ui = Ui::open();
    let (long, short) = ui.cx.update(|window, cx| {
        let width = px(146.);
        (
            fitted_name(&"DSC-RX100M2_DSC00416.ARW".into(), width, window, cx),
            fitted_name(&"DSC00416.ARW".into(), width, window, cx),
        )
    });
    assert!(long.starts_with("DSC-RX100M2_"), "{long}");
    assert!(long.ends_with(".ARW"), "{long}");
    assert_eq!(long.matches('\u{2026}').count(), 1, "{long}");
    assert!(
        long.chars().count() < "DSC-RX100M2_DSC00416.ARW".len(),
        "{long}"
    );
    assert_eq!(short.as_ref(), "DSC00416.ARW");
}

/// A Clear Cache an MCP client confirmed during a re-listing, whose end, the
/// idle point, passes while the dialog `ui` shows is up: the clear stays held.
pub(crate) fn hold_a_clear_past_the_idle_point(ui: &mut Ui) {
    ui.update(|view, cx| {
        view.resync.open();
        view.relist(cx);
        view.confirmed_clear(cx);
        assert!(view.clear.waiting());
    });
    ui.wait_until("the re-listing's end", |view| !view.clear_busy());
    ui.read(|view| assert!(view.clear.waiting(), "drained under a dialog"));
}

#[test]
fn canceling_the_trash_dialog_drains_a_held_clear() {
    let mut ui = Ui::open();
    ui.open_folder(&[("a.dng", 1), ("b.dng", 1)]);
    ui.update(|view, cx| {
        let paths = [view.files[0].to_string_lossy().into_owned()];
        view.confirm_trash(&paths, crate::trash::Mode::Trash, cx);
        assert!(view.trash.busy());
    });
    hold_a_clear_past_the_idle_point(&mut ui);
    let running = ui.update(|view, cx| {
        view.dismiss_trash(cx);
        view.clear.running()
    });
    assert!(running);
    ui.wait_until("the clear's end", |view| !view.clear.running());
}

/// Presses the right button on the middle of `bounds`' first `width` px, as
/// a right-click opening a menu does.
fn right_press(ui: &mut Ui, bounds: gpui_kit::Bounds<gpui_kit::Pixels>, width: f32) {
    let at = gpui_kit::point(
        bounds.origin.x + px(width / 2.),
        bounds.origin.y + bounds.size.height / 2.,
    );
    ui.cx.simulate_mouse_down(
        at,
        gpui_kit::MouseButton::Right,
        gpui_kit::Modifiers::default(),
    );
    ui.cx.run_until_parked();
}

/// Whether the right-click menu is open and has the keyboard, the view's
/// own handle not.
fn menu_has_keys(ui: &mut Ui) -> bool {
    use gpui_kit::Focusable as _;
    let view = ui.view.clone().unwrap();
    view.update_in(&mut ui.cx, |view, window, cx| {
        view.context
            .as_ref()
            .is_some_and(|open| open.menu.focus_handle(cx).is_focused(window))
            && !view.focus.is_focused(window)
    })
}

/// Whether the menu is closed and the view's handle has the keyboard.
fn view_has_keys(ui: &mut Ui) -> bool {
    let view = ui.view.clone().unwrap();
    view.update_in(&mut ui.cx, |view, window, _| {
        view.context.is_none() && view.focus.is_focused(window)
    })
}

fn clipboard(ui: &Ui) -> Option<String> {
    ui.cx.read_from_clipboard().and_then(|item| item.text())
}

#[test]
fn the_strip_menu_takes_the_arrows_and_enter_and_hands_other_keys_on() {
    let mut ui = Ui::open();
    ui.open_folder(&[("a.dng", 1), ("b.dng", 1), ("c.dng", 1)]);
    let cells = ui
        .cx
        .debug_bounds("strip-cells")
        .expect("the strip is not drawn");
    let (pitch, cell) = ui.read(|view| {
        let g = view.strip.geometry();
        (g.pitch, g.cell_width)
    });
    let second = gpui_kit::Bounds {
        origin: gpui_kit::point(cells.origin.x + px(pitch), cells.origin.y),
        size: cells.size,
    };
    let b = ui.read(|view| view.files[1].to_string_lossy().into_owned());
    let copied = crate::context::shown_path(&b);

    right_press(&mut ui, second, cell);
    assert_eq!(ui.current(), "b.dng");
    assert!(menu_has_keys(&mut ui), "the right press kept the keyboard");
    ui.cx.simulate_keystrokes("down up down down");
    assert!(menu_has_keys(&mut ui), "an arrow closed the menu");
    assert_eq!(ui.current(), "b.dng");
    // `up` from the first item wraps to the last and the next `down` wraps
    // back to the first (gpui-component's `select_up` / `select_down`), so
    // the highlight is on Select All; then the reveal item, then Copy Path.
    ui.cx.simulate_keystrokes("down enter");
    assert_eq!(clipboard(&ui).as_deref(), Some(copied.as_str()));
    assert!(view_has_keys(&mut ui));

    ui.cx
        .write_to_clipboard(gpui_kit::ClipboardItem::new_string(String::new()));
    right_press(&mut ui, second, cell);
    // Copy File Name, then back up to Copy Path.
    ui.cx.simulate_keystrokes("down down down down up enter");
    assert_eq!(clipboard(&ui).as_deref(), Some(copied.as_str()));
    assert!(view_has_keys(&mut ui));

    right_press(&mut ui, second, cell);
    ui.cx.simulate_keystrokes("escape");
    assert!(view_has_keys(&mut ui));
    assert_eq!(ui.current(), "b.dng");

    right_press(&mut ui, second, cell);
    ui.cx.simulate_keystrokes("right");
    assert!(view_has_keys(&mut ui));
    assert_eq!(ui.current(), "c.dng");

    right_press(&mut ui, second, cell);
    assert!(menu_has_keys(&mut ui));
    ui.cx.simulate_keystrokes("p");
    assert!(view_has_keys(&mut ui));
    let flag = ui.read(|view| view.judgments.get(&b).map(|s| s.flag));
    assert_eq!(flag, Some(Flag::Pick));
    ui.wait_idle("the current file's preview", 3);
}

#[test]
fn the_tree_menu_takes_the_arrows_and_enter() {
    let mut ui = Ui::open();
    ui.open_folder(&[("a.dng", 1), ("b.dng", 1)]);
    // The temporary folder is hidden, so not in the tree: the first root's
    // row is pressed instead.
    ui.wait_until("the tree's roots", |view| {
        view.roots_loaded && !view.tree_rows.is_empty()
    });
    ui.update(|view, _| {
        view.tree_scroll
            .scroll_to_item(0, gpui_kit::ScrollStrategy::Top)
    });
    let row = ui
        .cx
        .debug_bounds("tree-first-row")
        .expect("the tree's first row is not drawn");
    let (path, name) = ui.read(|view| {
        (
            view.tree_rows[0].path.clone(),
            view.tree_rows[0].name.clone(),
        )
    });

    right_press(&mut ui, row, f32::from(row.size.width));
    assert!(menu_has_keys(&mut ui), "the right press kept the keyboard");
    ui.cx.simulate_keystrokes("down up down");
    assert!(menu_has_keys(&mut ui), "an arrow closed the menu");
    assert_eq!(ui.current(), "a.dng");
    // `up` from the first item wraps to the last and the next `down` wraps
    // back to the first (gpui-component's `select_up` / `select_down`), so
    // the highlight is on the reveal item; then Copy Path, then Copy Folder
    // Name.
    ui.cx.simulate_keystrokes("down down enter");
    assert_eq!(clipboard(&ui), Some(name));
    assert!(view_has_keys(&mut ui));

    right_press(&mut ui, row, f32::from(row.size.width));
    ui.cx.simulate_keystrokes("down down down up enter");
    assert_eq!(clipboard(&ui), Some(path));
    assert!(view_has_keys(&mut ui));

    right_press(&mut ui, row, f32::from(row.size.width));
    ui.cx.simulate_keystrokes("escape");
    assert!(view_has_keys(&mut ui));
    assert_eq!(ui.current(), "a.dng");
}

/// The color label the library store holds for `path`.
pub(crate) fn stored_label(view: &Handpic, path: &str) -> Option<String> {
    let library = view.library.as_ref().unwrap();
    handpic_engine::index::lock(library).label(path).unwrap()
}

/// The first root's row as the tree holds it: its path, once the roots are
/// read, and its color label.
fn first_row(ui: &mut Ui) -> (String, Option<&'static str>) {
    ui.wait_until("the tree's roots", |view| {
        view.roots_loaded && !view.tree_rows.is_empty()
    });
    ui.read(|view| (view.tree_rows[0].path.clone(), view.tree_rows[0].label))
}

#[test]
fn the_tree_menu_sets_and_clears_the_folders_color_label() {
    let mut ui = Ui::open();
    let (path, label) = first_row(&mut ui);
    assert_eq!(label, None);
    let press = |ui: &mut Ui, keys: &str| {
        let row = ui
            .cx
            .debug_bounds("tree-first-row")
            .expect("the tree's first row is not drawn");
        right_press(ui, row, f32::from(row.size.width));
        ui.cx.simulate_keystrokes(keys);
        ui.cx.run_until_parked();
    };
    assert!(ui.cx.debug_bounds("tree-first-label").is_none());

    // The reveal item, the two copy items and Refresh, then Red, Orange.
    press(&mut ui, "down down down down down down enter");
    assert_eq!(first_row(&mut ui).1, Some("Orange"));
    assert!(ui.cx.debug_bounds("tree-first-label").is_some());
    ui.wait_until("the stored label", |view| {
        stored_label(view, &path).as_deref() == Some("Orange")
    });

    press(
        &mut ui,
        "down down down down down down down down down down down down enter",
    );
    assert_eq!(first_row(&mut ui).1, None);
    ui.wait_until("the cleared label", |view| {
        stored_label(view, &path).is_none()
    });
    assert!(ui.cx.debug_bounds("tree-first-label").is_none());
}

#[test]
fn two_quick_folder_labels_land_in_their_order() {
    let mut ui = Ui::open();
    let (path, _) = first_row(&mut ui);
    for (last, first) in [(Some("Blue"), Some("Red")), (None, Some("Pink"))] {
        ui.update(|view, cx| {
            view.set_folder_label(path.clone(), first, cx).detach();
            view.set_folder_label(path.clone(), last, cx).detach();
            assert_eq!(view.tree_rows[0].label, last);
            assert!(view.labels.as_ref().unwrap().drain(WAIT));
            assert_eq!(stored_label(view, &path).as_deref(), last);
        });
        assert_eq!(first_row(&mut ui).1, last);
    }
}

#[test]
fn a_failed_folder_label_is_reported_and_the_row_shows_the_stored_one() {
    let mut ui = Ui::open();
    let (path, _) = first_row(&mut ui);
    ui.update(|view, cx| {
        view.set_folder_label(path.clone(), Some("Green"), cx)
            .detach();
        // The store refuses a color it does not know.
        view.set_folder_label(path.clone(), Some("Teal"), cx)
            .detach();
        assert_eq!(view.tree_rows[0].label, Some("Teal"));
    });
    ui.wait_until("the failure", |view| !view.pane_errors().is_empty());
    ui.wait_until("the stored label's row", |view| {
        view.tree_rows[0].label == Some("Green")
    });
    let errors = ui.read(|view| view.pane_errors());
    assert!(
        errors[0].ends_with("could not set the color label: not a color label: Teal"),
        "{errors:?}"
    );
}

#[test]
fn an_mcp_folder_label_reaches_the_row_and_the_store() {
    let mut ui = Ui::open();
    let (path, _) = first_row(&mut ui);
    ui.update(|view, cx| {
        view.mcp_request(
            handpic_engine::mcp::Request {
                id: 1,
                kind: "set_folder_label",
                args: serde_json::json!({ "path": path, "label": "Purple" }),
            },
            cx,
        );
        assert_eq!(view.tree_rows[0].label, Some("Purple"));
    });
    ui.wait_until("the stored label", |view| {
        stored_label(view, &path).as_deref() == Some("Purple")
    });
}

#[test]
fn a_cache_clear_keeps_the_folder_labels() {
    let mut ui = Ui::open();
    let (path, _) = first_row(&mut ui);
    ui.update(|view, cx| {
        view.set_folder_label(path.clone(), Some("Yellow"), cx)
            .detach();
        view.confirmed_clear(cx);
        assert!(view.clear.running());
    });
    ui.wait_until("the clear's end", |view| !view.clear.running());
    ui.cx.run_until_parked();
    assert_eq!(first_row(&mut ui).1, Some("Yellow"));
    ui.update(|view, cx| view.read_folder_labels(cx));
    ui.wait_until("the stored label", |view| {
        stored_label(view, &path).as_deref() == Some("Yellow")
            && view.tree_rows[0].label == Some("Yellow")
    });
}

/// The middle of the `at`th cell's box, in window coordinates.
fn cell_middle(ui: &mut Ui, at: usize) -> gpui_kit::Point<gpui_kit::Pixels> {
    let cells = ui
        .cx
        .debug_bounds("strip-cells")
        .expect("the strip is not drawn");
    let (left, g) = ui.read(|view| {
        let g = view.strip.geometry();
        (at as f32 * g.pitch - view.strip.offset(), g)
    });
    point(
        cells.origin.x + px(left + g.cell_width / 2.),
        cells.origin.y + px(crate::strip::STRIP_PADDING + g.cell_height / 2.),
    )
}

/// A left press at `from`, a move past GPUI's drag threshold, then a move to
/// `out`, left of the window, and the release there. Whether a drag was
/// under way before the pointer left.
fn drag_out(ui: &mut Ui, from: gpui_kit::Point<gpui_kit::Pixels>) -> bool {
    let left = gpui_kit::MouseButton::Left;
    let none = gpui_kit::Modifiers::default();
    ui.cx.simulate_mouse_down(from, left, none);
    ui.cx
        .simulate_mouse_move(from + point(px(12.), px(0.)), left, none);
    let dragging = ui.cx.update(|_, cx| cx.has_active_drag());
    let out = point(px(-5.), from.y);
    ui.cx.simulate_mouse_move(out, left, none);
    ui.cx.simulate_mouse_up(out, left, none);
    ui.cx.run_until_parked();
    dragging
}

#[test]
fn a_drag_of_a_cell_out_of_the_window_after_select_all_offers_every_listed_file() {
    let mut ui = Ui::open();
    ui.open_folder(&[("a.dng", 1), ("b.dng", 1), ("c.dng", 1)]);
    ui.update(|view, cx| view.select_all(cx));
    let from = cell_middle(&mut ui, 1);
    assert!(drag_out(&mut ui, from), "the press started no drag");
    let (offers, listed, selected) = ui.read(|view| {
        let listed: Vec<_> = view
            .files
            .iter()
            .map(|path| {
                let shown = crate::context::shown_path(&path.to_string_lossy());
                (PathBuf::from(shown), false)
            })
            .collect();
        (
            view.drag_offers.clone(),
            listed,
            view.selection.selected.len(),
        )
    });
    assert_eq!(offers, [listed]);
    assert_eq!(selected, 3, "the drag collapsed the selection");
    assert_eq!(ui.current(), "b.dng");
}

#[test]
fn a_plain_click_on_a_selected_cell_selects_it_alone() {
    let mut ui = Ui::open();
    ui.open_folder(&[("a.dng", 1), ("b.dng", 1), ("c.dng", 1)]);
    ui.update(|view, cx| view.select_all(cx));
    let at = cell_middle(&mut ui, 1);
    let left = gpui_kit::MouseButton::Left;
    let none = gpui_kit::Modifiers::default();
    ui.cx.simulate_mouse_down(at, left, none);
    assert_eq!(ui.read(|view| view.selection.selected.len()), 3);
    ui.cx.simulate_mouse_up(at, left, none);
    let (selected, b) = ui.read(|view| {
        (
            view.selection.selected.clone(),
            view.files[1].to_string_lossy().into_owned(),
        )
    });
    assert_eq!(selected, std::collections::HashSet::from([b]));
    assert_eq!(ui.current(), "b.dng");
    assert!(ui.read(|view| view.drag_offers.is_empty()));
}

#[test]
fn a_release_after_the_focus_moved_off_the_pressed_cell_keeps_the_selection() {
    let mut ui = Ui::open();
    ui.open_folder(&[("a.dng", 1), ("b.dng", 1), ("c.dng", 1)]);
    ui.update(|view, cx| view.select_all(cx));
    let at = cell_middle(&mut ui, 1);
    let left = gpui_kit::MouseButton::Left;
    let none = gpui_kit::Modifiers::default();
    ui.cx.simulate_mouse_down(at, left, none);
    ui.update(|view, cx| view.focus_on(crate::pager::Move::To(2), cx));
    ui.cx.simulate_mouse_up(at, left, none);
    let (selected, current) = ui.read(|view| {
        (
            view.selection.selected.clone(),
            view.current_path().expect("a current file"),
        )
    });
    assert!(
        selected.contains(&current),
        "the current file left the selection"
    );
}

#[test]
fn a_press_on_the_strips_gutter_moved_out_of_the_window_offers_nothing() {
    let mut ui = Ui::open();
    ui.open_folder(&[("a.dng", 1), ("b.dng", 1), ("c.dng", 1)]);
    ui.update(|view, cx| view.select_all(cx));
    let cells = ui
        .cx
        .debug_bounds("strip-cells")
        .expect("the strip is not drawn");
    let height = ui.read(|view| view.strip.geometry().height);
    let mut gutter = cell_middle(&mut ui, 1);
    gutter.y = cells.origin.y + px(height + crate::stripheight::GUTTER / 2.);
    drag_out(&mut ui, gutter);
    assert!(ui.read(|view| view.drag_offers.is_empty()));
}
