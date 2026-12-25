//! What an administrator should see to on this server, a sentence each (V0.12.193): on System › Overview, and in the answer of
//! `/health/ready` when an administrator asks. Everybody else is only told whether the server can work.

use crate::*;

/// Under this a disk is full: a database can end anywhere in a write.
const FULL_BELOW_BYTES: u64 = 16 * 1024 * 1024;

fn disk(free: u64, floor: u64) -> Option<String> {
    if free < FULL_BELOW_BYTES {
        return Some(
            "The disk of the data folder is full, so nothing can be saved. Free some room or mount a larger volume."
                .to_owned(),
        );
    }
    (free < floor).then(|| {
        let free = quotas::format_bytes(free);
        format!("The disk of the data folder has {free} left, so uploads are refused (REPOMEMO_DISK_FLOOR_MB).")
    })
}

/// The problems of now, worst first.
pub(crate) fn problems(state: &AppState) -> Vec<String> {
    let mut problems = Vec::new();
    if let Some(free) = quotas::free_disk_bytes(state.storage.data_dir()) {
        problems.extend(disk(free, state.settings().disk_floor_mb * 1024 * 1024));
    }
    if let Some(days) = disk_days::full_in_days(state.storage.data_dir()).filter(|days| *days <= disk_days::WARN_DAYS) {
        problems.push(format!(
            "At the pace of the last thirty days the disk of the data folder is full in {days} days."
        ));
    }
    problems.extend(clock::problems());
    problems.extend(crate::model_watch::problems());
    for work in scheduled::list(state).into_iter().filter(|work| work.needs_a_look) {
        problems.push(format!(
            "Scheduled work needs a look: {}. Last: {}.",
            work.name, work.result
        ));
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_disk_and_one_under_the_floor_read_differently() {
        assert!(disk(1, 0).unwrap().contains("is full"));
        assert!(disk(100 << 20, 512 << 20).unwrap().contains("uploads are refused"));
        assert_eq!(disk(600 << 20, 512 << 20), None);
    }
}
