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

/// An index of this many passages or more is kept in a file too, so that a restart does not read every vector again (V0.14.101).
const KEPT_FROM: usize = 5_000;
/// How long a search waits for the index: after that it answers by keywords, and the index is ready for a later one.
const WAIT_FOR_INDEX: std::time::Duration = std::time::Duration::from_secs(2);

/// An index of this many values is shared among threads (V0.14.103), at most this many of them: about 20,000 passages of 768.
const SHARED_FROM: usize = 16_000_000;
const MOST_THREADS: usize = 8;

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
    fn new(model: &str, dims: usize, precision: VectorPrecision) -> Self {
        Self {
            model: model.to_owned(),
            dims,
            ids: Vec::new(),
            data: match precision {
                VectorPrecision::Full => Rows::Full(Vec::new()),
                VectorPrecision::Half => Rows::Half(Vec::new()),
                VectorPrecision::Byte => Rows::Byte(Vec::new(), Vec::new()),
            },
            positions: HashMap::new(),
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.ids.len()
    }

    pub(crate) fn model(&self) -> &str {
        &self.model
    }

    /// Whether its order must be checked against the full vectors.
    pub(crate) fn is_rough(&self) -> bool {
        matches!(self.data, Rows::Byte(..))
    }

    /// Drops the passages that are not in `there`.
    fn keep(&mut self, there: &std::collections::HashSet<String>) {
        let (dims, mut row) = (self.dims, 0);
        let stays: Vec<bool> = self.ids.iter().map(|id| there.contains(id)).collect();
        let mut stays_here = |_: usize| {
            row += 1;
            stays[(row - 1) / dims]
        };
        match &mut self.data {
            Rows::Full(data) => data.retain(|_| stays_here(0)),
            Rows::Half(data) => data.retain(|_| stays_here(0)),
            Rows::Byte(data, steps) => {
                data.retain(|_| stays_here(0));
                let mut kept = stays.iter();
                steps.retain(|_| kept.next().copied().unwrap_or_default());
            }
        }
        self.ids.retain(|id| there.contains(id));
        self.positions = self.ids.iter().cloned().zip(0..).collect();
    }

    /// The index as a file: what it is, its passages, then their values.
    fn write_to(&self, file: &mut impl std::io::Write, at: &str) -> std::io::Result<()> {
        let about = serde_json::json!({
            "form": KEPT_FORM, "model": self.model, "dims": self.dims, "kind": self.data.kind(), "ids": self.ids, "at": at,
        })
        .to_string();
        file.write_all(&(about.len() as u64).to_le_bytes())?;
        file.write_all(about.as_bytes())?;
        match &self.data {
            Rows::Full(data) => write_values(file, data, |value, out| out.extend(value.to_le_bytes())),
            Rows::Half(data) => write_values(file, data, |value, out| out.extend(value.to_le_bytes())),
            Rows::Byte(data, steps) => {
                write_values(file, steps, |value, out| out.extend(value.to_le_bytes()))?;
                write_values(file, data, |value, out| out.extend(value.to_le_bytes()))
            }
        }
    }

    /// An index read back, and when it was written; nothing for a file of another model, form or precision.
    fn read_from(
        file: &mut impl std::io::Read,
        model: &str,
        dims: usize,
        precision: VectorPrecision,
    ) -> Option<(Self, String)> {
        let mut size = [0; 8];
        file.read_exact(&mut size).ok()?;
        let mut about = Vec::new();
        std::io::Read::read_to_end(
            &mut std::io::Read::take(&mut *file, u64::from_le_bytes(size)),
            &mut about,
        )
        .ok()?;
        let about: serde_json::Value = serde_json::from_slice(&about).ok()?;
        let mut index = Self::new(model, dims, precision);
        let same = about["form"] == KEPT_FORM
            && about["model"] == model
            && about["dims"] == dims
            && about["kind"] == index.data.kind();
        if !same {
            return None;
        }
        index.ids = serde_json::from_value(about["ids"].clone()).ok()?;
        let values = index.ids.len() * dims;
        match &mut index.data {
            Rows::Full(data) => *data = read_values(file, values, f32::from_le_bytes)?,
            Rows::Half(data) => *data = read_values(file, values, u16::from_le_bytes)?,
            Rows::Byte(data, steps) => {
                *steps = read_values(file, index.ids.len(), f32::from_le_bytes)?;
                *data = read_values(file, values, i8::from_le_bytes)?;
            }
        }
        index.positions = index.ids.iter().cloned().zip(0..).collect();
        Some((index, about["at"].as_str()?.to_owned()))
    }

    fn bytes(&self) -> usize {
        let values = match &self.data {
            Rows::Full(data) => data.len() * std::mem::size_of::<f32>(),
            Rows::Half(data) => data.len() * std::mem::size_of::<u16>(),
            Rows::Byte(data, steps) => data.len() + steps.len() * std::mem::size_of::<f32>(),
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
            Rows::Byte(data, steps) => {
                let (bytes, step) = to_bytes(&unit);
                if range.end > data.len() {
                    data.extend(bytes);
                    steps.push(step);
                } else {
                    data[range].copy_from_slice(&bytes);
                    steps[position] = step;
                }
            }
        }
    }

    /// The closest passages of a part of the rows, in no order.
    fn best_of(
        &self,
        rows: std::ops::Range<usize>,
        query: &[f32],
        (bytes, step): &(Vec<i8>, f32),
        count: usize,
    ) -> Vec<(usize, f32)> {
        let values = rows.start * self.dims..rows.end * self.dims;
        let mut scored: Vec<(usize, f32)> = match &self.data {
            Rows::Full(data) => {
                let rows = rows.zip(data[values].chunks_exact(self.dims));
                rows.map(|(at, row)| (at, row.iter().zip(query).map(|(a, b)| a * b).sum()))
                    .collect()
            }
            Rows::Half(data) => {
                let rows = rows.zip(data[values].chunks_exact(self.dims));
                rows.map(|(at, row)| (at, row.iter().zip(query).map(|(&a, b)| from_half(a) * b).sum()))
                    .collect()
            }
            Rows::Byte(data, steps) => {
                let rows = rows.zip(data[values].chunks_exact(self.dims));
                rows.map(|(at, row)| (at, dot_bytes(row, bytes) as f32 * steps[at] * step))
                    .collect()
            }
        };
        if count < scored.len() {
            scored.select_nth_unstable_by(count - 1, |left, right| right.1.total_cmp(&left.1));
            scored.truncate(count);
        }
        scored
    }

    /// The `count` passages closest to `query` (a vector of length one),
    /// nearest first, with their similarity.
    pub(crate) fn nearest(&self, query: &[f32], count: usize) -> Vec<(String, f32)> {
        if query.len() != self.dims || self.ids.is_empty() || count == 0 {
            return Vec::new();
        }
        let bytes = to_bytes(query);
        let threads = if self.ids.len() * self.dims < SHARED_FROM {
            1
        } else {
            std::thread::available_parallelism()
                .map_or(1, |cores| cores.get())
                .min(MOST_THREADS)
        };
        let part = self.ids.len().div_ceil(threads);
        let parts = (0..self.ids.len())
            .step_by(part)
            .map(|from| from..(from + part).min(self.ids.len()));
        let best = |range| self.best_of(range, query, &bytes, count);
        let mut scored: Vec<(usize, f32)> = if threads == 1 {
            parts.flat_map(best).collect()
        } else {
            std::thread::scope(|scope| {
                let working: Vec<_> = parts.map(|range| scope.spawn(|| best(range))).collect();
                working
                    .into_iter()
                    .flat_map(|part| part.join().unwrap_or_default())
                    .collect()
            })
        };
        scored.sort_by(|left, right| right.1.total_cmp(&left.1));
        scored.truncate(count);
        scored
            .into_iter()
            .map(|(position, score)| (self.ids[position].clone(), score))
            .collect()
    }
}

