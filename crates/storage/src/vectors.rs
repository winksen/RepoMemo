//! An in-memory copy of a workspace's passage vectors, so a meaning search is
//! one pass over a matrix instead of a database scan that decodes every
//! vector for every query (roadmap P1).
//!
//! The copy is always checked against the database before it is used: the
//! number of vectors must match. Writes of the embedding queue update it in
//! place, so it stays current while a workspace is being embedded. A workspace
//! whose vectors would not fit the memory budget is searched by scanning the
//! database, as before.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};

use super::*;

/// Rows read from the database per page while an index is built.
const BUILD_PAGE: i64 = 2_000;

/// The vectors of one workspace for one embedding model, each scaled to
/// length one so a dot product is the cosine similarity.
pub(crate) struct WorkspaceVectors {
    model: String,
    dims: usize,
    ids: Vec<String>,
    data: Rows,
    positions: HashMap<String, usize>,
}

impl WorkspaceVectors {
    fn new(model: &str, dims: usize, half: bool) -> Self {
        Self {
            model: model.to_owned(),
            dims,
            ids: Vec::new(),
            data: if half {
                Rows::Half(Vec::new())
            } else {
                Rows::Full(Vec::new())
            },
            positions: HashMap::new(),
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.ids.len()
    }

    fn bytes(&self) -> usize {
        let values = match &self.data {
            Rows::Full(data) => data.len() * std::mem::size_of::<f32>(),
            Rows::Half(data) => data.len() * std::mem::size_of::<u16>(),
        };
        values + self.ids.len() * 64
    }

    /// Adds or replaces the vector of a passage. Vectors of another size or
    /// with no direction are ignored.
    fn put(&mut self, chunk_id: &str, vector: &[f32]) {
        if vector.len() != self.dims {
            return;
        }
        let Some(unit) = normalised(vector) else {
            return;
        };
        let position = match self.positions.get(chunk_id) {
            Some(&position) => position,
            None => {
                self.positions.insert(chunk_id.to_owned(), self.ids.len());
                self.ids.push(chunk_id.to_owned());
                self.ids.len() - 1
            }
        };
        let range = position * self.dims..(position + 1) * self.dims;
        match &mut self.data {
            Rows::Full(data) if range.end > data.len() => data.extend_from_slice(&unit),
            Rows::Full(data) => data[range].copy_from_slice(&unit),
            Rows::Half(data) if range.end > data.len() => data.extend(unit.iter().map(|&value| to_half(value))),
            Rows::Half(data) => {
                for (slot, &value) in data[range].iter_mut().zip(&unit) {
                    *slot = to_half(value);
                }
            }
        }
    }

    /// The `count` passages closest to `query` (a vector of length one),
    /// nearest first, with their similarity.
    pub(crate) fn nearest(&self, query: &[f32], count: usize) -> Vec<(String, f32)> {
        if query.len() != self.dims || self.ids.is_empty() || count == 0 {
            return Vec::new();
        }
        let mut scored = match &self.data {
            Rows::Full(data) => data
                .chunks_exact(self.dims)
                .map(|row| row.iter().zip(query).map(|(a, b)| a * b).sum::<f32>())
                .enumerate()
                .collect::<Vec<_>>(),
            Rows::Half(data) => data
                .chunks_exact(self.dims)
                .map(|row| row.iter().zip(query).map(|(&a, b)| from_half(a) * b).sum::<f32>())
                .enumerate()
                .collect::<Vec<_>>(),
        };
        let count = count.min(scored.len());
        if count < scored.len() {
            scored.select_nth_unstable_by(count - 1, |left, right| right.1.total_cmp(&left.1));
            scored.truncate(count);
        }
        scored.sort_by(|left, right| right.1.total_cmp(&left.1));
        scored
            .into_iter()
            .map(|(position, score)| (self.ids[position].clone(), score))
            .collect()
    }
}

/// The values of every passage, one row after the other: as they are, or in half precision (V0.11.52), which takes
/// half the memory and is widened to `f32` to compare.
enum Rows {
    Full(Vec<f32>),
    Half(Vec<u16>),
}

/// IEEE half precision, rounded to the nearest.
fn to_half(value: f32) -> u16 {
    let bits = value.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exponent = ((bits >> 23) & 0xff) as i32 - 127 + 15;
    let mantissa = bits & 0x007f_ffff;
    if exponent >= 31 {
        return sign | 0x7c00;
    }
    if exponent <= 0 {
        if exponent < -10 {
            return sign;
        }
        let shift = (14 - exponent) as u32;
        return sign | (((mantissa | 0x0080_0000) + (1 << (shift - 1))) >> shift) as u16;
    }
    // A carry out of the mantissa goes into the exponent, which is what rounding up means.
    sign | (((exponent as u32) << 10) + ((mantissa + 0x1000) >> 13)) as u16
}

fn from_half(half: u16) -> f32 {
    let sign = (u32::from(half) & 0x8000) << 16;
    let exponent = (u32::from(half) >> 10) & 0x1f;
    let mantissa = u32::from(half) & 0x03ff;
    match exponent {
        // Zero and the smallest values: the mantissa counts steps of 2^-24.
        0 => f32::from_bits(sign | (mantissa as f32 / 16_777_216.0).to_bits()),
        31 => f32::from_bits(sign | 0x7f80_0000 | (mantissa << 13)),
        _ => f32::from_bits(sign | ((exponent + 112) << 23) | (mantissa << 13)),
    }
}

/// The vector with length one, or `None` for one with no direction.
pub(crate) fn normalised(vector: &[f32]) -> Option<Vec<f32>> {
    let norm = vector.iter().map(|value| value * value).sum::<f32>().sqrt();
    if !norm.is_finite() || norm <= 0.0 {
        return None;
    }
    Some(vector.iter().map(|value| value / norm).collect())
}

/// Which files had their passages or vectors written, in order of a counter
/// that only goes up. Derived results that are expensive to make (the
/// knowledge map and Workspace Health read every vector) keep the number they
/// were made at per file and redo only the files written since (roadmap P11).
///
/// It lives in memory, like what it is compared with: after a restart both
/// start empty together.
#[derive(Default)]
pub(crate) struct VectorChanges {
    counter: std::sync::atomic::AtomicU64,
    workspaces: Mutex<HashMap<String, WorkspaceChanges>>,
}

#[derive(Default)]
struct WorkspaceChanges {
    /// Everything was written at once (vectors cleared, say).
    everything: u64,
    files: HashMap<String, u64>,
}

/// A copy of one workspace's journal, to ask "when was this file last written".
#[derive(Debug, Clone, Default)]
pub struct VectorStamps {
    everything: u64,
    files: HashMap<String, u64>,
}

impl VectorStamps {
    /// The counter value of the file's last write; changes whenever the file's passages or vectors do.
    pub fn of(&self, artifact_id: &str) -> u64 {
        self.files.get(artifact_id).copied().unwrap_or(0).max(self.everything)
    }
}

impl VectorChanges {
    pub(crate) fn touch<'a>(&self, workspace_id: &str, artifact_ids: impl IntoIterator<Item = &'a str>) {
        let value = self.counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
        if let Ok(mut workspaces) = self.workspaces.lock() {
            let changes = workspaces.entry(workspace_id.to_owned()).or_default();
            for artifact_id in artifact_ids {
                changes.files.insert(artifact_id.to_owned(), value);
            }
        }
    }

