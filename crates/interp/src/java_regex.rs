//! `java.util.regex` as JDK 19 implements it, for jCore's `Regex` and
//! `Matcher` (B4J profile).
//!
//! The parser and the matching nodes are a port of JDK 19's
//! `java.util.regex.Pattern` and `Matcher`, node for node, so that which
//! text matches, what each group captures and the order backtracking tries
//! things in are Java's. Positions count UTF-16 code units.
//!
//! What is not reproduced yet refuses with `ferro.NotSupportedError` when
//! the pattern is compiled: the `CANON_EQ` and `UNICODE_CHARACTER_CLASS`
//! flags, Unicode scripts, blocks and binary properties, the `java…`
//! properties that need more than the general category, `\N{name}`,
//! `\X` and `\b{g}`. Matching that would nest deeper than
//! [`MAX_DEPTH`] node calls raises `java.lang.StackOverflowError`, where
//! Java's limit depends on the thread's stack (`docs/deviations.md`, D11).

use std::cell::RefCell;
use std::rc::Rc;

use crate::case_mapping::{Gc, general_category, lower, upper};
use crate::strings::to_rust;
use crate::value::{
    Exc, ILLEGAL_ARGUMENT, ILLEGAL_STATE, INDEX_OUT_OF_BOUNDS, NOT_SUPPORTED, PATTERN_SYNTAX,
    STACK_OVERFLOW,
};

pub const UNIX_LINES: i32 = 0x01;
pub const CASE_INSENSITIVE: i32 = 0x02;
pub const COMMENTS: i32 = 0x04;
pub const MULTILINE: i32 = 0x08;
pub const LITERAL: i32 = 0x10;
pub const DOTALL: i32 = 0x20;
pub const UNICODE_CASE: i32 = 0x40;
pub const CANON_EQ: i32 = 0x80;
pub const UNICODE_CHARACTER_CLASS: i32 = 0x100;
const ALL_FLAGS: i32 = 0x1FF;

/// How many matching nodes may be active at once before matching raises
/// `StackOverflowError`. Java's limit depends on the thread's stack and
/// on the JIT: with a 1 MB stack, `(a|b)*` (about six nodes a character)
/// overflows at about 1,500 characters and `(?:a|b)*` (five) at about
/// 4,900.
pub const MAX_DEPTH: usize = 20_000;

/// How deeply a pattern may nest groups and classes before compiling it
/// refuses: Java reports a `PatternSyntaxException` ("Stack overflow
/// during pattern compilation") at a depth that depends on the stack.
const MAX_PARSE_DEPTH: usize = 500;

const MAX_REPS: i32 = 0x7FFF_FFFF;

fn not_supported(what: &str) -> Exc {
    Exc::new(
        NOT_SUPPORTED,
        format!("{what} in a regular expression is not supported yet"),
    )
}

/// The line separator of the B4J machine's JVM, which
/// `PatternSyntaxException.getMessage` puts between its lines.
fn line_separator() -> &'static str {
    if cfg!(windows) { "\r\n" } else { "\n" }
}

// ---------------------------------------------------------------------------
// ASCII ctype (java.util.regex.ASCII).

const A_UPPER: u32 = 0x100;
const A_LOWER: u32 = 0x200;
const A_DIGIT: u32 = 0x400;
const A_SPACE: u32 = 0x800;
const A_PUNCT: u32 = 0x1000;
const A_CNTRL: u32 = 0x2000;
const A_BLANK: u32 = 0x4000;
const A_HEX: u32 = 0x8000;
const A_UNDER: u32 = 0x10000;
const A_ALPHA: u32 = A_UPPER | A_LOWER;
const A_ALNUM: u32 = A_UPPER | A_LOWER | A_DIGIT;
const A_GRAPH: u32 = A_PUNCT | A_UPPER | A_LOWER | A_DIGIT;
const A_WORD: u32 = A_UPPER | A_LOWER | A_UNDER | A_DIGIT;

fn ascii_type(ch: i32) -> u32 {
    if ch & !0x7F != 0 {
        return 0;
    }
    let c = ch as u8;
    let mut t = 0;
    match c {
        0x00..=0x1F | 0x7F => t |= A_CNTRL,
        _ => {}
    }
    if matches!(c, 0x09..=0x0D | 0x20) {
        t |= A_SPACE;
    }
    if matches!(c, 0x09 | 0x20) {
        t |= A_BLANK;
    }
    if c.is_ascii_uppercase() {
        t |= A_UPPER;
    }
    if c.is_ascii_lowercase() {
        t |= A_LOWER;
    }
    if c.is_ascii_digit() {
        t |= A_DIGIT;
    }
    if c.is_ascii_hexdigit() {
        t |= A_HEX;
    }
    if c.is_ascii_punctuation() {
        t |= A_PUNCT;
    }
    if c == b'_' {
        t |= A_UNDER;
    }
    t
}

fn ascii_is(ch: i32, mask: u32) -> bool {
    ascii_type(ch) & mask != 0
}

fn is_ascii(ch: i32) -> bool {
    ch & !0x7F == 0
}

fn ascii_is_digit(ch: i32) -> bool {
    (b'0' as i32..=b'9' as i32).contains(&ch)
}

fn ascii_is_lower(ch: i32) -> bool {
    (b'a' as i32..=b'z' as i32).contains(&ch)
}

fn ascii_is_upper(ch: i32) -> bool {
    (b'A' as i32..=b'Z' as i32).contains(&ch)
}

fn ascii_to_lower(ch: i32) -> i32 {
    if ascii_is_upper(ch) { ch + 0x20 } else { ch }
}

fn ascii_to_upper(ch: i32) -> i32 {
    if ascii_is_lower(ch) { ch - 0x20 } else { ch }
}

/// `ASCII.toDigit`: the value of a hexadecimal digit.
fn ascii_to_digit(ch: i32) -> i32 {
    (ch as u8 as char).to_digit(16).unwrap_or(0) as i32
}

/// `Character.toUpperCase(int)` and `toLowerCase(int)`: the simple
/// mappings of Unicode 14.
fn to_upper(ch: i32) -> i32 {
    if ch < 0 { ch } else { upper(ch as u32) as i32 }
}

fn to_lower(ch: i32) -> i32 {
    if ch < 0 { ch } else { lower(ch as u32) as i32 }
}

fn category(ch: i32) -> Gc {
    general_category(ch.max(0) as u32)
}

fn is_letter_or_digit(ch: i32) -> bool {
    matches!(
        category(ch),
        Gc::Lu | Gc::Ll | Gc::Lt | Gc::Lm | Gc::Lo | Gc::Nd
    )
}

fn is_supplementary(ch: i32) -> bool {
    ch >= 0x10000 || (0xD800..=0xDFFF).contains(&ch)
}

fn is_high(u: u16) -> bool {
    (0xD800..=0xDBFF).contains(&u)
}

fn is_low(u: u16) -> bool {
    (0xDC00..=0xDFFF).contains(&u)
}

/// `Character.codePointAt(seq, i)`.
fn code_point_at(s: &[u16], i: usize) -> i32 {
    let hi = s[i];
    if is_high(hi) && i + 1 < s.len() && is_low(s[i + 1]) {
        0x10000 + (((hi as i32) - 0xD800) << 10) + (s[i + 1] as i32 - 0xDC00)
    } else {
        hi as i32
    }
}

/// `Character.codePointBefore(seq, i)`.
fn code_point_before(s: &[u16], i: usize) -> i32 {
    let lo = s[i - 1];
    if is_low(lo) && i >= 2 && is_high(s[i - 2]) {
        0x10000 + ((s[i - 2] as i32 - 0xD800) << 10) + (lo as i32 - 0xDC00)
    } else {
        lo as i32
    }
}

fn char_count(ch: i32) -> i32 {
    if ch >= 0x10000 { 2 } else { 1 }
}

/// `Pattern.countChars`.
fn count_chars(s: &[u16], index: i32, n: i32) -> i32 {
    let length = s.len() as i32;
    if n == 1 && index >= 0 && index < length && !is_high(s[index as usize]) {
        return 1;
    }
    let mut x = index;
    if n >= 0 {
        let mut i = 0;
        while x < length && i < n {
            let c = s[x as usize];
            x += 1;
            if is_high(c) && x < length && is_low(s[x as usize]) {
                x += 1;
            }
            i += 1;
        }
        return x - index;
    }
    if index == 0 {
        return 0;
    }
    let len = -n;
    let mut i = 0;
    while x > 0 && i < len {
        x -= 1;
        if is_low(s[x as usize]) && x > 0 && is_high(s[x as usize - 1]) {
            x -= 1;
        }
        i += 1;
    }
    index - x
}

// ---------------------------------------------------------------------------
// Character predicates.

#[derive(Debug)]
enum Pred {
    Single(i32),
    SingleI(i32, i32),
    SingleU(i32),
    Range(i32, i32),
    CiRange(i32, i32),
    CiRangeU(i32, i32),
    Bits(Rc<RefCell<[bool; 256]>>),
    Ctype(u32),
    /// A set of general categories (`1 << Gc as u32`).
    Category(u32),
    All,
    Dot,
    UnixDot,
    VertWs,
    HorizWs,
    AsciiDigit,
    AsciiWord,
    AsciiSpace,
    Java(JavaProp),
    Not(Cp),
    Or(Vec<Cp>),
    And(Cp, Cp),
}

#[derive(Debug, Clone, Copy)]
enum JavaProp {
    Letter,
    Digit,
    LetterOrDigit,
    Defined,
    SpaceChar,
    Whitespace,
    IsoControl,
}

/// A `CharPredicate`, and whether it is a `BmpCharPredicate` (which a
/// node then tests against one UTF-16 unit instead of a code point).
#[derive(Debug, Clone)]
struct Cp {
    pred: Rc<Pred>,
    bmp: bool,
}

fn cp(pred: Pred, bmp: bool) -> Cp {
    Cp {
        pred: Rc::new(pred),
        bmp,
    }
}

fn gc_mask(categories: &[Gc]) -> u32 {
    categories.iter().fold(0, |m, &g| m | 1 << g as u32)
}

impl Cp {
    fn is(&self, ch: i32) -> bool {
        match &*self.pred {
            Pred::Single(c) => ch == *c,
            Pred::SingleI(l, u) => ch == *l || ch == *u,
            Pred::SingleU(l) => *l == ch || *l == to_lower(to_upper(ch)),
            Pred::Range(l, u) => *l <= ch && ch <= *u,
            Pred::CiRange(l, u) => {
                (*l <= ch && ch <= *u)
                    || is_ascii(ch)
                        && ((*l..=*u).contains(&ascii_to_upper(ch))
                            || (*l..=*u).contains(&ascii_to_lower(ch)))
            }
            Pred::CiRangeU(l, u) => {
                if (*l..=*u).contains(&ch) {
                    return true;
                }
                let up = to_upper(ch);
                (*l..=*u).contains(&up) || (*l..=*u).contains(&to_lower(up))
            }
            Pred::Bits(bits) => (0..256).contains(&ch) && bits.borrow()[ch as usize],
            Pred::Ctype(mask) => ch < 128 && ascii_is(ch, *mask),
            Pred::Category(mask) => mask & (1 << category(ch) as u32) != 0,
            Pred::All => true,
            Pred::Dot => ch != 0x0A && ch != 0x0D && (ch | 1) != 0x2029 && ch != 0x85,
            Pred::UnixDot => ch != 0x0A,
            Pred::VertWs => {
                (0x0A..=0x0D).contains(&ch) || ch == 0x85 || ch == 0x2028 || ch == 0x2029
            }
            Pred::HorizWs => {
                ch == 0x09
                    || ch == 0x20
                    || ch == 0xA0
                    || ch == 0x1680
                    || ch == 0x180E
                    || (0x2000..=0x200A).contains(&ch)
                    || ch == 0x202F
                    || ch == 0x205F
                    || ch == 0x3000
            }
            Pred::AsciiDigit => ch < 128 && ascii_is_digit(ch),
            Pred::AsciiWord => ch < 128 && ascii_is(ch, A_WORD),
            Pred::AsciiSpace => ch < 128 && ascii_is(ch, A_SPACE),
            Pred::Java(p) => java_prop(*p, ch),
            Pred::Not(p) => !p.is(ch),
            Pred::Or(ps) => ps.iter().any(|p| p.is(ch)),
            Pred::And(a, b) => a.is(ch) && b.is(ch),
        }
    }

    fn negate(self) -> Cp {
        cp(Pred::Not(self), false)
    }

    fn union(self, other: Cp) -> Cp {
        let bmp = self.bmp && other.bmp;
        cp(Pred::Or(vec![self, other]), bmp)
    }

    fn and(self, other: Cp) -> Cp {
        let bmp = self.bmp && other.bmp;
        cp(Pred::And(self, other), bmp)
    }
}

fn java_prop(p: JavaProp, ch: i32) -> bool {
    let gc = category(ch);
    match p {
        JavaProp::Letter => matches!(gc, Gc::Lu | Gc::Ll | Gc::Lt | Gc::Lm | Gc::Lo),
        JavaProp::Digit => gc == Gc::Nd,
        JavaProp::LetterOrDigit => is_letter_or_digit(ch),
        JavaProp::Defined => gc != Gc::Cn,
        JavaProp::SpaceChar => matches!(gc, Gc::Zs | Gc::Zl | Gc::Zp),
        JavaProp::Whitespace => {
            (matches!(gc, Gc::Zs | Gc::Zl | Gc::Zp) && !matches!(ch, 0xA0 | 0x2007 | 0x202F))
                || (0x09..=0x0D).contains(&ch)
                || (0x1C..=0x1F).contains(&ch)
        }
        JavaProp::IsoControl => (0..=0x1F).contains(&ch) || (0x7F..=0x9F).contains(&ch),
    }
}

