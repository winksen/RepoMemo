//! The embedding model that runs in the server (V0.14.107): potion-base-8M, a table with one vector for each of 29,528 pieces of words.
//! The vector of a text is the mean of those of its pieces, so there is nothing to run and no other program. It knows English well and
//! other languages by the words they share with it.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, RwLock};

use anyhow::{ensure, Context, Result};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

/// The provider type of the model, and its name.
pub const BUILT_IN: &str = "built_in";
pub const BUILT_IN_MODEL: &str = "potion-base-8M";
/// The two files of the model.
pub const VECTORS_FILE: &str = "model.safetensors";
pub const WORDS_FILE: &str = "vocab.txt";
const DIMS: usize = 256;
/// Longer words are unknown to it.
const LONGEST_WORD: usize = 100;

static MODEL: RwLock<Option<Arc<BuiltInModel>>> = RwLock::new(None);

pub struct BuiltInModel {
    pieces: HashMap<String, usize>,
    vectors: Vec<f32>,
}

/// Reads the model from its folder, or forgets it when there is none.
pub fn load_built_in(folder: &Path) -> Result<bool> {
    let model = if folder.join(VECTORS_FILE).is_file() {
        let words = std::fs::read_to_string(folder.join(WORDS_FILE)).context("the words of the model are missing")?;
        Some(Arc::new(BuiltInModel::read(
            &words,
            &std::fs::read(folder.join(VECTORS_FILE))?,
        )?))
    } else {
        None
    };
    let there = model.is_some();
    if let Ok(mut held) = MODEL.write() {
        *held = model;
    }
    Ok(there)
}

pub fn built_in() -> Option<Arc<BuiltInModel>> {
    MODEL.read().ok()?.clone()
}

impl BuiltInModel {
    /// One table of 32-bit numbers in the safetensors form: the length of a header, the header, then the numbers.
    fn read(words: &str, file: &[u8]) -> Result<Self> {
        let size = file.first_chunk::<8>().map(|size| u64::from_le_bytes(*size) as usize);
        let numbers = size
            .and_then(|size| file.get(size.checked_add(8)?..))
            .context("the model cannot be read")?;
        let pieces: HashMap<String, usize> = words.lines().map(str::to_owned).zip(0..).collect();
        ensure!(
            !pieces.is_empty() && numbers.len() == pieces.len() * DIMS * 4,
            "the words and the vectors of the model do not go together"
        );
        let vectors = numbers
            .as_chunks::<4>()
            .0
            .iter()
            .map(|value| f32::from_le_bytes(*value))
            .collect();
        Ok(Self { pieces, vectors })
    }

    /// The mean of the vectors of its pieces, of length one; zeros for a text without a known word.
    pub fn embed(&self, text: &str) -> Vec<f32> {
        let mut sum = vec![0.0_f32; DIMS];
        for word in words(text) {
            for piece in self.pieces_of(&word) {
                let row = &self.vectors[piece * DIMS..(piece + 1) * DIMS];
                sum.iter_mut().zip(row).for_each(|(sum, value)| *sum += value);
            }
        }
        let length = sum.iter().map(|value| value * value).sum::<f32>().sqrt();
        if length > 0.0 {
            sum.iter_mut().for_each(|value| *value /= length);
        }
        sum
    }

    /// The longest known pieces from left to right; none when a part of the word is unknown.
    fn pieces_of(&self, word: &str) -> Vec<usize> {
        let mut found = Vec::new();
        let mut rest = word;
        while !rest.is_empty() {
            let ends = rest.char_indices().map(|(at, letter)| at + letter.len_utf8());
            let ends: Vec<usize> = ends.take(LONGEST_WORD + 1).collect();
            let known = ends.iter().rev().find_map(|end| {
                let piece = if found.is_empty() {
                    self.pieces.get(&rest[..*end])
                } else {
                    self.pieces.get(&format!("##{}", &rest[..*end]))
                };
                piece.map(|piece| (*piece, *end))
            });
            let Some((piece, end)) = known.filter(|_| ends.len() <= LONGEST_WORD) else {
                return Vec::new();
            };
            found.push(piece);
            rest = &rest[end..];
        }
        found
    }
}

/// Lower-case words without accents; a punctuation mark or a Chinese character is a word of its own.
fn words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    for letter in text
        .nfd()
        .filter(|letter| !is_combining_mark(*letter))
        .flat_map(char::to_lowercase)
    {
        let alone = letter.is_ascii_punctuation()
            || matches!(letter, '\u{2010}'..='\u{2027}' | '\u{2030}'..='\u{205e}' | '\u{3001}'..='\u{3003}'
                | '\u{3008}'..='\u{3011}' | '\u{4e00}'..='\u{9fff}' | '\u{3400}'..='\u{4dbf}' | '«' | '»' | '¿' | '¡' | '·');
        if letter.is_whitespace() || letter.is_control() || alone {
            if !word.is_empty() {
                words.push(std::mem::take(&mut word));
            }
            if alone {
                words.push(letter.to_string());
            }
        } else {
            word.push(letter);
        }
    }
    if !word.is_empty() {
        words.push(word);
    }
    words
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn a_text_is_the_mean_of_its_pieces() {
        let words = ["[UNK]", "harbour", "clos", "##es", "cafe", "."].join("\n");
        let mut vectors = vec![0.0_f32; 6 * DIMS];
        for piece in 0..6 {
            vectors[piece * DIMS + piece] = 1.0;
        }
        let mut file = 2_u64.to_le_bytes().to_vec();
        file.extend(b"{}");
        file.extend(vectors.iter().flat_map(|value| value.to_le_bytes()));
        let model = BuiltInModel::read(&words, &file).unwrap();
        let known = |text: &str| -> Vec<usize> {
            let vector = model.embed(text);
            (0..6).filter(|at| vector[*at] > 0.0).collect()
        };
        assert_eq!(known("The Harbour closes."), [1, 2, 3, 5]);
        assert_eq!(known("Café closing"), [4]);
        assert!(known("").is_empty());
        assert!((model.embed("harbour cafe")[1] - 0.5_f32.sqrt()).abs() < 1e-6);
        assert!(BuiltInModel::read("one\ntwo", &file).is_err());
    }
}