/// How the in-memory copies keep their values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VectorPrecision {
    Full,
    Half,
    /// A quarter of the memory; the nearest are read from the database and compared exactly.
    #[default]
    Byte,
}

impl VectorPrecision {
    /// Bytes a vector of `dims` values takes.
    fn bytes(self, dims: usize) -> usize {
        match self {
            Self::Full => dims * 4,
            Self::Half => dims * 2,
            Self::Byte => dims + 4,
        }
    }
}

/// Whole steps from -127 to 127, and what one step is worth.
fn to_bytes(unit: &[f32]) -> (Vec<i8>, f32) {
    let largest = unit.iter().fold(0.0_f32, |largest, value| largest.max(value.abs()));
    let step = (largest / 127.0).max(f32::MIN_POSITIVE);
    (unit.iter().map(|value| (value / step).round() as i8).collect(), step)
}

fn dot_bytes(left: &[i8], right: &[i8]) -> i32 {
    let products = left
        .iter()
        .zip(right)
        .map(|(a, b)| i32::from(i16::from(*a) * i16::from(*b)));
    products.sum()
}

/// The values of every passage, one row after the other: as they are, or in half precision (V0.11.52), which takes
/// half the memory and is widened to `f32` to compare.
enum Rows {
    Full(Vec<f32>),
    Half(Vec<u16>),
    /// One byte for each value, and what one step is worth in each row (V0.14.102). The best are compared again exactly.
    Byte(Vec<i8>, Vec<f32>),
}