/// `CharPredicates.forProperty`, or `None` for an unknown name. A name
/// FerroBASIC cannot evaluate yet refuses.
fn for_property(name: &str, ci: bool) -> Result<Option<Cp>, Exc> {
    use Gc::*;
    let cased = gc_mask(&[Lu, Ll, Lt]);
    let cat = |m: u32| Some(cp(Pred::Category(m), false));
    let ctype = |m: u32| Some(cp(Pred::Ctype(m), true));
    let range = |l: i32, u: i32| Some(cp(Pred::Range(l, u), true));
    let java = |p: JavaProp| Some(cp(Pred::Java(p), false));
    Ok(match name {
        "Cn" => cat(gc_mask(&[Cn])),
        "Lu" => cat(if ci { cased } else { gc_mask(&[Lu]) }),
        "Ll" => cat(if ci { cased } else { gc_mask(&[Ll]) }),
        "Lt" => cat(if ci { cased } else { gc_mask(&[Lt]) }),
        "Lm" => cat(gc_mask(&[Lm])),
        "Lo" => cat(gc_mask(&[Lo])),
        "Mn" => cat(gc_mask(&[Mn])),
        "Me" => cat(gc_mask(&[Me])),
        "Mc" => cat(gc_mask(&[Mc])),
        "Nd" => cat(gc_mask(&[Nd])),
        "Nl" => cat(gc_mask(&[Nl])),
        "No" => cat(gc_mask(&[No])),
        "Zs" => cat(gc_mask(&[Zs])),
        "Zl" => cat(gc_mask(&[Zl])),
        "Zp" => cat(gc_mask(&[Zp])),
        "Cc" => cat(gc_mask(&[Cc])),
        "Cf" => cat(gc_mask(&[Cf])),
        "Co" => cat(gc_mask(&[Co])),
        "Cs" => cat(gc_mask(&[Cs])),
        "Pd" => cat(gc_mask(&[Pd])),
        "Ps" => cat(gc_mask(&[Ps])),
        "Pe" => cat(gc_mask(&[Pe])),
        "Pc" => cat(gc_mask(&[Pc])),
        "Po" => cat(gc_mask(&[Po])),
        "Sm" => cat(gc_mask(&[Sm])),
        "Sc" => cat(gc_mask(&[Sc])),
        "Sk" => cat(gc_mask(&[Sk])),
        "So" => cat(gc_mask(&[So])),
        "Pi" => cat(gc_mask(&[Pi])),
        "Pf" => cat(gc_mask(&[Pf])),
        "L" => cat(gc_mask(&[Lu, Ll, Lt, Lm, Lo])),
        "M" => cat(gc_mask(&[Mn, Me, Mc])),
        "N" => cat(gc_mask(&[Nd, Nl, No])),
        "Z" => cat(gc_mask(&[Zs, Zl, Zp])),
        "C" => cat(gc_mask(&[Cc, Cf, Co, Cs, Cn])),
        "P" => cat(gc_mask(&[Pd, Ps, Pe, Pc, Po, Pi, Pf])),
        "S" => cat(gc_mask(&[Sm, Sc, Sk, So])),
        "LC" => cat(cased),
        "LD" => cat(gc_mask(&[Lu, Ll, Lt, Lm, Lo, Nd])),
        "L1" => range(0x00, 0xFF),
        "all" => Some(cp(Pred::All, false)),
        "ASCII" => range(0x00, 0x7F),
        "Alnum" => ctype(A_ALNUM),
        "Alpha" => ctype(A_ALPHA),
        "Blank" => ctype(A_BLANK),
        "Cntrl" => ctype(A_CNTRL),
        "Digit" => range('0' as i32, '9' as i32),
        "Graph" => ctype(A_GRAPH),
        "Lower" => {
            if ci {
                ctype(A_ALPHA)
            } else {
                range('a' as i32, 'z' as i32)
            }
        }
        "Print" => range(0x20, 0x7E),
        "Punct" => ctype(A_PUNCT),
        "Space" => ctype(A_SPACE),
        "Upper" => {
            if ci {
                ctype(A_ALPHA)
            } else {
                range('A' as i32, 'Z' as i32)
            }
        }
        "XDigit" => ctype(A_HEX),
        "javaLetter" => java(JavaProp::Letter),
        "javaDigit" => java(JavaProp::Digit),
        "javaLetterOrDigit" => java(JavaProp::LetterOrDigit),
        "javaDefined" => java(JavaProp::Defined),
        "javaSpaceChar" => java(JavaProp::SpaceChar),
        "javaWhitespace" => java(JavaProp::Whitespace),
        "javaISOControl" => java(JavaProp::IsoControl),
        "javaLowerCase"
        | "javaUpperCase"
        | "javaAlphabetic"
        | "javaIdeographic"
        | "javaTitleCase"
        | "javaJavaIdentifierStart"
        | "javaJavaIdentifierPart"
        | "javaUnicodeIdentifierStart"
        | "javaUnicodeIdentifierPart"
        | "javaIdentifierIgnorable"
        | "javaMirrored" => {
            return Err(not_supported(&format!("the property \\p{{{name}}}")));
        }
        _ => None,
    })
}

/// The names `CharPredicates.forUnicodeProperty` knows (after upper-casing).
const UNICODE_PROPERTIES: &[&str] = &[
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
    "ALNUM",
    "BLANK",
    "GRAPH",
    "PRINT",
];

// ---------------------------------------------------------------------------
// Nodes.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Qtype {
    Greedy,
    Lazy,
    Possessive,
    Independent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SliceCase {
    Exact,
    /// `CASE_INSENSITIVE`: the buffer holds ASCII lower case.
    Ascii,
    /// With `UNICODE_CASE`: the buffer holds `toLowerCase(toUpperCase(c))`.
    Unicode,
}

const BOUND_LEFT: i32 = 1;
const BOUND_RIGHT: i32 = 2;
const BOUND_BOTH: i32 = 3;
const BOUND_NONE: i32 = 4;

#[derive(Debug)]
enum Kind {
    /// `Pattern.accept`, the end of every sub-expression.
    Accept,
    /// `Pattern.lastAccept`, the end of the whole pattern.
    Last,
    Start {
        min_length: i32,
        supplementary: bool,
    },
    Begin,
    End,
    Caret,
    UnixCaret,
    LastMatch,
    Dollar(bool),
    UnixDollar(bool),
    LineEnding,
    Char(Cp),
    Slice {
        buf: Vec<i32>,
        case: SliceCase,
        supplementary: bool,
    },
    Ques {
        atom: usize,
        ty: Qtype,
    },
    Greedy {
        pred: Cp,
        cmin: i32,
    },
    Curly {
        atom: usize,
        cmin: i32,
        cmax: i32,
        ty: Qtype,
    },
    GroupCurly {
        atom: usize,
        cmin: i32,
        cmax: i32,
        ty: Qtype,
        local: usize,
        group: usize,
        capture: bool,
    },
    BranchConn,
    Branch {
        atoms: Vec<Option<usize>>,
        conn: usize,
    },
    GroupHead {
        local: usize,
    },
    GroupTail {
        local: usize,
        /// Twice the group number: the index of its start in `groups`.
        group: usize,
    },
    Prolog {
        looped: usize,
    },
    Loop {
        body: usize,
        count: usize,
        begin: usize,
        cmin: i32,
        cmax: i32,
        lazy: bool,
    },
    BackRef {
        group: usize,
        /// `None` when case-sensitive, else whether `UNICODE_CASE` applies.
        ci: Option<bool>,
    },
    Pos {
        cond: usize,
    },
    Neg {
        cond: usize,
    },
    LookBehindEnd,
    Behind {
        cond: usize,
        rmax: i32,
        rmin: i32,
        supplementary: bool,
        negative: bool,
    },
    Bound(i32),
}

#[derive(Debug)]
struct Node {
    kind: Kind,
    next: usize,
}

const ACCEPT: usize = 0;
const LAST: usize = 1;
const LOOKBEHIND_END: usize = 2;
const NONE: usize = usize::MAX;

/// A compiled `java.util.regex.Pattern`.
#[derive(Debug)]
pub struct Pattern {
    nodes: Vec<Node>,
    root: usize,
    match_root: usize,
    /// `capturingGroupCount`: the groups plus group 0.
    capturing: usize,
    locals: usize,
    named: Vec<(String, usize)>,
}

#[derive(Debug, Clone, Copy)]
struct TreeInfo {
    min_length: i32,
    max_length: i32,
    max_valid: bool,
    deterministic: bool,
}

impl TreeInfo {
    fn new() -> TreeInfo {
        TreeInfo {
            min_length: 0,
            max_length: 0,
            max_valid: true,
            deterministic: true,
        }
    }

    fn reset(&mut self) {
        *self = TreeInfo::new();
    }
}

fn study(nodes: &[Node], n: usize, info: &mut TreeInfo) -> bool {
    let node = &nodes[n];
    let next = node.next;
    let follow = |info: &mut TreeInfo| {
        if next == NONE {
            info.deterministic
        } else {
            study(nodes, next, info)
        }
    };
    match &node.kind {
        Kind::Start { .. } => {
            follow(info);
            info.max_valid = false;
            info.deterministic = false;
            false
        }
        Kind::Dollar(_) | Kind::UnixDollar(_) => {
            follow(info);
            info.deterministic
        }
        Kind::LineEnding => {
            info.min_length = info.min_length.wrapping_add(1);
            info.max_length = info.max_length.wrapping_add(2);
            follow(info)
        }
        Kind::Char(_) => {
            info.min_length = info.min_length.wrapping_add(1);
            info.max_length = info.max_length.wrapping_add(1);
            follow(info)
        }
        Kind::Slice { buf, .. } => {
            info.min_length = info.min_length.wrapping_add(buf.len() as i32);
            info.max_length = info.max_length.wrapping_add(buf.len() as i32);
            follow(info)
        }
        Kind::Ques { atom, ty } => {
            if *ty != Qtype::Independent {
                let min = info.min_length;
                study(nodes, *atom, info);
                info.min_length = min;
                info.deterministic = false;
            } else {
                study(nodes, *atom, info);
            }
            follow(info)
        }
        Kind::Greedy { cmin, .. } => {
            info.min_length = info.min_length.wrapping_add(*cmin);
            if info.max_valid {
                info.max_length = info.max_length.wrapping_add(MAX_REPS);
            }
            info.deterministic = false;
            follow(info)
        }
        Kind::Curly {
            atom, cmin, cmax, ..
        }
        | Kind::GroupCurly {
            atom, cmin, cmax, ..
        } => {
            let (min_l, max_l, max_v, detm) = (
                info.min_length,
                info.max_length,
                info.max_valid,
                info.deterministic,
            );
            info.reset();
            study(nodes, *atom, info);
            let mut temp = info.min_length.wrapping_mul(*cmin).wrapping_add(min_l);
            if temp < min_l {
                temp = 0xFFF_FFFF;
            }
            info.min_length = temp;
            if max_v & info.max_valid {
                let temp = info.max_length.wrapping_mul(*cmax).wrapping_add(max_l);
                info.max_length = temp;
                if temp < max_l {
                    info.max_valid = false;
                }
            } else {
                info.max_valid = false;
            }
            if info.deterministic && cmin == cmax {
                info.deterministic = detm;
            } else {
                info.deterministic = false;
            }
            follow(info)
        }
        Kind::BranchConn => info.deterministic,
        Kind::Branch { atoms, conn } => {
            let mut min_l = info.min_length;
            let mut max_l = info.max_length;
            let mut max_v = info.max_valid;
            let mut min_l2 = i32::MAX;
            let mut max_l2 = -1;
            for atom in atoms {
                info.reset();
                if let Some(a) = atom {
                    study(nodes, *a, info);
                }
                min_l2 = min_l2.min(info.min_length);
                max_l2 = max_l2.max(info.max_length);
                max_v &= info.max_valid;
            }
            min_l = min_l.wrapping_add(min_l2);
            max_l = max_l.wrapping_add(max_l2);
            info.reset();
            study(nodes, nodes[*conn].next, info);
            info.min_length = info.min_length.wrapping_add(min_l);
            info.max_length = info.max_length.wrapping_add(max_l);
            info.max_valid &= max_v;
            info.deterministic = false;
            false
        }
        Kind::Prolog { .. } | Kind::Loop { .. } => {
            info.max_valid = false;
            info.deterministic = false;
            false
        }
        Kind::BackRef { .. } => {
            info.max_valid = false;
            follow(info)
        }
        _ => follow(info),
    }
}

// ---------------------------------------------------------------------------
// The parser.

/// What `Pattern.compile` reports, already as the Java exception.
pub type CompileResult<T> = Result<T, Exc>;

struct Parser<'a> {
    pattern: &'a [u16],
    temp: Vec<i32>,
    cursor: usize,
    plen: usize,
    flags0: i32,
    nodes: Vec<Node>,
    root: usize,
    predicate: Option<Cp>,
    capturing: usize,
    local_count: usize,
    named: Vec<(String, usize)>,
    has_supplementary: bool,
    depth: usize,
}

/// The check `Pattern.compile` makes first, before it reads the pattern.
pub fn check_flags(flags: i32) -> CompileResult<()> {
    if flags & !ALL_FLAGS != 0 {
        return Err(Exc::new(
            ILLEGAL_ARGUMENT,
            format!("Unknown flag 0x{:x}", flags),
        ));
    }
    Ok(())
}

/// `Pattern.compile(pattern, flags)`.
pub fn compile(pattern: &[u16], flags: i32) -> CompileResult<Pattern> {
    check_flags(flags)?;
    if flags & UNICODE_CHARACTER_CLASS != 0 {
        return Err(not_supported("the UNICODE_CHARACTER_CLASS flag"));
    }
    if flags & CANON_EQ != 0 {
        return Err(not_supported("the CANON_EQ flag"));
    }
    let mut p = Parser {
        pattern,
        temp: Vec::new(),
        cursor: 0,
        plen: 0,
        flags0: flags,
        nodes: Vec::new(),
        root: NONE,
        predicate: None,
        capturing: 1,
        local_count: 0,
        named: Vec::new(),
        has_supplementary: false,
        depth: 0,
    };
    p.add(Kind::Accept);
    p.nodes[ACCEPT].next = NONE;
    p.add(Kind::Last);
    p.add(Kind::LookBehindEnd);
    let (root, match_root) = if pattern.is_empty() {
        let min_length = {
            let mut info = TreeInfo::new();
            study(&p.nodes, LAST, &mut info);
            info.min_length
        };
        let start = p.add(Kind::Start {
            min_length,
            supplementary: false,
        });
        p.nodes[start].next = LAST;
        (start, LAST)
    } else {
        p.compile()?
    };
    Ok(Pattern {
        nodes: p.nodes,
        root,
        match_root,
        capturing: p.capturing,
        locals: p.local_count,
        named: p.named,
    })
}

