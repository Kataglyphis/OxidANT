//! The Whisper vocabulary from tokenizer.json: byte-level BPE decoding and the special token ids.

use std::collections::{HashMap, HashSet};

use crate::Error;

/// The pieces and special tokens of a Whisper tokenizer.json.
pub struct Tokens {
    pieces: HashMap<u32, String>,
    specials: HashMap<String, u32>,
    special_ids: HashSet<u32>,
    byte_of: HashMap<char, u8>,
}

impl Tokens {
    /// Reads `model.vocab` and `added_tokens` from a Hugging Face tokenizer.json.
    pub fn parse(json: &str) -> Result<Self, Error> {
        let value: serde_json::Value = serde_json::from_str(json)
            .map_err(|err| Error::Model(format!("tokenizer.json: {err}")))?;
        let vocab = value
            .pointer("/model/vocab")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(|| Error::Model("tokenizer.json has no model.vocab".to_owned()))?;
        let pieces = vocab
            .iter()
            .filter_map(|(piece, id)| Some((u32::try_from(id.as_u64()?).ok()?, piece.clone())))
            .collect();
        let specials: HashMap<String, u32> = value
            .get("added_tokens")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|row| {
                let content = row.get("content")?.as_str()?.to_owned();
                let id = u32::try_from(row.get("id")?.as_u64()?).ok()?;
                Some((content, id))
            })
            .collect();
        let special_ids: HashSet<u32> = specials.values().copied().collect();
        Ok(Self {
            pieces,
            specials,
            special_ids,
            byte_of: byte_decoder(),
        })
    }

    /// The id of a special token such as `<|startoftranscript|>`.
    pub fn special(&self, content: &str) -> Option<u32> {
        self.specials.get(content).copied()
    }

    /// The ids of the language tokens such as `<|en|>`, in id order.
    pub fn language_ids(&self) -> Vec<u32> {
        let mut ids: Vec<u32> = self
            .specials
            .iter()
            .filter(|(content, _)| is_language(content))
            .map(|(_, &id)| id)
            .collect();
        ids.sort_unstable();
        ids
    }

    /// The text of the ids; special and unknown ids add nothing.
    pub fn decode(&self, ids: &[u32]) -> String {
        let bytes: Vec<u8> = ids
            .iter()
            .filter(|id| !self.special_ids.contains(id))
            .filter_map(|id| self.pieces.get(id))
            .flat_map(|piece| piece.chars().filter_map(|c| self.byte_of.get(&c).copied()))
            .collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

/// `<|xx|>` or `<|xxx|>` with lowercase letters: a language, not a task or a timestamp.
fn is_language(content: &str) -> bool {
    content
        .strip_prefix("<|")
        .and_then(|rest| rest.strip_suffix("|>"))
        .is_some_and(|code| {
            (2..=3).contains(&code.len()) && code.bytes().all(|b| b.is_ascii_lowercase())
        })
}

/// GPT-2's byte-to-character table, inverted: the byte each character of a piece stands for.
fn byte_decoder() -> HashMap<char, u8> {
    let mut bytes: Vec<u8> = (b'!'..=b'~')
        .chain(0xA1..=0xAC)
        .chain(0xAE..=0xFF)
        .collect();
    let mut chars: Vec<u32> = bytes.iter().map(|&b| u32::from(b)).collect();
    let mut shifted = 0;
    for byte in 0..=u8::MAX {
        if !bytes.contains(&byte) {
            bytes.push(byte);
            chars.push(256 + shifted);
            shifted += 1;
        }
    }
    bytes
        .into_iter()
        .zip(chars)
        .filter_map(|(byte, c)| char::from_u32(c).map(|c| (c, byte)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
        "model": {"vocab": {"Ġhi": 5, "!": 6, "Ã¤": 9, "<|endoftext|>": 50257}},
        "added_tokens": [
            {"id": 50257, "content": "<|endoftext|>"},
            {"id": 50259, "content": "<|en|>"},
            {"id": 50260, "content": "<|de|>"},
            {"id": 50261, "content": "<|transcribe|>"}
        ]
    }"#;

    #[test]
    fn byte_level_pieces_decode_to_utf8() {
        let tokens = Tokens::parse(SAMPLE).unwrap();
        assert_eq!(tokens.decode(&[5, 6]), " hi!");
        assert_eq!(tokens.decode(&[9]), "ä");
        assert_eq!(tokens.decode(&[5, 50257, 7]), " hi");
    }

    #[test]
    fn special_and_language_ids_come_from_the_added_tokens() {
        let tokens = Tokens::parse(SAMPLE).unwrap();
        assert_eq!(tokens.special("<|en|>"), Some(50259));
        assert_eq!(tokens.special("<|missing|>"), None);
        assert_eq!(tokens.language_ids(), vec![50259, 50260]);
    }

    #[test]
    fn a_file_without_a_vocabulary_is_refused() {
        assert!(matches!(Tokens::parse("{}"), Err(Error::Model(_))));
        assert!(matches!(Tokens::parse("not json"), Err(Error::Model(_))));
    }
}