impl Rows {
    fn kind(&self) -> &'static str {
        match self {
            Rows::Full(_) => "full",
            Rows::Half(_) => "half",
            Rows::Byte(..) => "byte",
        }
    }
}

/// The form of a kept index; another one is made again.
const KEPT_FORM: i64 = 1;

fn write_values<T: Copy>(
    file: &mut impl std::io::Write,
    values: &[T],
    put: impl Fn(T, &mut Vec<u8>),
) -> std::io::Result<()> {
    let mut bytes = Vec::new();
    for part in values.chunks(64 * 1024) {
        bytes.clear();
        part.iter().for_each(|value| put(*value, &mut bytes));
        file.write_all(&bytes)?;
    }
    Ok(())
}

fn read_values<T, const N: usize>(
    file: &mut impl std::io::Read,
    count: usize,
    get: impl Fn([u8; N]) -> T,
) -> Option<Vec<T>> {
    let mut values = Vec::with_capacity(count);
    let mut bytes = vec![0; 64 * 1024 * N];
    while values.len() < count {
        let part = &mut bytes[..(count - values.len()).min(64 * 1024) * N];
        file.read_exact(part).ok()?;
        values.extend(part.as_chunks::<N>().0.iter().map(|value| get(*value)));
    }
    Some(values)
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

/// What a search can do with the index of its workspace.
pub(crate) enum IndexState {
    Ready(Arc<RwLock<WorkspaceVectors>>),
    /// It is being made: this search does without.
    Making,
    /// The workspace has none: its vectors are read from the database.
    None,
}

/// Writes the file whole or not at all, and removes those of workspaces that are gone.
fn write_index(index: &WorkspaceVectors, path: &Path, at: &str, workspaces: &[String]) -> std::io::Result<()> {
    let folder = path.parent().unwrap_or(path);
    std::fs::create_dir_all(folder)?;
    for entry in std::fs::read_dir(folder)?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name
            .strip_suffix(".bin")
            .is_some_and(|id| workspaces.iter().all(|workspace| workspace != id))
        {
            std::fs::remove_file(entry.path())?;
        }
    }
    let unfinished = path.with_extension("part");
    let mut file = std::io::BufWriter::new(std::fs::File::create(&unfinished)?);
    index.write_to(&mut file, at)?;
    file.into_inner().map_err(|error| error.into_error())?.sync_all()?;
    std::fs::rename(unfinished, path)
}

/// An index and when it was last used.
struct Kept {
    index: Arc<RwLock<WorkspaceVectors>>,
    used: u64,
}

impl Kept {
    fn bytes(&self) -> usize {
        self.index.read().map(|index| index.bytes()).unwrap_or(0)
    }
}

/// What the engine keeps: one index per workspace, within one memory budget.
pub(crate) struct VectorCache {
    budget_bytes: usize,
    precision: VectorPrecision,
    workspaces: Mutex<HashMap<String, Kept>>,
    /// Counts the uses, to know which index was used longest ago.
    uses: std::sync::atomic::AtomicU64,
    /// Indexes unloaded to make room since the server started.
    unloaded: std::sync::atomic::AtomicU64,
    /// One build at a time, so a burst of searches does not build it many times.
    build: tokio::sync::Mutex<()>,
}