impl Parser<'_> {
    fn add(&mut self, kind: Kind) -> usize {
        self.nodes.push(Node { kind, next: ACCEPT });
        self.nodes.len() - 1
    }

    fn has(&self, f: i32) -> bool {
        self.flags0 & f != 0
    }

    fn t(&self, i: usize) -> i32 {
        self.temp.get(i).copied().unwrap_or(0)
    }

    fn error(&self, desc: &str) -> Exc {
        let index = self.cursor as i64 - 1;
        let sep = line_separator();
        let mut msg = String::from(desc);
        if index >= 0 {
            msg.push_str(&format!(" near index {index}"));
        }
        msg.push_str(sep);
        msg.push_str(&to_rust(self.pattern));
        if index >= 0 && (index as usize) < self.pattern.len() {
            msg.push_str(sep);
            for &u in &self.pattern[..index as usize] {
                msg.push(if u == '\t' as u16 { '\t' } else { ' ' });
            }
            msg.push('^');
        }
        Exc::new(PATTERN_SYNTAX, msg)
    }

    fn compile(&mut self) -> CompileResult<(usize, usize)> {
        // The pattern's code points, then two zeros.
        let mut i = 0;
        while i < self.pattern.len() {
            let c = code_point_at(self.pattern, i);
            if is_supplementary(c) {
                self.has_supplementary = true;
            }
            self.temp.push(c);
            i += char_count(c) as usize;
        }
        self.plen = self.temp.len();
        self.temp.push(0);
        self.temp.push(0);
        if !self.has(LITERAL) {
            self.remove_qe_quoting();
        }
        let match_root;
        if self.has(LITERAL) {
            let buf = self.temp[..self.plen].to_vec();
            let supplementary = self.has_supplementary;
            match_root = self.new_slice(buf, supplementary);
            self.nodes[match_root].next = LAST;
        } else {
            match_root = self.expr(LAST)?;
            if self.plen != self.cursor {
                if self.peek() == ')' as i32 {
                    return Err(self.error("Unmatched closing ')'"));
                } else if self.cursor == self.plen + 1 && self.t(self.plen - 1) == '\\' as i32 {
                    return Err(self.error("Unescaped trailing backslash"));
                } else {
                    return Err(self.error("Unexpected internal error"));
                }
            }
        }
        let root = if matches!(self.nodes[match_root].kind, Kind::Begin) {
            match_root
        } else {
            let mut info = TreeInfo::new();
            study(&self.nodes, match_root, &mut info);
            let start = self.add(Kind::Start {
                min_length: info.min_length,
                supplementary: self.has_supplementary,
            });
            self.nodes[start].next = match_root;
            start
        };
        Ok((root, match_root))
    }

    /// `Pattern.RemoveQEQuoting`.
    fn remove_qe_quoting(&mut self) {
        let p_len = self.plen;
        let mut i = 0;
        while i + 1 < p_len {
            if self.temp[i] != '\\' as i32 {
                i += 1;
            } else if self.temp[i + 1] != 'Q' as i32 {
                i += 2;
            } else {
                break;
            }
        }
        if p_len == 0 || i >= p_len - 1 {
            return;
        }
        let mut j = i;
        i += 2;
        let mut newtemp: Vec<i32> = self.temp[..j].to_vec();
        let push = |v: &mut Vec<i32>, j: &mut usize, c: i32| {
            v.truncate(*j);
            v.push(c);
            *j += 1;
        };
        let mut in_quote = true;
        let mut begin_quote = true;
        while i < p_len {
            let c = self.temp[i];
            i += 1;
            if !is_ascii(c) || ascii_is(c, A_ALPHA) {
                push(&mut newtemp, &mut j, c);
            } else if ascii_is_digit(c) {
                if begin_quote {
                    push(&mut newtemp, &mut j, '\\' as i32);
                    push(&mut newtemp, &mut j, 'x' as i32);
                    push(&mut newtemp, &mut j, '3' as i32);
                }
                push(&mut newtemp, &mut j, c);
            } else if c != '\\' as i32 {
                if in_quote {
                    push(&mut newtemp, &mut j, '\\' as i32);
                }
                push(&mut newtemp, &mut j, c);
            } else if in_quote {
                if self.t(i) == 'E' as i32 {
                    i += 1;
                    in_quote = false;
                } else {
                    push(&mut newtemp, &mut j, '\\' as i32);
                    push(&mut newtemp, &mut j, '\\' as i32);
                }
            } else if self.t(i) == 'Q' as i32 {
                i += 1;
                in_quote = true;
                begin_quote = true;
                continue;
            } else {
                push(&mut newtemp, &mut j, c);
                if i != p_len {
                    let next = self.temp[i];
                    i += 1;
                    push(&mut newtemp, &mut j, next);
                }
            }
            begin_quote = false;
        }
        newtemp.truncate(j);
        self.plen = j;
        newtemp.push(0);
        newtemp.push(0);
        self.temp = newtemp;
    }

    fn is_line_separator(&self, ch: i32) -> bool {
        if self.has(UNIX_LINES) {
            ch == '\n' as i32
        } else {
            ch == '\n' as i32 || ch == '\r' as i32 || (ch | 1) == 0x2029 || ch == 0x85
        }
    }

    fn peek_past_line(&mut self) -> i32 {
        self.cursor += 1;
        let mut ch = self.t(self.cursor);
        while ch != 0 && !self.is_line_separator(ch) {
            self.cursor += 1;
            ch = self.t(self.cursor);
        }
        if ch == 0 && self.cursor > self.plen {
            self.cursor = self.plen;
            ch = self.t(self.cursor);
        }
        ch
    }

    fn parse_past_line(&mut self) -> i32 {
        let mut ch = self.t(self.cursor);
        self.cursor += 1;
        while ch != 0 && !self.is_line_separator(ch) {
            ch = self.t(self.cursor);
            self.cursor += 1;
        }
        if ch == 0 && self.cursor > self.plen {
            self.cursor = self.plen;
            ch = self.t(self.cursor);
            self.cursor += 1;
        }
        ch
    }

    fn peek_past_whitespace(&mut self, mut ch: i32) -> i32 {
        while ascii_is(ch, A_SPACE) || ch == '#' as i32 {
            while ascii_is(ch, A_SPACE) {
                self.cursor += 1;
                ch = self.t(self.cursor);
            }
            if ch == '#' as i32 {
                ch = self.peek_past_line();
            }
        }
        ch
    }

    fn parse_past_whitespace(&mut self, mut ch: i32) -> i32 {
        while ascii_is(ch, A_SPACE) || ch == '#' as i32 {
            while ascii_is(ch, A_SPACE) {
                ch = self.t(self.cursor);
                self.cursor += 1;
            }
            if ch == '#' as i32 {
                ch = self.parse_past_line();
            }
        }
        ch
    }

    fn accept(&mut self, ch: i32, s: &str) -> CompileResult<()> {
        let mut test = self.t(self.cursor);
        self.cursor += 1;
        if self.has(COMMENTS) {
            test = self.parse_past_whitespace(test);
        }
        if ch != test {
            return Err(self.error(s));
        }
        Ok(())
    }

    fn mark(&mut self, c: i32) {
        let p = self.plen;
        self.temp[p] = c;
    }

    fn peek(&mut self) -> i32 {
        let ch = self.t(self.cursor);
        if self.has(COMMENTS) {
            self.peek_past_whitespace(ch)
        } else {
            ch
        }
    }

    fn read(&mut self) -> i32 {
        let ch = self.t(self.cursor);
        self.cursor += 1;
        if self.has(COMMENTS) {
            self.parse_past_whitespace(ch)
        } else {
            ch
        }
    }

    fn next(&mut self) -> i32 {
        self.cursor += 1;
        let ch = self.t(self.cursor);
        if self.has(COMMENTS) {
            self.peek_past_whitespace(ch)
        } else {
            ch
        }
    }

    fn next_escaped(&mut self) -> i32 {
        self.cursor += 1;
        self.t(self.cursor)
    }

    fn skip(&mut self) -> i32 {
        let i = self.cursor;
        let ch = self.t(i + 1);
        self.cursor = i + 2;
        ch
    }

    fn unread(&mut self) {
        self.cursor -= 1;
    }

    fn enter(&mut self) -> CompileResult<()> {
        self.depth += 1;
        if self.depth > MAX_PARSE_DEPTH {
            return Err(not_supported(&format!(
                "nesting more than {MAX_PARSE_DEPTH} groups or classes"
            )));
        }
        Ok(())
    }

    fn expr(&mut self, end: usize) -> CompileResult<usize> {
        self.enter()?;
        let mut prev: Option<usize> = None;
        let mut first_tail = NONE;
        let mut branch: Option<usize> = None;
        let mut branch_conn: Option<usize> = None;
        loop {
            let node = self.sequence(end)?;
            let node_tail = self.root;
            match prev {
                None => {
                    prev = Some(node);
                    first_tail = node_tail;
                }
                Some(p) => {
                    let conn = match branch_conn {
                        Some(c) => c,
                        None => {
                            let c = self.add(Kind::BranchConn);
                            self.nodes[c].next = end;
                            branch_conn = Some(c);
                            c
                        }
                    };
                    let node = if node == end {
                        None
                    } else {
                        self.nodes[node_tail].next = conn;
                        Some(node)
                    };
                    if Some(p) == branch {
                        if let Kind::Branch { atoms, .. } = &mut self.nodes[p].kind {
                            atoms.push(node);
                        }
                    } else {
                        let first = if p == end {
                            None
                        } else {
                            self.nodes[first_tail].next = conn;
                            Some(p)
                        };
                        let b = self.add(Kind::Branch {
                            atoms: vec![first, node],
                            conn,
                        });
                        branch = Some(b);
                        prev = Some(b);
                    }
                }
            }
            if self.peek() != '|' as i32 {
                self.depth -= 1;
                return Ok(prev.unwrap_or(end));
            }
            self.next();
        }
    }

    fn sequence(&mut self, end: usize) -> CompileResult<usize> {
        let mut head = NONE;
        let mut tail = NONE;
        loop {
            let ch = self.peek();
            let node;
            match ch {
                c if c == '(' as i32 => {
                    let Some(node) = self.group0()? else {
                        continue;
                    };
                    if head == NONE {
                        head = node;
                    } else {
                        self.nodes[tail].next = node;
                    }
                    tail = self.root;
                    continue;
                }
                c if c == '[' as i32 => {
                    let p = self.clazz(true)?;
                    node = self.new_char_property(p);
                }
                c if c == '\\' as i32 => {
                    let ch = self.next_escaped();
                    if ch == 'p' as i32 || ch == 'P' as i32 {
                        let mut one_letter = true;
                        let comp = ch == 'P' as i32;
                        let ch = self.next();
                        if ch != '{' as i32 {
                            self.unread();
                        } else {
                            one_letter = false;
                        }
                        let p = self.family(one_letter, comp)?;
                        node = self.new_char_property(p);
                    } else {
                        self.unread();
                        node = self.atom()?;
                    }
                }
                c if c == '^' as i32 => {
                    self.next();
                    node = if self.has(MULTILINE) {
                        if self.has(UNIX_LINES) {
                            self.add(Kind::UnixCaret)
                        } else {
                            self.add(Kind::Caret)
                        }
                    } else {
                        self.add(Kind::Begin)
                    };
                }
                c if c == '$' as i32 => {
                    self.next();
                    let multiline = self.has(MULTILINE);
                    node = if self.has(UNIX_LINES) {
                        self.add(Kind::UnixDollar(multiline))
                    } else {
                        self.add(Kind::Dollar(multiline))
                    };
                }
                c if c == '.' as i32 => {
                    self.next();
                    let pred = if self.has(DOTALL) {
                        Pred::All
                    } else if self.has(UNIX_LINES) {
                        Pred::UnixDot
                    } else {
                        Pred::Dot
                    };
                    node = self.add(Kind::Char(cp(pred, false)));
                }
                c if c == '|' as i32 || c == ')' as i32 => break,
                c if c == ']' as i32 || c == '}' as i32 => {
                    node = self.atom()?;
                }
                c if c == '?' as i32 || c == '*' as i32 || c == '+' as i32 => {
                    self.next();
                    let c = char::from_u32(ch as u32).unwrap_or('?');
                    return Err(self.error(&format!("Dangling meta character '{c}'")));
                }
                0 if self.cursor >= self.plen => break,
                _ => {
                    node = self.atom()?;
                }
            }
            let node = self.closure(node)?;
            if head == NONE {
                head = node;
                tail = node;
            } else {
                self.nodes[tail].next = node;
                tail = node;
            }
        }
        if head == NONE {
            return Ok(end);
        }
        self.nodes[tail].next = end;
        self.root = tail;
        Ok(head)
    }

    fn atom(&mut self) -> CompileResult<usize> {
        let mut buffer: Vec<i32> = Vec::new();
        let mut first = 0usize;
        let mut prev: usize = 0;
        let mut has_supplementary = false;
        let mut ch = self.peek();
        loop {
            match ch {
                c if c == '*' as i32 || c == '+' as i32 || c == '?' as i32 || c == '{' as i32 => {
                    if first > 1 {
                        self.cursor = prev;
                        first -= 1;
                    }
                    break;
                }
                c if b"$.^([|)".iter().any(|&b| c == b as i32) => {
                    break;
                }
                c if c == '\\' as i32 => {
                    let c = self.next_escaped();
                    if c == 'p' as i32 || c == 'P' as i32 {
                        if first > 0 {
                            self.unread();
                            break;
                        }
                        let comp = c == 'P' as i32;
                        let mut one_letter = true;
                        let c = self.next();
                        if c != '{' as i32 {
                            self.unread();
                        } else {
                            one_letter = false;
                        }
                        let p = self.family(one_letter, comp)?;
                        return Ok(self.new_char_property(p));
                    }
                    self.unread();
                    prev = self.cursor;
                    let c = self.escape(false, first == 0, false)?;
                    if c >= 0 {
                        buffer.truncate(first);
                        buffer.push(c);
                        first += 1;
                        if is_supplementary(c) {
                            has_supplementary = true;
                        }
                        ch = self.peek();
                        continue;
                    } else if first == 0 {
                        return Ok(self.root);
                    }
                    self.cursor = prev;
                    break;
                }
                0 if self.cursor >= self.plen => break,
                _ => {
                    prev = self.cursor;
                    buffer.truncate(first);
                    buffer.push(ch);
                    first += 1;
                    if is_supplementary(ch) {
                        has_supplementary = true;
                    }
                    ch = self.next();
                    continue;
                }
            }
        }
        buffer.truncate(first);
        if first == 1 {
            let p = self.single(buffer[0]);
            Ok(self.new_char_property(p))
        } else {
            Ok(self.new_slice(buffer, has_supplementary))
        }
    }

    fn new_slice(&mut self, buf: Vec<i32>, supplementary: bool) -> usize {
        let (buf, case) = if self.has(CASE_INSENSITIVE) {
            if self.has(UNICODE_CASE) {
                (
                    buf.iter().map(|&c| to_lower(to_upper(c))).collect(),
                    SliceCase::Unicode,
                )
            } else {
                (
                    buf.iter().map(|&c| ascii_to_lower(c)).collect(),
                    SliceCase::Ascii,
                )
            }
        } else {
            (buf, SliceCase::Exact)
        };
        self.add(Kind::Slice {
            buf,
            case,
            supplementary,
        })
    }

    fn new_char_property(&mut self, p: Cp) -> usize {
        if !p.bmp {
            self.has_supplementary = true;
        }
        self.add(Kind::Char(p))
    }

    fn single(&self, ch: i32) -> Cp {
        if self.has(CASE_INSENSITIVE) {
            if self.has(UNICODE_CASE) {
                let up = to_upper(ch);
                let low = to_lower(up);
                if up != low {
                    return cp(Pred::SingleU(low), false);
                }
            } else if is_ascii(ch) {
                let low = ascii_to_lower(ch);
                let up = ascii_to_upper(ch);
                if low != up {
                    return cp(Pred::SingleI(low, up), true);
                }
            }
        }
        if is_supplementary(ch) {
            return cp(Pred::Single(ch), false);
        }
        cp(Pred::Single(ch), true)
    }

    fn ref_(&mut self, mut ref_num: usize) -> usize {
        loop {
            let ch = self.peek();
            if ascii_is_digit(ch) {
                let new_ref = ref_num * 10 + (ch - '0' as i32) as usize;
                if self.capturing - 1 < new_ref {
                    break;
                }
                ref_num = new_ref;
                self.read();
            } else {
                break;
            }
        }
        let ci = if self.has(CASE_INSENSITIVE) {
            Some(self.has(UNICODE_CASE))
        } else {
            None
        };
        self.add(Kind::BackRef {
            group: ref_num * 2,
            ci,
        })
    }

    fn set_predicate(&mut self, p: Cp, inclass: bool) {
        if !inclass {
            self.root = self.new_char_property(p.clone());
        }
        self.predicate = Some(p);
    }

    /// `Pattern.escape`: a character, or -1 with `root` (outside a class)
    /// and `predicate` set when `create`.
    fn escape(&mut self, inclass: bool, create: bool, isrange: bool) -> CompileResult<i32> {
        let ch = self.skip();
        let c = char::from_u32(ch as u32).unwrap_or('\0');
        match c {
            '0' => return self.o(),
            '1'..='9' => {
                if !inclass {
                    if create {
                        self.root = self.ref_((ch - '0' as i32) as usize);
                    }
                    return Ok(-1);
                }
            }
            'A' => {
                if !inclass {
                    if create {
                        self.root = self.add(Kind::Begin);
                    }
                    return Ok(-1);
                }
            }
            'B' => {
                if !inclass {
                    if create {
                        self.root = self.add(Kind::Bound(BOUND_NONE));
                    }
                    return Ok(-1);
                }
            }
            'D' | 'd' | 'S' | 's' | 'W' | 'w' | 'H' | 'h' | 'V' | 'v' => {
                if c == 'v' && isrange {
                    return Ok(0x0B);
                }
                if create {
                    let (pred, bmp) = match c.to_ascii_lowercase() {
                        'd' => (Pred::AsciiDigit, true),
                        's' => (Pred::AsciiSpace, true),
                        'w' => (Pred::AsciiWord, true),
                        'h' => (Pred::HorizWs, true),
                        _ => (Pred::VertWs, true),
                    };
                    let mut p = cp(pred, bmp);
                    if c.is_ascii_uppercase() {
                        p = p.negate();
                    }
                    self.set_predicate(p, inclass);
                }
                return Ok(-1);
            }
            'G' => {
                if !inclass {
                    if create {
                        self.root = self.add(Kind::LastMatch);
                    }
                    return Ok(-1);
                }
            }
            'N' => return Err(not_supported("\\N{name}")),
            'R' => {
                if !inclass {
                    if create {
                        self.root = self.add(Kind::LineEnding);
                    }
                    return Ok(-1);
                }
            }
            'X' => {
                if !inclass {
                    return Err(not_supported("\\X"));
                }
            }
            'Z' => {
                if !inclass {
                    if create {
                        let multiline = false;
                        self.root = if self.has(UNIX_LINES) {
                            self.add(Kind::UnixDollar(multiline))
                        } else {
                            self.add(Kind::Dollar(multiline))
                        };
                    }
                    return Ok(-1);
                }
            }
            'a' => return Ok(0x07),
            'b' => {
                if !inclass {
                    if create {
                        if self.peek() == '{' as i32 {
                            if self.skip() == 'g' as i32 {
                                if self.read() == '}' as i32 {
                                    return Err(not_supported("\\b{g}"));
                                }
                                return Err(self.error("Illegal/unsupported escape sequence"));
                            }
                            self.unread();
                            self.unread();
                        }
                        self.root = self.add(Kind::Bound(BOUND_BOTH));
                    }
                    return Ok(-1);
                }
            }
            'c' => return self.c(),
            'e' => return Ok(0x1B),
            'f' => return Ok(0x0C),
            'k' => {
                if !inclass {
                    if self.read() != '<' as i32 {
                        return Err(
                            self.error("\\k is not followed by '<' for named capturing group")
                        );
                    }
                    let first = self.read();
                    let name = self.groupname(first)?;
                    let Some(group) = self.named_group(&name) else {
                        return Err(
                            self.error(&format!("named capturing group <{name}> does not exist"))
                        );
                    };
                    if create {
                        let ci = if self.has(CASE_INSENSITIVE) {
                            Some(self.has(UNICODE_CASE))
                        } else {
                            None
                        };
                        self.root = self.add(Kind::BackRef {
                            group: group * 2,
                            ci,
                        });
                    }
                    return Ok(-1);
                }
            }
            'n' => return Ok('\n' as i32),
            'r' => return Ok('\r' as i32),
            't' => return Ok('\t' as i32),
            'u' => return self.u(),
            'x' => return self.x(),
            'z' => {
                if !inclass {
                    if create {
                        self.root = self.add(Kind::End);
                    }
                    return Ok(-1);
                }
            }
            'C' | 'E' | 'F' | 'I' | 'J' | 'K' | 'L' | 'M' | 'O' | 'P' | 'Q' | 'T' | 'U' | 'Y'
            | 'g' | 'i' | 'j' | 'l' | 'm' | 'o' | 'p' | 'q' | 'y' => {}
            _ => return Ok(ch),
        }
        Err(self.error("Illegal/unsupported escape sequence"))
    }

    fn named_group(&self, name: &str) -> Option<usize> {
        self.named.iter().find(|(n, _)| n == name).map(|&(_, g)| g)
    }

    fn c(&mut self) -> CompileResult<i32> {
        if self.cursor < self.plen {
            return Ok(self.read() ^ 64);
        }
        Err(self.error("Illegal control escape sequence"))
    }

    fn o(&mut self) -> CompileResult<i32> {
        let is_oct = |c: i32| ('0' as i32..='7' as i32).contains(&c);
        let n = self.read();
        if is_oct(n) {
            let m = self.read();
            if is_oct(m) {
                let o = self.read();
                if is_oct(o) && ('0' as i32..='3' as i32).contains(&n) {
                    return Ok((n - '0' as i32) * 64 + (m - '0' as i32) * 8 + (o - '0' as i32));
                }
                self.unread();
                return Ok((n - '0' as i32) * 8 + (m - '0' as i32));
            }
            self.unread();
            return Ok(n - '0' as i32);
        }
        Err(self.error("Illegal octal escape sequence"))
    }

    fn x(&mut self) -> CompileResult<i32> {
        let mut n = self.read();
        if ascii_is(n, A_HEX) {
            let m = self.read();
            if ascii_is(m, A_HEX) {
                return Ok(ascii_to_digit(n) * 16 + ascii_to_digit(m));
            }
        } else if n == '{' as i32 && {
            let p = self.peek();
            ascii_is(p, A_HEX)
        } {
            let mut ch: i32 = 0;
            loop {
                n = self.read();
                if !ascii_is(n, A_HEX) {
                    break;
                }
                ch = (ch << 4) + ascii_to_digit(n);
                if ch > 0x10FFFF {
                    return Err(self.error("Hexadecimal codepoint is too big"));
                }
            }
            if n != '}' as i32 {
                return Err(self.error("Unclosed hexadecimal escape sequence"));
            }
            return Ok(ch);
        }
        Err(self.error("Illegal hexadecimal escape sequence"))
    }

    fn uxxxx(&mut self) -> CompileResult<i32> {
        let mut n = 0;
        for _ in 0..4 {
            let ch = self.read();
            if !ascii_is(ch, A_HEX) {
                return Err(self.error("Illegal Unicode escape sequence"));
            }
            n = n * 16 + ascii_to_digit(ch);
        }
        Ok(n)
    }

    fn u(&mut self) -> CompileResult<i32> {
        let n = self.uxxxx()?;
        if is_high(n as u16) {
            let cur = self.cursor;
            if self.read() == '\\' as i32 && self.read() == 'u' as i32 {
                let n2 = self.uxxxx()?;
                if is_low(n2 as u16) {
                    return Ok(0x10000 + ((n - 0xD800) << 10) + (n2 - 0xDC00));
                }
            }
            self.cursor = cur;
        }
        Ok(n)
    }

    fn clazz(&mut self, consume: bool) -> CompileResult<Cp> {
        self.enter()?;
        let mut prev: Option<Cp> = None;
        let mut curr: Option<Cp> = None;
        let bits = Rc::new(RefCell::new([false; 256]));
        let bits_cp = cp(Pred::Bits(bits.clone()), true);
        let mut is_neg = false;
        let mut has_bits = false;
        let mut ch = self.next();
        if ch == '^' as i32 && self.t(self.cursor - 1) == '[' as i32 {
            ch = self.next();
            is_neg = true;
        }
        loop {
            match ch {
                c if c == '[' as i32 => {
                    let c = self.clazz(true)?;
                    curr = Some(c.clone());
                    prev = Some(match prev {
                        None => c,
                        Some(p) => p.union(c),
                    });
                    ch = self.peek();
                    continue;
                }
                c if c == '&' as i32 => {
                    ch = self.next();
                    if ch == '&' as i32 {
                        ch = self.next();
                        let mut right: Option<Cp> = None;
                        while ch != ']' as i32 && ch != '&' as i32 {
                            let r = if ch == '[' as i32 {
                                self.clazz(true)?
                            } else {
                                self.unread();
                                self.clazz(false)?
                            };
                            right = Some(match right {
                                None => r,
                                Some(x) => x.union(r),
                            });
                            ch = self.peek();
                        }
                        if has_bits {
                            match prev {
                                None => {
                                    prev = Some(bits_cp.clone());
                                    curr = Some(bits_cp.clone());
                                }
                                Some(p) => prev = Some(p.union(bits_cp.clone())),
                            }
                            has_bits = false;
                        }
                        if right.is_some() {
                            curr = right.clone();
                        }
                        match prev {
                            None => match right {
                                None => return Err(self.error("Bad class syntax")),
                                Some(r) => prev = Some(r),
                            },
                            Some(p) => match curr.clone() {
                                None => return Err(self.error("Bad intersection syntax")),
                                Some(c) => prev = Some(p.and(c)),
                            },
                        }
                        continue;
                    }
                    // A literal '&': range() reads it.
                    self.unread();
                }
                0 => {
                    if self.cursor >= self.plen {
                        return Err(self.error("Unclosed character class"));
                    }
                }
                // A ']' first in the class is a literal, which range() reads.
                c if c == ']' as i32 && (prev.is_some() || has_bits) => {
                    if consume {
                        self.next();
                    }
                    let p = match prev {
                        None => bits_cp,
                        Some(p) if has_bits => p.union(bits_cp),
                        Some(p) => p,
                    };
                    self.depth -= 1;
                    return Ok(if is_neg { p.negate() } else { p });
                }
                _ => {}
            }
            let c = self.range(&bits)?;
            match c {
                None => has_bits = true,
                Some(c) => {
                    curr = Some(c.clone());
                    prev = Some(match prev {
                        None => c,
                        Some(p) => {
                            if Rc::ptr_eq(&p.pred, &c.pred) {
                                p
                            } else {
                                p.union(c)
                            }
                        }
                    });
                }
            }
            ch = self.peek();
        }
    }

    fn bits_or_single(&self, bits: &Rc<RefCell<[bool; 256]>>, ch: i32) -> Option<Cp> {
        let ci_u = self.has(CASE_INSENSITIVE) && self.has(UNICODE_CASE);
        if ch < 256
            && !(ci_u
                && matches!(
                    ch,
                    0xFF | 0xB5 | 0x49 | 0x69 | 0x53 | 0x73 | 0x4B | 0x6B | 0xC5 | 0xE5
                ))
        {
            let mut b = bits.borrow_mut();
            if self.has(CASE_INSENSITIVE) {
                if is_ascii(ch) {
                    b[ascii_to_upper(ch) as usize] = true;
                    b[ascii_to_lower(ch) as usize] = true;
                } else if self.has(UNICODE_CASE) {
                    b[to_lower(ch) as usize & 0xFF] = true;
                    b[to_upper(ch) as usize & 0xFF] = true;
                }
            }
            b[ch as usize] = true;
            return None;
        }
        Some(self.single(ch))
    }

    /// `Pattern.range`: `None` when the character went into `bits`.
    fn range(&mut self, bits: &Rc<RefCell<[bool; 256]>>) -> CompileResult<Option<Cp>> {
        let mut ch = self.peek();
        if ch == '\\' as i32 {
            ch = self.next_escaped();
            if ch == 'p' as i32 || ch == 'P' as i32 {
                let comp = ch == 'P' as i32;
                let mut one_letter = true;
                ch = self.next();
                if ch != '{' as i32 {
                    self.unread();
                } else {
                    one_letter = false;
                }
                return self.family(one_letter, comp).map(Some);
            }
            let isrange = self.t(self.cursor + 1) == '-' as i32;
            self.unread();
            ch = self.escape(true, true, isrange)?;
            if ch == -1 {
                return Ok(self.predicate.clone());
            }
        } else {
            self.next();
        }
        if ch >= 0 {
            if self.peek() == '-' as i32 {
                let end_range = self.t(self.cursor + 1);
                if end_range == '[' as i32 {
                    return Ok(self.bits_or_single(bits, ch));
                }
                if end_range != ']' as i32 {
                    self.next();
                    let mut m = self.peek();
                    if m == '\\' as i32 {
                        m = self.escape(true, false, true)?;
                    } else {
                        self.next();
                    }
                    if m < ch {
                        return Err(self.error("Illegal character range"));
                    }
                    let p = if self.has(CASE_INSENSITIVE) {
                        if self.has(UNICODE_CASE) {
                            cp(Pred::CiRangeU(ch, m), false)
                        } else {
                            cp(Pred::CiRange(ch, m), false)
                        }
                    } else {
                        let bmp = m < 0xD800 || (ch > 0xDFFF && m < 0x10000);
                        cp(Pred::Range(ch, m), bmp)
                    };
                    return Ok(Some(p));
                }
            }
            return Ok(self.bits_or_single(bits, ch));
        }
        let c = char::from_u32(ch as u32 & 0xFFFF).unwrap_or('\u{FFFD}');
        Err(self.error(&format!("Unexpected character '{c}'")))
    }

    fn family(&mut self, single_letter: bool, complement: bool) -> CompileResult<Cp> {
        self.next();
        let name: String;
        if single_letter {
            let c = self.t(self.cursor);
            name = char::from_u32(c as u32)
                .map(String::from)
                .unwrap_or_default();
            self.read();
        } else {
            let i = self.cursor;
            self.mark('}' as i32);
            while self.read() != '}' as i32 {}
            self.mark(0);
            let j = self.cursor;
            if j > self.plen {
                return Err(self.error("Unclosed character family"));
            }
            if i + 1 >= j {
                return Err(self.error("Empty character family"));
            }
            name = self.temp[i..j - 1]
                .iter()
                .filter_map(|&c| char::from_u32(c as u32))
                .collect();
        }
        let ci = self.has(CASE_INSENSITIVE);
        let p = if let Some(eq) = name.find('=') {
            let value = &name[eq + 1..];
            let key = name[..eq].to_ascii_lowercase();
            match key.as_str() {
                "sc" | "script" | "blk" | "block" => {
                    return Err(not_supported(&format!("the property \\p{{{name}}}")));
                }
                "gc" | "general_category" => for_property(value, ci)?,
                _ => None,
            }
            .ok_or_else(|| {
                self.error(&format!(
                    "Unknown Unicode property {{name=<{key}>, value=<{value}>}}"
                ))
            })?
        } else if name.starts_with("In") {
            return Err(not_supported(&format!("the block \\p{{{name}}}")));
        } else if let Some(short) = name.strip_prefix("Is") {
            if UNICODE_PROPERTIES.contains(&short.to_uppercase().as_str()) {
                return Err(not_supported(&format!("the property \\p{{{name}}}")));
            }
            match for_property(short, ci)? {
                Some(p) => p,
                // A script name, or an unknown one: Java tells them apart
                // with its script table.
                None => return Err(not_supported(&format!("the script \\p{{{name}}}"))),
            }
        } else {
            for_property(&name, ci)?
                .ok_or_else(|| self.error(&format!("Unknown character property name {{{name}}}")))?
        };
        Ok(if complement {
            self.has_supplementary = true;
            p.negate()
        } else {
            p
        })
    }

    fn groupname(&mut self, mut ch: i32) -> CompileResult<String> {
        let mut s = String::new();
        if !ascii_is(ch, A_ALPHA) {
            return Err(self.error("capturing group name does not start with a Latin letter"));
        }
        loop {
            s.push(ch as u8 as char);
            ch = self.read();
            if !ascii_is(ch, A_ALNUM) {
                break;
            }
        }
        if ch != '>' as i32 {
            return Err(self.error("named capturing group is missing trailing '>'"));
        }
        Ok(s)
    }

    /// `createGroup`: the head; `root` is the tail.
    fn create_group(&mut self, anonymous: bool) -> usize {
        let local = self.local_count;
        self.local_count += 1;
        let mut group = 0;
        if !anonymous {
            group = self.capturing;
            self.capturing += 1;
        }
        let head = self.add(Kind::GroupHead { local });
        self.root = self.add(Kind::GroupTail {
            local,
            group: group * 2,
        });
        head
    }

    fn group0(&mut self) -> CompileResult<Option<usize>> {
        self.enter()?;
        let mut capturing_group = false;
        let mut head;
        let mut tail;
        let save = self.flags0;
        self.root = NONE;
        let mut ch = self.next();
        if ch == '?' as i32 {
            ch = self.skip();
            let c = char::from_u32(ch as u32).unwrap_or('\0');
            match c {
                ':' => {
                    head = self.create_group(true);
                    tail = self.root;
                    let e = self.expr(tail)?;
                    self.nodes[head].next = e;
                }
                '=' | '!' => {
                    head = self.create_group(true);
                    tail = self.root;
                    let e = self.expr(tail)?;
                    self.nodes[head].next = e;
                    head = if c == '=' {
                        self.add(Kind::Pos { cond: head })
                    } else {
                        self.add(Kind::Neg { cond: head })
                    };
                    tail = head;
                }
                '>' => {
                    head = self.create_group(true);
                    tail = self.root;
                    let e = self.expr(tail)?;
                    self.nodes[head].next = e;
                    head = self.add(Kind::Ques {
                        atom: head,
                        ty: Qtype::Independent,
                    });
                    tail = head;
                }
                '<' => {
                    ch = self.read();
                    if ch != '=' as i32 && ch != '!' as i32 {
                        let name = self.groupname(ch)?;
                        if self.named_group(&name).is_some() {
                            return Err(self.error(&format!(
                                "Named capturing group <{name}> is already defined"
                            )));
                        }
                        capturing_group = true;
                        head = self.create_group(false);
                        tail = self.root;
                        self.named.push((name, self.capturing - 1));
                        let e = self.expr(tail)?;
                        self.nodes[head].next = e;
                    } else {
                        let start = self.cursor;
                        head = self.create_group(true);
                        tail = self.root;
                        let e = self.expr(tail)?;
                        self.nodes[head].next = e;
                        self.nodes[tail].next = LOOKBEHIND_END;
                        let mut info = TreeInfo::new();
                        study(&self.nodes, head, &mut info);
                        if !info.max_valid {
                            return Err(self.error(
                                "Look-behind group does not have an obvious maximum length",
                            ));
                        }
                        let supplementary = self.temp[start..self.plen]
                            .iter()
                            .any(|&c| is_supplementary(c));
                        head = self.add(Kind::Behind {
                            cond: head,
                            rmax: info.max_length,
                            rmin: info.min_length,
                            supplementary,
                            negative: ch == '!' as i32,
                        });
                        tail = head;
                    }
                }
                '$' | '@' => return Err(self.error("Unknown group type")),
                _ => {
                    self.unread();
                    self.add_flag();
                    ch = self.read();
                    if ch == ')' as i32 {
                        self.depth -= 1;
                        return Ok(None);
                    }
                    if ch != ':' as i32 {
                        return Err(self.error("Unknown inline modifier"));
                    }
                    head = self.create_group(true);
                    tail = self.root;
                    let e = self.expr(tail)?;
                    self.nodes[head].next = e;
                }
            }
        } else {
            capturing_group = true;
            head = self.create_group(false);
            tail = self.root;
            let e = self.expr(tail)?;
            self.nodes[head].next = e;
        }
        self.accept(')' as i32, "Unclosed group")?;
        self.flags0 = save;
        self.depth -= 1;

        let node = self.closure(head)?;
        if node == head {
            self.root = tail;
            return Ok(Some(node));
        }
        if head == tail {
            self.root = node;
            return Ok(Some(node));
        }
        match self.nodes[node].kind {
            Kind::Ques { ty, .. } => {
                if ty == Qtype::Possessive {
                    self.root = node;
                    return Ok(Some(node));
                }
                let conn = self.add(Kind::BranchConn);
                self.nodes[tail].next = conn;
                let atoms = if ty == Qtype::Greedy {
                    vec![Some(head), None]
                } else {
                    vec![None, Some(head)]
                };
                let branch = self.add(Kind::Branch { atoms, conn });
                self.root = conn;
                Ok(Some(branch))
            }
            Kind::Curly { cmin, cmax, ty, .. } => {
                if ty == Qtype::Possessive {
                    self.root = node;
                    return Ok(Some(node));
                }
                let mut info = TreeInfo::new();
                if study(&self.nodes, head, &mut info) {
                    let Kind::GroupTail { local, group } = self.nodes[tail].kind else {
                        unreachable!("a group ends with its tail");
                    };
                    let atom = self.nodes[head].next;
                    let gc = self.add(Kind::GroupCurly {
                        atom,
                        cmin,
                        cmax,
                        ty,
                        local,
                        group,
                        capture: capturing_group,
                    });
                    self.root = gc;
                    Ok(Some(gc))
                } else {
                    let Kind::GroupHead { local: begin } = self.nodes[head].kind else {
                        unreachable!("a group starts with its head");
                    };
                    let looped = self.add(Kind::Loop {
                        body: head,
                        count: self.local_count,
                        begin,
                        cmin,
                        cmax,
                        lazy: ty != Qtype::Greedy,
                    });
                    let prolog = self.add(Kind::Prolog { looped });
                    self.local_count += 1;
                    self.nodes[tail].next = looped;
                    self.root = looped;
                    Ok(Some(prolog))
                }
            }
            _ => Err(self.error("Internal logic error")),
        }
    }

    fn add_flag(&mut self) {
        let mut ch = self.peek();
        loop {
            let c = char::from_u32(ch as u32).unwrap_or('\0');
            match c {
                'i' => self.flags0 |= CASE_INSENSITIVE,
                'm' => self.flags0 |= MULTILINE,
                's' => self.flags0 |= DOTALL,
                'd' => self.flags0 |= UNIX_LINES,
                'u' => self.flags0 |= UNICODE_CASE,
                'c' => self.flags0 |= CANON_EQ,
                'x' => self.flags0 |= COMMENTS,
                'U' => self.flags0 |= UNICODE_CHARACTER_CLASS | UNICODE_CASE,
                '-' => {
                    self.next();
                    self.sub_flag();
                    return;
                }
                _ => return,
            }
            ch = self.next();
        }
    }

    fn sub_flag(&mut self) {
        let mut ch = self.peek();
        loop {
            let c = char::from_u32(ch as u32).unwrap_or('\0');
            match c {
                'i' => self.flags0 &= !CASE_INSENSITIVE,
                'm' => self.flags0 &= !MULTILINE,
                's' => self.flags0 &= !DOTALL,
                'd' => self.flags0 &= !UNIX_LINES,
                'u' => self.flags0 &= !UNICODE_CASE,
                'c' => self.flags0 &= !CANON_EQ,
                'x' => self.flags0 &= !COMMENTS,
                'U' => self.flags0 &= !(UNICODE_CHARACTER_CLASS | UNICODE_CASE),
                _ => return,
            }
            ch = self.next();
        }
    }

    fn qtype(&mut self) -> Qtype {
        let ch = self.next();
        if ch == '?' as i32 {
            self.next();
            Qtype::Lazy
        } else if ch == '+' as i32 {
            self.next();
            Qtype::Possessive
        } else {
            Qtype::Greedy
        }
    }

    fn curly(&mut self, prev: usize, cmin: i32) -> usize {
        let ty = self.qtype();
        if ty == Qtype::Greedy
            && let Kind::Char(p) = &self.nodes[prev].kind
        {
            let pred = p.clone();
            return self.add(Kind::Greedy { pred, cmin });
        }
        self.add(Kind::Curly {
            atom: prev,
            cmin,
            cmax: MAX_REPS,
            ty,
        })
    }

    fn closure(&mut self, prev: usize) -> CompileResult<usize> {
        let ch = self.peek();
        if self.flags_need_check() {
            return Err(not_supported("the U or c inline flag"));
        }
        match char::from_u32(ch as u32).unwrap_or('\0') {
            '?' => {
                let ty = self.qtype();
                Ok(self.add(Kind::Ques { atom: prev, ty }))
            }
            '*' => Ok(self.curly(prev, 0)),
            '+' => Ok(self.curly(prev, 1)),
            '{' => {
                let mut ch = self.skip();
                if !ascii_is_digit(ch) {
                    return Err(self.error("Illegal repetition"));
                }
                let mut cmin: i32 = 0;
                let cmax: i32;
                let overflow = |p: &Parser| p.error("Illegal repetition range");
                loop {
                    cmin = cmin
                        .checked_mul(10)
                        .and_then(|v| v.checked_add(ch - '0' as i32))
                        .ok_or_else(|| overflow(self))?;
                    ch = self.read();
                    if !ascii_is_digit(ch) {
                        break;
                    }
                }
                if ch == ',' as i32 {
                    ch = self.read();
                    if ch == '}' as i32 {
                        self.unread();
                        return Ok(self.curly(prev, cmin));
                    }
                    let mut max: i32 = 0;
                    while ascii_is_digit(ch) {
                        max = max
                            .checked_mul(10)
                            .and_then(|v| v.checked_add(ch - '0' as i32))
                            .ok_or_else(|| overflow(self))?;
                        ch = self.read();
                    }
                    cmax = max;
                } else {
                    cmax = cmin;
                }
                if ch != '}' as i32 {
                    return Err(self.error("Unclosed counted closure"));
                }
                if cmax < cmin {
                    return Err(self.error("Illegal repetition range"));
                }
                self.unread();
                let ty = self.qtype();
                Ok(if cmin == 0 && cmax == 1 {
                    self.add(Kind::Ques { atom: prev, ty })
                } else {
                    self.add(Kind::Curly {
                        atom: prev,
                        cmin,
                        cmax,
                        ty,
                    })
                })
            }
            _ => Ok(prev),
        }
    }

    /// Whether an inline flag turned on what FerroBASIC does not support.
    fn flags_need_check(&self) -> bool {
        self.has(UNICODE_CHARACTER_CLASS) || self.has(CANON_EQ)
    }
}

