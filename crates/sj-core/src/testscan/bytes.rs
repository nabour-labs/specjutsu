//! A test file's bytes as text and back, so that editing one that isn't UTF-8 changes no byte the
//! edit didn't mean to (SPEC-118, IDS-063).

use anyhow::{ensure, Result};

/// `bytes` as text, with each sequence that isn't UTF-8 decoded as one U+FFFD.
pub fn decode(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// The bytes of `edited`, an edit of `decode(original)`: its n-th U+FFFD gets back what the
/// n-th one stood for in `original`, a sequence that isn't UTF-8 or a U+FFFD itself. Errors
/// when the edit changed how many there are.
pub fn encode(original: &[u8], edited: &str) -> Result<Vec<u8>> {
    const REPLACEMENT: char = char::REPLACEMENT_CHARACTER;
    let mut stood_for: Vec<&[u8]> = Vec::new();
    for chunk in original.utf8_chunks() {
        let valid = chunk.valid().match_indices(REPLACEMENT);
        stood_for.extend(valid.map(|(_, s)| s.as_bytes()));
        if !chunk.invalid().is_empty() {
            stood_for.push(chunk.invalid());
        }
    }
    let mut parts = edited.split(REPLACEMENT);
    ensure!(
        parts.clone().count() == stood_for.len() + 1,
        "the edit changed the number of bytes that aren't UTF-8"
    );
    let mut out = parts.next().unwrap_or_default().as_bytes().to_vec();
    for (bytes, part) in stood_for.into_iter().zip(parts) {
        out.extend_from_slice(bytes);
        out.extend_from_slice(part.as_bytes());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `original` with `from` replaced by `to` in its text.
    fn edit(original: &[u8], from: &str, to: &str) -> Vec<u8> {
        encode(original, &decode(original).replace(from, to)).unwrap()
    }

    #[test]
    fn bytes_that_arent_utf_8_are_kept() {
        assert_eq!(
            edit(b"\xfc a \xe9\xe8\n\xff", "a", "bb"),
            b"\xfc bb \xe9\xe8\n\xff"
        );
    }

    #[test]
    fn a_valid_replacement_character_keeps_its_place_among_them() {
        assert_eq!(
            edit(b"\xe9 a \xef\xbf\xbd\xfc a \xef\xbf\xbd", "a", "b"),
            b"\xe9 b \xef\xbf\xbd\xfc b \xef\xbf\xbd"
        );
    }

    #[test]
    fn a_truncated_multi_byte_sequence_is_kept_whole() {
        assert_eq!(
            edit(b"\xe2\x82 a \xf0\x9f\x98", "a", "b"),
            b"\xe2\x82 b \xf0\x9f\x98"
        );
    }

    #[test]
    fn a_changed_count_is_an_error() {
        assert!(encode(b"a\xe9b", "ab").is_err());
        assert!(encode(b"ab", "a\u{fffd}b").is_err());
    }
}