    pub(crate) fn touch_everything(&self, workspace_id: &str) {
        let value = self.counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
        if let Ok(mut workspaces) = self.workspaces.lock() {
            workspaces.entry(workspace_id.to_owned()).or_default().everything = value;
        }
    }

    fn stamps(&self, workspace_id: &str) -> VectorStamps {
        self.workspaces
            .lock()
            .ok()
            .and_then(|workspaces| {
                workspaces.get(workspace_id).map(|changes| VectorStamps {
                    everything: changes.everything,
                    files: changes.files.clone(),
                })
            })
            .unwrap_or_default()
    }
}

/// What the engine keeps: one index per workspace, within one memory budget.
pub(crate) struct VectorCache {
    budget_bytes: usize,
    half: bool,
    workspaces: Mutex<HashMap<String, Arc<RwLock<WorkspaceVectors>>>>,
    /// One build at a time, so a burst of searches does not build it many times.
    build: tokio::sync::Mutex<()>,
}

impl VectorCache {
    pub(crate) fn new(budget_mb: u32, half: bool) -> Self {
        Self {
            budget_bytes: budget_mb as usize * 1024 * 1024,
            half,
            workspaces: Mutex::new(HashMap::new()),
            build: tokio::sync::Mutex::new(()),
        }
    }

