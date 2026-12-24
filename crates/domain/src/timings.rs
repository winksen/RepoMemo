//! How long things take (V0.12.190): a histogram for each kind of work and label, kept since the program started and read by the metrics.
//! It is here because the database, the AI providers and the server all write it.

use std::{
    collections::BTreeMap,
    sync::{Mutex, PoisonError},
    time::Duration,
};

/// The upper bounds of the buckets, in seconds. Over the last one only the count and the sum say it.
pub const BOUNDS: [f64; 12] = [0.005, 0.01, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0, 60.0, 600.0];

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Histogram {
    /// How many took at most the bound of the same place, and more than the one before it.
    pub buckets: [u64; BOUNDS.len()],
    pub count: u64,
    pub seconds: f64,
}

static ALL: Mutex<BTreeMap<&'static str, BTreeMap<String, Histogram>>> = Mutex::new(BTreeMap::new());

/// Told of each time as well, in the task that did the work.
type Told = fn(&'static str, &str, Duration);
static TOLD: std::sync::OnceLock<Told> = std::sync::OnceLock::new();

/// Tells `told` of every time from now on; only the first caller is.
pub fn on_observe(told: Told) {
    let _ = TOLD.set(told);
}

/// Notes that one piece of `work` took `took`. `label` is one of a few names of ours (a route, a kind of job), never from a person.
pub fn observe(work: &'static str, label: &str, took: Duration) {
    if let Some(told) = TOLD.get() {
        told(work, label, took);
    }
    let seconds = took.as_secs_f64();
    let mut all = ALL.lock().unwrap_or_else(PoisonError::into_inner);
    let labels = all.entry(work).or_default();
    if !labels.contains_key(label) {
        labels.insert(label.to_owned(), Histogram::default());
    }
    if let Some(histogram) = labels.get_mut(label) {
        if let Some(bucket) = BOUNDS.iter().position(|bound| seconds <= *bound) {
            histogram.buckets[bucket] += 1;
        }
        histogram.count += 1;
        histogram.seconds += seconds;
    }
}

/// The histograms of one kind of work by their label.
pub fn read(work: &str) -> Vec<(String, Histogram)> {
    let all = ALL.lock().unwrap_or_else(PoisonError::into_inner);
    all.get(work)
        .map(|labels| {
            labels
                .iter()
                .map(|(label, histogram)| (label.clone(), histogram.clone()))
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_time_is_in_one_bucket_and_a_very_long_one_in_none() {
        for milliseconds in [1, 5, 40, 3_600_000] {
            observe("test", "one", Duration::from_millis(milliseconds));
        }
        observe("test", "two", Duration::ZERO);
        let read = read("test");
        assert_eq!(read.len(), 2);
        let (label, one) = &read[0];
        assert_eq!(
            (label.as_str(), one.count, one.buckets[0], one.buckets[2]),
            ("one", 4, 2, 1)
        );
        assert_eq!(one.buckets.iter().sum::<u64>(), 3);
        assert!((one.seconds - 3600.046).abs() < 0.001);
    }
}
