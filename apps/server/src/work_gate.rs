//! Pausing background work (V0.12.142): each kind waits here before a piece of work begins, and what has begun is counted, so an
//! administrator can pause everything and see when nothing runs any more.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use crate::config::RuntimeSettings;
use crate::system::SettingsCell;

/// How often paused work looks whether it may go on.
const LOOK_AGAIN: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Copy)]
pub(crate) enum Work {
    Indexing,
    Embedding,
    Sync,
}

impl Work {
    const ALL: [Work; 3] = [Work::Indexing, Work::Embedding, Work::Sync];

    fn name(self) -> &'static str {
        match self {
            Work::Indexing => "indexing",
            Work::Embedding => "search vectors",
            Work::Sync => "syncs",
        }
    }

    fn paused(self, settings: &RuntimeSettings) -> bool {
        settings.read_only.is_some()
            || match self {
                Work::Indexing => settings.pause_indexing,
                Work::Embedding => settings.pause_embeddings,
                Work::Sync => settings.pause_syncs,
            }
    }
}

#[derive(Clone)]
pub(crate) struct WorkGate {
    runtime: Arc<SettingsCell>,
    running: Arc<AtomicUsize>,
    /// The server is about to stop: nothing begins any more.
    closed: Arc<AtomicBool>,
}

/// One piece of work that runs, until it is dropped.
pub(crate) struct Working(Arc<AtomicUsize>);

impl Drop for Working {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl WorkGate {
    pub(crate) fn new(runtime: Arc<SettingsCell>) -> Self {
        Self {
            runtime,
            running: Arc::default(),
            closed: Arc::default(),
        }
    }

    /// Lets nothing begin any more (V0.12.196).
    pub(crate) fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
    }

    /// Waits until what runs has ended, but not past `wait`; gives how much still runs.
    pub(crate) async fn finished(&self, wait: Duration) -> usize {
        let look = async {
            while self.running() > 0 {
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        };
        let _ = tokio::time::timeout(wait, look).await;
        self.running()
    }

    /// Waits while this kind of work is paused.
    pub(crate) async fn enter(&self, work: Work) -> Working {
        loop {
            // Counted before looking, so work never starts after a pause that already showed nothing running.
            self.running.fetch_add(1, Ordering::SeqCst);
            let working = Working(self.running.clone());
            if !self.closed.load(Ordering::SeqCst) && !work.paused(&self.runtime.current()) {
                return working;
            }
            drop(working);
            tokio::time::sleep(LOOK_AGAIN).await;
        }
    }

    /// The kinds of work that are paused.
    pub(crate) fn paused(&self) -> Vec<&'static str> {
        let settings = self.runtime.current();
        Work::ALL
            .into_iter()
            .filter(|work| work.paused(&settings))
            .map(Work::name)
            .collect()
    }

    /// How many pieces of work run now.
    pub(crate) fn running(&self) -> usize {
        self.running.load(Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_stop_waits_for_what_runs_and_lets_nothing_begin() {
        let config = crate::ServerConfig::for_test(std::env::temp_dir());
        let settings = SettingsCell::new(RuntimeSettings::from_config(&config), std::env::temp_dir());
        let gate = WorkGate::new(Arc::new(settings));
        let working = gate.enter(Work::Indexing).await;
        gate.close();
        assert_eq!(gate.finished(Duration::from_millis(150)).await, 1);
        let late = tokio::time::timeout(Duration::from_millis(50), gate.enter(Work::Sync)).await;
        assert!(late.is_err());
        drop(working);
        assert_eq!(gate.finished(Duration::from_secs(5)).await, 0);
    }
}
