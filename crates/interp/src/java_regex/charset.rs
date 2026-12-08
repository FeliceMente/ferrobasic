//! Which code points a character test accepts: literal characters with
//! or without case, ranges, the escapes `\d \w \s \h \v`, POSIX and
//! Unicode properties, and the classes built from them.

use crate::case_mapping::{Gc, general_category, lower, upper};
use crate::value::Exc;

use super::not_supported;

/// A test of one code point.
#[derive(Debug, Clone)]
pub(super) enum Pred {
    Range(u32, u32),
    /// An ASCII letter under `CASE_INSENSITIVE`: either case of it.
    AsciiCase(u32, u32),
    /// A character under `CASE_INSENSITIVE | UNICODE_CASE`, held as its
    /// folded form (the lower case of its upper case).
    UnicodeCase(u32),
    /// A range under `CASE_INSENSITIVE`: the character, or its upper or
    /// lower case, is in it (ASCII cases only without `UNICODE_CASE`).
    RangeCase {
        lo: u32,
        hi: u32,
        unicode: bool,
    },
    /// The general categories whose bits are set.
    Categories(u32),
    Named(Named),
    Union(Vec<Pred>),
    And(Box<Pred>, Box<Pred>),
    Not(Box<Pred>),
}

/// The tests that are neither a range nor a set of categories.
#[derive(Debug, Clone, Copy)]
pub(super) enum Named {
    Digit,
    Word,
    Space,
    HorizontalSpace,
    VerticalSpace,
    /// `.`: everything but the line terminators.
    Dot {
        unix: bool,
    },
    AsciiPunct,
    AsciiXDigit,
    JavaWhitespace,
    JavaIdentifierIgnorable,
    JavaIdentifierStart,
    JavaIdentifierPart,
}

fn bit(gc: Gc) -> u32 {
    1 << gc as u32
}

const LETTERS: u32 = 0b11111; // Lu Ll Lt Lm Lo
const CASED: u32 = 0b111; // Lu Ll Lt

fn category_mask(name: &str) -> Option<u32> {
    use Gc::*;
    let all: [(Gc, &str); 30] = [
        (Lu, "Lu"),
        (Ll, "Ll"),
        (Lt, "Lt"),
        (Lm, "Lm"),
        (Lo, "Lo"),
        (Mn, "Mn"),
        (Mc, "Mc"),
        (Me, "Me"),
        (Nd, "Nd"),
        (Nl, "Nl"),
        (No, "No"),
        (Pc, "Pc"),
        (Pd, "Pd"),
        (Ps, "Ps"),
        (Pe, "Pe"),
        (Pi, "Pi"),
        (Pf, "Pf"),
        (Po, "Po"),
        (Sm, "Sm"),
        (Sc, "Sc"),
        (Sk, "Sk"),
        (So, "So"),
        (Zs, "Zs"),
        (Zl, "Zl"),
        (Zp, "Zp"),
        (Cc, "Cc"),
        (Cf, "Cf"),
        (Cs, "Cs"),
        (Co, "Co"),
        (Cn, "Cn"),
    ];
    if let Some(&(gc, _)) = all.iter().find(|(_, n)| *n == name) {
        return Some(bit(gc));
    }
    if name.len() == 1 {
        let mask = all
            .iter()
            .filter(|(_, n)| n.starts_with(name))
            .fold(0, |m, &(gc, _)| m | bit(gc));
        if mask != 0 {
            return Some(mask);
        }
    }
    match name {
        "LC" => Some(CASED),
        "LD" => Some(LETTERS | bit(Nd)),
        _ => None,
    }
}

fn ascii(lo: u8, hi: u8) -> Pred {
    Pred::Range(lo as u32, hi as u32)
}

fn union(items: Vec<Pred>) -> Pred {
    Pred::Union(items)
}

