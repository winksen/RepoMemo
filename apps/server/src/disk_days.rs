//! When the disk will be full (V0.12.194): the free space of each of the last thirty days is kept in a file of the data folder, since it is
//! this machine's, and the line through them says when it reaches nothing.

use std::path::Path;

use chrono::NaiveDate;

const FILE: &str = "disk-days.json";
const DAYS: i64 = 30;
/// Fewer days than this say nothing of the next weeks.
const ENOUGH_DAYS: usize = 7;
pub(crate) const WARN_DAYS: i64 = 14;

type Days = std::collections::BTreeMap<NaiveDate, u64>;

fn read(data_dir: &Path) -> Days {
    let text = std::fs::read(data_dir.join(FILE)).unwrap_or_default();
    serde_json::from_slice(&text).unwrap_or_default()
}

/// Keeps the free space of today; the last look of a day is the one that stays.
pub(crate) fn note(data_dir: &Path, today: NaiveDate, free: u64) -> anyhow::Result<()> {
    let mut days = read(data_dir);
    days.insert(today, free);
    days.retain(|day, _| (today - *day).num_days() < DAYS);
    let part = data_dir.join(format!("{FILE}.part"));
    std::fs::write(&part, serde_json::to_vec(&days)?)?;
    std::fs::rename(part, data_dir.join(FILE))?;
    Ok(())
}

/// In how many days the disk is full at the pace of the last thirty, when it is getting fuller.
pub(crate) fn full_in_days(data_dir: &Path) -> Option<i64> {
    forecast(&read(data_dir))
}

fn forecast(days: &Days) -> Option<i64> {
    let (last, free) = days.last_key_value()?;
    if days.len() < ENOUGH_DAYS {
        return None;
    }
    // The slope of the straight line nearest to the days (least squares), in bytes a day.
    let points: Vec<(f64, f64)> = days
        .iter()
        .map(|(day, free)| ((*day - *last).num_days() as f64, *free as f64))
        .collect();
    let count = points.len() as f64;
    let (x, y) = points
        .iter()
        .fold((0.0, 0.0), |(x, y), point| (x + point.0 / count, y + point.1 / count));
    let (above, below) = points.iter().fold((0.0, 0.0), |(above, below), point| {
        (above + (point.0 - x) * (point.1 - y), below + (point.0 - x).powi(2))
    });
    let a_day = above / below;
    // Under a megabyte a day is noise.
    (a_day < -1e6).then(|| (*free as f64 / -a_day) as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn days(free: impl Fn(u64) -> u64, count: u64) -> Days {
        let first = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        (0..count)
            .map(|day| (first + chrono::Days::new(day), free(day)))
            .collect()
    }

    #[test]
    fn steady_growth_is_told_ahead_and_a_quiet_or_new_server_is_not() {
        let gigabyte = 1_000_000_000;
        assert_eq!(forecast(&days(|day| (43 - day) * gigabyte, 30)), Some(14));
        assert_eq!(forecast(&days(|_| 50 * gigabyte, 30)), None);
        assert_eq!(forecast(&days(|day| (20 + day) * gigabyte, 30)), None);
        assert_eq!(forecast(&days(|day| (43 - day) * gigabyte, 6)), None);
        assert_eq!(forecast(&Days::new()), None);
    }

    #[test]
    fn thirty_days_are_kept() {
        let folder = crate::tests::temp_data_dir("disk-days");
        std::fs::create_dir_all(&folder).unwrap();
        for (day, free) in days(|day| day, 40) {
            note(&folder, day, free).unwrap();
        }
        let kept = read(&folder);
        assert_eq!((kept.len(), kept.values().next()), (30, Some(&10)));
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
