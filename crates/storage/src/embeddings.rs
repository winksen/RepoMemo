//! How an embedding is stored and compared.

/// A chunk waiting for an embedding, with the context that makes its vector
/// more specific than the bare text.
#[derive(Debug, Clone)]
pub struct EmbeddingCandidate {
    pub chunk_id: String,
    pub title: String,
    pub path: String,
    pub artifact_type: String,
    pub heading_path: Option<String>,
    pub text: String,
}

pub fn encode_embedding(values: &[f32]) -> Vec<u8> {
    values.iter().flat_map(|value| value.to_le_bytes()).collect()
}

pub fn decode_embedding(bytes: &[u8]) -> Option<Vec<f32>> {
    if !bytes.len().is_multiple_of(4) {
        return None;
    }
    Some(
        bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|chunk| f32::from_le_bytes(*chunk))
            .collect(),
    )
}

pub(crate) fn cosine_similarity(left: &[f32], right: &[f32]) -> Option<f64> {
    if left.len() != right.len() || left.is_empty() {
        return None;
    }
    let (dot, left_norm, right_norm) =
        left.iter()
            .zip(right)
            .fold((0.0_f64, 0.0_f64, 0.0_f64), |(dot, left_norm, right_norm), (a, b)| {
                let a = f64::from(*a);
                let b = f64::from(*b);
                (dot + a * b, left_norm + a * a, right_norm + b * b)
            });
    (left_norm > 0.0 && right_norm > 0.0).then_some(dot / (left_norm.sqrt() * right_norm.sqrt()))
}
