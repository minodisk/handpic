//! The status row's task indicators: every running task in a fixed kind
//! order (`tasks`), the slot each kind's indicator takes (`slots`), how
//! full a counted one's circle is, a port of `progress.ts`'s
//! `progressWidth`, and the task popover's model: its open state (`Popover`),
//! a finished task lingering in its list (`Ended`) and the failure lines with
//! the source a dismiss clears (`failures`).

use std::time::{Duration, Instant};

use crate::{cache, icons, import, sequence, trash};

/// A task's kind, one status row slot each, in the slots' order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Scan,
    Trash,
    Folder,
    Update,
}

pub const KINDS: [Kind; 4] = [Kind::Scan, Kind::Trash, Kind::Folder, Kind::Update];

impl Kind {
    /// The Lucide icon drawn beside the kind's circle.
    pub fn icon(self) -> &'static str {
        match self {
            Kind::Scan => icons::SCAN_FACE,
            Kind::Trash => icons::TRASH,
            Kind::Folder => icons::FOLDER,
            Kind::Update => icons::DOWNLOAD,
        }
    }
}

/// How far a task got: counted, or not known (a held operation, a download
/// of unknown size, the update's verify), drawn dim and indeterminate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Amount {
    Counted { done: usize, total: usize },
    Unknown,
}

/// One running task: its kind, its name, how far it got, its tooltip's
/// one line, whether the popover offers its Cancel (a sequencing or import
/// run) and whether the idle gate holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    pub kind: Kind,
    pub label: String,
    pub amount: Amount,
    pub tip: String,
    pub cancel: bool,
    pub waiting: bool,
}

impl Task {
    /// The popover's count beside its bar: `done/total`, `waiting` for a held
    /// operation, else nothing.
    pub fn count(&self) -> String {
        match self.amount {
            Amount::Counted { done, total } => format!("{done}/{total}"),
            Amount::Unknown if self.waiting => "waiting".to_owned(),
            Amount::Unknown => String::new(),
        }
    }
}

/// A folder operation's run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FolderRun {
    Sequence,
    Import,
    /// A sidecar rewrite or delete, under its label.
    Sidecars(&'static str),
}

impl FolderRun {
    fn label(self) -> &'static str {
        match self {
            FolderRun::Sequence => sequence::LABEL,
            FolderRun::Import => import::LABEL,
            FolderRun::Sidecars(label) => label,
        }
    }
}

