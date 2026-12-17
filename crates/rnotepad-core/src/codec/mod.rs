//! Text codecs behind the Codec menu: Base64 and RFC 3986 percent encoding.
//!
//! Every operation works on a whole buffer.  Encoding cannot fail; decoding
//! reports [`CodecError`] with the byte offset of the first problem so the
//! caller can point the user at it instead of leaving the text untouched
//! without an explanation.

mod base64;
mod url;

use thiserror::Error;

/// One encoding offered by the Codec menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codec {
    /// RFC 4648 standard alphabet, padded output.
    Base64,
    /// RFC 4648 URL-safe alphabet (`-` and `_`), unpadded output.
    Base64Url,
    /// RFC 3986 percent encoding of UTF-8 bytes.
    Url,
}

/// The operations offered for every [`Codec`], in menu order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodecAction {
    Encode,
    Decode,
    Validate,
}

/// A decode failure.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CodecError {
    /// The input contains a character the selected alphabet does not define.
    #[error("invalid character at byte {offset}")]
    InvalidChar {
        /// Byte offset in the source buffer.
        offset: usize,
    },
    /// A `%` that is not followed by two hexadecimal digits.
    #[error("invalid percent escape at byte {offset}")]
    InvalidPercentEscape {
        /// Byte offset in the source buffer.
        offset: usize,
    },
    /// The decoded bytes are not valid UTF-8.
    #[error("decoded bytes are not valid UTF-8 (byte {offset})")]
    NonUtf8 {
        /// Byte offset in the decoded output, not in the source buffer.
        offset: usize,
    },
}

impl CodecError {
    /// Offset in the source buffer, when the failure points at one.
    ///
    /// [`Self::NonUtf8`] refers to the decoded output, which has no
    /// corresponding range in the buffer.
    #[must_use]
    pub fn source_offset(&self) -> Option<usize> {
        match self {
            Self::InvalidChar { offset } | Self::InvalidPercentEscape { offset } => Some(*offset),
            Self::NonUtf8 { .. } => None,
        }
    }
}

impl CodecAction {
    /// Every action in menu order.
    pub const ALL: [Self; 3] = [Self::Encode, Self::Decode, Self::Validate];
}

impl Codec {
    /// Every codec in menu order.
    pub const ALL: [Self; 3] = [Self::Base64, Self::Base64Url, Self::Url];

    /// Short name used in status messages.
    #[must_use]
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Base64 => "Base64",
            Self::Base64Url => "Base64 URL-safe",
            Self::Url => "URL",
        }
    }

    /// Full menu label of one action.
    #[must_use]
    pub fn label(self, action: CodecAction) -> &'static str {
        match (self, action) {
            (Self::Base64, CodecAction::Encode) => "Base64 Encode",
            (Self::Base64, CodecAction::Decode) => "Base64 Decode",
            (Self::Base64, CodecAction::Validate) => "Validate Base64",
            (Self::Base64Url, CodecAction::Encode) => "Base64 URL-safe Encode",
            (Self::Base64Url, CodecAction::Decode) => "Base64 URL-safe Decode",
            (Self::Base64Url, CodecAction::Validate) => "Validate Base64 URL-safe",
            (Self::Url, CodecAction::Encode) => "URL Encode",
            (Self::Url, CodecAction::Decode) => "URL Decode",
            (Self::Url, CodecAction::Validate) => "Validate URL Encoding",
        }
    }

    /// Encodes `input`; encoding cannot fail.
    #[must_use]
    pub fn encode(self, input: &str) -> String {
        match self {
            Self::Base64 => base64::encode(input, false),
            Self::Base64Url => base64::encode(input, true),
            Self::Url => url::encode(input),
        }
    }

    /// Decodes `input` back to UTF-8 text.
    pub fn decode(self, input: &str) -> Result<String, CodecError> {
        let bytes = match self {
            Self::Base64 => base64::decode(input, false)?,
            Self::Base64Url => base64::decode(input, true)?,
            Self::Url => url::decode(input)?,
        };
        decode_utf8(bytes)
    }

    /// Verifies that `input` is a complete encoded value.
    ///
    /// Returns the decoded byte length so the caller can report it.
    pub fn validate(self, input: &str) -> Result<usize, CodecError> {
        let bytes = match self {
            Self::Base64 => base64::decode(input, false)?,
            Self::Base64Url => base64::decode(input, true)?,
            Self::Url => url::decode(input)?,
        };
        let length = bytes.len();
        decode_utf8(bytes)?;
        Ok(length)
    }
}