    fn get(&self, workspace_id: &str) -> Option<Arc<RwLock<WorkspaceVectors>>> {
        self.workspaces.lock().ok()?.get(workspace_id).cloned()
    }

    /// Memory held by the indexes, and how many workspaces have one.
    pub(crate) fn usage(&self) -> (usize, usize) {
        let Ok(workspaces) = self.workspaces.lock() else {
            return (0, 0);
        };
        let bytes = workspaces
            .values()
            .map(|index| index.read().map(|index| index.bytes()).unwrap_or(0))
            .sum();
        (bytes, workspaces.len())
    }

    /// Brings freshly written vectors into an index that exists already.
    pub(crate) fn apply(&self, workspace_id: &str, model: &str, vectors: &[(String, Vec<f32>)]) {
        let Some(index) = self.get(workspace_id) else {
            return;
        };
        let Ok(mut index) = index.write() else {
            return;
        };
        if index.model != model {
            return;
        }
        for (chunk_id, vector) in vectors {
            index.put(chunk_id, vector);
        }
    }

    pub(crate) fn forget(&self, workspace_id: &str) {
        if let Ok(mut workspaces) = self.workspaces.lock() {
            workspaces.remove(workspace_id);
        }
    }

    fn store(&self, workspace_id: &str, index: WorkspaceVectors) -> Arc<RwLock<WorkspaceVectors>> {
        let index = Arc::new(RwLock::new(index));
        if let Ok(mut workspaces) = self.workspaces.lock() {
            // Workspaces take turns: another one's copy makes room.
            let others = workspaces
                .iter()
                .filter(|(id, _)| id.as_str() != workspace_id)
                .map(|(_, other)| other.read().map(|other| other.bytes()).unwrap_or(0))
                .sum::<usize>();
            let needed = index.read().map(|index| index.bytes()).unwrap_or(0);
            if others + needed > self.budget_bytes {
                workspaces.retain(|id, _| id == workspace_id);
            }
            workspaces.insert(workspace_id.to_owned(), index.clone());
        }
        index
    }
}

impl StorageEngine {
    /// When each file of a workspace last had its passages or vectors written
    /// (in this process: see `VectorChanges`).
    pub fn vector_stamps(&self, workspace_id: &str) -> VectorStamps {
        self.vector_changes.stamps(workspace_id)
    }

