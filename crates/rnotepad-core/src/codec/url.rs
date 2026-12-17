//! RFC 3986 percent encoding.
//!
//! Only the unreserved characters (`ALPHA / DIGIT / "-" / "." / "_" / "~"`)
//! stay literal; every other byte is written as an uppercase `%XX` escape of
//! its UTF-8 encoding.  `+` is an ordinary character, not a space, because
//! that convention belongs to form encoding rather than to RFC 3986.

use percent_encoding::{percent_decode_str, utf8_percent_encode, AsciiSet, CONTROLS};

use super::CodecError;

/// ASCII bytes that must be escaped.
///
/// [`percent_encoding::NON_ALPHANUMERIC`] cannot be used here: it would also
/// escape `-`, `.`, `_` and `~`, which RFC 3986 keeps literal.
const ENCODE_SET: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'!')
    .add(b'"')
    .add(b'#')
    .add(b'$')
    .add(b'%')
    .add(b'&')
    .add(b'\'')
    .add(b'(')
    .add(b')')
    .add(b'*')
    .add(b'+')
    .add(b',')
    .add(b'/')
    .add(b':')
    .add(b';')
    .add(b'<')
    .add(b'=')
    .add(b'>')
    .add(b'?')
    .add(b'@')
    .add(b'[')
    .add(b'\\')
    .add(b']')
    .add(b'^')
    .add(b'`')
    .add(b'{')
    .add(b'|')
    .add(b'}');

/// Percent-encodes `input` as UTF-8.
pub(super) fn encode(input: &str) -> String {
    utf8_percent_encode(input, ENCODE_SET).to_string()
}

/// Percent-decodes `input` into its raw bytes.
///
/// Escapes are validated before decoding so a malformed `%` sequence is
/// reported with the offset of the `%` itself rather than silently passing
/// through as literal text.
pub(super) fn decode(input: &str) -> Result<Vec<u8>, CodecError> {
    let bytes = input.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'%' {
            index += 1;
            continue;
        }
        if !is_hex_digit(bytes.get(index + 1)) || !is_hex_digit(bytes.get(index + 2)) {
            return Err(CodecError::InvalidPercentEscape { offset: index });
        }
        index += 3;
    }
    Ok(percent_decode_str(input).collect())
}

/// `true` when `byte` is one of the two hexadecimal digits of an escape.
fn is_hex_digit(byte: Option<&u8>) -> bool {
    byte.is_some_and(u8::is_ascii_hexdigit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_only_what_rfc_3986_requires() {
        assert_eq!(encode("a b"), "a%20b");
        assert_eq!(encode("a+b"), "a%2Bb");
        assert_eq!(encode("a/b?c=d&e"), "a%2Fb%3Fc%3Dd%26e");
        assert_eq!(encode("-._~"), "-._~");
        assert_eq!(encode("AZaz09"), "AZaz09");
        assert_eq!(encode("中"), "%E4%B8%AD");
    }

    #[test]
    fn decode_accepts_both_hex_cases() {
        assert_eq!(decode("a%2Fb").unwrap(), b"a/b");
        assert_eq!(decode("a%2fb").unwrap(), b"a/b");
        assert_eq!(decode("100%25").unwrap(), b"100%");
    }

    #[test]
    fn decode_reports_the_percent_offset() {
        assert_eq!(
            decode("ab%zz").unwrap_err(),
            CodecError::InvalidPercentEscape { offset: 2 }
        );
        assert_eq!(
            decode("é%").unwrap_err(),
            CodecError::InvalidPercentEscape { offset: 2 }
        );
    }
}
