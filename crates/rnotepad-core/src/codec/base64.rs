//! Base64 (RFC 4648) with the standard and URL-safe alphabets.
//!
//! Decoding is deliberately tolerant: ASCII whitespace is ignored and padding
//! may be missing, because tokens copied from logs or URLs often lose both.

use ::base64::engine::general_purpose::{
    GeneralPurpose, GeneralPurposeConfig, STANDARD, URL_SAFE_NO_PAD,
};
use ::base64::engine::DecodePaddingMode;
use ::base64::{alphabet, DecodeError, Engine};

use super::CodecError;

/// Decoding accepts input with or without padding.
const DECODE_CONFIG: GeneralPurposeConfig =
    GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent);

/// Standard alphabet, tolerant on padding.
const TOLERANT_STANDARD: GeneralPurpose = GeneralPurpose::new(&alphabet::STANDARD, DECODE_CONFIG);

/// URL-safe alphabet, tolerant on padding.
const TOLERANT_URL_SAFE: GeneralPurpose = GeneralPurpose::new(&alphabet::URL_SAFE, DECODE_CONFIG);

/// Encodes `input` with the standard or the URL-safe alphabet.
///
/// The standard alphabet keeps its `=` padding; the URL-safe variant omits it
/// so the result can be placed in a URL or a file name unchanged.
pub(super) fn encode(input: &str, url_safe: bool) -> String {
    if url_safe {
        URL_SAFE_NO_PAD.encode(input)
    } else {
        STANDARD.encode(input)
    }
}

/// Decodes `input`, ignoring ASCII whitespace and accepting missing padding.
pub(super) fn decode(input: &str, url_safe: bool) -> Result<Vec<u8>, CodecError> {
    let (filtered, offsets) = strip_whitespace(input);
    let engine = if url_safe {
        &TOLERANT_URL_SAFE
    } else {
        &TOLERANT_STANDARD
    };
    engine
        .decode(&filtered)
        .map_err(|error| CodecError::InvalidChar {
            offset: source_offset(&error, &offsets, input.len()),
        })
}

/// Removes ASCII whitespace and records the source offset of every kept byte.
///
/// The mapping is what lets a decode error point at the original buffer even
/// though the engine only sees the filtered input.
fn strip_whitespace(input: &str) -> (Vec<u8>, Vec<usize>) {
    let mut filtered = Vec::with_capacity(input.len());
    let mut offsets = Vec::with_capacity(input.len());
    for (offset, byte) in input.bytes().enumerate() {
        if byte.is_ascii_whitespace() {
            continue;
        }
        filtered.push(byte);
        offsets.push(offset);
    }
    (filtered, offsets)
}

/// Source byte offset of a decoder error.
///
/// Length errors report the position just past the input, which is where the
/// remaining symbols are missing.
fn source_offset(error: &DecodeError, offsets: &[usize], input_len: usize) -> usize {
    let index = match error {
        DecodeError::InvalidByte(index, _)
        | DecodeError::InvalidLastSymbol(index, _)
        | DecodeError::InvalidLength(index) => Some(*index),
        DecodeError::InvalidPadding => None,
    };
    index
        .and_then(|index| offsets.get(index).copied())
        .unwrap_or(input_len)
}