/// What runs, as the view holds it.
#[derive(Clone, Debug, Default)]
pub struct Sources {
    /// The scan's running pass, as the status line names it, with its
    /// `(done, total)`.
    pub scan: Option<(&'static str, usize, usize)>,
    /// A Move to Trash or Delete Permanently run, or its redo, under its
    /// label.
    pub trash: Option<(&'static str, trash::Mode, usize, usize)>,
    /// The undo of a run, under its label.
    pub undo: Option<(&'static str, usize, usize)>,
    pub folder: Option<(FolderRun, usize, usize)>,
    /// A folder run with no count (a rename, a split by capture date), under
    /// its label.
    pub folder_uncounted: Option<&'static str>,
    /// The operation the idle gate holds, its kind and its label.
    pub held: Option<(Kind, &'static str)>,
    /// The update's download, its percent when the size is known, `None` also
    /// while it is verified, with the update's phase text.
    pub update: Option<(Option<u8>, String)>,
}

/// Every running task, scan, trash, folder and update in that order, a
/// kind's running task before the one the gate holds.
pub fn tasks(sources: Sources) -> Vec<Task> {
    let counted = |done, total| Amount::Counted { done, total };
    let mut tasks = Vec::new();
    if let Some((name, done, total)) = sources.scan {
        tasks.push(Task {
            kind: Kind::Scan,
            label: "Scan".to_owned(),
            amount: counted(done, total),
            tip: format!("{name} {done}/{total}"),
            cancel: false,
            waiting: false,
        });
    }
    let held = |kind: Kind| {
        sources
            .held
            .filter(|(held, _)| *held == kind)
            .map(|(_, label)| Task {
                kind,
                label: label.to_owned(),
                amount: Amount::Unknown,
                tip: format!("{label}: waiting for the scan to finish"),
                cancel: false,
                waiting: true,
            })
    };
    if let Some((label, mode, done, total)) = sources.trash {
        tasks.push(Task {
            kind: Kind::Trash,
            label: label.to_owned(),
            amount: counted(done, total),
            tip: trash::progress_status(mode, done, total),
            cancel: false,
            waiting: false,
        });
    }
    if let Some((label, done, total)) = sources.undo {
        tasks.push(Task {
            kind: Kind::Trash,
            label: label.to_owned(),
            amount: counted(done, total),
            tip: format!("{label} {done} / {total}"),
            cancel: false,
            waiting: false,
        });
    }
    tasks.extend(held(Kind::Trash));
    if let Some((run, done, total)) = sources.folder {
        tasks.push(Task {
            kind: Kind::Folder,
            label: run.label().to_owned(),
            amount: counted(done, total),
            tip: match run {
                FolderRun::Sequence => sequence::progress_status(done, total),
                FolderRun::Import => import::progress_status(done, total),
                FolderRun::Sidecars(label) => format!("{label} {done} / {total}"),
            },
            cancel: matches!(run, FolderRun::Sequence | FolderRun::Import),
            waiting: false,
        });
    }
    if sources.folder.is_none()
        && let Some(label) = sources.folder_uncounted
    {
        tasks.push(Task {
            kind: Kind::Folder,
            label: label.to_owned(),
            amount: Amount::Unknown,
            tip: format!("{label}\u{2026}"),
            cancel: false,
            waiting: false,
        });
    }
    tasks.extend(held(Kind::Folder));
    if let Some((percent, text)) = sources.update {
        tasks.push(Task {
            kind: Kind::Update,
            label: "Update".to_owned(),
            amount: match percent {
                Some(percent) => counted(percent.into(), 100),
                None => Amount::Unknown,
            },
            tip: text,
            cancel: false,
            waiting: false,
        });
    }
    tasks
}

/// Each kind's slot in `KINDS` order with the task it shows, its first, an
/// empty slot keeping its place.
pub fn slots(tasks: &[Task]) -> [(Kind, Option<&Task>); 4] {
    KINDS.map(|kind| (kind, tasks.iter().find(|task| task.kind == kind)))
}

/// How long a finished task stays in the popover's list.
pub const LINGER: Duration = Duration::from_secs(5);

/// The operation that last came back, which the popover lists until `LINGER`
/// after `at`: its name, the message `get_status` reports for it and whether
/// it failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ended {
    pub label: &'static str,
    pub text: String,
    pub failed: bool,
    pub at: Instant,
}

impl Ended {
    /// The ended operation `label`, unless it is a cache clear, which keeps to
    /// its settings page.
    pub fn of(
        label: &'static str,
        text: Option<String>,
        failed: bool,
        at: Instant,
    ) -> Option<Self> {
        (label != cache::CLEAR_LABEL).then(|| Ended {
            label,
            text: text.unwrap_or_default(),
            failed,
            at,
        })
    }

    /// When it leaves the list.
    pub fn gone_at(&self) -> Instant {
        self.at + LINGER
    }

    /// Whether it is still listed at `now`.
    pub fn lingers(&self, now: Instant) -> bool {
        now < self.gone_at()
    }
}

/// Where a failure line comes from, which its dismiss clears: one of the
/// folder's sidecar read errors, the export listing's failure, the tree's
/// note, or one of the write and trash failures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Note(usize),
    Outputs,
    Tree,
    Write(usize),
}

/// One failure line and its source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub source: Source,
    pub text: String,
}

/// Every failure line, as `get_status` reports them: the notes, the export
/// listing's failure, the tree's note, then the write lines.
pub fn failures(
    notes: &[String],
    outputs: Option<&str>,
    tree: Option<&str>,
    writes: Vec<String>,
) -> Vec<Failure> {
    let line = |source, text: &str| Failure {
        source,
        text: text.to_owned(),
    };
    notes
        .iter()
        .enumerate()
        .map(|(at, note)| line(Source::Note(at), note))
        .chain(outputs.map(|text| line(Source::Outputs, text)))
        .chain(tree.map(|text| line(Source::Tree, text)))
        .chain(
            writes
                .iter()
                .enumerate()
                .map(|(at, text)| line(Source::Write(at), text)),
        )
        .collect()
}

/// Drop the first note equal to `text`; none equal, nothing.
pub fn remove_note(notes: &mut Vec<String>, text: &str) {
    if let Some(at) = notes.iter().position(|note| note == text) {
        notes.remove(at);
    }
}

/// The failure slot's tooltip.
pub fn failure_tip(count: usize) -> String {
    match count {
        1 => "1 failure".to_owned(),
        n => format!("{n} failures"),
    }
}

/// Whether the task popover is open. A press outside it closes it; the press
/// that did is remembered, so the same press reaching an indicator does not
/// open it again (as `menu::Menus`).
#[derive(Debug, Default)]
pub struct Popover {
    open: bool,
    dismissed: Option<(f32, f32)>,
}

impl Popover {
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// A press on an indicator at `at`: open it, unless that same press just
    /// closed it.
    pub fn toggle(&mut self, at: (f32, f32)) {
        let closed_by_this_press = self.dismissed.take() == Some(at);
        self.open = !closed_by_this_press && !self.open;
    }