/// What a property name means, as `\p{name}` reads it without the `Is`
/// prefix or a `gc=` key: `Ok(None)` for a name Java does not know.
/// `ci` is `CASE_INSENSITIVE`, which widens the case properties.
pub(super) fn property(name: &str, ci: bool) -> Result<Option<Pred>, Exc> {
    if let Some(mask) = category_mask(name) {
        let mask = if ci && matches!(name, "Lu" | "Ll" | "Lt") {
            CASED
        } else {
            mask
        };
        return Ok(Some(Pred::Categories(mask)));
    }
    let letters = || union(vec![ascii(b'a', b'z'), ascii(b'A', b'Z')]);
    let p = match name {
        "L1" => Pred::Range(0, 0xFF),
        "all" => Pred::Range(0, 0x10FFFF),
        "ASCII" => ascii(0, 0x7F),
        "Lower" if ci => letters(),
        "Upper" if ci => letters(),
        "Lower" => ascii(b'a', b'z'),
        "Upper" => ascii(b'A', b'Z'),
        "Alpha" => letters(),
        "Digit" => ascii(b'0', b'9'),
        "Alnum" => union(vec![letters(), ascii(b'0', b'9')]),
        "Punct" => Pred::Named(Named::AsciiPunct),
        "Graph" => ascii(0x21, 0x7E),
        "Print" => ascii(0x20, 0x7E),
        "Blank" => union(vec![ascii(b' ', b' '), ascii(b'\t', b'\t')]),
        "Cntrl" => union(vec![ascii(0, 0x1F), ascii(0x7F, 0x7F)]),
        "XDigit" => Pred::Named(Named::AsciiXDigit),
        "Space" => union(vec![ascii(b' ', b' '), ascii(b'\t', b'\r')]),
        "javaDigit" => Pred::Categories(bit(Gc::Nd)),
        "javaLetter" => Pred::Categories(LETTERS),
        "javaLetterOrDigit" => Pred::Categories(LETTERS | bit(Gc::Nd)),
        "javaSpaceChar" => Pred::Categories(bit(Gc::Zs) | bit(Gc::Zl) | bit(Gc::Zp)),
        "javaTitleCase" if ci => Pred::Categories(CASED),
        "javaTitleCase" => Pred::Categories(bit(Gc::Lt)),
        "javaDefined" => Pred::Not(Box::new(Pred::Categories(bit(Gc::Cn)))),
        "javaISOControl" => union(vec![Pred::Range(0, 0x1F), Pred::Range(0x7F, 0x9F)]),
        "javaWhitespace" => Pred::Named(Named::JavaWhitespace),
        "javaIdentifierIgnorable" => Pred::Named(Named::JavaIdentifierIgnorable),
        "javaJavaIdentifierStart" => Pred::Named(Named::JavaIdentifierStart),
        "javaJavaIdentifierPart" => Pred::Named(Named::JavaIdentifierPart),
        "javaLowerCase"
        | "javaUpperCase"
        | "javaAlphabetic"
        | "javaIdeographic"
        | "javaMirrored"
        | "javaUnicodeIdentifierStart"
        | "javaUnicodeIdentifierPart" => {
            return Err(not_supported(&format!("the property \\p{{{name}}}")));
        }
        _ => return Ok(None),
    };
    Ok(Some(p))
}

/// The names that `\p{Is…}` reads as a Unicode binary property (Java
/// upper-cases them first), which would need more than the general
/// category.
pub(super) fn is_binary_property(name: &str) -> bool {
    const NAMES: &[&str] = &[
        "ALPHABETIC",
        "ASSIGNED",
        "CONTROL",
        "EMOJI",
        "EMOJI_PRESENTATION",
        "EMOJI_MODIFIER",
        "EMOJI_MODIFIER_BASE",
        "EMOJI_COMPONENT",
        "EXTENDED_PICTOGRAPHIC",
        "HEXDIGIT",
        "HEX_DIGIT",
        "IDEOGRAPHIC",
        "JOINCONTROL",
        "JOIN_CONTROL",
        "LETTER",
        "LOWERCASE",
        "NONCHARACTERCODEPOINT",
        "NONCHARACTER_CODE_POINT",
        "TITLECASE",
        "PUNCTUATION",
        "UPPERCASE",
        "WHITESPACE",
        "WHITE_SPACE",
        "WORD",
        // The POSIX names, which `Is` turns into their Unicode forms.
        "ALNUM",
        "ALPHA",
        "BLANK",
        "CNTRL",
        "DIGIT",
        "GRAPH",
        "LOWER",
        "PRINT",
        "PUNCT",
        "SPACE",
        "UPPER",
        "XDIGIT",
    ];
    NAMES.contains(&name.to_ascii_uppercase().as_str())
}

