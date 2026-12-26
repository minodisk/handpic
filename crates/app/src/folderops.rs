//! The folder operations of the tree's right-click menu: which flow is under
//! way, the one-flow-at-a-time rule, the shared confirmation dialog
//! (`dialog.rs`) and its drawing, and the dispatch of a folder menu action.
//! So far `Rewrite Sidecars from Index…` and `Delete Sidecars…`
//! (`sidecars.rs`), `Sequence JPEG Timestamps…` (`sequence.rs`), `Import…`
//! (`import.rs`), `Rename by Capture Date…` (`datefolder.rs`) and the tree's
//! inline `Rename…` (`rename.rs`), with what follows a folder rename
//! (`folder_renamed`); the
//! window's view keeps one `FolderOps`, and this module adds to its `impl`,
//! as a child module reaches its private fields.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use futures::channel::oneshot;
use gpui_kit::component::{
    ActiveTheme, Disableable, WindowExt,
    button::{Button as UiButton, ButtonVariants},
    dialog::{self as component, DialogFooter},
    input::{Input, InputEvent, InputState},
    notification::Notification,
    tooltip::Tooltip,
};
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Entity, FocusHandle, Focusable, FontWeight,
    HighlightStyle, KeyDownEvent, MouseButton, ScrollStrategy, SharedString, StyledText,
    Subscription, Task, WeakEntity, Window, div, prelude::*, px, transparent_black,
};
use handpic_engine::{
    datefolder::{self as datefolders, Kind as DateKind, Split},
    foldersidecars::{self, DeletePreview, Preview, Summary},
    import::{self as importer, ImportSettings, Plan, Ran as Imported},
    listing::canonicalize,
    rename::{self as renamer, Context as Moves, Renamed},
    sequence::{self as sequencer, Ran as Sequenced},
    sidecar,
    text::{SCAN_RUNNING, SIZE_BASE, format_bytes},
    trash::Summary as TrashSummary,
};

use crate::companion::{FolderOp, Op};
use crate::datefolder::{self, DateFolderFlow};
use crate::dialog::{self, Button, Content, Dialog, Row, Style};
use crate::import::{self, ImportFlow, Uses};
use crate::judgment::State;
use crate::rename::{
    self, Decision, Held, InlineRename, Outcome, PENDING_TITLE, Pending, PendingRename, RENAMING,
    RenamesInFlight, SLOW_CLICK_DELAY, SlowClick, commit, display_name, edit_outcome,
};
use crate::scan::Event;
use crate::sequence::{self, SequenceFlow};
use crate::sidecars::{self, Kind, SidecarFlow, Target};
use crate::tree::{self, IGNORE_CASE};
use crate::{Handpic, HeldOp, TREE_ROW_HEIGHT, context, keys, labels, palette, trash};

/// The folder operations' view state: the flows, the one dialog, laid out
/// only while open, and the sequencing run under way.
#[derive(Default)]
pub struct FolderOps {
    sidecars: SidecarFlow,
    sequence: SequenceFlow,
    dialog: Option<Dialog>,
    /// The sequencing run's cancel flag, which the app's quit sets too
    /// (`sequence_quit`), and how far the run got, in the task popover.
    sequence_cancel: Option<Arc<AtomicBool>>,
    sequence_quit: Option<Subscription>,
    sequencing: Option<String>,
    sequence_progress: Option<(usize, usize)>,
    import: ImportFlow,
    /// The plan the import dialog shows, which its run copies.
    import_plan: Option<ImportPlan>,
    import_previews: u64,
    /// The folders the import run uses, unknown until it has created its
    /// destination folders.
    import_uses: Uses,
    /// The import dialog while its run goes on with the dialog aside.
    aside: Option<Dialog>,
    import_cancel: Option<Arc<AtomicBool>>,
    import_quit: Option<Subscription>,
    /// The import's reading or progress note, then its result, which stays
    /// until the next open of a folder or import.
    importing: Option<String>,
    imported: Option<String>,
    import_progress: Option<(usize, usize)>,
    /// How far the Rewrite Sidecars or Delete Sidecars run got.
    sidecar_progress: Option<(usize, usize)>,
    date: DateFolderFlow,
    /// The tree's live inline rename, the rename the gate holds as its row
    /// shows it, the renames in flight and the slow second click.
    editing: Option<Edit>,
    pending: PendingRename,
    renames: RenamesInFlight,
    slow: SlowClick,
}

/// The id an import's end notification goes under, so the next one
/// replaces it in the notification center.
struct ImportEnded;

/// A live inline rename and the text input drawn over its row's name.
struct Edit {
    rename: InlineRename,
    input: Entity<InputState>,
    _events: Subscription,
}

impl FolderOps {
    /// A folder flow is under way, from its preview to its run's end.
    pub fn busy(&self) -> bool {
        self.sidecars.busy() || self.sequence.busy() || self.import_busy() || self.date.busy()
    }

    /// An import is under way, its dialog shown or not; a rename of a
    /// folder it uses is refused meanwhile (`import_uses`).
    pub fn import_busy(&self) -> bool {
        self.import.busy()
    }

    /// The folders the import under way uses, `None` without one.
    pub fn import_uses(&self) -> Option<&Uses> {
        self.import_busy().then_some(&self.import_uses)
    }

    /// Why the import under way refuses a rename of the folder `path`.
    fn rename_refusal(&self, path: &str) -> Option<&'static str> {
        self.import_uses()?.rename_refusal(path, IGNORE_CASE)
    }

    /// A folder was opened afresh: the last import's result goes.
    pub fn clear_imported(&mut self) {
        self.imported = None;
    }

    pub fn dialog_open(&self) -> bool {
        self.dialog.is_some()
    }

    /// `path` is a folder whose rename or date split is in flight, or one
    /// under it, so about to be at another path.
    pub fn moving(&self, path: &str) -> bool {
        self.renames.blocks(path, IGNORE_CASE)
            || self
                .date
                .running()
                .is_some_and(|dir| tree::relation(path, dir, IGNORE_CASE).is_some())
    }

    /// An inline rename is live.
    pub fn editing(&self) -> bool {
        self.editing.is_some()
    }

    /// The note of a sequencing run under way, for `get_status`.
    pub fn note(&self) -> Option<String> {
        self.sequencing.clone()
    }

    /// The folder dialog shown.
    pub fn dialog(&self) -> Option<&Dialog> {
        self.dialog.as_ref()
    }

    /// The sidecar flow's folder and operation, while one is under way.
    pub fn sidecar_target(&self) -> Option<&Target> {
        self.sidecars.target()
    }

    /// The sidecar or sequencing flow under way: its name, and whether its
    /// preview is still being read.
    pub fn flow(&self) -> Option<(&'static str, bool)> {
        if let Some(target) = self.sidecars.target() {
            return Some((target.kind.label(), !self.sidecars.is_open()));
        }
        if self.import.busy() {
            return Some((import::LABEL, self.import.previewing()));
        }
        if self.date.busy() {
            return Some((datefolder::LABEL, self.date.previewing()));
        }
        self.sequence
            .busy()
            .then(|| (sequence::LABEL, !self.sequence.is_open()))
    }

    /// An import run is under way, its dialog shown or aside, which its
    /// Cancel stops.
    pub fn import_running(&self) -> bool {
        self.import_cancel.is_some()
    }

    /// How many files the import run has copied, `(done, total)`.
    pub fn import_progress(&self) -> Option<(usize, usize)> {
        self.import_progress
    }

    /// A sequencing run is under way, which its Cancel stops.
    pub fn sequence_running(&self) -> bool {
        self.sequence_cancel.is_some()
    }

    /// How far the sequencing run got, `(done, total)`.
    pub fn sequence_progress(&self) -> Option<(usize, usize)> {
        self.sequence_progress
    }

    /// How far the sidecar run got, `(done, total)`: rows rewritten or
    /// sidecars moved.
    pub fn sidecar_progress(&self) -> Option<(usize, usize)> {
        self.sidecar_progress
    }

    /// The import's line for `get_status`: the run's note, else its result,
    /// its own line, so it hides no other note.
    pub fn import_note(&self) -> Option<String> {
        self.importing.clone().or_else(|| self.imported.clone())
    }
}

/// A message of a folder operation's run, sent from its thread into the
/// view's channel.
#[derive(Clone, Copy, Debug)]
// Every variant reports a run's progress; the shared postfix is the meaning.
#[allow(clippy::enum_variant_names)]
pub enum Message {
    /// How far the sequencing run `run` got.
    SequenceProgress { run: u64, done: usize, total: usize },
    /// How many files the import run `run` has copied.
    ImportProgress { run: u64, done: usize, total: usize },
    /// How far the sidecar run in flight got.
    SidecarProgress { done: usize, total: usize },
}

/// A previewed import: its id, the source as the tree named it (`dir`), the
/// canonical source and the destination root the run's log line names, and
/// the plan.
struct ImportPlan {
    id: u64,
    dir: String,
    source: String,
    root: String,
    plan: Plan,
}

/// What a sidecar preview read.
enum Previewed {
    Rewrite(Preview),
    Delete(DeletePreview),
}

/// What a date run did: a rename, with the folder's canonical path before
/// and after it, or a split of the canonical folder.
enum DateRan {
    Renamed(Renamed, (String, String)),
    Split(Split, String),
}

/// What a sidecar run did.
enum Ran {
    Rewrote(Result<Summary, String>),
    Deleted(Result<TrashSummary, String>),
}

