//! Java's charsets for `BytesToString`: `Charset.forName` and the decoding
//! `new String(byte[], int, int, String)` does, as OpenJDK 19 behaves
//! (`jdk-19.0.2+7`, the recording machine's JDK). Part of the B4J profile,
//! like `number.rs`.
//!
//! Only the three charsets `String` decodes itself are known: UTF-8,
//! US-ASCII and ISO-8859-1, under their JDK names and aliases
//! (`make/data/charsetmapping/charsets`). Another charset of the JDK
//! (`charset_names.txt`) passes the lookup, as in Java, and the array
//! and range are checked; then a slice with bytes stops the program
//! rather than being decoded differently, and an empty one is `""`. Any
//! other legal name is unknown to Java too.
//!
//! The UTF-8 decoder is FerroBASIC's own, written from the Unicode
//! standard's well-formed sequences (Table 3-7) and its practice of one
//! U+FFFD per maximal subpart, with the one difference Java shows: it
//! takes `ED A0`–`ED BF` as the start of a sequence, and replaces the
//! surrogate the three bytes encode with one U+FFFD.

use crate::value::{Exc, NOT_SUPPORTED, UNSUPPORTED_ENCODING, try_grow_text};

/// A charset `String` decodes itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Charset {
    Utf8,
    UsAscii,
    Latin1,
    /// Another charset of the JDK, by the name the program gave: Java
    /// would decode with it, which FerroBASIC cannot do yet.
    Jdk(String),
}

const UTF_8: &[&str] = &["UTF-8", "UTF8", "unicode-1-1-utf-8"];
const US_ASCII: &[&str] = &[
    "US-ASCII",
    "iso-ir-6",
    "ANSI_X3.4-1986",
    "ISO_646.irv:1991",
    "ASCII",
    "ISO646-US",
    "us",
    "IBM367",
    "cp367",
    "csASCII",
    "646",
    "iso_646.irv:1983",
    "ANSI_X3.4-1968",
    "ascii7",
];
const ISO_8859_1: &[&str] = &[
    "ISO-8859-1",
    "iso-ir-100",
    "ISO_8859-1",
    "latin1",
    "l1",
    "IBM819",
    "cp819",
    "csISOLatin1",
    "819",
    "IBM-819",
    "ISO8859_1",
    "ISO_8859-1:1987",
    "ISO_8859_1",
    "8859_1",
    "ISO8859-1",
];

/// `String.lookupCharset`: `Charset.forName`, whose names and aliases
/// match whatever their case; an illegal name, or one no charset of the
/// JDK has, raises `UnsupportedEncodingException` with the name as its
/// message.
pub fn lookup(name: &str) -> Result<Charset, Exc> {
    let in_jdk = || {
        include_str!("charset_names.txt")
            .lines()
            .filter(|line| !line.starts_with('#'))
            .any(|n| n.eq_ignore_ascii_case(name))
    };
    let is = |names: &[&str]| names.iter().any(|n| n.eq_ignore_ascii_case(name));
    if is(UTF_8) {
        Ok(Charset::Utf8)
    } else if is(US_ASCII) {
        Ok(Charset::UsAscii)
    } else if is(ISO_8859_1) {
        Ok(Charset::Latin1)
    } else if !is_legal_name(name) || !in_jdk() {
        Err(Exc::new(UNSUPPORTED_ENCODING, name))
    } else {
        Ok(Charset::Jdk(name.to_string()))
    }
}

/// `Charset.checkName`: a letter or digit, then letters, digits and
/// `-+:_.`. No charset has another name.
fn is_legal_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && chars.all(|c| c.is_ascii_alphanumeric() || "-+:_.".contains(c))
}

const REPL: u16 = 0xfffd;

/// Decodes `bytes` as `new String(bytes, …, charset)` does: malformed
/// input becomes U+FFFD (recorded: `level1/bytes_invalid_sequences`).
/// Another JDK charset decodes nothing to `""`, and stops the program on
/// any byte.
pub fn decode(charset: &Charset, bytes: &[i8]) -> Result<Vec<u16>, Exc> {
    let mut out = Vec::new();
    if bytes.is_empty() {
        return Ok(out);
    }
    try_grow_text(&mut out, bytes.len())?;
    match charset {
        Charset::Latin1 => out.extend(bytes.iter().map(|&b| b as u8 as u16)),
        Charset::UsAscii => out.extend(bytes.iter().map(|&b| match b {
            0.. => b as u16,
            _ => REPL,
        })),
        // UTF-8 never gives more UTF-16 units than bytes.
        Charset::Utf8 => decode_utf8(bytes, &mut out),
        Charset::Jdk(name) => {
            return Err(Exc::new(
                NOT_SUPPORTED,
                format!(
                    "the charset `{name}` is not supported yet: BytesToString knows \
                     UTF-8, US-ASCII and ISO-8859-1"
                ),
            ));
        }
    }
    Ok(out)
}