    /// A press at `at` outside the popover.
    pub fn dismiss(&mut self, at: (f32, f32)) {
        if self.open {
            self.open = false;
            self.dismissed = Some(at);
        }
    }

    /// Escape. Whether it was open.
    pub fn close(&mut self) -> bool {
        self.dismissed = None;
        std::mem::take(&mut self.open)
    }
}

/// The indicator's share of the track: 0 while nothing is counted, never
/// above 1.
pub fn fraction(done: usize, total: usize) -> f32 {
    if total == 0 {
        return 0.;
    }
    (done as f32 / total as f32).min(1.)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{datefolder, rename};

    fn kinds(tasks: &[Task]) -> Vec<Kind> {
        tasks.iter().map(|task| task.kind).collect()
    }

    #[test]
    fn a_zero_total_is_an_empty_bar() {
        assert_eq!(fraction(0, 0), 0.);
        assert_eq!(fraction(3, 0), 0.);
    }

    #[test]
    fn the_fraction_is_done_over_total_capped_at_one() {
        assert_eq!(fraction(0, 4), 0.);
        assert_eq!(fraction(1, 4), 0.25);
        assert_eq!(fraction(4, 4), 1.);
        assert_eq!(fraction(5, 4), 1.);
    }

    #[test]
    fn nothing_running_is_no_task_and_four_empty_slots() {
        let tasks = tasks(Sources::default());
        assert!(tasks.is_empty());
        assert_eq!(slots(&tasks), KINDS.map(|kind| (kind, None)));
    }

    #[test]
    fn the_scan_alone_is_its_pass_counted() {
        let tasks = tasks(Sources {
            scan: Some(("analyzing", 3, 10)),
            ..Sources::default()
        });
        assert_eq!(
            tasks,
            [Task {
                kind: Kind::Scan,
                label: "Scan".into(),
                amount: Amount::Counted { done: 3, total: 10 },
                tip: "analyzing 3/10".into(),
                cancel: false,
                waiting: false,
            }]
        );
    }

    #[test]
    fn a_trash_run_alone_tells_its_progress() {
        let tasks = tasks(Sources {
            trash: Some(("Delete Permanently", trash::Mode::Delete, 2, 5)),
            ..Sources::default()
        });
        assert_eq!(kinds(&tasks), [Kind::Trash]);
        assert_eq!(tasks[0].label, "Delete Permanently");
        assert_eq!(tasks[0].amount, Amount::Counted { done: 2, total: 5 });
        assert_eq!(
            tasks[0].tip,
            trash::progress_status(trash::Mode::Delete, 2, 5)
        );
    }

    #[test]
    fn an_undo_alone_is_a_trash_task_under_its_label() {
        let tasks = tasks(Sources {
            undo: Some(("Undo Move to Trash", 1, 4)),
            ..Sources::default()
        });
        assert_eq!(kinds(&tasks), [Kind::Trash]);
        assert_eq!(tasks[0].tip, "Undo Move to Trash 1 / 4");
    }

    #[test]
    fn each_folder_run_alone_tells_its_progress() {
        for (run, label, tip) in [
            (
                FolderRun::Sequence,
                sequence::LABEL,
                sequence::progress_status(1, 2),
            ),
            (
                FolderRun::Import,
                import::LABEL,
                import::progress_status(1, 2),
            ),
            (
                FolderRun::Sidecars("Delete Sidecars"),
                "Delete Sidecars",
                "Delete Sidecars 1 / 2".to_owned(),
            ),
        ] {
            let tasks = tasks(Sources {
                folder: Some((run, 1, 2)),
                ..Sources::default()
            });
            assert_eq!(kinds(&tasks), [Kind::Folder]);
            assert_eq!(tasks[0].label, label);
            assert_eq!(tasks[0].amount, Amount::Counted { done: 1, total: 2 });
            assert_eq!(tasks[0].tip, tip);
        }
    }

    #[test]
    fn a_held_operation_is_unknown_and_waits_for_the_scan() {
        let tasks = tasks(Sources {
            held: Some((Kind::Folder, "Rename")),
            ..Sources::default()
        });
        assert_eq!(kinds(&tasks), [Kind::Folder]);
        assert_eq!(tasks[0].amount, Amount::Unknown);
        assert_eq!(tasks[0].tip, "Rename: waiting for the scan to finish");
    }

    #[test]
    fn the_update_is_counted_by_percent_else_unknown() {
        let tasks = tasks(Sources {
            update: Some((Some(40), "Downloading Handpic 2.0.0\u{2026} 40%".into())),
            ..Sources::default()
        });
        assert_eq!(kinds(&tasks), [Kind::Update]);
        assert_eq!(
            tasks[0].amount,
            Amount::Counted {
                done: 40,
                total: 100
            }
        );
        assert_eq!(tasks[0].tip, "Downloading Handpic 2.0.0\u{2026} 40%");
        let tasks = super::tasks(Sources {
            update: Some((None, "Verifying Handpic 2.0.0\u{2026}".into())),
            ..Sources::default()
        });
        assert_eq!(tasks[0].amount, Amount::Unknown);
        assert_eq!(tasks[0].tip, "Verifying Handpic 2.0.0\u{2026}");
    }

    #[test]
    fn several_kinds_keep_the_fixed_order() {
        let tasks = tasks(Sources {
            scan: Some(("scanning", 1, 9)),
            trash: Some(("Move to Trash", trash::Mode::Trash, 0, 3)),
            folder: Some((FolderRun::Import, 4, 8)),
            update: Some((None, "Downloading Handpic 2.0.0\u{2026}".into())),
            ..Sources::default()
        });
        assert_eq!(
            kinds(&tasks),
            [Kind::Scan, Kind::Trash, Kind::Folder, Kind::Update]
        );
        let slots = slots(&tasks);
        assert_eq!(slots.map(|(kind, _)| kind), KINDS);
        assert!(slots.iter().all(|(_, task)| task.is_some()));
    }

    #[test]
    fn an_empty_kind_keeps_its_slot() {
        let tasks = tasks(Sources {
            scan: Some(("scanning", 1, 9)),
            update: Some((Some(5), String::new())),
            ..Sources::default()
        });
        let slots = slots(&tasks);
        assert_eq!(
            slots.map(|(_, task)| task.map(|t| t.kind)),
            [Some(Kind::Scan), None, None, Some(Kind::Update)]
        );
    }

    #[test]
    fn a_kinds_running_task_comes_before_the_held_one_and_takes_the_slot() {
        let tasks = tasks(Sources {
            trash: Some(("Move to Trash", trash::Mode::Trash, 1, 2)),
            held: Some((Kind::Trash, "Delete Permanently")),
            ..Sources::default()
        });
        assert_eq!(kinds(&tasks), [Kind::Trash, Kind::Trash]);
        assert_eq!(tasks[1].amount, Amount::Unknown);
        assert_eq!(slots(&tasks)[1].1, Some(&tasks[0]));
    }

    #[test]
    fn a_held_operation_of_one_kind_leaves_the_others_alone() {
        let tasks = tasks(Sources {
            scan: Some(("scanning", 0, 3)),
            held: Some((Kind::Trash, "Move to Trash")),
            ..Sources::default()
        });
        assert_eq!(kinds(&tasks), [Kind::Scan, Kind::Trash]);
    }

    #[test]
    fn each_kind_has_its_icon() {
        assert_eq!(
            KINDS.map(Kind::icon),
            [
                icons::SCAN_FACE,
                icons::TRASH,
                icons::FOLDER,
                icons::DOWNLOAD
            ]
        );
    }

    #[test]
    fn an_uncounted_folder_run_is_an_unknown_task_under_its_label() {
        for label in [rename::LABEL, datefolder::LABEL] {
            let tasks = tasks(Sources {
                folder_uncounted: Some(label),
                ..Sources::default()
            });
            assert_eq!(tasks.len(), 1);
            assert_eq!(tasks[0].kind, Kind::Folder);
            assert_eq!(tasks[0].label, label);
            assert_eq!(tasks[0].amount, Amount::Unknown);
            assert_eq!(tasks[0].tip, format!("{label}\u{2026}"));
        }
    }

    #[test]
    fn only_a_sequencing_or_import_run_is_cancellable() {
        for (run, cancel) in [
            (FolderRun::Sequence, true),
            (FolderRun::Import, true),
            (FolderRun::Sidecars("Delete Sidecars"), false),
        ] {
            let tasks = tasks(Sources {
                folder: Some((run, 0, 1)),
                ..Sources::default()
            });
            assert_eq!(tasks[0].cancel, cancel, "{run:?}");
        }
        let tasks = tasks(Sources {
            scan: Some(("scanning", 0, 1)),
            trash: Some(("Move to Trash", trash::Mode::Trash, 0, 1)),
            undo: Some(("Undo Move to Trash", 0, 1)),
            folder_uncounted: Some(rename::LABEL),
            held: Some((Kind::Folder, sequence::LABEL)),
            update: Some((None, String::new())),
            ..Sources::default()
        });
        assert_eq!(tasks.len(), 6);
        assert!(tasks.iter().all(|task| !task.cancel));
    }

    #[test]
    fn the_count_is_done_over_total_waiting_for_a_held_one_else_empty() {
        let mut tasks = tasks(Sources {
            scan: Some(("scanning", 2, 9)),
            held: Some((Kind::Trash, "Move to Trash")),
            folder_uncounted: Some(rename::LABEL),
            ..Sources::default()
        });
        assert!(tasks[1].waiting);
        assert!(!tasks[0].waiting && !tasks[2].waiting);
        assert_eq!(
            tasks.drain(..).map(|task| task.count()).collect::<Vec<_>>(),
            ["2/9", "waiting", ""]
        );
    }

    #[test]
    fn an_ended_task_lingers_until_its_time_is_up() {
        let at = Instant::now();
        let ended = Ended::of(import::LABEL, Some("Imported 3 files".into()), false, at).unwrap();
        assert_eq!(ended.text, "Imported 3 files");
        assert!(ended.lingers(at));
        assert!(ended.lingers(at + LINGER - Duration::from_millis(1)));
        assert!(!ended.lingers(at + LINGER));
        assert!(!ended.lingers(at + LINGER * 2));
        assert_eq!(ended.gone_at(), at + LINGER);
    }

    #[test]
    fn a_cache_clear_does_not_end_in_the_list() {
        let at = Instant::now();
        assert_eq!(Ended::of(cache::CLEAR_LABEL, None, false, at), None);
        let failed = Ended::of(rename::LABEL, None, true, at).unwrap();
        assert!(failed.failed);
        assert_eq!(failed.text, "");
    }

    #[test]
    fn a_note_dismiss_follows_the_text_when_the_list_shifted() {
        let mut notes = vec!["a.xmp: bad".to_owned(), "b.xmp: bad".to_owned()];
        let clicked = failures(&notes, None, None, Vec::new())[1].clone();
        notes.remove(0);
        remove_note(&mut notes, &clicked.text);
        assert!(notes.is_empty());
        notes = vec!["c.xmp: bad".to_owned()];
        remove_note(&mut notes, &clicked.text);
        assert_eq!(notes, ["c.xmp: bad"]);
    }

    #[test]
    fn the_failures_keep_get_status_order_and_name_their_sources() {
        let notes = ["a.xmp: bad".to_owned(), "b.xmp: bad".to_owned()];
        let lines = failures(
            &notes,
            Some("Output unreadable"),
            Some("tree failed"),
            vec!["c.arw: store failed".into()],
        );
        assert_eq!(
            lines
                .iter()
                .map(|line| (line.source, line.text.as_str()))
                .collect::<Vec<_>>(),
            [
                (Source::Note(0), "a.xmp: bad"),
                (Source::Note(1), "b.xmp: bad"),
                (Source::Outputs, "Output unreadable"),
                (Source::Tree, "tree failed"),
                (Source::Write(0), "c.arw: store failed"),
            ]
        );
        assert!(failures(&[], None, None, Vec::new()).is_empty());
    }

    #[test]
    fn the_failure_tip_counts_them() {
        assert_eq!(failure_tip(1), "1 failure");
        assert_eq!(failure_tip(3), "3 failures");
    }

    #[test]
    fn the_popover_toggles_and_the_press_that_closed_it_does_not_reopen_it() {
        let mut popover = Popover::default();
        assert!(!popover.is_open());
        popover.toggle((5., 5.));
        assert!(popover.is_open());
        popover.dismiss((5., 5.));
        assert!(!popover.is_open());
        popover.toggle((5., 5.));
        assert!(!popover.is_open());
        popover.toggle((5., 5.));
        assert!(popover.is_open());
        popover.dismiss((90., 5.));
        popover.toggle((6., 5.));
        assert!(popover.is_open());
        popover.toggle((6., 5.));
        assert!(!popover.is_open());
    }

    #[test]
    fn escape_closes_the_popover() {
        let mut popover = Popover::default();
        assert!(!popover.close());
        popover.toggle((0., 0.));
        assert!(popover.close());
        assert!(!popover.is_open());
        popover.dismiss((1., 1.));
        popover.toggle((1., 1.));
        assert!(popover.is_open());
    }
}
