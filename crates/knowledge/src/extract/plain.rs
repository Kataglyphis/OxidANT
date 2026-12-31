//! Bytes to text: Unicode with or without its mark, else Windows-1252, the old German default.

use encoding_rs::{UTF_16BE, UTF_16LE, UTF_8, WINDOWS_1252};

use super::Refusal;

pub fn decode(bytes: &[u8]) -> Result<String, Refusal> {
    if let Some((encoding, mark)) = encoding_rs::Encoding::for_bom(bytes) {
        return Ok(encoding
            .decode_without_bom_handling(&bytes[mark..])
            .0
            .into_owned());
    }
    if bytes.contains(&0) {
        return utf16_without_mark(bytes).ok_or_else(|| Refusal::broken("not a text file"));
    }
    let (text, _, failed) = UTF_8.decode(bytes);
    if !failed {
        return Ok(text.into_owned());
    }
    Ok(WINDOWS_1252.decode(bytes).0.into_owned())
}

/// Latin letters in UTF-16 have a zero in every second byte, always on the same side; a program's file has not.
fn utf16_without_mark(bytes: &[u8]) -> Option<String> {
    let head = &bytes[..bytes.len().min(4_096) & !1];
    let zeros = |offset: usize| {
        head.iter()
            .skip(offset)
            .step_by(2)
            .filter(|b| **b == 0)
            .count()
    };
    let (even, odd, half) = (zeros(0), zeros(1), head.len() / 2);
    let encoding = match (even, odd) {
        (0, odd) if odd * 10 > half * 8 => UTF_16LE,
        (even, 0) if even * 10 > half * 8 => UTF_16BE,
        _ => return None,
    };
    Some(encoding.decode_without_bom_handling(bytes).0.into_owned())
}