impl VectorCache {
    pub(crate) fn new(budget_mb: u32, precision: VectorPrecision) -> Self {
        Self {
            budget_bytes: budget_mb as usize * 1024 * 1024,
            precision,
            workspaces: Mutex::new(HashMap::new()),
            uses: Default::default(),
            unloaded: Default::default(),
            build: tokio::sync::Mutex::new(()),
        }
    }

    fn get(&self, workspace_id: &str) -> Option<Arc<RwLock<WorkspaceVectors>>> {
        let mut workspaces = self.workspaces.lock().ok()?;
        let kept = workspaces.get_mut(workspace_id)?;
        kept.used = self.next_use();
        Some(kept.index.clone())
    }

    /// Memory held by the indexes, and how many workspaces have one.
    pub(crate) fn usage(&self) -> (usize, usize) {
        let Ok(workspaces) = self.workspaces.lock() else {
            return (0, 0);
        };
        let bytes = workspaces.values().map(Kept::bytes).sum();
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
        drop(index);
        if let Ok(mut workspaces) = self.workspaces.lock() {
            self.unload_until(&mut workspaces, 0, workspace_id);
        }
    }

    pub(crate) fn forget(&self, workspace_id: &str) {
        if let Ok(mut workspaces) = self.workspaces.lock() {
            workspaces.remove(workspace_id);
        }
    }

    fn next_use(&self) -> u64 {
        self.uses.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    }