    /// The in-memory index of a workspace's vectors from `model`, built when
    /// missing or out of date. `None` when there are no vectors, the index is
    /// turned off, or the vectors would not fit the budget: the caller then
    /// scans the database.
    pub(crate) async fn vector_index(
        &self,
        workspace_id: &str,
        model: &str,
    ) -> Result<Option<Arc<RwLock<WorkspaceVectors>>>> {
        if self.vectors.budget_bytes == 0 {
            return Ok(None);
        }
        let row = self
            .db
            .read(
                "SELECT COUNT(*) AS total, COALESCE(MAX(dimensions), 0) AS dims
             FROM chunk_embeddings WHERE workspace_id = ?1 AND model = ?2",
            )
            .bind(workspace_id)
            .bind(model)
            .fetch_one()
            .await?;
        let total = row.get::<i64>("total")?.max(0) as usize;
        let dims = row.get::<i64>("dims")?.max(0) as usize;
        if total == 0 || dims == 0 {
            self.vectors.forget(workspace_id);
            return Ok(None);
        }
        let is_current = |index: &Arc<RwLock<WorkspaceVectors>>| {
            index
                .read()
                .map(|index| index.model == model && index.len() == total)
                .unwrap_or(false)
        };
        if let Some(index) = self.vectors.get(workspace_id).filter(is_current) {
            return Ok(Some(index));
        }
        let value_bytes = if self.vectors.half {
            std::mem::size_of::<u16>()
        } else {
            std::mem::size_of::<f32>()
        };
        if total * (dims * value_bytes + 64) > self.vectors.budget_bytes {
            self.vectors.forget(workspace_id);
            return Ok(None);
        }

        let _building = self.vectors.build.lock().await;
        if let Some(index) = self.vectors.get(workspace_id).filter(is_current) {
            return Ok(Some(index));
        }
        let started = std::time::Instant::now();
        let mut built = WorkspaceVectors::new(model, dims, self.vectors.half);
        let mut after = String::new();
        loop {
            let rows = self
                .db
                .read(
                    "SELECT chunk_id, vector_blob FROM chunk_embeddings
                 WHERE workspace_id = ?1 AND model = ?2 AND chunk_id > ?3
                 ORDER BY chunk_id LIMIT ?4",
                )
                .bind(workspace_id)
                .bind(model)
                .bind(&after)
                .bind(BUILD_PAGE)
                .fetch_all()
                .await?;
            let Some(last) = rows.last() else {
                break;
            };
            after = last.get::<String>("chunk_id")?;
            let page = rows.len();
            for row in &rows {
                if let Some(vector) = decode_embedding(&row.get::<Vec<u8>>("vector_blob")?) {
                    built.put(&row.get::<String>("chunk_id")?, &vector);
                }
            }
            if (page as i64) < BUILD_PAGE {
                break;
            }
        }
        tracing::debug!(
            target: "timing",
            workspace_id,
            vectors = built.len(),
            elapsed_ms = started.elapsed().as_millis() as u64,
            "Built the vector index"
        );
        Ok(Some(self.vectors.store(workspace_id, built)))
    }