/// The escapes `\d \w \s \h \v` (lower case; the caller negates for
/// upper case).
pub(super) fn escape_class(letter: u8) -> Pred {
    match letter {
        b'd' => Pred::Named(Named::Digit),
        b'w' => Pred::Named(Named::Word),
        b's' => Pred::Named(Named::Space),
        b'h' => Pred::Named(Named::HorizontalSpace),
        _ => Pred::Named(Named::VerticalSpace),
    }
}

/// The folded forms in Latin-1 that a character outside Latin-1 folds to:
/// `i` (U+0130, U+0131), `k` (U+212A), `s` (U+017F), `ß` (U+1E9E), `å`
/// (U+212B) and `ÿ` (U+0178). A test checks this list against the case
/// tables. (`ß` itself has no case, so only U+1E9E builds this test.)
const LATIN1_WITH_WIDE_PARTNER: [u32; 6] = [0x69, 0x6B, 0x73, 0xDF, 0xE5, 0xFF];

/// A literal character under the case flags.
pub(super) fn single(c: u32, ci: bool, unicode_case: bool) -> Pred {
    if ci {
        if unicode_case {
            let folded = lower(upper(c));
            if upper(c) != folded {
                return Pred::UnicodeCase(folded);
            }
        } else if c < 128 && (c as u8).is_ascii_alphabetic() {
            let l = (c as u8).to_ascii_lowercase() as u32;
            return Pred::AsciiCase(l, l - 32);
        }
    }
    Pred::Range(c, c)
}

/// A class range under the case flags.
pub(super) fn range(lo: u32, hi: u32, ci: bool, unicode_case: bool) -> Pred {
    if ci {
        Pred::RangeCase {
            lo,
            hi,
            unicode: unicode_case,
        }
    } else {
        Pred::Range(lo, hi)
    }
}

pub(super) fn is_word_char(c: u32) -> bool {
    c < 128 && ((c as u8).is_ascii_alphanumeric() || c == b'_' as u32)
}

/// The line terminators of `.`, `^` and `$` outside `UNIX_LINES`.
pub(super) fn is_line_terminator(c: u32) -> bool {
    matches!(c, 0x0A | 0x0D | 0x85 | 0x2028 | 0x2029)
}

fn in_categories(c: u32, mask: u32) -> bool {
    mask & bit(general_category(c)) != 0
}

pub(super) fn is_letter_or_digit(c: u32) -> bool {
    in_categories(c, LETTERS | bit(Gc::Nd))
}

impl Named {
    fn test(self, c: u32) -> bool {
        match self {
            Named::Digit => (b'0' as u32..=b'9' as u32).contains(&c),
            Named::Word => is_word_char(c),
            Named::Space => matches!(c, 0x20 | 0x09..=0x0D),
            Named::HorizontalSpace => matches!(
                c,
                0x20 | 0x09 | 0xA0 | 0x1680 | 0x180E | 0x2000..=0x200A | 0x202F | 0x205F | 0x3000
            ),
            Named::VerticalSpace => matches!(c, 0x0A..=0x0D | 0x85 | 0x2028 | 0x2029),
            Named::Dot { unix: true } => c != 0x0A,
            Named::Dot { unix: false } => !is_line_terminator(c),
            Named::AsciiPunct => c < 128 && (c as u8).is_ascii_punctuation(),
            Named::AsciiXDigit => c < 128 && (c as u8).is_ascii_hexdigit(),
            Named::JavaWhitespace => {
                matches!(c, 0x09..=0x0D | 0x1C..=0x1F)
                    || (in_categories(c, bit(Gc::Zs) | bit(Gc::Zl) | bit(Gc::Zp))
                        && !matches!(c, 0xA0 | 0x2007 | 0x202F))
            }
            Named::JavaIdentifierIgnorable => {
                matches!(c, 0..=8 | 0x0E..=0x1B | 0x7F..=0x9F) || in_categories(c, bit(Gc::Cf))
            }
            Named::JavaIdentifierStart => {
                in_categories(c, LETTERS | bit(Gc::Nl) | bit(Gc::Sc) | bit(Gc::Pc))
            }
            Named::JavaIdentifierPart => {
                in_categories(
                    c,
                    LETTERS
                        | bit(Gc::Nl)
                        | bit(Gc::Sc)
                        | bit(Gc::Pc)
                        | bit(Gc::Nd)
                        | bit(Gc::Mc)
                        | bit(Gc::Mn),
                ) || Named::JavaIdentifierIgnorable.test(c)
            }
        }
    }
}