    /// How many indexes made room for others since the server started.
    pub(crate) fn unloaded(&self) -> u64 {
        self.unloaded.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Unloads the indexes used longest ago until `needed` more bytes fit; that of `workspace_id` goes first, since it is
    /// about to be made again (V0.14.104).
    fn make_room(&self, workspace_id: &str, needed: usize) {
        let Ok(mut workspaces) = self.workspaces.lock() else {
            return;
        };
        workspaces.remove(workspace_id);
        self.unload_until(&mut workspaces, needed, "");
    }

    fn unload_until(&self, workspaces: &mut HashMap<String, Kept>, needed: usize, spared: &str) {
        while workspaces.values().map(Kept::bytes).sum::<usize>() + needed > self.budget_bytes {
            let others = workspaces.iter().filter(|(id, _)| id.as_str() != spared);
            let Some(oldest) = others.min_by_key(|(_, kept)| kept.used).map(|(id, _)| id.clone()) else {
                // It has grown past the budget on its own: the database is scanned instead.
                workspaces.clear();
                return;
            };
            workspaces.remove(&oldest);
            self.unloaded.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    }

    fn store(&self, workspace_id: &str, index: WorkspaceVectors) -> Arc<RwLock<WorkspaceVectors>> {
        let index = Arc::new(RwLock::new(index));
        if let Ok(mut workspaces) = self.workspaces.lock() {
            let kept = Kept {
                index: index.clone(),
                used: self.next_use(),
            };
            workspaces.insert(workspace_id.to_owned(), kept);
            self.unload_until(&mut workspaces, 0, workspace_id);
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
        let needed = total * (self.vectors.precision.bytes(dims) + 64);
        if needed > self.vectors.budget_bytes {
            self.vectors.forget(workspace_id);
            return Ok(None);
        }

        let _building = self.vectors.build.lock().await;
        if let Some(index) = self.vectors.get(workspace_id).filter(is_current) {
            return Ok(Some(index));
        }
        self.vectors.make_room(workspace_id, needed);
        let started = std::time::Instant::now();
        let at = Utc::now().to_rfc3339();
        let kept = self.kept_index(workspace_id, model, dims).await;
        let was_kept = kept.is_some();
        let (mut built, since) = kept.unwrap_or_else(|| {
            (
                WorkspaceVectors::new(model, dims, self.vectors.precision),
                String::new(),
            )
        });
        if was_kept {
            let there = self
                .db
                .read("SELECT chunk_id FROM chunk_embeddings WHERE workspace_id = ?1 AND model = ?2")
                .bind(workspace_id)
                .bind(model)
                .scalar_all::<String>()
                .await?;
            built.keep(&there.into_iter().collect());
        }
        // Everything, or what was written since the file was.
        let (mut after, mut read) = (String::new(), 0);
        loop {
            let rows = self
                .db
                .read(
                    "SELECT chunk_id, vector_blob FROM chunk_embeddings
                 WHERE workspace_id = ?1 AND model = ?2 AND chunk_id > ?3 AND updated_at >= ?5
                 ORDER BY chunk_id LIMIT ?4",
                )
                .bind(workspace_id)
                .bind(model)
                .bind(&after)
                .bind(BUILD_PAGE)
                .bind(&since)
                .fetch_all()
                .await?;
            let Some(last) = rows.last() else {
                break;
            };
            after = last.get::<String>("chunk_id")?;
            let page = rows.len();
            read += page;
            for row in &rows {
                if let Some(vector) = decode_embedding(&row.get::<Vec<u8>>("vector_blob")?) {
                    built.put(&row.get::<String>("chunk_id")?, &vector);
                }
            }
            if (page as i64) < BUILD_PAGE {
                break;
            }
        }
        // A file that no longer agrees with the database is not worth mending.
        if was_kept && built.len() != total {
            let _ = tokio::fs::remove_file(self.index_file(workspace_id)).await;
            return Ok(None);
        }
        if built.len() >= KEPT_FROM && read > 0 {
            built = self.keep_index(workspace_id, built, at).await?;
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

    /// Indexes that made room for those of other workspaces since the server started.
    pub fn vector_indexes_unloaded(&self) -> u64 {
        self.vectors.unloaded()
    }

    fn index_file(&self, workspace_id: &str) -> PathBuf {
        self.data_dir.join("vector-index").join(format!("{workspace_id}.bin"))
    }

    async fn kept_index(&self, workspace_id: &str, model: &str, dims: usize) -> Option<(WorkspaceVectors, String)> {
        let (path, model, half) = (self.index_file(workspace_id), model.to_owned(), self.vectors.precision);
        let read = move || {
            let mut file = std::io::BufReader::new(std::fs::File::open(path).ok()?);
            WorkspaceVectors::read_from(&mut file, &model, dims, half)
        };
        tokio::task::spawn_blocking(read).await.ok()?
    }

    /// Writes the index beside the database and gives it back. A disk that refuses only costs the next start its time.
    async fn keep_index(&self, workspace_id: &str, index: WorkspaceVectors, at: String) -> Result<WorkspaceVectors> {
        let workspaces = self.db.read("SELECT id FROM workspaces").scalar_all::<String>().await?;
        let path = self.index_file(workspace_id);
        Ok(tokio::task::spawn_blocking(move || {
            if let Err(error) = write_index(&index, &path, &at, &workspaces) {
                tracing::warn!(%error, "The vector index could not be kept in a file");
            }
            index
        })
        .await?)
    }

    /// The index, or nothing when it takes longer to make than a search should: it is made all the same (V0.14.101).
    pub(crate) async fn vector_index_soon(&self, workspace_id: &str, model: &str) -> Result<IndexState> {
        let (storage, workspace, model) = (self.clone(), workspace_id.to_owned(), model.to_owned());
        let making = tokio::spawn(async move { storage.vector_index(&workspace, &model).await });
        match tokio::time::timeout(WAIT_FOR_INDEX, making).await {
            Ok(made) => Ok(made??.map_or(IndexState::None, IndexState::Ready)),
            Err(_) => Ok(IndexState::Making),
        }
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
        let mut index = WorkspaceVectors::new("m", 2, VectorPrecision::Full);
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
        let mut full = WorkspaceVectors::new("m", 64, VectorPrecision::Full);
        let mut half = WorkspaceVectors::new("m", 64, VectorPrecision::Half);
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
        // One byte: the first twelve are among the first fifty, which are compared again.
        let mut byte = WorkspaceVectors::new("m", 64, VectorPrecision::Byte);
        for passage in 0..500 {
            byte.put(&passage.to_string(), &row(&full, passage));
        }
        assert!(byte.bytes() < half.bytes());
        for passage in 0..20 {
            let query = row(&full, passage * 7);
            let near = byte.nearest(&query, 50);
            let exact = full.nearest(&query, 12);
            assert!(exact.iter().all(|(id, _)| near.iter().any(|(other, _)| other == id)));
        }
    }

    impl WorkspaceVectors {
        fn row_as_values(&self, at: usize) -> Vec<f32> {
            match &self.data {
                Rows::Byte(data, steps) => {
                    let row = &data[at * self.dims..(at + 1) * self.dims];
                    normalised(
                        &row.iter()
                            .map(|value| f32::from(*value) * steps[at])
                            .collect::<Vec<_>>(),
                    )
                    .unwrap()
                }
                _ => unreachable!(),
            }
        }
    }

    fn row(index: &WorkspaceVectors, at: usize) -> Vec<f32> {
        match &index.data {
            Rows::Full(data) => data[at * index.dims..(at + 1) * index.dims].to_vec(),
            _ => unreachable!(),
        }
    }

    #[test]
    fn a_large_index_is_shared_among_threads() {
        let mut index = WorkspaceVectors::new("m", 1_000, VectorPrecision::Byte);
        for passage in 0..SHARED_FROM / 1_000 + 7 {
            let mut vector = vec![0.0; 1_000];
            vector[passage % 1_000] = 1.0;
            vector[(passage / 1_000) % 1_000] += 0.5;
            index.put(&passage.to_string(), &vector);
        }
        for asked in ["3", "9999", "16006"] {
            let at = index.positions[asked];
            let near = index.nearest(&index.row_as_values(at), 5);
            assert_eq!((near[0].0.as_str(), near.len()), (asked, 5));
        }
    }

    #[test]
    fn the_index_used_longest_ago_makes_room() {
        let one = |id: &str| {
            let mut index = WorkspaceVectors::new("m", 60_000, VectorPrecision::Full);
            index.put(id, &vec![1.0; 60_000]);
            index
        };
        // Each takes 240,064 bytes: four fit in a mebibyte.
        let cache = VectorCache::new(1, VectorPrecision::Full);
        for id in ["a", "b", "c", "d"] {
            cache.store(id, one(id));
        }
        assert!(cache.get("a").is_some());
        cache.store("e", one("e"));
        assert!(cache.get("b").is_none() && cache.get("a").is_some());
        assert_eq!((cache.unloaded(), cache.usage().1), (1, 4));
        cache.make_room("f", 500_000);
        assert!(cache.usage().0 + 500_000 <= 1024 * 1024);
        let more: Vec<_> = (0..5).map(|at| (at.to_string(), vec![1.0; 60_000])).collect();
        cache.apply("e", "m", &more);
        assert!(cache.usage().0 <= 1024 * 1024);
    }

    #[test]
    fn an_index_comes_back_from_its_file() {
        for half in [VectorPrecision::Full, VectorPrecision::Half, VectorPrecision::Byte] {
            let mut index = WorkspaceVectors::new("m", 2, half);
            for (id, vector) in [("east", [2.0, 0.0]), ("north", [0.0, 3.0]), ("west", [-1.0, 0.0])] {
                index.put(id, &vector);
            }
            let mut file = Vec::new();
            index.write_to(&mut file, "2026-01-01").unwrap();
            assert!(WorkspaceVectors::read_from(&mut file.as_slice(), "other", 2, half).is_none());
            assert!(WorkspaceVectors::read_from(&mut &file[..file.len() - 1], "m", 2, half).is_none());
            let (mut back, at) = WorkspaceVectors::read_from(&mut file.as_slice(), "m", 2, half).unwrap();
            assert_eq!(at, "2026-01-01");
            back.keep(&["north".to_owned(), "west".to_owned()].into());
            back.put("south", &[0.0, -1.0]);
            let names = |query: &[f32]| back.nearest(query, 1).remove(0).0;
            assert_eq!(
                (back.len(), names(&[0.0, 1.0]), names(&[0.0, -1.0])),
                (3, "north".into(), "south".into())
            );
        }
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