    /// Memory held by the vector indexes (bytes) and the workspaces that have one.
    pub fn vector_index_usage(&self) -> (usize, usize) {
        self.vectors.usage()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_returns_the_closest_passages_first() {
        let mut index = WorkspaceVectors::new("m", 2, false);
        index.put("east", &[2.0, 0.0]);
        index.put("north", &[0.0, 3.0]);
        index.put("north-east", &[1.0, 1.0]);
        index.put("ignored", &[1.0]);
        index.put("empty", &[0.0, 0.0]);
        assert_eq!(index.len(), 3);
        let query = normalised(&[1.0, 0.2]).unwrap();
        let found = index.nearest(&query, 2);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].0, "east");
        assert_eq!(found[1].0, "north-east");
        assert!(found[0].1 > found[1].1);
        assert!(
            (found[0].1 - 0.9806).abs() < 0.01,
            "cosine similarity, not a raw dot product"
        );
        // Writing a passage again replaces its vector.
        index.put("east", &[0.0, 5.0]);
        assert_eq!(index.len(), 3);
        assert_eq!(index.nearest(&normalised(&[0.0, 1.0]).unwrap(), 1)[0].1.round(), 1.0);
        assert!(index.nearest(&[1.0, 0.0, 0.0], 3).is_empty(), "other sizes never match");
    }

    #[test]
    fn half_precision_keeps_values_close_and_the_nearest_the_same() {
        for value in [0.0_f32, 1.0, -0.25, 0.5, 1.0 / 3.0, -0.001, 3.0e-6] {
            let back = from_half(to_half(value));
            assert!(
                (back - value).abs() <= value.abs() / 1000.0 + 6.0e-8,
                "{value} came back {back}"
            );
        }
        // Not the evaluation set of D6: spread-out vectors of a fixed sequence.
        let mut seed = 7_u32;
        let mut next = move || {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (seed >> 16) as f32 / 32_768.0 - 1.0
        };
        let mut full = WorkspaceVectors::new("m", 64, false);
        let mut half = WorkspaceVectors::new("m", 64, true);
        for passage in 0..500 {
            let vector = (0..64).map(|_| next()).collect::<Vec<_>>();
            full.put(&passage.to_string(), &vector);
            half.put(&passage.to_string(), &vector);
        }
        assert!(half.bytes() < full.bytes());
        let mut shared = 0;
        for _ in 0..20 {
            let query = normalised(&(0..64).map(|_| next()).collect::<Vec<_>>()).unwrap();
            let top = |index: &WorkspaceVectors| {
                index
                    .nearest(&query, 12)
                    .into_iter()
                    .map(|found| found.0)
                    .collect::<std::collections::HashSet<_>>()
            };
            shared += top(&full).intersection(&top(&half)).count();
        }
        assert!(shared as f32 / 240.0 >= 0.99, "{shared} of 240");
    }

    crate::tests_postgres::on_both! {
        async fn a_passage_is_found_by_its_meaning(storage) {
            use crate::tests_postgres::{add_file, add_passage, person_workspace_file};
            let (_, workspace, east) = person_workspace_file(storage, "east.md").await;
            let north = add_file(storage, &workspace, "north.md").await;
            for file in [&east, &north] {
                add_passage(storage, &workspace, file, "Where", file).await;
            }
            let mut vectors = Vec::new();
            let kept = [east.clone()].into();
            let rest = storage.chunks_missing_embeddings(&workspace, "m", 9, &kept).await.unwrap();
            assert_eq!(rest.iter().map(|waiting| waiting.title.as_str()).collect::<Vec<_>>(), ["north.md"]);
            for waiting in storage.chunks_missing_embeddings(&workspace, "m", 9, &Default::default()).await.unwrap() {
                let vector = if waiting.title == "east.md" { vec![2.0, 0.1] } else { vec![0.0, 1.0] };
                vectors.push((waiting.chunk_id, vector));
            }
            storage.upsert_embeddings(&workspace, "m", vectors).await.unwrap();
            assert_eq!(storage.embedding_coverage(&workspace, "m").await.unwrap(), (2, 2));
            let request = SearchRequest { workspace_id: workspace.clone(), ..Default::default() };
            // From the index in memory, then from the rows of the database.
            let found = storage.search_chunks_by_embedding(&request, "m", &[1.0, 0.0]).await.unwrap();
            assert_eq!(found.iter().map(|hit| hit.artifact_id.as_str()).collect::<Vec<_>>(), [&east, &north]);
            let scanned = storage.scan_chunks_by_embedding(&request, &[], "m", &[1.0, 0.0]).await.unwrap();
            assert_eq!(scanned[0].artifact_id, east);
            assert_eq!(storage.artifact_embedding_centroids(&workspace, "m").await.unwrap().len(), 2);
            assert_eq!(storage.chunk_counts_by_artifact(&workspace, Some("m")).await.unwrap()[&east], (1, 1));
            // Another model fills its own beside them, and then takes their place.
            let waiting = storage.chunks_missing_embeddings(&workspace, "new", 9, &Default::default()).await.unwrap();
            assert_eq!(waiting.len(), 2);
            let vectors = waiting.into_iter().map(|one| (one.chunk_id, vec![1.0, 0.0, 0.0])).collect();
            storage.upsert_embeddings(&workspace, "new", vectors).await.unwrap();
            assert_eq!(storage.embedding_coverage(&workspace, "m").await.unwrap(), (2, 2));
            storage.drop_other_vectors(&workspace, "new").await.unwrap();
            assert_eq!(storage.embedding_coverage(&workspace, "m").await.unwrap(), (0, 2));
            assert_eq!(storage.clear_workspace_embeddings(&workspace).await.unwrap(), 2);
        }
    }
}