fn ascii_lower(c: u32) -> u32 {
    if (b'A' as u32..=b'Z' as u32).contains(&c) {
        c + 32
    } else {
        c
    }
}

fn ascii_upper(c: u32) -> u32 {
    if (b'a' as u32..=b'z' as u32).contains(&c) {
        c - 32
    } else {
        c
    }
}

impl Pred {
    /// Whether the test can accept a supplementary character or a
    /// surrogate, as Java judges it when it chooses how a search steps:
    /// negations, Unicode
    /// properties and ranges compared by case all count, and so does a
    /// Latin-1 letter under `UNICODE_CASE` that has a case partner
    /// outside Latin-1 (`k` and the Kelvin sign, for instance).
    pub(super) fn is_wide(&self) -> bool {
        match self {
            // A surrogate in the range counts too.
            Pred::Range(lo, hi) => *hi >= 0xD800 && (*lo <= 0xDFFF || *hi >= 0x10000),
            Pred::AsciiCase(..) => false,
            Pred::UnicodeCase(folded) => {
                *folded >= 0x100 || LATIN1_WITH_WIDE_PARTNER.contains(folded)
            }
            Pred::RangeCase { .. } | Pred::Categories(_) | Pred::Not(_) => true,
            Pred::Named(n) => matches!(
                n,
                Named::JavaWhitespace
                    | Named::JavaIdentifierIgnorable
                    | Named::JavaIdentifierStart
                    | Named::JavaIdentifierPart
            ),
            Pred::Union(ps) => ps.iter().any(Pred::is_wide),
            Pred::And(a, b) => a.is_wide() || b.is_wide(),
        }
    }

    pub(super) fn test(&self, c: u32) -> bool {
        match self {
            Pred::Range(lo, hi) => (*lo..=*hi).contains(&c),
            Pred::AsciiCase(a, b) => c == *a || c == *b,
            Pred::UnicodeCase(folded) => lower(upper(c)) == *folded,
            Pred::RangeCase { lo, hi, unicode } => {
                let r = *lo..=*hi;
                if r.contains(&c) {
                    true
                } else if *unicode {
                    r.contains(&upper(c)) || r.contains(&lower(c))
                } else {
                    c < 128 && (r.contains(&ascii_upper(c)) || r.contains(&ascii_lower(c)))
                }
            }
            Pred::Categories(mask) => in_categories(c, *mask),
            Pred::Named(n) => n.test(c),
            Pred::Union(items) => items.iter().any(|p| p.test(c)),
            Pred::And(a, b) => a.test(c) && b.test(c),
            Pred::Not(p) => !p.test(c),
        }
    }
}

/// A predicate with its answers for ASCII worked out in advance.
#[derive(Debug, Clone)]
pub(super) struct CharTest {
    ascii: u128,
    pred: Pred,
}

impl CharTest {
    pub(super) fn new(pred: Pred) -> CharTest {
        let ascii = (0..128u32).fold(
            0u128,
            |bits, c| {
                if pred.test(c) { bits | 1 << c } else { bits }
            },
        );
        CharTest { ascii, pred }
    }

    pub(super) fn test(&self, c: u32) -> bool {
        if c < 128 {
            self.ascii >> c & 1 != 0
        } else {
            self.pred.test(c)
        }
    }
}

/// Unicode-case equality of two code points, as a case-insensitive back
/// reference compares them.
pub(super) fn same_ignoring_case(a: u32, b: u32, unicode: bool) -> bool {
    if a == b {
        return true;
    }
    if unicode {
        let (ua, ub) = (upper(a), upper(b));
        ua == ub || lower(ua) == lower(ub)
    } else {
        ascii_lower(a) == ascii_lower(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latin1_letters_with_a_partner_outside_latin1() {
        let mut found: Vec<u32> = (0x100..0x10000)
            .filter(|c| !(0xD800..0xE000).contains(c))
            .map(|c| lower(upper(c)))
            .filter(|&f| f < 0x100)
            .collect();
        found.sort_unstable();
        found.dedup();
        assert_eq!(found, LATIN1_WITH_WIDE_PARTNER);
    }
}
