//! Java's charsets for `BytesToString`: `Charset.forName` and the decoding
//! `new String(byte[], int, int, String)` does, as in OpenJDK 19
//! (`java/lang/String.java` at `jdk-19.0.2+7`, the recording machine's
//! JDK). Part of the B4J profile, like `number.rs`.
//!
//! Only the three charsets `String` decodes itself are known: UTF-8,
//! US-ASCII and ISO-8859-1, under their JDK names and aliases
//! (`make/data/charsetmapping/charsets`). Another legal name may be a
//! charset of the JDK that FerroBASIC does not have yet: it is refused at
//! run time rather than decoded differently.

use crate::value::{Exc, NOT_SUPPORTED, UNSUPPORTED_ENCODING};

/// A charset `String` decodes itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Charset {
    Utf8,
    UsAscii,
    Latin1,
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
/// match whatever their case; an illegal or unknown name raises
/// `UnsupportedEncodingException` with the name as its message.
pub fn lookup(name: &str) -> Result<Charset, Exc> {
    let is = |names: &[&str]| names.iter().any(|n| n.eq_ignore_ascii_case(name));
    if is(UTF_8) {
        Ok(Charset::Utf8)
    } else if is(US_ASCII) {
        Ok(Charset::UsAscii)
    } else if is(ISO_8859_1) {
        Ok(Charset::Latin1)
    } else if !is_legal_name(name) {
        Err(Exc::new(UNSUPPORTED_ENCODING, name))
    } else {
        Err(Exc::new(
            NOT_SUPPORTED,
            format!(
                "the charset `{name}` is not supported yet: BytesToString knows \
                 UTF-8, US-ASCII and ISO-8859-1"
            ),
        ))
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
pub fn decode(charset: Charset, bytes: &[i8]) -> Vec<u16> {
    match charset {
        Charset::Latin1 => bytes.iter().map(|&b| b as u8 as u16).collect(),
        Charset::UsAscii => bytes
            .iter()
            .map(|&b| if b >= 0 { b as u16 } else { REPL })
            .collect(),
        Charset::Utf8 => decode_utf8(bytes),
    }
}

fn is_not_continuation(b: i32) -> bool {
    (b & 0xc0) != 0x80
}

fn is_malformed3(b1: i32, b2: i32, b3: i32) -> bool {
    (b1 == 0xe0u8 as i8 as i32 && (b2 & 0xe0) == 0x80) || (b2 & 0xc0) != 0x80 || (b3 & 0xc0) != 0x80
}

fn is_malformed3_2(b1: i32, b2: i32) -> bool {
    (b1 == 0xe0u8 as i8 as i32 && (b2 & 0xe0) == 0x80) || (b2 & 0xc0) != 0x80
}

fn is_malformed4(b2: i32, b3: i32, b4: i32) -> bool {
    (b2 & 0xc0) != 0x80 || (b3 & 0xc0) != 0x80 || (b4 & 0xc0) != 0x80
}

/// `b1` and `b2` unsigned.
fn is_malformed4_2(b1: i32, b2: i32) -> bool {
    (b1 == 0xf0 && !(0x90..=0xbf).contains(&b2))
        || (b1 == 0xf4 && (b2 & 0xf0) != 0x80)
        || (b2 & 0xc0) != 0x80
}

fn is_malformed4_3(b3: i32) -> bool {
    (b3 & 0xc0) != 0x80
}

/// The bytes a malformed 3-byte sequence at `sp` takes.
fn malformed3(src: &[i8], sp: usize) -> usize {
    let b1 = src[sp] as i32;
    let b2 = src[sp + 1] as i32;
    if (b1 == 0xe0u8 as i8 as i32 && (b2 & 0xe0) == 0x80) || is_not_continuation(b2) {
        1
    } else {
        2
    }
}

/// The bytes a malformed 4-byte sequence at `sp` takes.
fn malformed4(src: &[i8], sp: usize) -> usize {
    let b1 = src[sp] as u8 as i32;
    let b2 = src[sp + 1] as u8 as i32;
    if b1 > 0xf4
        || (b1 == 0xf0 && !(0x90..=0xbf).contains(&b2))
        || (b1 == 0xf4 && (b2 & 0xf0) != 0x80)
        || is_not_continuation(b2)
    {
        return 1;
    }
    if is_not_continuation(src[sp + 2] as i32) {
        return 2;
    }
    3
}

/// `String.decodeUTF8_UTF16` with replacement, step for step.
fn decode_utf8(src: &[i8]) -> Vec<u16> {
    let mut dst = Vec::with_capacity(src.len());
    let sl = src.len();
    let mut sp = 0;
    while sp < sl {
        let b1 = src[sp] as i32;
        sp += 1;
        if b1 >= 0 {
            dst.push(b1 as u16);
        } else if (b1 >> 5) == -2 && (b1 & 0x1e) != 0 {
            if sp < sl {
                let b2 = src[sp] as i32;
                sp += 1;
                if is_not_continuation(b2) {
                    dst.push(REPL);
                    sp -= 1;
                } else {
                    dst.push((((b1 & 0x1f) << 6) | (b2 & 0x3f)) as u16);
                }
                continue;
            }
            dst.push(REPL);
            break;
        } else if (b1 >> 4) == -2 {
            if sp + 1 < sl {
                let b2 = src[sp] as i32;
                let b3 = src[sp + 1] as i32;
                sp += 2;
                if is_malformed3(b1, b2, b3) {
                    dst.push(REPL);
                    sp -= 3;
                    sp += malformed3(src, sp);
                } else {
                    let c = (((b1 & 0x0f) << 12) | ((b2 & 0x3f) << 6) | (b3 & 0x3f)) as u16;
                    dst.push(if (0xd800..=0xdfff).contains(&c) {
                        REPL
                    } else {
                        c
                    });
                }
                continue;
            }
            if sp < sl && is_malformed3_2(b1, src[sp] as i32) {
                dst.push(REPL);
                continue;
            }
            dst.push(REPL);
            break;
        } else if (b1 >> 3) == -2 {
            if sp + 2 < sl {
                let b2 = src[sp] as i32;
                let b3 = src[sp + 1] as i32;
                let b4 = src[sp + 2] as i32;
                sp += 3;
                let uc =
                    ((b1 & 0x07) << 18) | ((b2 & 0x3f) << 12) | ((b3 & 0x3f) << 6) | (b4 & 0x3f);
                // `decode4` keeps the bits above the payload when the
                // bytes are not continuations, but `isMalformed4` is true
                // then, so only well-formed bytes reach the range check.
                if is_malformed4(b2, b3, b4) || !(0x10000..=0x10ffff).contains(&uc) {
                    dst.push(REPL);
                    sp -= 4;
                    sp += malformed4(src, sp);
                } else {
                    let v = uc - 0x10000;
                    dst.push((0xd800 + (v >> 10)) as u16);
                    dst.push((0xdc00 + (v & 0x3ff)) as u16);
                }
                continue;
            }
            let b1 = b1 & 0xff;
            if b1 > 0xf4 || (sp < sl && is_malformed4_2(b1, src[sp] as u8 as i32)) {
                dst.push(REPL);
                continue;
            }
            sp += 1;
            dst.push(REPL);
            if sp < sl && is_malformed4_3(src[sp] as i32) {
                continue;
            }
            break;
        } else {
            dst.push(REPL);
        }
    }
    dst
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utf8(bytes: &[u8]) -> Vec<u16> {
        decode(
            Charset::Utf8,
            &bytes.iter().map(|&b| b as i8).collect::<Vec<_>>(),
        )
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
        assert_eq!(lookup("windows-1252").unwrap_err().kind, NOT_SUPPORTED);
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
        assert_eq!(decode(Charset::UsAscii, &bytes), [0x41, 0xfffd]);
        assert_eq!(decode(Charset::Latin1, &bytes), [0x41, 0xff]);
    }
}