/// Converts decoded bytes to text, reporting the first invalid offset.
fn decode_utf8(bytes: Vec<u8>) -> Result<String, CodecError> {
    String::from_utf8(bytes).map_err(|error| CodecError::NonUtf8 {
        offset: error.utf8_error().valid_up_to(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const RFC_4648_VECTORS: [(&str, &str); 7] = [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
        ("fooba", "Zm9vYmE="),
        ("foobar", "Zm9vYmFy"),
    ];

    #[test]
    fn base64_matches_rfc_4648_vectors() {
        for (plain, encoded) in RFC_4648_VECTORS {
            assert_eq!(Codec::Base64.encode(plain), encoded);
            assert_eq!(Codec::Base64.decode(encoded).unwrap(), plain);
        }
    }

    #[test]
    fn base64_url_safe_uses_its_own_alphabet_without_padding() {
        // The UTF-8 bytes of U+00FF U+00FE hold the bit patterns of '/' and '_'.
        let text = "\u{00ff}\u{00fe}";
        assert_eq!(Codec::Base64.encode(text), "w7/Dvg==");
        assert_eq!(Codec::Base64Url.encode(text), "w7_Dvg");
        assert_eq!(Codec::Base64Url.decode("w7_Dvg").unwrap(), text);
    }

    #[test]
    fn base64_decode_ignores_whitespace_and_missing_padding() {
        assert_eq!(Codec::Base64.decode("Zm9v\nYmFy").unwrap(), "foobar");
        assert_eq!(Codec::Base64.decode(" Zm8 ").unwrap(), "fo");
    }

    #[test]
    fn base64_decode_reports_the_source_offset() {
        let error = Codec::Base64.decode("Zm9v\n*").unwrap_err();
        assert_eq!(error, CodecError::InvalidChar { offset: 5 });
        assert_eq!(error.source_offset(), Some(5));
    }

    #[test]
    fn base64_decode_rejects_non_utf8_output() {
        // "/w==" decodes to the single byte 0xFF, which is not UTF-8.
        let error = Codec::Base64.decode("/w==").unwrap_err();
        assert_eq!(error, CodecError::NonUtf8 { offset: 0 });
        assert_eq!(error.source_offset(), None);
    }

    #[test]
    fn url_encode_keeps_only_the_unreserved_set() {
        assert_eq!(Codec::Url.encode("a b"), "a%20b");
        assert_eq!(Codec::Url.encode("-._~"), "-._~");
        assert_eq!(Codec::Url.encode("a+b"), "a%2Bb");
        assert_eq!(Codec::Url.encode("中"), "%E4%B8%AD");
    }

    #[test]
    fn url_decode_is_case_insensitive_and_keeps_plus_literal() {
        assert_eq!(Codec::Url.decode("a%20b").unwrap(), "a b");
        assert_eq!(Codec::Url.decode("a%2bb").unwrap(), "a+b");
        assert_eq!(Codec::Url.decode("a+b").unwrap(), "a+b");
        assert_eq!(Codec::Url.decode("%E4%B8%AD").unwrap(), "中");
    }

    #[test]
    fn url_decode_reports_invalid_escapes() {
        assert_eq!(
            Codec::Url.decode("ab%zz").unwrap_err(),
            CodecError::InvalidPercentEscape { offset: 2 }
        );
        assert_eq!(
            Codec::Url.decode("ab%4").unwrap_err(),
            CodecError::InvalidPercentEscape { offset: 2 }
        );
    }

    #[test]
    fn validate_returns_the_decoded_length() {
        assert_eq!(Codec::Base64.validate("Zm9vYmFy").unwrap(), 6);
        assert_eq!(Codec::Url.validate("a%20b").unwrap(), 3);
        assert!(Codec::Base64.validate("*").is_err());
        assert!(Codec::Url.validate("%zz").is_err());
    }

    #[test]
    fn labels_cover_every_pair_in_menu_order() {
        let labels: Vec<&str> = Codec::ALL
            .into_iter()
            .flat_map(|codec| CodecAction::ALL.map(|action| codec.label(action)))
            .collect();
        assert_eq!(
            labels,
            [
                "Base64 Encode",
                "Base64 Decode",
                "Validate Base64",
                "Base64 URL-safe Encode",
                "Base64 URL-safe Decode",
                "Validate Base64 URL-safe",
                "URL Encode",
                "URL Decode",
                "Validate URL Encoding",
            ]
        );
    }
}