/// What a byte starts in UTF-8: how many continuation bytes follow it,
/// the range the first of them must fall in, and the payload bits of the
/// lead byte (Unicode Table 3-7). `None` for a byte that starts nothing.
/// `ED` accepts `A0`–`BF` as well, as Java does.
fn lead(b: u8) -> Option<(usize, std::ops::RangeInclusive<u8>, u32)> {
    let any = 0x80..=0xbf;
    Some(match b {
        0xc2..=0xdf => (1, any, u32::from(b & 0x1f)),
        0xe0 => (2, 0xa0..=0xbf, 0),
        0xe1..=0xef => (2, any, u32::from(b & 0x0f)),
        0xf0 => (3, 0x90..=0xbf, 0),
        0xf1..=0xf3 => (3, any, u32::from(b & 0x07)),
        0xf4 => (3, 0x80..=0x8f, u32::from(b & 0x07)),
        _ => return None,
    })
}

fn decode_utf8(bytes: &[i8], out: &mut Vec<u16>) {
    let byte = |k: usize| bytes.get(k).map(|&b| b as u8);
    let mut i = 0;
    while let Some(first) = byte(i) {
        if first < 0x80 {
            out.push(u16::from(first));
            i += 1;
            continue;
        }
        let Some((needed, second, mut code)) = lead(first) else {
            out.push(REPL);
            i += 1;
            continue;
        };
        // The longest prefix of a well-formed sequence: one replacement
        // stands for it when it is cut short.
        let mut taken = 1;
        while taken <= needed {
            let Some(b) = byte(i + taken) else {
                break;
            };
            let fits = if taken == 1 {
                second.contains(&b)
            } else {
                b & 0xc0 == 0x80
            };
            if !fits {
                break;
            }
            code = (code << 6) | u32::from(b & 0x3f);
            taken += 1;
        }
        i += taken;
        match char::from_u32(code) {
            Some(c) if taken == needed + 1 => {
                let mut units = [0; 2];
                out.extend_from_slice(c.encode_utf16(&mut units));
            }
            _ => out.push(REPL),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utf8(bytes: &[u8]) -> Vec<u16> {
        decode(
            &Charset::Utf8,
            &bytes.iter().map(|&b| b as i8).collect::<Vec<_>>(),
        )
        .unwrap()
    }

    #[test]
    fn names_and_aliases() {
        assert_eq!(lookup("utf-8").unwrap(), Charset::Utf8);
        assert_eq!(lookup("UTF8").unwrap(), Charset::Utf8);
        assert_eq!(lookup("ascii").unwrap(), Charset::UsAscii);
        assert_eq!(lookup("Latin1").unwrap(), Charset::Latin1);
        let e = lookup("no such").unwrap_err();
        assert_eq!(
            (e.kind, e.message.as_deref()),
            (UNSUPPORTED_ENCODING, Some("no such"))
        );
        assert_eq!(lookup("").unwrap_err().kind, UNSUPPORTED_ENCODING);
        // A legal name no JDK charset has is unknown to Java too, so a
        // program can catch it; a charset of the JDK is refused.
        let e = lookup("X-NO-SUCH-CHARSET").unwrap_err();
        assert_eq!(
            (e.kind, e.message.as_deref()),
            (UNSUPPORTED_ENCODING, Some("X-NO-SUCH-CHARSET"))
        );
        for name in [
            "windows-1252",
            "Cp1252",
            "UTF-16",
            "x-UTF-16LE-BOM",
            "Shift_JIS",
        ] {
            let charset = lookup(name).unwrap();
            assert_eq!(charset, Charset::Jdk(name.into()));
            assert_eq!(decode(&charset, &[]).unwrap(), []);
            assert_eq!(
                decode(&charset, &[65]).unwrap_err().kind,
                NOT_SUPPORTED,
                "{name}"
            );
        }
    }

    #[test]
    fn utf8_decodes_like_jdk_19() {
        // Recorded: `level1/bytes_invalid_sequences`.
        assert_eq!(utf8(&[0xc3, 0x28]), [0xfffd, 0x28]);
        assert_eq!(
            utf8("é€😀".as_bytes()),
            "é€😀".encode_utf16().collect::<Vec<_>>()
        );
        // An encoded surrogate: one replacement for all three bytes.
        assert_eq!(utf8(&[0xed, 0xa0, 0x80]), [0xfffd]);
        // Overlong forms.
        assert_eq!(utf8(&[0xc0, 0x80]), [0xfffd, 0xfffd]);
        assert_eq!(utf8(&[0xe0, 0x80, 0x80]), [0xfffd, 0xfffd, 0xfffd]);
        // A truncated sequence at the end: one replacement, then the end.
        assert_eq!(utf8(&[0x41, 0xe2, 0x82]), [0x41, 0xfffd]);
        assert_eq!(utf8(&[0xf0, 0x9f, 0x98]), [0xfffd]);
        // Beyond U+10FFFF.
        assert_eq!(
            utf8(&[0xf4, 0x90, 0x80, 0x80]),
            [0xfffd, 0xfffd, 0xfffd, 0xfffd]
        );
    }

    #[test]
    fn single_byte_charsets() {
        let bytes = [0x41i8, -1];
        assert_eq!(decode(&Charset::UsAscii, &bytes).unwrap(), [0x41, 0xfffd]);
        assert_eq!(decode(&Charset::Latin1, &bytes).unwrap(), [0x41, 0xff]);
    }
}