// ---------------------------------------------------------------------------
// Matching.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AcceptMode {
    NoAnchor,
    EndAnchor,
}

/// The state of a `java.util.regex.Matcher`, without its text.
#[derive(Debug, Clone)]
struct State {
    groups: Vec<i32>,
    locals: Vec<i32>,
    first: i32,
    last: i32,
    old_last: i32,
    from: i32,
    to: i32,
    lookbehind_to: i32,
    accept_mode: AcceptMode,
    depth: usize,
    overflow: bool,
}

fn stack_overflow() -> Exc {
    Exc::bare(STACK_OVERFLOW)
}

struct Ctx<'a> {
    nodes: &'a [Node],
    s: &'a [u16],
    st: &'a mut State,
}

impl Ctx<'_> {
    fn m(&mut self, n: usize, i: i32) -> bool {
        if self.st.overflow {
            return false;
        }
        self.st.depth += 1;
        if self.st.depth > MAX_DEPTH {
            self.st.overflow = true;
            self.st.depth -= 1;
            return false;
        }
        let r = self.m0(n, i);
        self.st.depth -= 1;
        r && !self.st.overflow
    }

    fn at(&self, i: i32) -> i32 {
        self.s[i as usize] as i32
    }

    fn m0(&mut self, n: usize, i: i32) -> bool {
        let nodes = self.nodes;
        let node = &nodes[n];
        let next = node.next;
        let to = self.st.to;
        match &node.kind {
            Kind::Accept => {
                self.st.last = i;
                self.st.groups[0] = self.st.first;
                self.st.groups[1] = i;
                true
            }
            Kind::Last => {
                if self.st.accept_mode == AcceptMode::EndAnchor && i != to {
                    return false;
                }
                self.st.last = i;
                self.st.groups[0] = self.st.first;
                self.st.groups[1] = i;
                true
            }
            Kind::Start {
                min_length,
                supplementary,
            } => {
                if i > to - min_length {
                    return false;
                }
                let guard = to - min_length;
                let mut i = i;
                while i <= guard {
                    if self.m(next, i) {
                        self.st.first = i;
                        self.st.groups[0] = i;
                        self.st.groups[1] = self.st.last;
                        return true;
                    }
                    if self.st.overflow {
                        return false;
                    }
                    if *supplementary {
                        if i == guard {
                            break;
                        }
                        let c = self.s[i as usize];
                        i += 1;
                        if is_high(c) && i < self.s.len() as i32 && is_low(self.s[i as usize]) {
                            i += 1;
                        }
                    } else {
                        i += 1;
                    }
                }
                false
            }
            Kind::Begin => {
                if i == self.st.from && self.m(next, i) {
                    self.st.first = i;
                    self.st.groups[0] = i;
                    self.st.groups[1] = self.st.last;
                    true
                } else {
                    false
                }
            }
            Kind::End => i == to && self.m(next, i),
            Kind::Caret => {
                if i == to {
                    return false;
                }
                if i > self.st.from {
                    let ch = self.at(i - 1);
                    if ch != 0x0A && ch != 0x0D && (ch | 1) != 0x2029 && ch != 0x85 {
                        return false;
                    }
                    if ch == 0x0D && self.at(i) == 0x0A {
                        return false;
                    }
                }
                self.m(next, i)
            }
            Kind::UnixCaret => {
                if i == to {
                    return false;
                }
                if i > self.st.from && self.at(i - 1) != 0x0A {
                    return false;
                }
                self.m(next, i)
            }
            Kind::LastMatch => i == self.st.old_last && self.m(next, i),
            Kind::Dollar(multiline) => {
                let end = to;
                if !multiline {
                    if i < end - 2 {
                        return false;
                    }
                    if i == end - 2 && (self.at(i) != 0x0D || self.at(i + 1) != 0x0A) {
                        return false;
                    }
                }
                if i < end {
                    let ch = self.at(i);
                    if ch == 0x0A {
                        if i > 0 && self.at(i - 1) == 0x0D {
                            return false;
                        }
                        if *multiline {
                            return self.m(next, i);
                        }
                    } else if ch == 0x0D || ch == 0x85 || (ch | 1) == 0x2029 {
                        if *multiline {
                            return self.m(next, i);
                        }
                    } else {
                        return false;
                    }
                }
                self.m(next, i)
            }
            Kind::UnixDollar(multiline) => {
                if i < to {
                    let ch = self.at(i);
                    if ch == 0x0A {
                        if !multiline && i != to - 1 {
                            return false;
                        }
                        if *multiline {
                            return self.m(next, i);
                        }
                    } else {
                        return false;
                    }
                }
                self.m(next, i)
            }
            Kind::LineEnding => {
                if i < to {
                    let ch = self.at(i);
                    if matches!(ch, 0x0A | 0x0B | 0x0C | 0x85 | 0x2028 | 0x2029) {
                        return self.m(next, i + 1);
                    }
                    if ch == 0x0D {
                        let i = i + 1;
                        if i < to && self.at(i) == 0x0A && self.m(next, i + 1) {
                            return true;
                        }
                        return self.m(next, i);
                    }
                }
                false
            }
            Kind::Char(p) => {
                if i < to {
                    if p.bmp {
                        return p.is(self.at(i)) && self.m(next, i + 1);
                    }
                    let ch = code_point_at(self.s, i as usize);
                    let j = i + char_count(ch);
                    if j <= to {
                        return p.is(ch) && self.m(next, j);
                    }
                }
                false
            }
            Kind::Slice {
                buf,
                case,
                supplementary,
            } => {
                if !supplementary {
                    for (j, &b) in buf.iter().enumerate() {
                        let k = i + j as i32;
                        if k >= to {
                            return false;
                        }
                        let c = self.at(k);
                        let same = match case {
                            SliceCase::Exact => b == c,
                            SliceCase::Ascii => b == c || b == ascii_to_lower(c),
                            SliceCase::Unicode => b == c || b == to_lower(to_upper(c)),
                        };
                        if !same {
                            return false;
                        }
                    }
                    return self.m(next, i + buf.len() as i32);
                }
                let mut x = i;
                for &b in buf {
                    if x >= to {
                        return false;
                    }
                    let c = code_point_at(self.s, x as usize);
                    let same = match case {
                        SliceCase::Exact => b == c,
                        SliceCase::Ascii => b == c || b == ascii_to_lower(c),
                        SliceCase::Unicode => b == c || b == to_lower(to_upper(c)),
                    };
                    if !same {
                        return false;
                    }
                    x += char_count(c);
                    if x > to {
                        return false;
                    }
                }
                self.m(next, x)
            }
            Kind::Ques { atom, ty } => match ty {
                Qtype::Greedy => {
                    (self.m(*atom, i) && {
                        let last = self.st.last;
                        self.m(next, last)
                    }) || self.m(next, i)
                }
                Qtype::Lazy => {
                    self.m(next, i)
                        || (self.m(*atom, i) && {
                            let last = self.st.last;
                            self.m(next, last)
                        })
                }
                Qtype::Possessive => {
                    let i = if self.m(*atom, i) { self.st.last } else { i };
                    self.m(next, i)
                }
                Qtype::Independent => {
                    self.m(*atom, i) && {
                        let last = self.st.last;
                        self.m(next, last)
                    }
                }
            },
            Kind::Greedy { pred, cmin } => self.greedy(pred, *cmin, next, i),
            Kind::Curly {
                atom,
                cmin,
                cmax,
                ty,
            } => {
                let mut i = i;
                let mut j = 0;
                while j < *cmin {
                    if self.m(*atom, i) {
                        i = self.st.last;
                        j += 1;
                        continue;
                    }
                    return false;
                }
                match ty {
                    Qtype::Greedy => self.curly0(*atom, *cmax, next, i, j),
                    Qtype::Lazy => self.curly1(*atom, *cmax, next, i, j),
                    _ => self.curly2(*atom, *cmax, next, i, j),
                }
            }
            Kind::GroupCurly {
                atom,
                cmin,
                cmax,
                ty,
                local,
                group,
                capture,
            } => self.group_curly(*atom, *cmin, *cmax, *ty, *local, *group, *capture, next, i),
            Kind::BranchConn => self.m(next, i),
            Kind::Branch { atoms, conn } => {
                for atom in atoms {
                    match atom {
                        None => {
                            if self.m(nodes[*conn].next, i) {
                                return true;
                            }
                        }
                        Some(a) => {
                            if self.m(*a, i) {
                                return true;
                            }
                        }
                    }
                    if self.st.overflow {
                        return false;
                    }
                }
                false
            }
            Kind::GroupHead { local } => {
                let save = self.st.locals[*local];
                self.st.locals[*local] = i;
                let ret = self.m(next, i);
                self.st.locals[*local] = save;
                ret
            }
            Kind::GroupTail { local, group } => {
                let tmp = self.st.locals[*local];
                if tmp >= 0 {
                    let (gs, ge) = (self.st.groups[*group], self.st.groups[group + 1]);
                    self.st.groups[*group] = tmp;
                    self.st.groups[group + 1] = i;
                    if self.m(next, i) {
                        return true;
                    }
                    self.st.groups[*group] = gs;
                    self.st.groups[group + 1] = ge;
                    false
                } else {
                    self.st.last = i;
                    true
                }
            }
            Kind::Prolog { looped } => self.loop_init(*looped, i),
            Kind::Loop { .. } => self.loop_match(n, i),
            Kind::BackRef { group, ci } => {
                let j = self.st.groups[*group];
                let k = self.st.groups[group + 1];
                let size = k - j;
                if j < 0 {
                    return false;
                }
                if i + size > to {
                    return false;
                }
                match ci {
                    None => {
                        for index in 0..size {
                            if self.at(i + index) != self.at(j + index) {
                                return false;
                            }
                        }
                    }
                    Some(unicode) => {
                        let (mut x, mut y) = (i as usize, j as usize);
                        let mut count = size;
                        let mut index = 0;
                        while index < count {
                            let c1 = code_point_at(self.s, x);
                            let c2 = code_point_at(self.s, y);
                            if c1 != c2 {
                                if *unicode {
                                    let cc1 = to_upper(c1);
                                    let cc2 = to_upper(c2);
                                    if cc1 != cc2 && to_lower(cc1) != to_lower(cc2) {
                                        return false;
                                    }
                                } else if ascii_to_lower(c1) != ascii_to_lower(c2) {
                                    return false;
                                }
                            }
                            x += char_count(c1) as usize;
                            y += char_count(c2) as usize;
                            if c1 >= 0x10000 {
                                count -= 1;
                            }
                            index += 1;
                        }
                    }
                }
                self.m(next, i + size)
            }
            Kind::Pos { cond } => self.m(*cond, i) && self.m(next, i),
            Kind::Neg { cond } => !self.m(*cond, i) && !self.st.overflow && self.m(next, i),
            Kind::LookBehindEnd => i == self.st.lookbehind_to,
            Kind::Behind {
                cond,
                rmax,
                rmin,
                supplementary,
                negative,
            } => {
                let start = self.st.from;
                let saved = self.st.lookbehind_to;
                self.st.lookbehind_to = i;
                let mut matched = false;
                if *supplementary {
                    let rmax_chars = count_chars(self.s, i, -rmax);
                    let rmin_chars = count_chars(self.s, i, -rmin);
                    let from = (i - rmax_chars).max(start);
                    let mut j = i - rmin_chars;
                    while !matched && j >= from {
                        matched = self.m(*cond, j);
                        j -= if j > from {
                            count_chars(self.s, j, -1)
                        } else {
                            1
                        };
                    }
                } else {
                    let from = (i - rmax).max(start);
                    let mut j = i - rmin;
                    while !matched && j >= from {
                        matched = self.m(*cond, j);
                        j -= 1;
                    }
                }
                self.st.lookbehind_to = saved;
                if self.st.overflow {
                    return false;
                }
                (matched != *negative) && self.m(next, i)
            }
            Kind::Bound(ty) => (self.bound(i) & ty) > 0 && self.m(next, i),
        }
    }

    fn greedy(&mut self, pred: &Cp, cmin: i32, next: usize, i: i32) -> bool {
        let to = self.st.to;
        let mut i = i;
        let mut n = 0;
        if pred.bmp {
            while i < to && pred.is(self.at(i)) {
                i += 1;
                n += 1;
            }
            while n >= cmin {
                if self.m(next, i) {
                    return true;
                }
                if self.st.overflow {
                    return false;
                }
                i -= 1;
                n -= 1;
            }
            return false;
        }
        let starti = i;
        while i < to {
            let mut ch = code_point_at(self.s, i as usize);
            let mut len = char_count(ch);
            if i + len > to {
                ch = self.at(i);
                len = 1;
            }
            if !pred.is(ch) {
                break;
            }
            i += len;
            n += 1;
        }
        while n >= cmin {
            if self.m(next, i) {
                return true;
            }
            if n == cmin || self.st.overflow {
                return false;
            }
            let ch = code_point_before(self.s, i as usize);
            i = starti.max(i - char_count(ch));
            n -= 1;
        }
        false
    }

    fn curly0(&mut self, atom: usize, cmax: i32, next: usize, i: i32, j: i32) -> bool {
        let (mut i, mut j) = (i, j);
        if j >= cmax {
            return self.m(next, i);
        }
        let back_limit = j;
        // Java's `while` here runs once: it ends in `return`, or breaks on
        // a zero-length match.
        if self.m(atom, i) && self.st.last != i {
            let k = self.st.last - i;
            i = self.st.last;
            j += 1;
            while j < cmax {
                if !self.m(atom, i) {
                    break;
                }
                if i + k != self.st.last {
                    let last = self.st.last;
                    if self.curly0(atom, cmax, next, last, j + 1) {
                        return true;
                    }
                    break;
                }
                i += k;
                j += 1;
            }
            while j >= back_limit {
                if self.m(next, i) {
                    return true;
                }
                if self.st.overflow {
                    return false;
                }
                i -= k;
                j -= 1;
            }
            return false;
        }
        self.m(next, i)
    }

    fn curly1(&mut self, atom: usize, cmax: i32, next: usize, i: i32, j: i32) -> bool {
        let (mut i, mut j) = (i, j);
        loop {
            if self.m(next, i) {
                return true;
            }
            if j >= cmax || self.st.overflow {
                return false;
            }
            if !self.m(atom, i) {
                return false;
            }
            if i == self.st.last {
                return false;
            }
            i = self.st.last;
            j += 1;
        }
    }

    fn curly2(&mut self, atom: usize, cmax: i32, next: usize, i: i32, j: i32) -> bool {
        let (mut i, mut j) = (i, j);
        while j < cmax {
            if !self.m(atom, i) {
                break;
            }
            if i == self.st.last {
                break;
            }
            i = self.st.last;
            j += 1;
        }
        self.m(next, i)
    }

    #[allow(clippy::too_many_arguments)]
    fn group_curly(
        &mut self,
        atom: usize,
        cmin: i32,
        cmax: i32,
        ty: Qtype,
        local: usize,
        group: usize,
        capture: bool,
        next: usize,
        i: i32,
    ) -> bool {
        let save0 = self.st.locals[local];
        let (mut save1, mut save2) = (0, 0);
        if capture {
            save1 = self.st.groups[group];
            save2 = self.st.groups[group + 1];
        }
        self.st.locals[local] = -1;
        let mut ret = true;
        let mut i = i;
        for _ in 0..cmin {
            if self.m(atom, i) {
                if capture {
                    self.st.groups[group] = i;
                    self.st.groups[group + 1] = self.st.last;
                }
                i = self.st.last;
            } else {
                ret = false;
                break;
            }
        }
        if ret {
            ret = match ty {
                Qtype::Greedy => self.gc0(atom, cmax, group, capture, next, i, cmin),
                Qtype::Lazy => self.gc1(atom, cmax, group, capture, next, i, cmin),
                _ => self.gc2(atom, cmax, group, capture, next, i, cmin),
            };
        }
        if !ret {
            self.st.locals[local] = save0;
            if capture {
                self.st.groups[group] = save1;
                self.st.groups[group + 1] = save2;
            }
        }
        ret
    }

    #[allow(clippy::too_many_arguments)]
    fn gc0(
        &mut self,
        atom: usize,
        cmax: i32,
        group: usize,
        capture: bool,
        next: usize,
        i: i32,
        j: i32,
    ) -> bool {
        let (mut i, mut j) = (i, j);
        let min = j;
        let (mut save0, mut save1) = (0, 0);
        if capture {
            save0 = self.st.groups[group];
            save1 = self.st.groups[group + 1];
        }
        'outer: {
            if j >= cmax {
                break 'outer;
            }
            if !self.m(atom, i) {
                break 'outer;
            }
            let k = self.st.last - i;
            if k <= 0 {
                if capture {
                    self.st.groups[group] = i;
                    self.st.groups[group + 1] = i + k;
                }
                i += k;
                break 'outer;
            }
            loop {
                if capture {
                    self.st.groups[group] = i;
                    self.st.groups[group + 1] = i + k;
                }
                i += k;
                j += 1;
                if j >= cmax {
                    break;
                }
                if !self.m(atom, i) {
                    break;
                }
                if i + k != self.st.last {
                    if self.gc0(atom, cmax, group, capture, next, i, j) {
                        return true;
                    }
                    break;
                }
            }
            while j > min {
                if self.m(next, i) {
                    if capture {
                        self.st.groups[group + 1] = i;
                        self.st.groups[group] = i - k;
                    }
                    return true;
                }
                if self.st.overflow {
                    return false;
                }
                i -= k;
                if capture {
                    self.st.groups[group + 1] = i;
                    self.st.groups[group] = i - k;
                }
                j -= 1;
            }
        }
        if capture {
            self.st.groups[group] = save0;
            self.st.groups[group + 1] = save1;
        }
        self.m(next, i)
    }

    #[allow(clippy::too_many_arguments)]
    fn gc1(
        &mut self,
        atom: usize,
        cmax: i32,
        group: usize,
        capture: bool,
        next: usize,
        i: i32,
        j: i32,
    ) -> bool {
        let (mut i, mut j) = (i, j);
        loop {
            if self.m(next, i) {
                return true;
            }
            if j >= cmax || self.st.overflow {
                return false;
            }
            if !self.m(atom, i) {
                return false;
            }
            if i == self.st.last {
                return false;
            }
            if capture {
                self.st.groups[group] = i;
                self.st.groups[group + 1] = self.st.last;
            }
            i = self.st.last;
            j += 1;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn gc2(
        &mut self,
        atom: usize,
        cmax: i32,
        group: usize,
        capture: bool,
        next: usize,
        i: i32,
        j: i32,
    ) -> bool {
        let (mut i, mut j) = (i, j);
        while j < cmax {
            if !self.m(atom, i) {
                break;
            }
            if capture {
                self.st.groups[group] = i;
                self.st.groups[group + 1] = self.st.last;
            }
            if i == self.st.last {
                break;
            }
            i = self.st.last;
            j += 1;
        }
        self.m(next, i)
    }

    fn loop_fields(&self, n: usize) -> (usize, usize, usize, i32, i32, bool, usize) {
        match &self.nodes[n].kind {
            Kind::Loop {
                body,
                count,
                begin,
                cmin,
                cmax,
                lazy,
            } => (
                *body,
                *count,
                *begin,
                *cmin,
                *cmax,
                *lazy,
                self.nodes[n].next,
            ),
            _ => unreachable!("a Prolog points at its Loop"),
        }
    }

    fn loop_match(&mut self, n: usize, i: i32) -> bool {
        let (body, count_i, begin, cmin, cmax, lazy, next) = self.loop_fields(n);
        if i > self.st.locals[begin] {
            let count = self.st.locals[count_i];
            if count < cmin {
                self.st.locals[count_i] = count + 1;
                let b = self.m(body, i);
                if !b {
                    self.st.locals[count_i] = count;
                }
                return b;
            }
            if lazy {
                if self.m(next, i) {
                    return true;
                }
                if count < cmax && !self.st.overflow {
                    self.st.locals[count_i] = count + 1;
                    let b = self.m(body, i);
                    if !b {
                        self.st.locals[count_i] = count;
                    }
                    return b;
                }
                return false;
            }
            if count < cmax {
                self.st.locals[count_i] = count + 1;
                if self.m(body, i) {
                    return true;
                }
                self.st.locals[count_i] = count;
                if self.st.overflow {
                    return false;
                }
            }
        }
        self.m(next, i)
    }

    fn loop_init(&mut self, n: usize, i: i32) -> bool {
        let (body, count_i, _, cmin, cmax, lazy, next) = self.loop_fields(n);
        let save = self.st.locals[count_i];
        let ret;
        if lazy {
            if 0 < cmin {
                self.st.locals[count_i] = 1;
                ret = self.m(body, i);
            } else if self.m(next, i) {
                ret = true;
            } else if 0 < cmax && !self.st.overflow {
                self.st.locals[count_i] = 1;
                ret = self.m(body, i);
            } else {
                ret = false;
            }
        } else if 0 < cmin {
            self.st.locals[count_i] = 1;
            ret = self.m(body, i);
        } else if 0 < cmax {
            self.st.locals[count_i] = 1;
            let r = self.m(body, i);
            ret = r || (!self.st.overflow && self.m(next, i));
        } else {
            ret = self.m(next, i);
        }
        self.st.locals[count_i] = save;
        ret
    }

    /// `Bound.check`.
    fn bound(&self, i: i32) -> i32 {
        let start = self.st.from;
        let end = self.st.to;
        let mut left = false;
        if i > start {
            let ch = code_point_before(self.s, i as usize);
            left = ascii_is(ch, A_WORD) && ch < 128
                || (category(ch) == Gc::Mn && self.has_base_character(i - 1));
        }
        let mut right = false;
        if i < end {
            let ch = code_point_at(self.s, i as usize);
            right = ascii_is(ch, A_WORD) && ch < 128
                || (category(ch) == Gc::Mn && self.has_base_character(i));
        }
        if left ^ right {
            if right { BOUND_LEFT } else { BOUND_RIGHT }
        } else {
            BOUND_NONE
        }
    }

    fn has_base_character(&self, i: i32) -> bool {
        let start = self.st.from;
        let mut x = i;
        while x >= start {
            let ch = code_point_at(self.s, x as usize);
            if is_letter_or_digit(ch) {
                return true;
            }
            if category(ch) == Gc::Mn {
                x -= 1;
                continue;
            }
            return false;
        }
        false
    }
}

/// A `java.util.regex.Matcher` over its text.
#[derive(Debug, Clone)]
pub struct Matcher {
    pattern: Rc<Pattern>,
    text: Rc<Vec<u16>>,
    st: State,
}

impl Matcher {
    pub fn new(pattern: Rc<Pattern>, text: Rc<Vec<u16>>) -> Matcher {
        let groups = pattern.capturing.max(10) * 2;
        let locals = pattern.locals;
        let to = text.len() as i32;
        Matcher {
            pattern,
            text,
            st: State {
                groups: vec![-1; groups],
                locals: vec![-1; locals],
                first: -1,
                last: 0,
                old_last: -1,
                from: 0,
                to,
                lookbehind_to: 0,
                accept_mode: AcceptMode::NoAnchor,
                depth: 0,
                overflow: false,
            },
        }
    }

    fn run(&mut self, root: usize, from: i32, mode: AcceptMode) -> Result<bool, Exc> {
        let from = from.max(0);
        self.st.first = from;
        self.st.old_last = if self.st.old_last < 0 {
            from
        } else {
            self.st.old_last
        };
        self.st.groups.iter_mut().for_each(|g| *g = -1);
        self.st.accept_mode = mode;
        self.st.depth = 0;
        self.st.overflow = false;
        let pattern = self.pattern.clone();
        let text = self.text.clone();
        let mut ctx = Ctx {
            nodes: &pattern.nodes,
            s: &text,
            st: &mut self.st,
        };
        let result = ctx.m(root, from);
        if self.st.overflow {
            return Err(stack_overflow());
        }
        if !result {
            self.st.first = -1;
        }
        self.st.old_last = self.st.last;
        Ok(result)
    }

    /// `Matcher.matches`.
    pub fn matches(&mut self) -> Result<bool, Exc> {
        let (root, from) = (self.pattern.match_root, self.st.from);
        self.run(root, from, AcceptMode::EndAnchor)
    }

    /// `Matcher.find`.
    pub fn find(&mut self) -> Result<bool, Exc> {
        let mut next = self.st.last;
        if next == self.st.first {
            next += 1;
        }
        if next < self.st.from {
            next = self.st.from;
        }
        if next > self.st.to {
            self.st.groups.iter_mut().for_each(|g| *g = -1);
            return Ok(false);
        }
        let root = self.pattern.root;
        self.run(root, next, AcceptMode::NoAnchor)
    }

    /// `Matcher.groupCount`.
    pub fn group_count(&self) -> i32 {
        self.pattern.capturing as i32 - 1
    }

    fn check_group(&self, group: i32, no_match: &str) -> Result<usize, Exc> {
        if self.st.first < 0 {
            return Err(Exc::new(ILLEGAL_STATE, no_match));
        }
        if group < 0 || group > self.group_count() {
            return Err(Exc::new(INDEX_OUT_OF_BOUNDS, format!("No group {group}")));
        }
        Ok(group as usize * 2)
    }

    /// `Matcher.group(int)`: `None` for a group that did not take part.
    pub fn group(&self, group: i32) -> Result<Option<Vec<u16>>, Exc> {
        let g = self.check_group(group, "No match found")?;
        let (s, e) = (self.st.groups[g], self.st.groups[g + 1]);
        if s == -1 || e == -1 {
            return Ok(None);
        }
        Ok(Some(self.text[s as usize..e as usize].to_vec()))
    }

    /// `Matcher.start(int)`.
    pub fn start(&self, group: i32) -> Result<i32, Exc> {
        let g = self.check_group(group, "No match available")?;
        Ok(self.st.groups[g])
    }

    /// `Matcher.end(int)`.
    pub fn end(&self, group: i32) -> Result<i32, Exc> {
        let g = self.check_group(group, "No match available")?;
        Ok(self.st.groups[g + 1])
    }

    /// `Matcher.appendExpandedReplacement`.
    fn expand(&self, replacement: &[u16], out: &mut Vec<u16>) -> Result<(), Exc> {
        let illegal = |m: &str| Exc::new(ILLEGAL_ARGUMENT, m);
        let mut cursor = 0;
        while cursor < replacement.len() {
            let next_char = replacement[cursor];
            if next_char == '\\' as u16 {
                cursor += 1;
                if cursor == replacement.len() {
                    return Err(illegal("character to be escaped is missing"));
                }
                out.push(replacement[cursor]);
                cursor += 1;
            } else if next_char == '$' as u16 {
                cursor += 1;
                if cursor == replacement.len() {
                    return Err(illegal("Illegal group reference: group index is missing"));
                }
                let mut next_char = replacement[cursor];
                let ref_num: i32;
                if next_char == '{' as u16 {
                    cursor += 1;
                    let mut name = String::new();
                    while cursor < replacement.len() {
                        next_char = replacement[cursor];
                        if (next_char as u32) < 128 && (next_char as u8).is_ascii_alphanumeric() {
                            name.push(next_char as u8 as char);
                            cursor += 1;
                        } else {
                            break;
                        }
                    }
                    if name.is_empty() {
                        return Err(illegal("named capturing group has 0 length name"));
                    }
                    if next_char != '}' as u16 {
                        return Err(illegal("named capturing group is missing trailing '}'"));
                    }
                    if name.as_bytes()[0].is_ascii_digit() {
                        return Err(illegal(&format!(
                            "capturing group name {{{name}}} starts with digit character"
                        )));
                    }
                    let Some(&(_, g)) = self.pattern.named.iter().find(|(n, _)| *n == name) else {
                        return Err(illegal(&format!("No group with name {{{name}}}")));
                    };
                    ref_num = g as i32;
                    cursor += 1;
                } else {
                    let first = next_char as i32 - '0' as i32;
                    if !(0..=9).contains(&first) {
                        return Err(illegal("Illegal group reference"));
                    }
                    let mut r = first;
                    cursor += 1;
                    while cursor < replacement.len() {
                        let digit = replacement[cursor] as i32 - '0' as i32;
                        if !(0..=9).contains(&digit) {
                            break;
                        }
                        let new_ref = r * 10 + digit;
                        if self.group_count() < new_ref {
                            break;
                        }
                        r = new_ref;
                        cursor += 1;
                    }
                    ref_num = r;
                }
                let (s, e) = (self.start(ref_num)?, self.end(ref_num)?);
                if s != -1 && e != -1 {
                    out.extend_from_slice(&self.text[s as usize..e as usize]);
                }
            } else {
                out.push(next_char);
                cursor += 1;
            }
        }
        Ok(())
    }
}

/// `pattern.matcher(text).matches()`.
pub fn matches(pattern: Rc<Pattern>, text: Rc<Vec<u16>>) -> Result<bool, Exc> {
    Matcher::new(pattern, text).matches()
}

/// `pattern.matcher(text).replaceAll(replacement)`.
pub fn replace_all(
    pattern: Rc<Pattern>,
    text: Rc<Vec<u16>>,
    replacement: &[u16],
) -> Result<Vec<u16>, Exc> {
    let mut m = Matcher::new(pattern, text.clone());
    if !m.find()? {
        return Ok(text.to_vec());
    }
    let mut out = Vec::new();
    let mut last_append = 0usize;
    loop {
        let mut result = Vec::new();
        m.expand(replacement, &mut result)?;
        out.extend_from_slice(&text[last_append..m.st.first as usize]);
        out.extend_from_slice(&result);
        last_append = m.st.last as usize;
        if !m.find()? {
            break;
        }
    }
    out.extend_from_slice(&text[last_append..]);
    Ok(out)
}

/// `pattern.split(text)`, whose limit is 0.
pub fn split(pattern: Rc<Pattern>, text: Rc<Vec<u16>>) -> Result<Vec<Vec<u16>>, Exc> {
    let mut index = 0usize;
    let mut list: Vec<Vec<u16>> = Vec::new();
    let mut m = Matcher::new(pattern, text.clone());
    while m.find()? {
        let (start, end) = (m.st.groups[0] as usize, m.st.groups[1] as usize);
        if index == 0 && index == start && start == end {
            continue;
        }
        list.push(text[index..start].to_vec());
        index = end;
    }
    if index == 0 {
        return Ok(vec![text.to_vec()]);
    }
    list.push(text[index..].to_vec());
    while list.last().is_some_and(|s| s.is_empty()) {
        list.pop();
    }
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::strings::to_utf16;

    fn pat(p: &str, flags: i32) -> Rc<Pattern> {
        Rc::new(compile(&to_utf16(p), flags).unwrap_or_else(|e| panic!("{p}: {e:?}")))
    }

    fn text(s: &str) -> Rc<Vec<u16>> {
        Rc::new(to_utf16(s))
    }

    fn is_match(p: &str, s: &str) -> bool {
        matches(pat(p, 0), text(s)).unwrap()
    }

    /// Every match as `start-end:group1|group2…`, with `-` for a group
    /// that did not take part.
    fn finds(p: &str, flags: i32, s: &str) -> String {
        let mut m = Matcher::new(pat(p, flags), text(s));
        let mut out = Vec::new();
        while m.find().unwrap() {
            let mut item = format!("{}-{}", m.start(0).unwrap(), m.end(0).unwrap());
            for g in 1..=m.group_count() {
                item.push(if g == 1 { ':' } else { '|' });
                match m.group(g).unwrap() {
                    Some(v) => item.push_str(&to_rust(&v)),
                    None => item.push('-'),
                }
            }
            out.push(item);
        }
        out.join(" ")
    }

    fn syntax_error(p: &str) -> String {
        let e = compile(&to_utf16(p), 0).unwrap_err();
        assert_eq!(e.kind, PATTERN_SYNTAX, "{p}");
        e.message.unwrap()
    }

    fn split_str(p: &str, s: &str) -> Vec<String> {
        split(pat(p, 0), text(s))
            .unwrap()
            .iter()
            .map(|v| to_rust(v))
            .collect()
    }

    fn replace(p: &str, s: &str, r: &str) -> Result<String, Exc> {
        replace_all(pat(p, 0), text(s), &to_utf16(r)).map(|v| to_rust(&v))
    }

    // The expected values below are JDK 21's (whose java.util.regex agrees
    // with JDK 19's source on them).

    #[test]
    fn whole_matches() {
        assert!(is_match("a*b", "aaab"));
        assert!(!is_match("a*b", "aaabc"));
        assert!(is_match("", ""));
        assert!(!is_match("", "a"));
        assert!(is_match("[a-c]+\\d{2,3}", "abc123"));
        assert!(!is_match("[a-c]+\\d{2,3}", "abc1234"));
        assert!(is_match("(?i)hello", "HeLLo"));
        assert!(is_match("\\w+@\\w+\\.com", "me@site.com"));
        assert!(!is_match("\\w", "é"));
        assert!(is_match("\\p{L}", "é"));
        assert!(is_match("\\p{Lu}+", "ÀB"));
        assert!(is_match("[^abc]", "d"));
        assert!(is_match("a.c", "abc"));
        assert!(!is_match("a.c", "a\nc"));
        assert!(is_match("(?s)a.c", "a\nc"));
        assert!(is_match("\\Qa.b\\E", "a.b"));
        assert!(!is_match("\\Qa.b\\E", "axb"));
        assert!(is_match("[a-z&&[^aeiou]]+", "xyz"));
        assert!(!is_match("[a-z&&[^aeiou]]+", "xaz"));
        assert!(is_match("(a)(b)?\\2?c", "ac"));
        assert!(is_match("(?<x>ab)\\k<x>", "abab"));
        assert!(is_match("a++b", "aab"));
        assert!(!is_match("a++a", "aaa"));
        assert!(is_match("(?i)straße", "STRAßE"));
        assert!(!is_match("(?i)é", "É"));
        assert!(is_match("(?iu)é", "É"));
        assert!(is_match("\\x41\\u0042\\0103", "ABC"));
        assert!(is_match("😀.", "😀😀"));
        assert!(is_match("[😀-😂]", "😁"));
    }

    #[test]
    fn finding_and_groups() {
        assert_eq!(finds("a", 0, "banana"), "1-2 3-4 5-6");
        assert_eq!(finds("a*", 0, "baaa"), "0-0 1-4 4-4");
        assert_eq!(finds("(a)|(b)", 0, "ab"), "0-1:a|- 1-2:-|b");
        assert_eq!(finds("(a|b)*", 0, "abba"), "0-4:a 4-4:-");
        assert_eq!(finds("(\\w)+", 0, "ab cd"), "0-2:b 3-5:d");
        assert_eq!(finds("(a*)+", 0, "b"), "0-0: 1-1:");
        assert_eq!(finds("(a*)*", 0, "aa"), "0-2: 2-2:");
        assert_eq!(finds("(?=(\\d))", 0, "a1b2"), "1-1:1 3-3:2");
        assert_eq!(finds("(?<=a)b", 0, "abcb"), "1-2");
        assert_eq!(finds("(?<!a)b", 0, "abcb"), "3-4");
        // `a+` has a maximum length as far as Java's look-behind check goes.
        assert_eq!(finds("(?<=a+)b", 0, "aab"), "2-3");
        assert_eq!(finds("\\bfoo\\b", 0, "foo foobar xfoo foo"), "0-3 16-19");
        assert_eq!(finds("^\\w+$", MULTILINE, "ab\ncd\r\nef"), "0-2 3-5 7-9");
        assert_eq!(finds("$", 0, "ab\n"), "2-2 3-3");
        assert_eq!(finds("x*?", 0, "xx"), "0-0 1-1 2-2");
        assert_eq!(finds("(ab|a)(bc|c)", 0, "abc"), "0-3:ab|c");
        assert_eq!(finds("((a)|b)+", 0, "ab"), "0-2:b|a");
        assert_eq!(finds("(a|ab)(c|bcd)(d*)", 0, "abcd"), "0-4:a|bcd|");
        assert_eq!(finds("\\R", 0, "a\r\nb\nc"), "1-3 4-5");
        assert_eq!(finds("(?i)[a-c]", 0, "AbC"), "0-1 1-2 2-3");
        assert_eq!(finds("\\Gab", 0, "ababxab"), "0-2 2-4");
    }

    #[test]
    fn replacement_templates() {
        assert_eq!(
            replace("(\\w+) (\\w+)", "hello world", "$2 $1").unwrap(),
            "world hello"
        );
        assert_eq!(replace("a", "banana", "\\$").unwrap(), "b$n$n$");
        assert_eq!(replace("(?<n>a)", "ba", "[${n}]").unwrap(), "b[a]");
        assert_eq!(replace("x*", "abc", "-").unwrap(), "-a-b-c-");
        assert_eq!(replace("(a)", "a", "$11").unwrap(), "a1");
        let e = replace("a", "a", "$1").unwrap_err();
        assert_eq!(
            e.to_java_string(),
            "java.lang.IndexOutOfBoundsException: No group 1"
        );
        let e = replace("a", "a", "$").unwrap_err();
        assert_eq!(
            e.to_java_string(),
            "java.lang.IllegalArgumentException: Illegal group reference: group index is missing"
        );
        assert_eq!(replace("a", "xyz", "$9").unwrap(), "xyz");
    }

    #[test]
    fn splitting() {
        assert_eq!(split_str(",", "a,b,,c,,"), ["a", "b", "", "c"]);
        assert_eq!(split_str(",", ",a"), ["", "a"]);
        assert_eq!(split_str("", "abc"), ["a", "b", "c"]);
        assert_eq!(split_str(",", ""), [""]);
        assert_eq!(split_str(",", ",,,"), Vec::<String>::new());
        assert_eq!(split_str("\\s*", " a b"), ["", "", "a", "", "b"]);
    }

    #[test]
    fn syntax_errors() {
        let nl = line_separator();
        assert_eq!(
            syntax_error("["),
            format!("Unclosed character class near index 0{nl}[{nl}^")
        );
        assert_eq!(
            syntax_error("a)"),
            format!("Unmatched closing ')' near index 0{nl}a){nl}^")
        );
        assert_eq!(
            syntax_error("*a"),
            format!("Dangling meta character '*' near index 0{nl}*a{nl}^")
        );
        assert_eq!(
            syntax_error("ab\\"),
            format!("Unescaped trailing backslash near index 3{nl}ab\\")
        );
        assert_eq!(
            syntax_error("(ab"),
            format!("Unclosed group near index 3{nl}(ab")
        );
        assert_eq!(
            syntax_error("a{2,1}"),
            format!("Illegal repetition range near index 5{nl}a{{2,1}}{nl}     ^")
        );
        assert_eq!(
            syntax_error("{x"),
            format!("Illegal repetition near index 1{nl}{{x{nl} ^")
        );
        assert_eq!(
            syntax_error("[z-a]"),
            format!("Illegal character range near index 3{nl}[z-a]{nl}   ^")
        );
        assert_eq!(
            syntax_error("\\p{Foo}"),
            format!(
                "Unknown character property name {{Foo}} near index 6{nl}\\p{{Foo}}{nl}      ^"
            )
        );
        assert_eq!(
            syntax_error("(?<=(ab)*)b"),
            format!(
                "Look-behind group does not have an obvious maximum length near index 8{nl}(?<=(ab)*)b{nl}        ^"
            )
        );
    }

    #[test]
    fn flags() {
        let e = compile(&to_utf16("a"), 0x200).unwrap_err();
        assert_eq!(
            e.to_java_string(),
            "java.lang.IllegalArgumentException: Unknown flag 0x200"
        );
        assert_eq!(
            compile(&to_utf16("a"), 0x100).unwrap_err().kind,
            NOT_SUPPORTED
        );
        assert_eq!(
            compile(&to_utf16("\\p{IsLatin}"), 0).unwrap_err().kind,
            NOT_SUPPORTED
        );
        assert!(matches(pat("a.b", LITERAL), text("a.b")).unwrap());
        assert!(matches(pat("A B # c", COMMENTS | CASE_INSENSITIVE), text("ab")).unwrap());
    }

    #[test]
    fn deep_backtracking_overflows() {
        // On a stack as large as `ferro`'s own.
        let worker = std::thread::Builder::new()
            .stack_size(256 * 1024 * 1024)
            .spawn(|| {
                let long = "ab".repeat(20_000);
                let e = matches(pat("(a|b)*", 0), text(&long)).unwrap_err();
                assert_eq!(e.kind, STACK_OVERFLOW);
                // Shorter text still matches.
                assert!(matches(pat("(a|b)*", 0), text(&"ab".repeat(1000))).unwrap());
                // A run of one class is matched without recursing.
                assert!(matches(pat("[ab]*", 0), text(&long)).unwrap());
            })
            .unwrap();
        worker.join().unwrap();
    }

    #[test]
    fn no_match_state() {
        let m = Matcher::new(pat("(a)", 0), text("b"));
        assert_eq!(
            m.group(0).unwrap_err().to_java_string(),
            "java.lang.IllegalStateException: No match found"
        );
        assert_eq!(
            m.start(0).unwrap_err().to_java_string(),
            "java.lang.IllegalStateException: No match available"
        );
        assert_eq!(m.group_count(), 1);
        let mut m = Matcher::new(pat("(a)", 0), text("a"));
        assert!(m.find().unwrap());
        assert_eq!(
            m.group(2).unwrap_err().to_java_string(),
            "java.lang.IndexOutOfBoundsException: No group 2"
        );
        assert!(!m.find().unwrap());
        assert!(m.group(0).is_err());
    }
}
