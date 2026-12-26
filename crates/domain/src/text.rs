//! What a file's bytes say, whatever encoding it was saved in (V0.14.38).

use std::borrow::Cow;

use chardetng::{EncodingDetector, Iso2022JpDetection, Utf8Detection};
use encoding_rs::{Encoding, UTF_16BE, UTF_16LE};

/// The text of a file, or none when its bytes are not text. UTF-8 first; then what a mark at the start says, UTF-16 without a mark,
/// and at last a guess among the older encodings (Windows-1252, Shift-JIS and others), which a very short text can mislead.
pub fn decode_text(bytes: &[u8]) -> Option<Cow<'_, str>> {
    if let Some((encoding, mark)) = Encoding::for_bom(bytes) {
        return Some(encoding.decode_without_bom_handling(&bytes[mark..]).0);
    }
    if bytes.contains(&0) {
        return wide_without_mark(bytes).map(|encoding| encoding.decode_without_bom_handling(bytes).0);
    }
    match std::str::from_utf8(bytes) {
        Ok(text) => return Some(Cow::Borrowed(text)),
        // Only the last character is cut, as in the first part of a long file.
        Err(error) if error.error_len().is_none() && error.valid_up_to() > 0 => {
            return std::str::from_utf8(&bytes[..error.valid_up_to()])
                .ok()
                .map(Cow::Borrowed);
        }
        Err(_) => {}
    }
    let is_control = |byte: &u8| *byte < 0x20 && !matches!(byte, b'\t' | b'\n' | b'\r' | 0x0c);
    if bytes.iter().any(is_control) {
        return None;
    }
    let mut detector = EncodingDetector::new(Iso2022JpDetection::Deny);
    detector.feed(bytes, true);
    let encoding = detector.guess(None, Utf8Detection::Deny);
    Some(encoding.decode_without_bom_handling(bytes).0)
}

/// The same, with the marks of what cannot be read for a file that is not text.
pub fn decode_text_lossy(bytes: &[u8]) -> Cow<'_, str> {
    decode_text(bytes).unwrap_or_else(|| String::from_utf8_lossy(bytes))
}

/// Western text in UTF-16 has a zero in most of its pairs, always on the same side.
fn wide_without_mark(bytes: &[u8]) -> Option<&'static Encoding> {
    let pairs = bytes[..bytes.len().min(8192)].as_chunks::<2>().0;
    let zeros = |side: usize| pairs.iter().filter(|pair| pair[side] == 0).count();
    match (zeros(0), zeros(1)) {
        (0, low) if low * 2 > pairs.len() => Some(UTF_16LE),
        (high, 0) if high * 2 > pairs.len() => Some(UTF_16BE),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_text_shows_its_accents() {
        let french = "Procès-verbal de la réunion : le café coûte 2 €, où est passé l'été ?";
        let old = encoding_rs::WINDOWS_1252.encode(french).0;
        let wide: Vec<u8> = french.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let marked = [
            &[0xfe, 0xff],
            &french.encode_utf16().flat_map(u16::to_be_bytes).collect::<Vec<_>>()[..],
        ]
        .concat();
        let russian = "Протокол собрания: кран не работает";
        for (bytes, text) in [
            (french.as_bytes(), french),
            (&old, french),
            (&wide, french),
            (&marked, french),
            (&encoding_rs::WINDOWS_1251.encode(russian).0, russian),
            ("\u{feff}été".as_bytes(), "été"),
            (&"été".as_bytes()[..4], "ét"),
        ] {
            assert_eq!(decode_text(bytes).as_deref(), Some(text));
        }
        assert_eq!(decode_text(&[0, 159, 146, 150]), None);
        assert_eq!(decode_text(&[0x89, b'P', 1, 2, 0xff]), None);
    }
}
