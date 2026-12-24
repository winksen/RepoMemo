//! Taking turns (V0.12.141): work that runs one at a time goes to the workspace that waited longest since its last turn, so many
//! repositories of one workspace do not hold up the single one of another.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use tokio::sync::oneshot;

#[derive(Default)]
struct State {
    busy: bool,
    waiting: VecDeque<(String, oneshot::Sender<Turn>)>,
    /// When each workspace last had a turn, as a count.
    last: HashMap<String, u64>,
    count: u64,
}

#[derive(Clone, Default)]
pub(crate) struct Turns(Arc<Mutex<State>>);

/// The right to work, until it is dropped.
pub(crate) struct Turn(Turns);

impl Drop for Turn {
    fn drop(&mut self) {
        self.0.hand_on();
    }
}

impl Turns {
    /// Waits until it is this workspace's turn.
    pub(crate) async fn take(&self, workspace_id: &str) -> Turn {
        let (sender, receiver) = oneshot::channel();
        let start = {
            let mut state = self.lock();
            state.waiting.push_back((workspace_id.to_owned(), sender));
            !std::mem::replace(&mut state.busy, true)
        };
        if start {
            self.hand_on();
        }
        receiver.await.expect("a turn is always handed on")
    }

    fn hand_on(&self) {
        let mut state = self.lock();
        // The first of those whose workspace had its turn the longest ago, or never.
        let next = state
            .waiting
            .iter()
            .enumerate()
            .min_by_key(|(place, (workspace, _))| (state.last.get(workspace).copied().unwrap_or(0), *place))
            .map(|(place, _)| place);
        let Some((workspace_id, sender)) = next.and_then(|place| state.waiting.remove(place)) else {
            state.busy = false;
            // Nobody waits, so whoever comes next starts level.
            state.last.clear();
            return;
        };
        state.count += 1;
        let count = state.count;
        state.last.insert(workspace_id, count);
        drop(state);
        // Whoever stopped waiting gives the turn back at once, and dropping it hands it on.
        let _ = sender.send(Turn(self.clone()));
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_workspace_with_one_waits_for_one_turn_of_a_workspace_with_many() {
        let turns = Turns::default();
        let done = Arc::new(Mutex::new(Vec::new()));
        let first = turns.take("a").await;
        let mut tasks = Vec::new();
        for (workspace, name) in [("a", "a2"), ("a", "a3"), ("gone", "gone"), ("b", "b1"), ("c", "c1")] {
            let (turns, done) = (turns.clone(), done.clone());
            tasks.push(tokio::spawn(async move {
                let _turn = turns.take(workspace).await;
                done.lock().unwrap().push(name);
            }));
            tokio::task::yield_now().await;
        }
        tasks.remove(2).abort();
        tokio::task::yield_now().await;
        drop(first);
        for task in tasks {
            task.await.unwrap();
        }
        assert_eq!(*done.lock().unwrap(), ["b1", "c1", "a2", "a3"]);
        // Free again for whoever comes next.
        drop(turns.take("a").await);
    }
}