/// A folder as the dialog and the status name it: its last component, else
/// the whole path (a root).
fn name_of(dir: &str) -> String {
    Path::new(dir).file_name().map_or_else(
        || dir.to_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

impl Handpic {
    /// An item of the folder tree's menu that `folder_action` does not handle
    /// itself.
    pub(crate) fn folder_op(
        &mut self,
        action: context::Action,
        path: String,
        cx: &mut Context<Self>,
    ) {
        self.mcp_folder = None;
        let kind = match action {
            context::Action::RewriteSidecars => Kind::Rewrite,
            context::Action::DeleteSidecars => Kind::Delete,
            context::Action::SequenceTimestamps => return self.start_sequence(path, cx),
            context::Action::ImportFolder => return self.start_import(path, cx),
            context::Action::RenameByDate => return self.start_date_folder(path, cx),
            _ => return,
        };
        self.request_sidecars(Target { kind, dir: path }, cx);
    }

    /// Through the gate: the preview is read at once with no listing or scan
    /// under way, else the request waits for the scan's end without
    /// canceling it.
    fn request_sidecars(&mut self, target: Target, cx: &mut Context<Self>) {
        let busy = self.resync.busy() || self.gate.in_flight();
        let label = target.kind.label();
        match self.gate_request(label, HeldOp::Sidecars(target), busy, cx) {
            Some(HeldOp::Sidecars(target)) => self.start_sidecars(target, cx),
            Some(_) => {}
            None => log::info!("sidecars: {label} held for the scan's end"),
        }
        cx.notify();
    }

    /// Read the preview of `target` on a background task, the judgment
    /// stores still queued and the sidecar writer flushed first. Nothing
    /// starts while the settings, the trash dialog or another folder flow
    /// is open or busy.
    pub(crate) fn start_sidecars(&mut self, target: Target, cx: &mut Context<Self>) {
        if self.settings_view.read(cx).is_open()
            || self.trash.busy()
            || self.folderops.sequence.busy()
            || self.folderops.import.busy()
            || self.folderops.date.busy()
            || !self.folderops.sidecars.start(target.clone())
        {
            return;
        }
        let (stores, writer, format) = (
            self.stores.clone(),
            self.writer.clone(),
            self.settings.format,
        );
        let index = self.reader.clone().or_else(|| self.index.clone().ok());
        let Target { kind, dir } = target;
        cx.spawn(async move |this, cx| {
            let name = name_of(&dir);
            let previewed = cx
                .background_spawn(async move {
                    stores.drain(sidecar::DRAIN_TIMEOUT);
                    if let Some(writer) = &writer {
                        writer.flush(sidecar::DRAIN_TIMEOUT);
                    }
                    let dir = canonicalize(&dir);
                    match kind {
                        Kind::Rewrite => {
                            let index = index.ok_or("no index cache available")?;
                            foldersidecars::preview(&dir, &index, format).map(Previewed::Rewrite)
                        }
                        Kind::Delete => foldersidecars::doomed(&dir, format).map(|doomed| {
                            Previewed::Delete(foldersidecars::delete_preview(
                                &doomed,
                                format,
                                |bytes| format_bytes(bytes, SIZE_BASE),
                            ))
                        }),
                    }
                })
                .await;
            this.update(cx, |this, cx| this.sidecars_previewed(&name, previewed, cx))
                .ok();
        })
        .detach();
    }

    /// The preview came back: its dialog opens, or a refusal goes to the
    /// status and ends the flow.
    fn sidecars_previewed(
        &mut self,
        name: &str,
        previewed: Result<Previewed, String>,
        cx: &mut Context<Self>,
    ) {
        match previewed {
            Ok(previewed) if self.folderops.sidecars.previewed() => {
                let (content, run, style) = match previewed {
                    Previewed::Rewrite(preview) => (
                        Content {
                            title: "Rewrite Sidecars from Index".to_owned(),
                            rows: rows(sidecars::rewrite_rows(&preview)),
                            notes: vec![sidecars::rewrite_total_line(&preview, name)],
                            running_note: sidecars::REWRITE_RUNNING_NOTE.to_owned(),
                            ..Content::default()
                        },
                        "Rewrite",
                        Style::Primary,
                    ),
                    Previewed::Delete(preview) => (
                        Content {
                            title: "Delete Sidecars".to_owned(),
                            rows: rows(sidecars::delete_rows(&preview)),
                            notes: vec![sidecars::delete_total_line(&preview, name)],
                            running_note: sidecars::DELETE_RUNNING_NOTE.to_owned(),
                            ..Content::default()
                        },
                        "Move to Trash",
                        Style::Destructive,
                    ),
                };
                let dialog = Dialog::new(content, run, style, true);
                let op = self
                    .folderops
                    .sidecars
                    .target()
                    .cloned()
                    .map(FolderOp::Sidecars);
                if op.is_some() && self.mcp_folder == op {
                    self.folderops.sidecars.end();
                    self.mcp_previewed(op, dialog);
                } else {
                    self.show_folder_dialog(dialog, cx);
                }
            }
            Ok(_) => {}
            Err(e) => {
                if let Some(target) = self.folderops.sidecars.target() {
                    self.record_failed(target.kind.label(), e.clone());
                }
                self.folderops.sidecars.end();
                self.set_step_note(Some(e), cx);
            }
        }
        cx.notify();
    }

    /// Open the folder dialog on `dialog`, the menus closed.
    fn show_folder_dialog(&mut self, dialog: Dialog, cx: &mut Context<Self>) {
        self.menus.close();
        self.context = None;
        self.folderops.dialog = Some(dialog);
        self.follow_folder_dialog(cx);
    }

    /// The preview of the folder operation an MCP client started came back:
    /// its dialog's content becomes the `Pending` a confirming call runs.
    fn mcp_previewed(&mut self, op: Option<FolderOp>, dialog: Dialog) {
        self.mcp_folder = None;
        if let Some(op) = op {
            log::info!("{}: {} previewed over MCP", op.label(), op.dir());
            self.keep_pending(Op::Folder(op, Some(dialog)));
        }
    }

    /// Run the folder operation an MCP client confirmed, as its dialog's run
    /// button does, with no dialog: the flow taken to its previewed state,
    /// then run with its own rules (a sidecar run refused with the scan
    /// message while a listing or scan is under way).
    pub(crate) fn run_confirmed(
        &mut self,
        op: FolderOp,
        dialog: Option<Dialog>,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        log::info!("{}: {} confirmed over MCP", op.label(), op.dir());
        match op {
            FolderOp::Sidecars(target) => {
                if !self.folderops.sidecars.start(target) {
                    return Err("another folder operation is under way in Handpic".to_owned());
                }
                self.folderops.sidecars.previewed();
                self.run_sidecars(cx);
                if !self.folderops.sidecars.busy() {
                    return Err(SCAN_RUNNING.to_owned());
                }
            }
            FolderOp::Sequence(dir) => {
                if !self.folderops.sequence.start(dir) {
                    return Err("another folder operation is under way in Handpic".to_owned());
                }
                self.folderops.sequence.previewed();
                self.run_sequence(cx);
            }
            FolderOp::Import { plan, .. } => {
                // The run copies the plan the preview read, not one read since.
                if self.folderops.import_plan.as_ref().map(|kept| kept.id) != plan {
                    return Err("the import was previewed again since; preview again".to_owned());
                }
                if !self.folderops.import.start() {
                    return Err("another folder operation is under way in Handpic".to_owned());
                }
                self.folderops.import.previewed(plan);
                self.run_import(cx);
                // The dialog the tree's `Import…` brings back to cancel the run.
                self.folderops.aside = dialog.map(|mut dialog| {
                    dialog.set_running_cancelable();
                    dialog
                });
            }
            FolderOp::Date(dir) => {
                if !self.folderops.date.start(dir) {
                    return Err("another folder operation is under way in Handpic".to_owned());
                }
                self.folderops.date.previewed();
                self.run_date_folder(cx);
                if !self.folderops.date.busy() {
                    return Err(SCAN_RUNNING.to_owned());
                }
            }
        }
        Ok(())
    }

    /// The run button: refused with the scan message if a listing or scan
    /// started while the dialog was open; else run on a background task, in
    /// flight so no listing or scan starts under it, the buttons disabled.
    fn run_sidecars(&mut self, cx: &mut Context<Self>) {
        let Some(Target { kind, dir }) = self.folderops.sidecars.run() else {
            return;
        };
        if self.resync.busy() || self.gate.in_flight() {
            self.folderops.sidecars.end();
            self.folderops.dialog = None;
            self.follow_folder_dialog(cx);
            self.set_step_note(Some(SCAN_RUNNING.to_owned()), cx);
            self.record_failed(kind.label(), SCAN_RUNNING.to_owned());
            cx.notify();
            return;
        }
        if let Some(dialog) = &mut self.folderops.dialog {
            dialog.set_running();
        }
        self.running_op = Some(kind.label());
        if kind == Kind::Delete {
            self.write_errors.run_started();
        }
        self.folderops.sidecar_progress = Some((0, 0));
        self.gate.enter_in_flight();
        if self.dir.is_some() {
            self.resync.hold();
        }
        let (stores, writer, index, runs, events) = (
            self.stores.clone(),
            self.writer.clone(),
            self.index.clone().ok(),
            self.runs.clone(),
            self.events.clone(),
        );
        let (format, names) = (self.settings.format, self.settings.names.clone());
        let started = Instant::now();
        cx.spawn(async move |this, cx| {
            let name = name_of(&dir);
            let (dir, ran) = cx
                .background_spawn(async move {
                    stores.drain(sidecar::DRAIN_TIMEOUT);
                    if let Some(writer) = &writer {
                        writer.flush(sidecar::DRAIN_TIMEOUT);
                    }
                    let dir = canonicalize(&dir);
                    let progress = |done, total| {
                        let _ = events.unbounded_send(Event::FolderOp(Message::SidecarProgress {
                            done,
                            total,
                        }));
                    };
                    let ran = match kind {
                        Kind::Rewrite => Ran::Rewrote(match (writer, index) {
                            (None, _) => Err("the sidecar writer is not running".to_owned()),
                            (_, None) => Err("no index cache available".to_owned()),
                            (Some(writer), Some(index)) => foldersidecars::rewrite(
                                &dir,
                                &index,
                                &writer,
                                format,
                                &names,
                                foldersidecars::REWRITE_DRAIN,
                                progress,
                            ),
                        }),
                        Kind::Delete => Ran::Deleted(foldersidecars::delete_run(
                            &dir,
                            format,
                            index.as_deref(),
                            &runs,
                            progress,
                        )),
                    };
                    (dir, ran)
                })
                .await;
            log::info!(
                "sidecars: {} of {dir} in {}ms",
                kind.label(),
                started.elapsed().as_millis()
            );
            this.update(cx, |this, cx| this.sidecars_ran(&name, dir, ran, cx))
                .ok();
        })
        .detach();
        cx.notify();
    }

    /// A run came back and the dialog closes. A delete ends as a move to the
    /// Trash of sidecars does (`trashed`); a rewrite says what it wrote and
    /// leaves the strip alone, the index being what the strip shows.
    fn sidecars_ran(&mut self, name: &str, dir: String, ran: Ran, cx: &mut Context<Self>) {
        self.folderops.sidecar_progress = None;
        self.folderops.sidecars.end();
        self.folderops.dialog = None;
        self.follow_folder_dialog(cx);
        let result = match ran {
            Ran::Deleted(result) => {
                return self.trashed(
                    vec![dir],
                    trash::Mode::Trash,
                    trash::What::Sidecars,
                    false,
                    false,
                    result,
                    cx,
                );
            }
            Ran::Rewrote(result) => result,
        };
        self.gate.leave_in_flight();
        let ok = result.is_ok();
        let note = match result {
            Ok(summary) => {
                log::info!("sidecars: rewrote {dir}: {summary:?}");
                sidecars::rewritten_status(&summary, name)
            }
            Err(e) => {
                log::error!("sidecars: rewrite of {dir} failed: {e}");
                e
            }
        };
        self.set_step_note(Some(note), cx);
        if let Some(name) = self.running_op.take() {
            self.record_op(name, ok);
        }
        if let Some(folder) = self.deferred_open.take() {
            self.open(folder, None, None, cx).detach();
        } else if self.resync.finished() {
            self.relist(cx);
        }
        self.drain_clear(cx);
        cx.notify();
    }

    /// A run of sidecars to the Trash, or its redo, came back: when it moved
    /// something out of the open folder, the strip's judgments go, and the
    /// re-listing reads the cleared rows back.
    pub(crate) fn sidecars_trashed(&mut self, dirs: &[String], summary: &TrashSummary) {
        let opens = self
            .dir
            .as_deref()
            .is_some_and(|dir| trash::opens_target(dir, dirs, IGNORE_CASE));
        if !opens || summary.moved.is_empty() {
            return;
        }
        for path in &self.all {
            self.touched.remove(path);
            self.judgments.insert(path.clone(), State::default());
        }
        self.mark_strip();
    }

    /// `Sequence JPEG Timestamps…`: read the preview of `dir` on a background
    /// task. It neither waits for a scan nor touches it or the index, and
    /// needs no open folder. Nothing starts while the settings, the trash
    /// dialog or another folder flow is open or busy.
    fn start_sequence(&mut self, dir: String, cx: &mut Context<Self>) {
        if self.settings_view.read(cx).is_open()
            || self.trash.busy()
            || self.folderops.sidecars.busy()
            || self.folderops.import.busy()
            || self.folderops.date.busy()
            || !self.folderops.sequence.start(dir.clone())
        {
            return;
        }
        cx.spawn(async move |this, cx| {
            let read = dir.clone();
            let previewed = cx
                .background_spawn(async move { sequencer::preview(Path::new(&read)) })
                .await;
            this.update(cx, |this, cx| this.sequence_previewed(dir, previewed, cx))
                .ok();
        })
        .detach();
        cx.notify();
    }

    /// The preview came back: its dialog opens, or the failure goes to the
    /// pane's notes keyed by the folder and the flow ends.
    fn sequence_previewed(
        &mut self,
        dir: String,
        previewed: Result<sequencer::Preview, String>,
        cx: &mut Context<Self>,
    ) {
        match previewed {
            Ok(preview) if self.folderops.sequence.previewed() => {
                let mut lines = vec![
                    sequence::source_line(&dir),
                    sequence::output_line(&preview.output_dir),
                ];
                lines.extend(sequence::rebuild_notice(&preview).map(str::to_owned));
                let content = Content {
                    title: sequence::LABEL.to_owned(),
                    lines,
                    rows: preview
                        .rows
                        .iter()
                        .map(|row| {
                            let parts = sequence::row_parts(row);
                            Row {
                                text: parts.head + &parts.same,
                                accent: parts.diff,
                                muted: row.old == row.new,
                            }
                        })
                        .collect(),
                    notes: vec![
                        sequence::written_line(&preview.rows, &preview.output_dir),
                        sequence::capture_time_line(&preview.rows),
                    ],
                    errors: preview.failed.iter().map(sequence::failure_text).collect(),
                    running_note: sequence::RUNNING_NOTE.to_owned(),
                    ..Content::default()
                };
                let dialog = Dialog::new(content, "Run", Style::Primary, !preview.rows.is_empty());
                let op = Some(FolderOp::Sequence(dir));
                if self.mcp_folder == op {
                    self.folderops.sequence.fail();
                    self.mcp_previewed(op, dialog);
                } else {
                    self.show_folder_dialog(dialog, cx);
                }
            }
            Ok(_) => {}
            Err(e) => {
                self.folderops.sequence.fail();
                self.record_failed(sequence::LABEL, e.clone());
                self.write_failed(trash::Origin::Other, dir, e);
            }
        }
        cx.notify();
    }

    /// The run button: the run goes on a thread of its own with a cancel
    /// flag, its progress through the view's channel tagged with its id, the
    /// dialog's Cancel left enabled to cancel it. The app's quit only sets
    /// the flag.
    fn run_sequence(&mut self, cx: &mut Context<Self>) {
        let Some((dir, run)) = self.folderops.sequence.run() else {
            return;
        };
        if let Some(dialog) = &mut self.folderops.dialog {
            dialog.set_running_cancelable();
        }
        self.folderops.sequencing = Some(sequence::progress_status(0, 0));
        self.folderops.sequence_progress = Some((0, 0));
        // A trash run an MCP client confirmed keeps its own label.
        if self.running_op.is_none() {
            self.running_op = Some(sequence::LABEL);
        }
        let cancel = Arc::new(AtomicBool::new(false));
        self.folderops.sequence_cancel = Some(cancel.clone());
        self.folderops.sequence_quit = Some({
            let cancel = cancel.clone();
            cx.on_app_quit(move |_, _| {
                cancel.store(true, Ordering::Relaxed);
                async {}
            })
        });
        let events = self.events.clone();
        let (reply, ran) = oneshot::channel();
        let started = Instant::now();
        let path = dir.clone();
        std::thread::spawn(move || {
            let ran = sequencer::run(Path::new(&path), &cancel, |done, total| {
                let _ = events.unbounded_send(Event::FolderOp(Message::SequenceProgress {
                    run,
                    done,
                    total,
                }));
            });
            let _ = reply.send(ran);
        });
        cx.spawn(async move |this, cx| {
            let ran = ran.await.unwrap_or_else(|_| Sequenced {
                output_dir: String::new(),
                written: 0,
                total: 0,
                failed: vec![sequencer::Failure {
                    path: dir.clone(),
                    message: "the run stopped unexpectedly".to_owned(),
                }],
                canceled: false,
            });
            log::info!(
                "sequence: {dir} written={} total={} failed={} canceled={} in {}ms",
                ran.written,
                ran.total,
                ran.failed.len(),
                ran.canceled,
                started.elapsed().as_millis()
            );
            this.update(cx, |this, cx| this.sequence_ran(run, ran, cx))
                .ok();
        })
        .detach();
        cx.notify();
    }

    /// The run `run` ended: the dialog closes, the failures go to the notes,
    /// the status says what it wrote, and the output folder is revealed
    /// unless the run was canceled or wrote nothing.
    fn sequence_ran(&mut self, run: u64, ran: Sequenced, cx: &mut Context<Self>) {
        if !self.folderops.sequence.done(run) {
            return;
        }
        self.folderops.dialog = None;
        self.follow_folder_dialog(cx);
        self.folderops.sequencing = None;
        self.folderops.sequence_progress = None;
        self.folderops.sequence_cancel = None;
        self.folderops.sequence_quit = None;
        for failure in &ran.failed {
            self.write_failed(
                trash::Origin::Other,
                failure.path.clone(),
                failure.message.clone(),
            );
        }
        self.set_step_note(sequence::done_status(&ran), cx);
        // The slot may name a trash run that overlapped; that run's end owns it.
        if self.running_op == Some(sequence::LABEL) {
            self.running_op = None;
        }
        match sequence::folder_error(&ran) {
            Some(failure) => {
                self.record_failed(sequence::LABEL, sequence::failure_text(failure));
            }
            None => self.record_op(sequence::LABEL, true),
        }
        if let Some(out) = sequence::reveal_after(&ran) {
            cx.reveal_path(Path::new(out));
        }
        cx.notify();
    }

    /// `Import…`: while a run is under way with its dialog aside, show the
    /// dialog again; else plan the import of every photo under `dir` into
    /// the import settings' root and pattern on a background task, the
    /// pane saying it reads meanwhile. It neither waits for a scan nor
    /// touches the index, and needs no open folder. Nothing starts while the
    /// settings, the trash dialog or another folder flow is open or busy.
    fn start_import(&mut self, dir: String, cx: &mut Context<Self>) {
        if self.settings_view.read(cx).is_open()
            || self.trash.busy()
            || self.folderops.sidecars.busy()
            || self.folderops.sequence.busy()
            || self.folderops.date.busy()
        {
            return;
        }
        if self.folderops.import.reopen() {
            self.menus.close();
            self.context = None;
            self.folderops.dialog = self.folderops.aside.take();
            self.follow_folder_dialog(cx);
            cx.notify();
            return;
        }
        if !self.folderops.import.start() {
            return;
        }
        self.folderops.imported = None;
        self.folderops.importing = Some(import::reading_note(&dir));
        self.folderops.import_previews += 1;
        let id = self.folderops.import_previews;
        let settings = ImportSettings {
            root: self.settings.import_root.clone(),
            pattern: self.settings.import_pattern.clone(),
        };
        cx.spawn(async move |this, cx| {
            let read = dir.clone();
            let previewed = cx
                .background_spawn(async move {
                    let source = canonicalize(&read);
                    if let Some(reason) = importer::refusal(&settings) {
                        let empty = Plan {
                            destinations: Vec::new(),
                            undated: Vec::new(),
                        };
                        let mut preview = importer::summarize(None, source, &empty);
                        preview.refusal = Some(reason);
                        return Ok((preview, None));
                    }
                    let plan = importer::plan_dir(Path::new(&source), &settings)?;
                    let preview = importer::summarize(Some(id), source.clone(), &plan);
                    Ok((
                        preview,
                        Some(ImportPlan {
                            id,
                            dir: read,
                            source,
                            root: settings.root,
                            plan,
                        }),
                    ))
                })
                .await;
            this.update(cx, |this, cx| this.import_previewed(dir, previewed, cx))
                .ok();
        })
        .detach();
        cx.notify();
    }

    /// The plan came back: its dialog opens, the plan kept for the run, or
    /// the failure goes to the pane's notes keyed by the folder and the flow
    /// ends.
    fn import_previewed(
        &mut self,
        dir: String,
        previewed: Result<(importer::Preview, Option<ImportPlan>), String>,
        cx: &mut Context<Self>,
    ) {
        self.folderops.importing = None;
        match previewed {
            Ok((preview, plan)) if self.folderops.import.previewed(preview.id) => {
                let mut lines = vec![import::source_line(&preview.source)];
                if preview.refusal.is_none() {
                    lines.push(import::total_line(&preview));
                }
                let content = Content {
                    title: import::LABEL.to_owned(),
                    lines,
                    rows: rows(import::folder_rows(&preview)),
                    lists: vec![
                        (
                            import::COLLISIONS_HEADING.to_owned(),
                            import::collision_items(&preview),
                        ),
                        (import::UNDATED_HEADING.to_owned(), preview.undated.clone()),
                    ],
                    notes: import::import_note(&preview).into_iter().collect(),
                    running_note: import::RUNNING_NOTE.to_owned(),
                    ..Content::default()
                };
                self.folderops.import_plan = plan;
                let dialog = Dialog::new(content, "Run", Style::Primary, import::can_run(&preview));
                if self.mcp_folder
                    == Some(FolderOp::Import {
                        dir: dir.clone(),
                        plan: None,
                    })
                {
                    self.folderops.import.fail();
                    let op = FolderOp::Import {
                        dir,
                        plan: preview.id,
                    };
                    self.mcp_previewed(Some(op), dialog);
                } else {
                    self.show_folder_dialog(dialog, cx);
                }
            }
            Ok(_) => {}
            Err(e) => {
                self.folderops.import.fail();
                self.record_failed(import::LABEL, e.clone());
                self.write_failed(trash::Origin::Other, dir, e);
            }
        }
        cx.notify();
    }

    /// The run button: a thread of its own creates the destination folders,
    /// then copies the plan the dialog showed with a cancel flag, its
    /// progress through the view's channel tagged with its id. Once the
    /// folders exist the first opens as a click in the tree opens it and the
    /// dialog steps aside; the run's report waits for that open, which
    /// clears the notes. The app's quit only sets the flag.
    fn run_import(&mut self, cx: &mut Context<Self>) {
        let Some((preview, run)) = self.folderops.import.run() else {
            return;
        };
        let Some(ImportPlan {
            dir,
            source,
            root,
            plan,
            ..
        }) = self
            .folderops
            .import_plan
            .take()
            .filter(|plan| plan.id == preview)
        else {
            self.folderops.import.fail();
            self.folderops.dialog = None;
            self.follow_folder_dialog(cx);
            return;
        };
        if let Some(dialog) = &mut self.folderops.dialog {
            dialog.set_running_cancelable();
        }
        self.folderops.importing = Some(import::progress_status(0, 0));
        self.folderops.import_progress = Some((0, 0));
        // A trash run an MCP client confirmed keeps its own label.
        if self.running_op.is_none() {
            self.running_op = Some(import::LABEL);
        }
        let cancel = Arc::new(AtomicBool::new(false));
        self.folderops.import_cancel = Some(cancel.clone());
        self.folderops.import_quit = Some({
            let cancel = cancel.clone();
            cx.on_app_quit(move |_, _| {
                cancel.store(true, Ordering::Relaxed);
                async {}
            })
        });
        let events = self.events.clone();
        let (folders_sent, folders) = oneshot::channel();
        let (reply, ran) = oneshot::channel();
        let from = source.clone();
        std::thread::spawn(move || {
            let prepared = importer::prepare(&plan);
            let _ = folders_sent.send(prepared.folders.clone());
            let mut last = None;
            let ran = importer::run_plan(prepared, &cancel, |p, _| {
                if last != Some(p.files_done) {
                    last = Some(p.files_done);
                    let _ = events.unbounded_send(Event::FolderOp(Message::ImportProgress {
                        run,
                        done: p.files_done,
                        total: p.files_total,
                    }));
                }
            });
            log::info!("{}", importer::log_line(&from, &root, &ran));
            let _ = reply.send(ran);
        });
        let spellings = vec![dir, context::shown_path(&source)];
        cx.spawn(async move |this, cx| {
            let opening = match folders.await {
                Ok(folders) => this
                    .update(cx, |this, cx| {
                        this.import_started(run, spellings, folders, cx)
                    })
                    .ok()
                    .flatten(),
                Err(_) => None,
            };
            if let Some(opening) = opening {
                opening.await;
            }
            let ran = ran.await.unwrap_or_else(|_| Imported {
                copied: 0,
                skipped: 0,
                failed: vec![importer::Failure {
                    path: source,
                    message: "the import stopped unexpectedly".to_owned(),
                }],
                canceled: false,
                bytes: 0,
                elapsed_ms: 0,
                folders: Vec::new(),
            });
            this.update(cx, |this, cx| this.import_ran(run, ran, cx))
                .ok();
        })
        .detach();
        cx.notify();
    }

    /// The run `run` of `source`, in its spellings, created its destination
    /// `folders`: a rename of another folder is allowed from here on, its
    /// dialog steps aside unless a cancel was asked for, and the first
    /// folder opens.
    fn import_started(
        &mut self,
        run: u64,
        source: Vec<String>,
        folders: Vec<String>,
        cx: &mut Context<Self>,
    ) -> Option<Task<()>> {
        if !self.folderops.import.accepts(run) {
            return None;
        }
        if self.folderops.import.started(run) {
            // A run an MCP client confirmed has its dialog aside already.
            if let Some(dialog) = self.folderops.dialog.take() {
                self.folderops.aside = Some(dialog);
            }
            self.follow_folder_dialog(cx);
        }
        cx.notify();
        let first = folders.first().cloned();
        self.folderops.import_uses = Uses::Folders {
            source,
            destinations: folders,
        };
        Some(self.open_from_tree(first?, cx))
    }

    /// The run `run` ended: the dialog closes, the failures go to the notes,
    /// the result stays in them and shows as a toast, and the open folder is
    /// re-listed when it is one of the run's, so a file that landed before
    /// its watch was set shows.
    fn import_ran(&mut self, run: u64, ran: Imported, cx: &mut Context<Self>) {
        if !self.folderops.import.done(run) {
            return;
        }
        self.folderops.dialog = None;
        self.folderops.aside = None;
        self.follow_folder_dialog(cx);
        self.folderops.importing = None;
        self.folderops.import_progress = None;
        self.folderops.import_cancel = None;
        self.folderops.import_quit = None;
        self.folderops.import_uses = Uses::Unknown;
        for failure in &ran.failed {
            self.write_failed(
                trash::Origin::Other,
                failure.path.clone(),
                failure.message.clone(),
            );
        }
        self.folderops.imported = Some(import::done_status(&ran));
        self.toast(import::done_status(&ran), cx);
        // The slot may name a trash run that overlapped; that run's end owns it.
        if self.running_op == Some(import::LABEL) {
            self.running_op = None;
        }
        self.record_finished(import::LABEL, import::done_status(&ran));
        let window = self.window;
        let ended = ran.clone();
        cx.defer(move |cx| {
            window
                .update(cx, |_, window, cx| {
                    if let Some((title, body)) =
                        import::done_notification(&ended, window.is_window_active())
                    {
                        window.push_notification(
                            Notification::new()
                                .id::<ImportEnded>()
                                .title(title)
                                .message(body)
                                .system(),
                            cx,
                        );
                    }
                })
                .ok();
        });
        let opens = self
            .dir
            .as_deref()
            .is_some_and(|dir| trash::opens_target(dir, &ran.folders, IGNORE_CASE));
        if opens && self.resync.changed() {
            self.relist(cx);
        }
        cx.notify();
    }

    /// `Rename by Capture Date…`: not held by the gate but refused with the
    /// scan message while a listing, a scan or a run is under way, since the
    /// plan could be stale by its end; else planned on a background task
    /// from the index's capture times. Nothing starts while the settings,
    /// the trash dialog or another folder flow is open or busy.
    fn start_date_folder(&mut self, dir: String, cx: &mut Context<Self>) {
        if self.settings_view.read(cx).is_open() || self.trash.busy() || self.folderops.busy() {
            return;
        }
        if self.resync.busy() || self.gate.in_flight() {
            self.set_step_note(Some(SCAN_RUNNING.to_owned()), cx);
            cx.notify();
            return;
        }
        if !self.folderops.date.start(dir.clone()) {
            return;
        }
        let index = self.reader.clone().or_else(|| self.index.clone().ok());
        cx.spawn(async move |this, cx| {
            let previewed = cx
                .background_spawn(async move {
                    let dir = canonicalize(&dir);
                    let plan = datefolders::plan_of(index.as_deref(), &dir)?;
                    Ok::<_, String>(datefolders::preview(Path::new(&dir), plan))
                })
                .await;
            this.update(cx, |this, cx| this.date_folder_previewed(previewed, cx))
                .ok();
        })
        .detach();
        cx.notify();
    }

    /// The plan came back: its dialog opens, or the refusal goes to the
    /// status and the flow ends.
    fn date_folder_previewed(
        &mut self,
        previewed: Result<datefolders::Preview, String>,
        cx: &mut Context<Self>,
    ) {
        match previewed {
            Ok(preview) if self.folderops.date.previewed() => {
                let reason = datefolder::disabled_reason(&preview);
                let content = Content {
                    title: datefolder::LABEL.to_owned(),
                    lines: vec![datefolder::date_title_line(&preview)],
                    rows: rows(datefolder::date_rows(&preview)),
                    notes: [
                        datefolder::undated_line(&preview),
                        datefolder::removal_note(&preview),
                    ]
                    .into_iter()
                    .flatten()
                    .collect(),
                    reason: reason.clone(),
                    running_note: datefolder::RUNNING_NOTE.to_owned(),
                    ..Content::default()
                };
                let dialog = Dialog::new(content, "Run", Style::Primary, reason.is_none());
                let op = self
                    .folderops
                    .date
                    .dir()
                    .map(|dir| FolderOp::Date(dir.to_owned()));
                if op.is_some() && self.mcp_folder == op {
                    self.folderops.date.end();
                    self.mcp_previewed(op, dialog);
                } else {
                    self.show_folder_dialog(dialog, cx);
                }
            }
            Ok(_) => {}
            Err(e) => {
                self.folderops.date.end();
                self.record_failed(datefolder::LABEL, e.clone());
                self.set_step_note(Some(e), cx);
            }
        }
        cx.notify();
    }

    /// The run button: refused with the scan message if a listing or scan
    /// started while the dialog was open; else, the buttons disabled, on a
    /// background task in flight so no listing or scan starts under it: the
    /// queued judgment stores, the sidecar writer and the folder label writes
    /// flushed, the folder planned again (the preview is not trusted across the dialog) and
    /// refused on a collision or a folder already named, then renamed to its
    /// one date or split into one folder per date. The folder watcher and the
    /// tree watches on it are released by the engine around the moves.
    fn run_date_folder(&mut self, cx: &mut Context<Self>) {
        let Some(dir) = self.folderops.date.run() else {
            return;
        };
        if self.resync.busy() || self.gate.in_flight() {
            self.folderops.date.end();
            self.folderops.dialog = None;
            self.follow_folder_dialog(cx);
            self.set_step_note(Some(SCAN_RUNNING.to_owned()), cx);
            self.record_failed(datefolder::LABEL, SCAN_RUNNING.to_owned());
            cx.notify();
            return;
        }
        if let Some(dialog) = &mut self.folderops.dialog {
            dialog.set_running();
        }
        if self.running_op.is_none() {
            self.running_op = Some(datefolder::LABEL);
        }
        self.gate.enter_in_flight();
        if self.dir.is_some() {
            self.resync.hold();
        }
        let (stores, writer, index, library, labels, runs) = (
            self.stores.clone(),
            self.writer.clone(),
            self.index.clone().ok(),
            self.library.clone(),
            self.labels.clone(),
            self.runs.clone(),
        );
        let (watch, trees) = (self.watch.clone(), self.tree_watch.clone());
        let started = Instant::now();
        cx.spawn(async move |this, cx| {
            let caller = dir.clone();
            let ran = cx
                .background_spawn(async move {
                    stores.drain(sidecar::DRAIN_TIMEOUT);
                    if let Some(writer) = &writer {
                        writer.flush(sidecar::DRAIN_TIMEOUT);
                    }
                    drain_labels(labels.as_ref());
                    let canonical = canonicalize(&caller);
                    let index = index.as_deref();
                    let plan = datefolders::plan_of(index, &canonical)?;
                    if !plan.collisions.is_empty() {
                        return Err(format!("{} already exists", plan.collisions.join(", ")));
                    }
                    let moves = Moves {
                        watch: &watch,
                        trees: &trees,
                        index,
                        library: library.as_deref(),
                        runs: &runs,
                    };
                    match plan.kind {
                        DateKind::Named => Err(format!(
                            "{} is already named its capture date",
                            datefolders::file_name(Path::new(&canonical))
                        )),
                        DateKind::Rename => {
                            renamer::rename_folder(&moves, &caller, &plan.groups[0].name).map(
                                |renamed| {
                                    let new = canonicalize(&renamed.path);
                                    DateRan::Renamed(renamed, (canonical, new))
                                },
                            )
                        }
                        DateKind::Split => {
                            datefolders::split_folder(&moves, &canonical, &caller, &plan)
                                .map(|split| DateRan::Split(split, canonical))
                        }
                    }
                })
                .await;
            log::info!(
                "datefolder: {dir} {} in {}ms",
                match &ran {
                    Ok(DateRan::Renamed(renamed, _)) => format!("renamed to {}", renamed.path),
                    Ok(DateRan::Split(split, _)) => format!("split into {}", split.moved.len()),
                    Err(e) => format!("failed: {e}"),
                },
                started.elapsed().as_millis()
            );
            this.update(cx, |this, cx| this.date_folder_ran(dir, ran, cx))
                .ok();
        })
        .detach();
        cx.notify();
    }

    /// The run came back and the dialog closes. A rename ends in
    /// `folder_renamed`. A split's failures go to the notes and the status
    /// says what moved; when the split folder was the open one it is
    /// re-listed if it remains, else the first date folder opens; a click
    /// on the removed folder or under it, deferred during the run, opens the
    /// first date folder too, and is dropped when there is none; and the
    /// parent is re-listed in the tree.
    fn date_folder_ran(
        &mut self,
        dir: String,
        ran: Result<DateRan, String>,
        cx: &mut Context<Self>,
    ) {
        self.gate.leave_in_flight();
        self.folderops.date.end();
        self.folderops.dialog = None;
        self.follow_folder_dialog(cx);
        if self.running_op == Some(datefolder::LABEL) {
            self.running_op = None;
        }
        let (split, canonical) = match ran {
            Ok(DateRan::Renamed(renamed, canonical)) => {
                self.record_finished(datefolder::LABEL, renamed_text(&renamed));
                return self.folder_renamed(&dir, &renamed.path, canonical, renamed.warning, cx);
            }
            Ok(DateRan::Split(split, canonical)) => (split, canonical),
            Err(e) => {
                self.record_failed(datefolder::LABEL, e.clone());
                self.set_step_note(Some(e), cx);
                self.settle_folder_run(cx);
                cx.notify();
                return;
            }
        };
        for failure in &split.failed {
            self.write_failed(
                trash::Origin::Other,
                failure.path.clone(),
                format!("could not move: {}", failure.message),
            );
        }
        if !split.removed {
            self.tree.clear_listed_count(&dir, IGNORE_CASE);
        }
        let status = datefolder::split_status(&split, &name_of(&dir));
        self.record_finished(datefolder::LABEL, status.clone());
        let opens = self
            .dir
            .as_deref()
            .is_some_and(|open| trash::opens_target(open, &[canonical], IGNORE_CASE));
        let first = split.moved.first().filter(|_| split.removed);
        let gone = split.removed
            && self
                .deferred_open
                .take_if(|folder| {
                    tree::relation(&folder.to_string_lossy(), &dir, IGNORE_CASE).is_some()
                })
                .is_some();
        if !gone && (self.deferred_open.is_some() || !opens) {
            self.set_step_note(Some(status), cx);
            self.settle_folder_run(cx);
        } else if !split.removed {
            self.set_step_note(Some(status), cx);
            self.resync.open();
            self.relist(cx);
        } else if let Some(first) = first {
            self.open_with_note(PathBuf::from(&first.path), Some(status), cx);
        } else {
            self.set_step_note(Some(status), cx);
            self.settle_folder_run(cx);
        }
        self.tree_refresh(datefolder::parent_of(&dir), cx);
        self.read_folder_counts(cx);
        self.read_folder_labels(cx);
        cx.notify();
    }

    /// The folder `path` (the tree's spelling) is now `new_path`, its
    /// canonical path going from `canonical.0` to `canonical.1`: the tree
    /// renames the node in place with
    /// its state, its open row and cursor follow, the trash runs of both
    /// histories follow (the engine's recorded runs already did), and the
    /// tree's watched set is handed over afresh. When the open folder is the
    /// renamed one or under it, it is reopened under its new path, its
    /// judgments and last viewed file coming back from the carried index
    /// rows; a warning goes to the status once that open has landed.
    pub(crate) fn folder_renamed(
        &mut self,
        path: &str,
        new_path: &str,
        canonical: (String, String),
        warning: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.tree
            .rename_folder(path, new_path, &name_of(new_path), IGNORE_CASE);
        let moved = |p: &str| tree::rebase(p, path, new_path, IGNORE_CASE);
        self.tree_open = self.tree_open.take().map(|p| moved(&p).unwrap_or(p));
        self.tree_cursor = self.tree_cursor.take().map(|p| moved(&p).unwrap_or(p));
        self.reveal_collapsed = self.reveal_collapsed.take().map(|p| moved(&p).unwrap_or(p));
        let (old, new) = canonical;
        self.undo.map_trash_dirs(|dir| {
            tree::rebase(dir, &old, &new, IGNORE_CASE).unwrap_or_else(|| dir.to_owned())
        });
        self.tree_watched = None;
        self.tree_changed(cx);
        self.read_folder_counts(cx);
        self.read_folder_labels(cx);
        let reopen = match self.deferred_open.take() {
            Some(folder) => Some(
                moved(&folder.to_string_lossy())
                    .map(PathBuf::from)
                    .unwrap_or(folder),
            ),
            None => self
                .dir
                .as_deref()
                .and_then(|dir| tree::rebase(dir, &old, &new, IGNORE_CASE))
                .map(|dir| PathBuf::from(context::shown_path(&dir))),
        };
        match reopen {
            Some(folder) => self.open_with_note(folder, warning, cx),
            None => {
                if warning.is_some() {
                    self.set_step_note(warning, cx);
                }
                self.settle_folder_run(cx);
            }
        }
        cx.notify();
    }

    /// Open `folder` as a click in the tree opens it, then put `note` in the
    /// status, which the open's fresh listing would otherwise clear.
    fn open_with_note(&mut self, folder: PathBuf, note: Option<String>, cx: &mut Context<Self>) {
        let opening = self.open(folder, None, None, cx);
        cx.spawn(async move |this, cx| {
            opening.await;
            let Some(note) = note else { return };
            this.update(cx, |this, cx| {
                this.set_step_note(Some(note), cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// A folder run ended without reopening a folder: the folder the tree
    /// asked for meanwhile opens, else a change the watcher saw meanwhile
    /// re-lists.
    fn settle_folder_run(&mut self, cx: &mut Context<Self>) {
        if let Some(folder) = self.deferred_open.take() {
            self.open(folder, None, None, cx).detach();
        } else if self.resync.finished() {
            self.relist(cx);
        }
        self.drain_clear(cx);
    }

    /// A message of a folder operation's run; one of an ended run is
    /// dropped.
    pub(crate) fn folder_op_message(&mut self, message: Message, cx: &mut Context<Self>) {
        match message {
            Message::SequenceProgress { run, done, total } => {
                if self.folderops.sequence.accepts(run) {
                    self.folderops.sequencing = Some(sequence::progress_status(done, total));
                    self.folderops.sequence_progress = Some((done, total));
                    cx.notify();
                }
            }
            Message::ImportProgress { run, done, total } => {
                if self.folderops.import.accepts(run) {
                    self.folderops.importing = Some(import::progress_status(done, total));
                    self.folderops.import_progress = Some((done, total));
                    cx.notify();
                }
            }
            // The last message can land after the run came back.
            Message::SidecarProgress { done, total } => {
                if self.folderops.sidecar_progress.is_some() {
                    self.folderops.sidecar_progress = Some((done, total));
                    cx.notify();
                }
            }
        }
    }

    /// The dialog's Cancel, or Escape when `key`.
    /// An import run whose dialog is aside (an MCP client's
    /// `cancel_operation`) is canceled as its Cancel does.
    pub(crate) fn dismiss_folder_dialog(&mut self, key: bool, cx: &mut Context<Self>) {
        if self.folderops.import.is_open() || self.folderops.import_running() {
            match self.folderops.import.dismiss(key) {
                import::Dismiss::Close => {
                    self.folderops.dialog = None;
                    self.folderops.import_plan = None;
                }
                import::Dismiss::Aside => self.folderops.aside = self.folderops.dialog.take(),
                import::Dismiss::Cancel => {
                    if let Some(cancel) = &self.folderops.import_cancel {
                        cancel.store(true, Ordering::Relaxed);
                    }
                }
                import::Dismiss::None => {}
            }
            self.follow_folder_dialog(cx);
            self.drain_clear(cx);
            cx.notify();
        } else if self.folderops.sequence.is_open() {
            match self.folderops.sequence.dismiss() {
                sequence::Dismiss::Close => self.folderops.dialog = None,
                sequence::Dismiss::Cancel => {
                    if let Some(cancel) = &self.folderops.sequence_cancel {
                        cancel.store(true, Ordering::Relaxed);
                    }
                }
                sequence::Dismiss::None => {}
            }
            self.follow_folder_dialog(cx);
            self.drain_clear(cx);
            cx.notify();
        } else if self.folderops.sidecars.dismiss() || self.folderops.date.dismiss() {
            self.folderops.dialog = None;
            self.follow_folder_dialog(cx);
            self.drain_clear(cx);
            cx.notify();
        }
    }

    fn press_folder_dialog(&mut self, button: Button, cx: &mut Context<Self>) {
        match button {
            Button::Run if self.folderops.import.is_open() => self.run_import(cx),
            Button::Run if self.folderops.sequence.is_open() => self.run_sequence(cx),
            Button::Run if self.folderops.sidecars.is_open() => self.run_sidecars(cx),
            Button::Run if self.folderops.date.is_open() => self.run_date_folder(cx),
            Button::Run => {}
            Button::Cancel => self.dismiss_folder_dialog(false, cx),
        }
    }

    /// A key pressed in the dialog; true when it goes on to the focused
    /// button, which presses itself on Enter or Space. Every other key
    /// stops in the dialog.
    fn folder_dialog_key(&mut self, name: Option<&str>, cx: &mut Context<Self>) -> bool {
        let Some(dialog) = &self.folderops.dialog else {
            return false;
        };
        match dialog.key(name) {
            dialog::Key::Dismiss => {
                self.dismiss_folder_dialog(true, cx);
                false
            }
            dialog::Key::Press => true,
            dialog::Key::Swallow => false,
        }
    }

    /// Open the dialog when a flow shows one and close it when none is
    /// shown (a run's end, a dismissal, the import stepping aside), called
    /// wherever `folderops.dialog` changes, the only places it opens or
    /// closes. The focus goes to `Dialog::focus` on the opening and again
    /// whenever that changes (a cancelable run's start moves it to Cancel).
    pub(crate) fn follow_folder_dialog(&mut self, cx: &mut Context<Self>) {
        if self.folderops.dialog.is_none() {
            self.folder_modal.close(cx);
            return;
        }
        let this = cx.weak_entity();
        let buttons = self.folder_buttons.clone();
        let focused = Cell::new(None);
        self.folder_modal.open(cx, move |shell, window, cx| {
            let focus = this
                .upgrade()
                .and_then(|view| view.read(cx).folderops.dialog.as_ref()?.focus());
            if focus.is_some() && focused.replace(focus) != focus {
                let at = match focus {
                    Some(Button::Run) => 0,
                    _ => 1,
                };
                buttons[at].focus(window, cx);
            }
            folder_dialog(shell, &this, &buttons, cx)
        });
    }
}

/// The open folder dialog, inside `modal`'s shell, rebuilt from the view's
/// `folderops.dialog` on every rebuild of the dialog layer: the title, the
/// lines, the rows (in the component's body, which scrolls under its
/// scrollbar when long, an accent part in the pick color), then in the
/// footer the notes, the errors, the reason, the running note while the run
/// is under way, and the run and Cancel buttons on the focus handles
/// `buttons` holds. Its keys reach `folder_dialog_key` before the focused
/// button sees them.
fn folder_dialog(
    shell: component::Dialog,
    this: &WeakEntity<Handpic>,
    buttons: &[FocusHandle; 2],
    cx: &mut App,
) -> component::Dialog {
    let Some(view) = this.upgrade() else {
        return shell;
    };
    let Some(dialog) = &view.read(cx).folderops.dialog else {
        return shell;
    };
    let content = &dialog.content;
    let button = |id: &'static str, label: String, which: Button| {
        let this = this.clone();
        let at = match which {
            Button::Run => 0,
            Button::Cancel => 1,
        };
        UiButton::new(id)
            .track_focus(&buttons[at])
            .px(px(12.))
            .disabled(!dialog.enabled(which))
            .child(
                div()
                    .text_size(px(13.6))
                    .font_weight(FontWeight::MEDIUM)
                    .child(label),
            )
            .on_click(move |_: &ClickEvent, _, cx| {
                this.update(cx, |this, cx| this.press_folder_dialog(which, cx))
                    .ok();
            })
    };
    let run = button("folder-dialog-run", dialog.run_label.clone(), Button::Run);
    let run = match dialog.style {
        Style::Primary => run.primary(),
        Style::Destructive => run.danger(),
    };
    let (muted_color, danger) = (cx.theme().muted_foreground, cx.theme().danger);
    let muted = |text: &String| div().text_color(muted_color).child(text.clone());
    let lists_empty =
        content.rows.is_empty() && content.lists.iter().all(|(_, items)| items.is_empty());
    let lines: Vec<SharedString> = content.lines.iter().cloned().map(Into::into).collect();
    let keys = this.clone();
    shell
        .title(content.title.clone())
        .when(!lines.is_empty(), |shell| {
            shell.content(move |body, _, _| {
                let last = lines.len() - 1;
                // The component's content and body are both `flex_1`, which
                // would give the lines half of the dialog's height.
                body.gap_2()
                    .flex_none()
                    .children(lines.iter().enumerate().map(|(at, line)| {
                        div()
                            .when(at == last, |d| {
                                d.debug_selector(|| "folder-dialog-line".to_owned())
                            })
                            .child(line.clone())
                    }))
            })
        })
        .when(!lists_empty, |shell| {
            shell.child(
                div()
                    .debug_selector(|| "folder-dialog-list".to_owned())
                    .flex()
                    .flex_col()
                    .children(content.rows.iter().map(|row| {
                        let text = format!("\u{2022} {}", row.text);
                        let accent = text.len()..text.len() + row.accent.len();
                        div().when(row.muted, |d| d.text_color(muted_color)).child(
                            StyledText::new(text + &row.accent).with_highlights([(
                                accent,
                                HighlightStyle {
                                    color: Some(palette::mark(palette::Mark::Pick, false)),
                                    ..HighlightStyle::default()
                                },
                            )]),
                        )
                    }))
                    .children(
                        content
                            .lists
                            .iter()
                            .filter(|(_, items)| !items.is_empty())
                            .map(|(heading, items)| {
                                div()
                                    .flex()
                                    .flex_col()
                                    .pt_2()
                                    .child(heading.clone())
                                    .children(
                                        items
                                            .iter()
                                            .map(|item| div().child(format!("\u{2022} {item}"))),
                                    )
                            }),
                    ),
            )
        })
        .footer(
            div()
                .debug_selector(|| "folder-dialog-footer".to_owned())
                .flex()
                .flex_col()
                .gap_2()
                .capture_key_down(move |e: &KeyDownEvent, window, cx| {
                    let name = keys::key_name(&e.keystroke);
                    let press = keys
                        .update(cx, |this, cx| this.folder_dialog_key(name.as_deref(), cx))
                        .unwrap_or(false);
                    if !press {
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                })
                .children(content.notes.iter().map(|note| div().child(note.clone())))
                .children(
                    content
                        .errors
                        .iter()
                        .map(|e| div().text_color(danger).child(e.clone())),
                )
                .children(content.reason.as_ref().map(muted))
                .when(dialog.running(), |d| d.child(muted(&content.running_note)))
                .child(DialogFooter::new().child(run).child(button(
                    "folder-dialog-cancel",
                    "Cancel".to_owned(),
                    Button::Cancel,
                ))),
        )
}

/// The tree's inline rename: its editor, the rename and its hold.
impl Handpic {
    /// A folder rename in flight moves the open folder: it is the renamed
    /// folder or under it. The open folder is tested by the tree's spelling
    /// (`tree_open`), which the in-flight renames hold, as well as by the
    /// canonical `dir`, for an open that is not in the tree yet.
    pub(crate) fn renaming(&self) -> bool {
        let renames = &self.folderops.renames;
        self.tree_open
            .as_deref()
            .is_some_and(|open| renames.blocks(open, IGNORE_CASE))
            || self
                .dir
                .as_deref()
                .is_some_and(|dir| renames.blocks(&context::shown_path(dir), IGNORE_CASE))
    }

    /// The name of the tree's row `at`: the text input while it is being
    /// renamed, else its name, or the held rename's name in the pending
    /// style. A click on the open folder's name arms the slow click instead
    /// of toggling the row.
    pub(crate) fn tree_name(&self, at: usize, cx: &mut Context<Self>) -> AnyElement {
        let row = &self.tree_rows[at];
        if let Some(edit) = self
            .folderops
            .editing
            .as_ref()
            .filter(|edit| edit.rename.path == row.path)
        {
            return div()
                .id(("tree-name", at))
                .flex_1()
                .min_w_0()
                // The input's padding and border take 8 px of the row.
                .line_height(px(TREE_ROW_HEIGHT - 8.))
                .on_click(|_, _, cx| cx.stop_propagation())
                .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                    // The input propagates an Escape it has no use for.
                    if event.keystroke.key == "escape" {
                        cx.stop_propagation();
                        this.rename_event(false, window, cx);
                    }
                }))
                .child(
                    Input::new(&edit.input)
                        .focus_bordered(false)
                        .bg(transparent_black())
                        .border_color(cx.theme().primary)
                        .rounded_sm()
                        .px(px(3.))
                        .py(px(1.))
                        .text_size(px(13.)),
                )
                .into_any_element();
        }
        let pending = self
            .folderops
            .pending
            .current()
            .filter(|pending| pending.path == row.path);
        let name = display_name(pending, &row.path, &row.name);
        let (danger, muted) = (cx.theme().danger, cx.theme().muted_foreground);
        let name = div()
            .id(("tree-name", at))
            .flex_1()
            .min_w_0()
            .truncate()
            .when(row.failed.is_some(), |s| s.text_color(danger))
            .when(pending.is_some(), |s| {
                s.italic()
                    .text_color(muted)
                    .tooltip(|window, cx| Tooltip::new(PENDING_TITLE).build(window, cx))
            })
            .child(if pending.is_some() {
                format!("\u{25f7} {name}")
            } else {
                name.to_owned()
            });
        if self.tree_open_row != Some(at) || row.depth == 0 {
            return name.into_any_element();
        }
        let path = row.path.clone();
        name.on_click(cx.listener(move |this, e: &ClickEvent, window, cx| {
            this.tree_name_clicked(&path, e, window, cx);
        }))
        .into_any_element()
    }

    /// A click on the open folder's name: without a modifier it neither
    /// toggles the row nor reopens the folder; a single click arms the slow
    /// click, whose rename starts `SLOW_CLICK_DELAY` later unless a press or
    /// a key disarms it, and a double-click disarms it.
    fn tree_name_clicked(
        &mut self,
        path: &str,
        e: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let modifiers = e.modifiers();
        if modifiers.secondary(cx) || modifiers.shift {
            return;
        }
        cx.stop_propagation();
        if e.click_count() != 1 {
            self.folderops.slow.cancel();
            return;
        }
        self.folderops.slow.click(path, true, Instant::now());
        let path = path.to_owned();
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(SLOW_CLICK_DELAY).await;
            this.update_in(cx, |this, window, cx| {
                if this.folderops.slow.due(&path, Instant::now()) {
                    this.start_rename(path, None, window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// A press anywhere disarms the slow click; the arming click comes after
    /// its own press.
    pub(crate) fn disarm_slow_click(&mut self) {
        self.folderops.slow.cancel();
    }

    /// A key disarms the slow click; true while an inline rename is live,
    /// whose input owns every key it does not take itself, so none reaches
    /// the tree or the keymap.
    pub(crate) fn rename_owns_keys(&mut self) -> bool {
        self.folderops.slow.cancel();
        self.folderops.editing.is_some()
    }

    /// Opening a folder whose rename is in flight, or one under it, is
    /// refused with a note: the tree still draws it at a path about to move.
    pub(crate) fn refuse_renaming(&mut self, path: &str, cx: &mut Context<Self>) -> bool {
        if !self.folderops.renames.blocks(path, IGNORE_CASE) {
            return false;
        }
        self.tree_note = Some(RENAMING.to_owned());
        cx.notify();
        true
    }

    /// `Rename…`, or a slow click: the row's name turns into a text input
    /// holding its name (the pending one while a rename of it is held), or
    /// `filled` (an MCP client's name), selected whole and focused. A live
    /// edit is ended by its `implicit` decision first (confirmed when it is
    /// the user's own, dropped when it holds a client's name).
    pub(crate) fn start_rename(
        &mut self,
        path: String,
        filled: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.folderops.slow.cancel();
        if self.refuse_renaming(&path, cx) {
            return;
        }
        if let Some(edit) = &self.folderops.editing {
            let decision = edit.rename.implicit();
            self.finish_rename(decision, cx);
        }
        let Some(at) = self.tree_rows.iter().position(|row| row.path == path) else {
            return;
        };
        let name = display_name(
            self.folderops.pending.current(),
            &path,
            &self.tree_rows[at].name,
        )
        .to_owned();
        let input = cx.new(|cx| InputState::new(window, cx));
        input.update(cx, |input, cx| {
            input.set_value(filled.as_deref().unwrap_or(&name), window, cx);
            input.select_all(window, cx);
        });
        let events = cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
            InputEvent::PressEnter { .. } => this.rename_event(true, window, cx),
            InputEvent::Blur => {
                let commit = this
                    .folderops
                    .editing
                    .as_ref()
                    .is_none_or(|edit| edit.rename.implicit() == Decision::Confirm);
                this.rename_event_blur(commit, window, cx);
            }
            _ => {}
        });
        window.focus(&input.focus_handle(cx), cx);
        self.folderops.editing = Some(Edit {
            rename: if filled.is_some() {
                InlineRename::asked(path, name)
            } else {
                InlineRename::new(path, name)
            },
            input,
            _events: events,
        });
        self.tree_scroll.scroll_to_item(at, ScrollStrategy::Nearest);
        cx.notify();
    }

    /// A lost focus ends the edit by `InlineRename::implicit` (`commit`), but
    /// does nothing while the window is inactive: the edit waits for the
    /// window to come back.
    fn rename_event_blur(&mut self, commit: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !window.is_window_active() {
            return;
        }
        self.rename_event(commit, window, cx);
    }

    /// The input's Enter confirms, its Escape cancels. After either the tree
    /// has the keyboard again.
    fn rename_event(&mut self, commit: bool, window: &mut Window, cx: &mut Context<Self>) {
        if commit && !window.is_window_active() {
            return;
        }
        let Some(input) = self
            .folderops
            .editing
            .as_ref()
            .map(|edit| edit.input.clone())
        else {
            return;
        };
        let focused = input.focus_handle(cx).is_focused(window);
        self.finish_rename(
            if commit {
                Decision::Confirm
            } else {
                Decision::Cancel
            },
            cx,
        );
        if focused || window.focused(cx).is_none() {
            window.focus(&self.focus, cx);
            self.set_tree_keys(true, cx);
        }
    }

    /// End the live edit with `decision`, once. A confirmed name acts on the
    /// folder as the tree has it now: nothing when it is gone; on a row
    /// whose rename is held, the real name cancels it.
    fn finish_rename(&mut self, decision: Decision, cx: &mut Context<Self>) {
        let Some(mut edit) = self.folderops.editing.take() else {
            return;
        };
        cx.notify();
        if commit(&mut edit.rename, decision) != Some(Decision::Confirm) {
            return;
        }
        let typed = edit.input.read(cx).value().to_string();
        let InlineRename { path, original, .. } = edit.rename;
        if !self.tree.has(&path) {
            return;
        }
        let real = self
            .tree_rows
            .iter()
            .find(|row| row.path == path)
            .map_or(original, |row| row.name.clone());
        match edit_outcome(self.folderops.pending.current(), &path, &real, &typed) {
            Outcome::Keep => {}
            Outcome::Cancel => self.cancel_pending_rename(&path, cx),
            Outcome::Rename(name) => self.request_rename(path, name, cx),
        }
    }

    /// An MCP client's `rename_folder` while `mcpAllowDestructive` is off:
    /// the tree's inline rename opens on `path` with `name` filled in, for
    /// the user to confirm with Enter, once this update is over and the
    /// window can be reached.
    pub(crate) fn ask_rename(&mut self, path: String, name: String, cx: &mut Context<Self>) {
        let (window, this) = (self.window, cx.weak_entity());
        cx.defer(move |cx| {
            window
                .update(cx, |_, window, cx| {
                    this.update(cx, |this, cx| {
                        this.start_rename(path, Some(name), window, cx);
                    })
                    .ok();
                })
                .ok();
        });
    }

    /// The real name typed back on the row whose rename is held: the held
    /// rename is dropped, the row shows its real name and the status says
    /// so. Only while that rename is still the one held.
    fn cancel_pending_rename(&mut self, path: &str, cx: &mut Context<Self>) {
        let held = self.gate.waiting() == Some(rename::LABEL)
            && self
                .folderops
                .pending
                .current()
                .is_some_and(|pending| pending.path == path);
        if let Some(op) = held.then(|| self.gate.discard()).flatten()
            && let Some(note) = self.held_dropped(op, None)
        {
            self.set_step_note(Some(note.to_owned()), cx);
        }
    }

    /// A confirmed name, through the gate under `Rename…`: run at once with
    /// no listing, scan or run under way, else held, its row showing the new
    /// name in the pending style. A held rename cancels the scan, as a held
    /// move to the Trash does, and runs once it has stopped; a listing under
    /// way has its scan canceled as it starts (`opened`). Refused while an
    /// import under way uses the folder, or has not yet said which it uses.
    pub(crate) fn request_rename(&mut self, path: String, name: String, cx: &mut Context<Self>) {
        if let Some(refusal) = self.folderops.rename_refusal(&path) {
            self.set_step_note(Some(refusal.to_owned()), cx);
            return;
        }
        let busy = self.resync.busy() || self.gate.in_flight();
        let mark = busy.then(|| self.folderops.pending.mark(path.clone(), name.clone()));
        match self.gate_request(
            rename::LABEL,
            HeldOp::Rename(Held { path, name, mark }),
            busy,
            cx,
        ) {
            Some(HeldOp::Rename(held)) => {
                self.run_rename(held, cx);
            }
            Some(_) => {}
            None => {
                log::info!("rename: held for the scan's end");
                // Held on another run in flight alone, there is no scan to
                // stop and no listing to clear a mark.
                if self.resync.busy() {
                    self.scan.cancel();
                    // Busy, so this only marks the re-listing at the scan's
                    // end, which rescans what the canceled scan left when the
                    // rename does not reopen the folder (an open drops it).
                    self.resync.changed();
                }
            }
        }
        cx.notify();
    }

    /// The gate's `request`, a held rename it replaces being dropped through
    /// `held_dropped` first, so its row shows its real name again and the
    /// status says it was canceled (unless a rename of the same folder
    /// replaced it).
    pub(crate) fn gate_request(
        &mut self,
        label: &'static str,
        op: HeldOp,
        busy: bool,
        cx: &mut Context<Self>,
    ) -> Option<HeldOp> {
        if let Some(old) = self.gate.discard() {
            if let Some(name) = Self::held_name(&old) {
                self.record_dropped(name, "a later request replaced it");
            }
            let by = match &op {
                HeldOp::Rename(held) => Some(held.path.as_str()),
                _ => None,
            };
            if let Some(note) = self.held_dropped(old, by) {
                self.set_step_note(Some(note.to_owned()), cx);
            }
        }
        self.gate.request(label, op, busy)
    }

    /// A held operation was dropped, by an open or a later request (`by`
    /// naming the folder a replacing rename is of): a rename's row shows
    /// its real name again, and the status note to show, if any.
    pub(crate) fn held_dropped(&mut self, op: HeldOp, by: Option<&str>) -> Option<&'static str> {
        let HeldOp::Rename(held) = op else {
            return None;
        };
        if let Some(mark) = &held.mark {
            self.folderops.pending.clear(mark);
        }
        rename::dropped_status(&held.path, by)
    }

    /// `task` (an open's listing), then `note` in the status, which the
    /// open's fresh listing would otherwise clear.
    pub(crate) fn note_after(
        &mut self,
        task: Task<()>,
        note: &'static str,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        cx.spawn(async move |this, cx| {
            task.await;
            this.update(cx, |this, cx| {
                this.set_step_note(Some(note.to_owned()), cx);
                cx.notify();
            })
            .ok();
        })
    }

    /// Run a rename on a background task, in flight so no listing or scan
    /// starts under it: the queued judgment stores, the sidecar writer and the
    /// folder label writes flushed, then the engine's folder rename, which releases the folder
    /// watcher and the tree watches around it. Until it settles, the folder
    /// and everything under it can be neither opened nor renamed. Judged
    /// again as in `request_rename`, since an import can have begun while it
    /// was held; false when it did not start.
    pub(crate) fn run_rename(&mut self, held: Held, cx: &mut Context<Self>) -> bool {
        let Held { path, name, mark } = held;
        if let Some(refusal) = self.folderops.rename_refusal(&path) {
            if let Some(mark) = &mark {
                self.folderops.pending.clear(mark);
            }
            self.set_step_note(Some(refusal.to_owned()), cx);
            self.record_failed(rename::LABEL, refusal.to_owned());
            cx.notify();
            return false;
        }
        self.folderops.renames.start(path.clone());
        if self.running_op.is_none() {
            self.running_op = Some(rename::LABEL);
        }
        self.gate.enter_in_flight();
        if self.dir.is_some() {
            self.resync.hold();
        }
        let (stores, writer, index, library, labels, runs) = (
            self.stores.clone(),
            self.writer.clone(),
            self.index.clone().ok(),
            self.library.clone(),
            self.labels.clone(),
            self.runs.clone(),
        );
        let (watch, trees) = (self.watch.clone(), self.tree_watch.clone());
        let started = Instant::now();
        cx.spawn(async move |this, cx| {
            let dir = path.clone();
            let ran = cx
                .background_spawn(async move {
                    stores.drain(sidecar::DRAIN_TIMEOUT);
                    if let Some(writer) = &writer {
                        writer.flush(sidecar::DRAIN_TIMEOUT);
                    }
                    drain_labels(labels.as_ref());
                    let old = canonicalize(&dir);
                    let moves = Moves {
                        watch: &watch,
                        trees: &trees,
                        index: index.as_deref(),
                        library: library.as_deref(),
                        runs: &runs,
                    };
                    renamer::rename_folder(&moves, &dir, &name).map(|renamed| {
                        let new = canonicalize(&renamed.path);
                        (renamed, (old, new))
                    })
                })
                .await;
            log::info!(
                "rename: {path} {} in {}ms",
                match &ran {
                    Ok((renamed, _)) => format!("renamed to {}", renamed.path),
                    Err(e) => format!("failed: {e}"),
                },
                started.elapsed().as_millis()
            );
            this.update(cx, |this, cx| this.rename_ran(path, mark, ran, cx))
                .ok();
        })
        .detach();
        cx.notify();
        true
    }

    /// The rename came back: the folder can be opened and renamed again,
    /// its pending name goes, and it ends in `folder_renamed`, or the
    /// refusal goes to the status and the row keeps its name.
    fn rename_ran(
        &mut self,
        path: String,
        mark: Option<Pending>,
        ran: Result<(Renamed, (String, String)), String>,
        cx: &mut Context<Self>,
    ) {
        self.gate.leave_in_flight();
        self.folderops.renames.settle(&path);
        if let Some(mark) = &mark {
            self.folderops.pending.clear(mark);
        }
        if self.running_op == Some(rename::LABEL) {
            self.running_op = None;
        }
        match ran {
            Ok((renamed, canonical)) => {
                self.record_finished(rename::LABEL, renamed_text(&renamed));
                self.folder_renamed(&path, &renamed.path, canonical, renamed.warning, cx);
            }
            Err(e) => {
                self.record_failed(rename::LABEL, e.clone());
                self.set_step_note(Some(e), cx);
                self.settle_folder_run(cx);
                self.request_prefetch(cx);
                cx.notify();
            }
        }
    }
}

/// The folder label writes given before a rename or a split land before it
/// moves the rows.
fn drain_labels(labels: Option<&labels::Queue>) {
    if let Some(labels) = labels
        && !labels.drain(sidecar::DRAIN_TIMEOUT)
    {
        log::warn!("the folder label writes did not drain before the move");
    }
}

/// What `get_status` reports of a folder rename that came back: the new
/// path, and the warning the status shows, if any.
fn renamed_text(renamed: &Renamed) -> String {
    match &renamed.warning {
        Some(warning) => format!("renamed to {}; {warning}", renamed.path),
        None => format!("renamed to {}", renamed.path),
    }
}

fn rows(texts: Vec<String>) -> Vec<Row> {
    texts.into_iter().map(Row::from).collect()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use gpui_kit::{Bounds, Pixels, ScrollDelta, ScrollEvent, point, px};

    use handpic_engine::datefolder::Moved;

    use super::*;
    use crate::uitest::{Ui, hold_a_clear_past_the_idle_point, stored_label};

    /// The surface's gap between the lines and the body (`modal.rs`'s
    /// `gap_2`, the component's `gap_y_2`).
    const GAP: Pixels = px(8.);

    struct Drawn {
        surface: Bounds<Pixels>,
        line: Bounds<Pixels>,
        list: Bounds<Pixels>,
        footer: Bounds<Pixels>,
    }

    #[test]
    fn canceling_a_folder_dialog_drains_a_held_clear() {
        let mut ui = Ui::open();
        let folder = ui.open_folder(&[("a.dng", 1), ("b.dng", 1)]);
        let dir = folder.to_string_lossy().into_owned();
        ui.update(|view, cx| {
            let target = Target {
                kind: Kind::Rewrite,
                dir,
            };
            assert!(view.folderops.sidecars.start(target));
            assert!(view.folderops.sidecars.previewed());
            view.show_folder_dialog(
                Dialog::new(Content::default(), "Rewrite", Style::Primary, true),
                cx,
            );
            assert!(view.folderops.dialog_open());
        });
        hold_a_clear_past_the_idle_point(&mut ui);
        let running = ui.update(|view, cx| {
            view.dismiss_folder_dialog(true, cx);
            view.clear.running()
        });
        assert!(running);
        ui.wait_until("the clear's end", |view| !view.clear.running());
    }

    /// A folder dialog with two lines, `rows` rows and a headed list of
    /// three, as Import's.
    fn open_dialog(ui: &mut Ui, rows: usize) {
        let content = Content {
            title: "Import".to_owned(),
            lines: vec![
                "Copy 3 files into 1 folder.".to_owned(),
                "Source: /photos".to_owned(),
            ],
            rows: (0..rows).map(|i| Row::from(format!("row {i}"))).collect(),
            lists: vec![(
                "Skipped".to_owned(),
                vec!["a".to_owned(), "b".to_owned(), "c".to_owned()],
            )],
            ..Content::default()
        };
        ui.update(|view, cx| {
            view.show_folder_dialog(Dialog::new(content, "Import", Style::Primary, true), cx);
        });
    }

    fn close_dialog(ui: &mut Ui) {
        ui.update(|view, cx| {
            view.folderops.dialog = None;
            view.follow_folder_dialog(cx);
        });
    }

    fn drawn(ui: &mut Ui) -> Drawn {
        let mut at = |selector| {
            ui.cx
                .debug_bounds(selector)
                .unwrap_or_else(|| panic!("{selector} is not drawn"))
        };
        Drawn {
            surface: at("dialog-0"),
            line: at("folder-dialog-line"),
            list: at("folder-dialog-list"),
            footer: at("folder-dialog-footer"),
        }
    }

    #[test]
    fn short_list_sits_under_the_lines_whole() {
        let mut ui = Ui::open();
        open_dialog(&mut ui, 10);
        let d = drawn(&mut ui);
        let room = ui.cx.update(|window, _| window.viewport_size().height);
        assert!(
            d.surface.size.height < room - px(100.),
            "the dialog fills the window: {:?} of {room:?}",
            d.surface
        );
        assert!(
            d.list.top() - d.line.bottom() <= GAP,
            "a band between the last line {:?} and the list {:?}",
            d.line,
            d.list
        );
        assert!(
            d.list.bottom() <= d.footer.top() - GAP,
            "the list {:?} runs under the footer {:?}",
            d.list,
            d.footer
        );
        close_dialog(&mut ui);
    }

    #[test]
    fn long_list_scrolls_from_under_the_lines_to_its_last_row() {
        let mut ui = Ui::open();
        open_dialog(&mut ui, 300);
        let d = drawn(&mut ui);
        assert!(
            d.list.top() - d.line.bottom() <= GAP,
            "a band between the last line {:?} and the list {:?}",
            d.line,
            d.list
        );
        assert!(
            d.list.bottom() > d.footer.top(),
            "the list fits: {:?}",
            d.list
        );
        let over = point(d.list.left() + px(20.), d.list.top() + px(20.));
        for _ in 0..20 {
            ui.cx.simulate_event(ScrollEvent {
                position: over,
                delta: ScrollDelta::Pixels(point(px(0.), px(-1000.))),
                ..ScrollEvent::default()
            });
            ui.cx.run_until_parked();
        }
        let d = drawn(&mut ui);
        assert!(
            d.list.bottom() <= d.footer.top() - GAP + px(1.),
            "scrolled to the end, the list {:?} still runs under the footer {:?}",
            d.list,
            d.footer
        );
        assert!(
            d.list.bottom() >= d.footer.top() - GAP - px(1.),
            "scrolled past the end: the list {:?}, the footer {:?}",
            d.list,
            d.footer
        );
        close_dialog(&mut ui);
    }

    /// The drawn row of `path`.
    fn row_of<'a>(view: &'a Handpic, path: &str) -> &'a tree::Row {
        view.tree_rows
            .iter()
            .find(|row| row.path == path)
            .unwrap_or_else(|| panic!("{path} is not drawn"))
    }

    /// The path of the drawn row named `name` under the temporary folder.
    fn drawn_path(ui: &Ui, name: &str) -> String {
        ui.read(|view| {
            view.tree_rows
                .iter()
                .find(|row| row.depth > 0 && row.name == name)
                .map(|row| row.path.clone())
                .unwrap_or_else(|| panic!("{name} is not drawn"))
        })
    }

    /// A folder `clicked` holding a folder `inner` in the temporary folder,
    /// which the tree takes as a root; with nothing open, `clicked`'s row
    /// drawn expanded and listed. Its path as the tree spells it.
    fn expanded_folder(ui: &mut Ui) -> String {
        fs::create_dir_all(ui.dir().join("clicked").join("inner")).unwrap();
        let root = ui.dir().to_string_lossy().into_owned();
        ui.wait_until("the roots", |view| view.roots_loaded);
        ui.update(|view, cx| {
            view.tree.add_roots([tree::Child {
                name: "root".into(),
                path: root.clone(),
                is_link: false,
            }]);
            view.tree_changed(cx);
            view.tree_toggle(root, cx);
        });
        ui.wait_until("the root's listing", |view| {
            view.tree_rows.iter().any(|row| row.name == "clicked")
        });
        let clicked = drawn_path(ui, "clicked");
        ui.update(|view, cx| view.tree_toggle(clicked.clone(), cx));
        ui.wait_until("the folder's listing", |view| {
            view.tree_rows.iter().any(|row| row.name == "inner")
        });
        ui.read(|view| {
            assert!(row_of(view, &clicked).expanded);
            assert_eq!(view.tree_open_row, None);
        });
        clicked
    }

    /// The held click's open has landed on `name`, its reveal done.
    fn wait_revealed(ui: &mut Ui, name: &str, path: &str) {
        ui.wait_until("the held click's open", |view| {
            view.dir.as_ref().is_some_and(|dir| dir.ends_with(name))
                && view.status_of().idle()
                && view.tree_cursor.as_deref() == Some(path)
                && view
                    .tree_open_row
                    .is_some_and(|at| view.tree_rows[at].path == path)
        });
    }

    #[test]
    fn a_held_collapse_click_drops_a_held_rename_and_keeps_the_row_collapsed() {
        let mut ui = Ui::open();
        let clicked = expanded_folder(&mut ui);
        let held = ui.update(|view, cx| {
            view.gate.enter_in_flight();
            view.request_rename(clicked.clone(), "renamed".into(), cx);
            view.gate.waiting()
        });
        assert_eq!(held, Some(rename::LABEL));
        ui.update(|view, cx| {
            view.tree_row_clicked(clicked.clone(), cx);
            assert!(!row_of(view, &clicked).expanded);
            assert_eq!(view.reveal_collapsed.as_deref(), Some(clicked.as_str()));
            assert!(view.deferred_open.is_some());
        });
        ui.update(|view, cx| {
            view.gate.leave_in_flight();
            view.settle_folder_run(cx);
        });
        wait_revealed(&mut ui, "clicked", &clicked);
        ui.read(|view| {
            assert!(!row_of(view, &clicked).expanded);
            assert_eq!(view.gate.waiting(), None);
        });
        assert!(Path::new(&clicked).is_dir());
        assert!(!ui.dir().join("renamed").exists());
    }

    #[test]
    fn a_click_on_a_folder_under_a_rename_in_flight_is_refused() {
        let mut ui = Ui::open();
        let clicked = expanded_folder(&mut ui);
        let inner = drawn_path(&ui, "inner");
        ui.update(|view, cx| {
            view.request_rename(clicked.clone(), "renamed".into(), cx);
            assert!(view.gate.in_flight());
            for path in [&clicked, &inner] {
                view.tree_note = None;
                view.tree_row_clicked(path.clone(), cx);
                assert_eq!(view.tree_note.as_deref(), Some(RENAMING));
                assert!(row_of(view, &clicked).expanded);
                assert_eq!(view.reveal_collapsed, None);
                assert_eq!(view.deferred_open, None);
            }
        });
        ui.wait_until("the rename's end", |view| !view.gate.in_flight());
        let note = ui.read(|view| view.step_note.clone());
        assert!(
            ui.dir().join("renamed").is_dir(),
            "no renamed folder, step note {note:?}"
        );
    }

    /// An import's copy under way from `/card`, its folders created; no run
    /// is behind it.
    fn importing_into(view: &mut Handpic, destination: &str) {
        let flow = &mut view.folderops.import;
        assert!(flow.start());
        assert!(flow.previewed(Some(1)));
        let (_, run) = flow.run().unwrap();
        assert!(flow.started(run));
        view.folderops.import_uses = Uses::Folders {
            source: vec!["/card".to_owned()],
            destinations: vec![destination.to_owned()],
        };
    }

    #[test]
    fn a_folder_the_running_import_does_not_use_is_renamed() {
        let mut ui = Ui::open();
        let clicked = expanded_folder(&mut ui);
        let other = ui.dir().join("other").to_string_lossy().into_owned();
        ui.update(|view, cx| {
            importing_into(view, &other);
            view.request_rename(clicked.clone(), "renamed".into(), cx);
            assert!(view.gate.in_flight());
        });
        ui.wait_until("the rename's end", |view| !view.gate.in_flight());
        assert!(ui.dir().join("renamed").is_dir());
        assert!(!Path::new(&clicked).exists());
        ui.read(|view| assert!(view.folderops.import_busy()));
    }

    #[test]
    fn a_folder_the_running_import_uses_is_not_renamed() {
        let mut ui = Ui::open();
        let clicked = expanded_folder(&mut ui);
        let inner = drawn_path(&ui, "inner");
        ui.update(|view, cx| {
            importing_into(view, &inner);
            for path in [&inner, &clicked] {
                view.step_note = None;
                view.request_rename(path.clone(), "renamed".into(), cx);
                assert!(!view.gate.in_flight());
                assert_eq!(view.step_note.as_deref(), Some(rename::RENAME_USED));
            }
        });
        assert!(Path::new(&inner).is_dir());
    }

    #[test]
    fn a_held_rename_of_a_folder_an_import_uses_by_then_is_refused() {
        let mut ui = Ui::open();
        let clicked = expanded_folder(&mut ui);
        ui.update(|view, cx| {
            view.gate.enter_in_flight();
            view.request_rename(clicked.clone(), "renamed".into(), cx);
            assert_eq!(view.gate.waiting(), Some(rename::LABEL));
            assert!(view.folderops.pending.current().is_some());
            importing_into(view, &clicked);
            view.gate.leave_in_flight();
            view.finished(cx);
            assert_eq!(view.gate.waiting(), None);
            assert!(!view.gate.in_flight());
            assert!(view.folderops.pending.current().is_none());
            assert_eq!(view.step_note.as_deref(), Some(rename::RENAME_USED));
        });
        assert!(Path::new(&clicked).is_dir());
    }

    #[test]
    fn a_run_records_the_folders_it_uses_until_it_ends() {
        let mut ui = Ui::open();
        let clicked = expanded_folder(&mut ui);
        let inner = drawn_path(&ui, "inner");
        let other = ui.dir().join("other").to_string_lossy().into_owned();
        ui.update(|view, cx| {
            // A run whose folders are created, then one with none created.
            for (source, folders, used) in [
                ("/card".to_owned(), vec![inner.clone()], &clicked),
                (clicked.clone(), Vec::new(), &clicked),
            ] {
                let flow = &mut view.folderops.import;
                assert!(flow.start());
                assert!(flow.previewed(Some(1)));
                let (_, run) = flow.run().unwrap();
                assert_eq!(view.folderops.import_uses(), Some(&Uses::Unknown));
                if let Some(opening) = view.import_started(run, vec![source], folders, cx) {
                    opening.detach();
                }
                assert_eq!(
                    view.folderops.rename_refusal(used),
                    Some(rename::RENAME_USED)
                );
                assert_eq!(view.folderops.rename_refusal(&other), None);
                view.import_ran(
                    run,
                    Imported {
                        copied: 0,
                        skipped: 0,
                        failed: Vec::new(),
                        canceled: true,
                        bytes: 0,
                        elapsed_ms: 0,
                        folders: Vec::new(),
                    },
                    cx,
                );
                assert_eq!(view.folderops.import_uses(), None);
            }
            assert!(view.folderops.import.start());
            assert_eq!(view.folderops.import_uses(), Some(&Uses::Unknown));
        });
    }

    #[test]
    fn a_label_chosen_just_before_a_rename_follows_the_folder() {
        let mut ui = Ui::open();
        let clicked = expanded_folder(&mut ui);
        let inner = drawn_path(&ui, "inner");
        // Another connection's write keeps the label's waiting at the store
        // when the rename starts.
        let library = ui.read(|view| view.library.clone().unwrap());
        let (held, holding) = std::sync::mpsc::channel();
        let holder = std::thread::spawn(move || {
            let _library = handpic_engine::index::lock(&library);
            held.send(()).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(200));
        });
        holding.recv().unwrap();
        ui.update(|view, cx| {
            view.set_folder_label(clicked.clone(), Some("Red"), cx)
                .detach();
            view.set_folder_label(inner.clone(), Some("Blue"), cx)
                .detach();
            view.request_rename(clicked.clone(), "renamed".into(), cx);
            assert!(view.gate.in_flight());
        });
        holder.join().unwrap();
        ui.wait_until("the rename's end", |view| !view.gate.in_flight());
        let renamed = drawn_path(&ui, "renamed");
        let label = |name: &'static str| {
            move |view: &Handpic| {
                view.tree_rows
                    .iter()
                    .find(|row| row.name == name)
                    .and_then(|row| row.label)
            }
        };
        ui.update(|view, cx| view.read_folder_labels(cx));
        ui.wait_until("the labels read back", |view| {
            label("renamed")(view) == Some("Red") && label("inner")(view) == Some("Blue")
        });
        ui.read(|view| {
            assert_eq!(stored_label(view, &renamed).as_deref(), Some("Red"));
            let moved = drawn_path(&ui, "inner");
            assert_eq!(stored_label(view, &moved).as_deref(), Some("Blue"));
            assert_eq!(stored_label(view, &clicked), None);
            assert_eq!(stored_label(view, &inner), None);
        });
    }

    #[test]
    fn a_label_is_refused_while_its_folder_is_being_moved() {
        let mut ui = Ui::open();
        let clicked = expanded_folder(&mut ui);
        let inner = drawn_path(&ui, "inner");
        ui.update(|view, cx| {
            view.request_rename(clicked.clone(), "renamed".into(), cx);
            for path in [&clicked, &inner] {
                view.tree_note = None;
                view.set_folder_label(path.clone(), Some("Red"), cx)
                    .detach();
                assert_eq!(view.tree_note.as_deref(), Some(RENAMING));
                assert_eq!(row_of(view, path).label, None);
            }
        });
        ui.wait_until("the rename's end", |view| !view.gate.in_flight());
        ui.read(|view| {
            let library = view.library.as_ref().unwrap();
            assert_eq!(handpic_engine::index::lock(library).labels(), Ok(vec![]));
        });

        let renamed = drawn_path(&ui, "renamed");
        ui.update(|view, cx| {
            assert!(view.folderops.date.start(renamed.clone()));
            assert!(!view.folderops.moving(&renamed));
            assert!(view.folderops.date.previewed());
            assert!(view.folderops.date.run().is_some());
            view.set_folder_label(renamed.clone(), Some("Red"), cx)
                .detach();
            assert_eq!(row_of(view, &renamed).label, None);
            view.folderops.date.end();
            assert!(!view.folderops.moving(&renamed));
        });
    }

    #[test]
    fn the_date_folders_of_a_split_show_the_label_they_inherit() {
        let mut ui = Ui::open();
        expanded_folder(&mut ui);
        let inner = drawn_path(&ui, "inner");
        let date = Path::new(&inner)
            .with_file_name("2026-11-27")
            .to_string_lossy()
            .into_owned();
        ui.update(|view, cx| {
            view.set_folder_label(inner.clone(), Some("Green"), cx)
                .detach();
            assert!(view.labels.as_ref().unwrap().drain(sidecar::DRAIN_TIMEOUT));
            // The engine's part of the split, which the test's run skips.
            handpic_engine::index::lock(view.library.as_ref().unwrap())
                .split_folder(&inner, std::slice::from_ref(&date), true)
                .unwrap();
        });
        split_inner_with_deferred(&mut ui, &inner, &inner);
        ui.wait_until("the date folder's labeled row", |view| {
            view.tree_rows
                .iter()
                .any(|row| row.path == date && row.label == Some("Green"))
        });
        ui.wait_until("the first date folder's open", |view| {
            view.status_of().idle()
        });
    }

    #[test]
    fn a_held_collapse_click_follows_a_date_folder_rename() {
        let mut ui = Ui::open();
        let clicked = expanded_folder(&mut ui);
        ui.update(|view, cx| {
            view.gate.enter_in_flight();
            view.tree_row_clicked(clicked.clone(), cx);
            assert!(!row_of(view, &clicked).expanded);
            assert!(view.deferred_open.is_some());
        });
        let renamed = Path::new(&clicked)
            .with_file_name("2026-11-27")
            .to_string_lossy()
            .into_owned();
        let old = canonicalize(&clicked);
        fs::rename(&clicked, &renamed).unwrap();
        let new = canonicalize(&renamed);
        ui.update(|view, cx| {
            view.gate.leave_in_flight();
            view.folder_renamed(&clicked, &renamed, (old, new), None, cx);
        });
        wait_revealed(&mut ui, "2026-11-27", &renamed);
        ui.read(|view| assert!(!row_of(view, &renamed).expanded));
    }

    /// `clicked`'s folder `inner` split into a date folder beside it and
    /// removed, while the open of the folder `deferred` waits for the run;
    /// the number of opens before the run's end.
    fn split_inner_with_deferred(ui: &mut Ui, inner: &str, deferred: &str) -> u64 {
        let opens = ui.update(|view, cx| {
            view.gate.enter_in_flight();
            view.tree_row_clicked(deferred.to_owned(), cx);
            assert!(view.deferred_open.is_some());
            view.opens()
        });
        let canonical = canonicalize(inner);
        let date = Path::new(inner)
            .with_file_name("2026-11-27")
            .to_string_lossy()
            .into_owned();
        fs::remove_dir(inner).unwrap();
        fs::create_dir(&date).unwrap();
        let split = Split {
            moved: vec![Moved {
                name: "2026-11-27".into(),
                path: date,
                count: 1,
            }],
            failed: Vec::new(),
            left: Vec::new(),
            removed: true,
            warning: None,
        };
        ui.update(|view, cx| {
            view.date_folder_ran(inner.to_owned(), Ok(DateRan::Split(split, canonical)), cx);
        });
        opens
    }

    #[test]
    fn a_held_click_on_a_folder_a_split_removed_opens_the_first_date_folder() {
        let mut ui = Ui::open();
        expanded_folder(&mut ui);
        let inner = drawn_path(&ui, "inner");
        let opens = split_inner_with_deferred(&mut ui, &inner, &inner);
        ui.wait_until("the first date folder's open", |view| {
            view.dir
                .as_ref()
                .is_some_and(|dir| dir.ends_with("2026-11-27"))
                && view.status_of().idle()
        });
        ui.read(|view| {
            assert_eq!(view.deferred_open, None);
            assert_eq!(view.opens(), opens + 1);
        });
    }

    #[test]
    fn a_kept_split_folder_shows_no_count_until_listed_again() {
        let mut ui = Ui::open();
        expanded_folder(&mut ui);
        let inner = drawn_path(&ui, "inner");
        fs::write(Path::new(&inner).join("a.dng"), b"x").unwrap();
        ui.update(|view, cx| view.tree_toggle(inner.clone(), cx));
        ui.wait_until("the inner folder's listing", |view| {
            row_of(view, &inner).raw_count.is_some()
        });
        let canonical = canonicalize(&inner);
        let date = Path::new(&inner)
            .with_file_name("2026-11-27")
            .to_string_lossy()
            .into_owned();
        fs::create_dir(&date).unwrap();
        let split = Split {
            moved: vec![Moved {
                name: "2026-11-27".into(),
                path: date,
                count: 1,
            }],
            failed: Vec::new(),
            left: vec!["a.dng".into()],
            removed: false,
            warning: None,
        };
        ui.update(|view, cx| {
            view.tree.set_cached_counts(Vec::new(), IGNORE_CASE);
            view.date_folder_ran(inner.clone(), Ok(DateRan::Split(split, canonical)), cx);
            let row = view.tree.rows().into_iter().find(|row| row.path == inner);
            assert_eq!(row.map(|row| row.raw_count), Some(None));
        });
    }

    #[test]
    fn a_held_click_on_another_folder_opens_it_after_a_split() {
        let mut ui = Ui::open();
        let clicked = expanded_folder(&mut ui);
        let inner = drawn_path(&ui, "inner");
        let opens = split_inner_with_deferred(&mut ui, &inner, &clicked);
        ui.wait_until("the held click's open", |view| {
            view.dir
                .as_ref()
                .is_some_and(|dir| dir.ends_with("clicked"))
                && view.status_of().idle()
        });
        ui.read(|view| {
            assert_eq!(view.deferred_open, None);
            assert_eq!(view.opens(), opens + 1);
        });
    }
}
