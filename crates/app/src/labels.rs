//! The folder labels' way to the library store and back: one thread running
//! the writes and the reads in the order they were given, so two quick
//! choices on one folder cannot land reversed and a read given after a write
//! answers with it in. A folder rename, a date split and the quit `drain` it
//! first.

use std::{
    sync::{Arc, Mutex, mpsc},
    thread,
    time::Duration,
};

use futures::channel::oneshot;
use handpic_engine::{index, library::Library};

type Rows = Vec<(String, String)>;

enum Job {
    Set {
        folder: String,
        color: Option<&'static str>,
        reply: oneshot::Sender<Result<(), String>>,
    },
    Read(oneshot::Sender<Result<Rows, String>>),
    Barrier(mpsc::Sender<()>),
}

#[derive(Clone)]
pub struct Queue {
    jobs: mpsc::Sender<Job>,
}

impl Queue {
    /// The thread over `library`, which ends once every clone is dropped.
    pub fn new(library: Arc<Mutex<Library>>) -> Self {
        let (jobs, queued) = mpsc::channel::<Job>();
        thread::Builder::new()
            .name("folder-labels".into())
            .spawn(move || {
                for job in queued {
                    match job {
                        Job::Set {
                            folder,
                            color,
                            reply,
                        } => {
                            let written = index::lock(&library).set_label(&folder, color);
                            reply.send(written).ok();
                        }
                        Job::Read(reply) => {
                            let rows = index::lock(&library).labels();
                            reply.send(rows).ok();
                        }
                        Job::Barrier(done) => {
                            done.send(()).ok();
                        }
                    }
                }
            })
            .expect("spawn the folder label thread");
        Self { jobs }
    }

    /// Queues a write of `folder`'s label, a clear with `None`; the future
    /// gives its outcome.
    pub fn set(
        &self,
        folder: String,
        color: Option<&'static str>,
    ) -> impl Future<Output = Result<(), String>> + use<> {
        let (reply, outcome) = oneshot::channel();
        self.jobs
            .send(Job::Set {
                folder,
                color,
                reply,
            })
            .ok();
        answered(outcome)
    }

    /// Queues a read of every stored label.
    pub fn read(&self) -> impl Future<Output = Result<Rows, String>> + use<> {
        let (reply, outcome) = oneshot::channel();
        self.jobs.send(Job::Read(reply)).ok();
        answered(outcome)
    }

    /// Waits until everything queued so far has run, at most `timeout`.
    /// `false` when the wait timed out or the thread is gone.
    pub fn drain(&self, timeout: Duration) -> bool {
        let (done, reached) = mpsc::channel();
        if self.jobs.send(Job::Barrier(done)).is_err() {
            return false;
        }
        reached.recv_timeout(timeout).is_ok()
    }
}

async fn answered<T>(outcome: oneshot::Receiver<Result<T, String>>) -> Result<T, String> {
    outcome
        .await
        .unwrap_or_else(|_| Err("the folder label thread is not running".into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::executor::block_on;

    /// Bounds a loaded runner, not a timing claim.
    const DRAIN_MAX: Duration = Duration::from_secs(30);

    #[test]
    fn writes_land_in_the_order_given_and_a_read_answers_after_them() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(&dir.path().join("library.sqlite"), false).unwrap();
        let library = Arc::new(Mutex::new(library));
        let queue = Queue::new(library.clone());
        // Held, so everything below is queued before any of it runs.
        let held = index::lock(&library);
        let first = queue.set("/p".into(), Some("Red"));
        let refused = queue.set("/p".into(), Some("Teal"));
        let last = queue.set("/p".into(), Some("Blue"));
        let read = queue.read();
        let clear = queue.set("/p".into(), None);
        drop(held);
        assert_eq!(block_on(first), Ok(()));
        assert_eq!(block_on(refused), Err("not a color label: Teal".into()));
        assert_eq!(block_on(last), Ok(()));
        assert_eq!(
            block_on(read),
            Ok(vec![("/p".to_owned(), "Blue".to_owned())])
        );
        assert_eq!(block_on(clear), Ok(()));
        let _unread = queue.set("/q".into(), Some("Pink"));
        assert!(queue.drain(DRAIN_MAX));
        assert_eq!(
            index::lock(&library).labels(),
            Ok(vec![("/q".to_owned(), "Pink".to_owned())])
        );
    }
}
