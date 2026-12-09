//! One limit on the document readers of the whole server (V0.11.124, audit SA-9).
//!
//! Every reading, in a child process or on a thread, takes a permit first, so fifty people previewing heavy documents
//! at once start at most the limit's number of readers and the rest wait their turn. The permit is held by a blocking
//! thread, so this is a counter with a condition variable, not an async semaphore.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// The readers that may run at once, unless the operator says otherwise: the number of processors, and at least two.
pub fn default_reader_limit() -> usize {
    std::thread::available_parallelism()
        .map_or(2, |count| count.get())
        .max(2)
}

pub(crate) struct Gate {
    state: Mutex<(usize, usize)>,
    changed: Condvar,
}

/// A place among the running readers, given back when dropped.
pub(crate) struct Permit<'a>(&'a Gate);

impl Gate {
    pub(crate) const fn new(limit: usize) -> Self {
        Self {
            state: Mutex::new((limit, 0)),
            changed: Condvar::new(),
        }
    }

    pub(crate) fn set_limit(&self, limit: usize) {
        if let Ok(mut state) = self.state.lock() {
            state.0 = limit.max(1);
        }
        self.changed.notify_all();
    }

    /// Waits for a place, at most `wait` (for ever when `None`), and gives up when `cancel` is set.
    pub(crate) fn acquire(&self, wait: Option<Duration>, cancel: Option<&AtomicBool>) -> Option<Permit<'_>> {
        let started = Instant::now();
        let mut state = self.state.lock().ok()?;
        loop {
            if state.1 < state.0 {
                state.1 += 1;
                return Some(Permit(self));
            }
            if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
                return None;
            }
            let slice = match wait {
                Some(total) => {
                    let left = total.checked_sub(started.elapsed())?;
                    left.min(Duration::from_millis(100))
                }
                None => Duration::from_millis(100),
            };
            state = self.changed.wait_timeout(state, slice).ok()?.0;
        }
    }

    #[cfg(test)]
    fn running(&self) -> usize {
        self.state.lock().map_or(0, |state| state.1)
    }
}

impl Drop for Permit<'_> {
    fn drop(&mut self) {
        if let Ok(mut state) = self.0.state.lock() {
            state.1 = state.1.saturating_sub(1);
        }
        self.0.changed.notify_one();
    }
}

pub(crate) static GATE: Gate = Gate::new(usize::MAX);

/// Sets how many readers may run at once on the whole server; at least one.
pub fn set_reader_limit(limit: usize) {
    GATE.set_limit(limit);
}

thread_local! {
    static CANCEL: RefCell<Option<Arc<AtomicBool>>> = const { RefCell::new(None) };
}

/// Runs `work` so that the readings it starts end, their child process killed, once `cancel` is set: the request that
/// wanted them went away.
pub fn with_reader_cancel<T>(cancel: Arc<AtomicBool>, work: impl FnOnce() -> T) -> T {
    let before = CANCEL.with(|slot| slot.replace(Some(cancel)));
    let result = work();
    CANCEL.with(|slot| *slot.borrow_mut() = before);
    result
}

/// The cancellation flag of the reading this thread runs, if any.
pub(crate) fn current_cancel() -> Option<Arc<AtomicBool>> {
    CANCEL.with(|slot| slot.borrow().clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn at_most_the_limit_run_at_once_and_the_rest_wait() {
        static GATE: Gate = Gate::new(3);
        let inside = Arc::new(AtomicUsize::new(0));
        let most = Arc::new(AtomicUsize::new(0));
        let threads: Vec<_> = (0..4)
            .map(|_| {
                let (inside, most) = (inside.clone(), most.clone());
                std::thread::spawn(move || {
                    let permit = GATE.acquire(Some(Duration::from_secs(10)), None).unwrap();
                    let now = inside.fetch_add(1, Ordering::SeqCst) + 1;
                    most.fetch_max(now, Ordering::SeqCst);
                    std::thread::sleep(Duration::from_millis(150));
                    inside.fetch_sub(1, Ordering::SeqCst);
                    drop(permit);
                })
            })
            .collect();
        for thread in threads {
            thread.join().unwrap();
        }
        assert_eq!(most.load(Ordering::SeqCst), 3, "four callers, three places");
        assert_eq!(GATE.running(), 0, "every place was given back");
    }

    #[test]
    fn a_wait_ends_when_it_runs_out_or_is_cancelled() {
        let gate = Gate::new(1);
        let held = gate.acquire(None, None).unwrap();
        assert!(gate.acquire(Some(Duration::from_millis(150)), None).is_none());
        let cancel = AtomicBool::new(true);
        assert!(gate.acquire(None, Some(&cancel)).is_none());
        drop(held);
        assert!(gate.acquire(None, None).is_some());
    }
}
