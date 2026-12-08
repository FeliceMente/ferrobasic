//! Reading a pattern into a syntax tree, with the errors and error
//! positions `Pattern.compile` reports.

use crate::strings::to_rust;
use crate::value::{Exc, PATTERN_SYNTAX};

use super::charset::{CharTest, Pred, escape_class, is_binary_property, property, range, single};
use super::{
    CASE_INSENSITIVE, COMMENTS, DOTALL, LITERAL, MAX_REPS, MULTILINE, UNICODE_CASE, UNIX_LINES,
    line_separator, not_supported,
};

/// How deeply groups and classes may nest before compiling refuses:
/// Java reports a stack overflow during compilation at a depth that
/// depends on the thread's stack.
const MAX_NESTING: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Greedy,
    Lazy,
    Possessive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Assert {
    /// `\A`, and `^` without `MULTILINE`.
    Begin,
    /// `\z`.
    End,
    /// `$` (and `\Z`, which is `$` without `MULTILINE`).
    Dollar {
        multiline: bool,
        unix: bool,
    },
    /// `^` with `MULTILINE`.
    LineStart {
        unix: bool,
    },
    WordBoundary,
    NotWordBoundary,
    /// `\G`.
    LastMatch,
}

#[derive(Debug, Clone)]
pub(super) enum Node {
    Empty,
    /// One code point that passes the test with this index.
    Char(usize),
    Seq(Vec<Node>),
    Alt(Vec<Node>),
    /// A group: capturing with its number, or not (`(?:…)`, `(?i:…)`).
    Group(Option<usize>, Box<Node>),
    Repeat {
        node: Box<Node>,
        min: i32,
        max: i32,
        kind: Kind,
        /// Written `?` (`??`, `?+`), which Java treats apart from `{0,1}`.
        ques: bool,
    },
    Atomic(Box<Node>),
    Look {
        behind: bool,
        negate: bool,
        /// For a look-behind: whether it steps back over surrogate pairs,
        /// which Java's does when a supplementary character or a lone
        /// surrogate stands in the pattern at or after its `(`.
        by_code_point: bool,
        node: Box<Node>,
    },
    BackRef {
        group: usize,
        /// `Some(unicode_case)` under `CASE_INSENSITIVE`.
        case: Option<bool>,
    },
    Assert(Assert),
    /// `\R`.
    LineBreak,
}

pub(super) struct Parsed {
    pub(super) root: Node,
    pub(super) tests: Vec<CharTest>,
    /// The capturing groups, group 0 included.
    pub(super) groups: usize,
    pub(super) names: Vec<(String, usize)>,
    /// Whether the pattern holds a supplementary character or a lone
    /// surrogate, which makes searching and look-behind step over
    /// surrogate pairs.
    pub(super) supplementary: bool,
    /// Whether a character test can accept a supplementary character
    /// (or, for a few Latin-1 letters under `UNICODE_CASE`, a character
    /// outside Latin-1), which also makes a search step over surrogate
    /// pairs.
    pub(super) wide: bool,
}

struct Parser<'a> {
    original: &'a [u16],
    cp: Vec<u32>,
    pos: usize,
    flags: i32,
    tests: Vec<CharTest>,
    groups: usize,
    names: Vec<(String, usize)>,
    nesting: usize,
    wide: bool,
    /// Where the last supplementary character or lone surrogate of the
    /// pattern stands.
    last_supplementary: Option<usize>,
}

fn is_digit(c: Option<u32>) -> bool {
    c.is_some_and(|c| (b'0' as u32..=b'9' as u32).contains(&c))
}

fn is_ascii_letter(c: Option<u32>) -> bool {
    c.is_some_and(|c| c < 128 && (c as u8).is_ascii_alphabetic())
}

fn hex_value(c: Option<u32>) -> Option<u32> {
    let c = c?;
    if c < 128 {
        (c as u8 as char).to_digit(16)
    } else {
        None
    }
}

fn is_surrogate(c: u32) -> bool {
    (0xD800..=0xDFFF).contains(&c)
}

/// The pattern as code points; a lone surrogate stays a code point of
/// its own.
fn code_points(s: &[u16]) -> Vec<u32> {
    char::decode_utf16(s.iter().copied())
        .map(|r| match r {
            Ok(c) => c as u32,
            Err(e) => e.unpaired_surrogate() as u32,
        })
        .collect()
}

/// Rewrites every `\Q…\E` quotation as escaped characters: letters and
/// non-ASCII characters stay,
/// a digit that opens the quotation becomes `\x3d` (so it cannot extend
/// a back reference before it), and everything else gets a backslash.
/// Error positions count in the rewritten pattern, as Java's do.
fn unquote(cp: &[u32]) -> Vec<u32> {
    const BACKSLASH: u32 = b'\\' as u32;
    let mut out = Vec::with_capacity(cp.len());
    let mut i = 0;
    while i < cp.len() {
        let c = cp[i];
        if c != BACKSLASH {
            out.push(c);
            i += 1;
            continue;
        }
        match cp.get(i + 1) {
            Some(&q) if q == b'Q' as u32 => {
                i += 2;
                let mut first = true;
                while i < cp.len() {
                    if cp[i] == BACKSLASH && cp.get(i + 1) == Some(&(b'E' as u32)) {
                        i += 2;
                        break;
                    }
                    let q = cp[i];
                    if q >= 128 || (q as u8).is_ascii_alphabetic() {
                        out.push(q);
                    } else if q < 128 && (q as u8).is_ascii_digit() {
                        if first {
                            out.extend([BACKSLASH, b'x' as u32, b'3' as u32]);
                        }
                        out.push(q);
                    } else {
                        out.extend([BACKSLASH, q]);
                    }
                    first = false;
                    i += 1;
                }
            }
            Some(&next) => {
                out.extend([c, next]);
                i += 2;
            }
            None => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

pub(super) fn syntax_error(original: &[u16], desc: &str, index: isize) -> Exc {
    let nl = line_separator();
    let pattern = to_rust(original);
    let mut msg = desc.to_string();
    if index >= 0 {
        msg.push_str(&format!(" near index {index}"));
    }
    msg.push_str(nl);
    msg.push_str(&pattern);
    if index >= 0 && (index as usize) < original.len() {
        msg.push_str(nl);
        msg.push_str(&" ".repeat(index as usize));
        msg.push('^');
    }
    Exc::new(PATTERN_SYNTAX, msg)
}

pub(super) fn parse(pattern: &[u16], flags: i32) -> Result<Parsed, Exc> {
    let cp = code_points(pattern);
    let supplementary = cp.iter().any(|&c| c >= 0x10000 || is_surrogate(c));
    let mut p = Parser {
        original: pattern,
        cp: Vec::new(),
        pos: 0,
        flags,
        tests: Vec::new(),
        groups: 1,
        names: Vec::new(),
        nesting: 0,
        wide: false,
        last_supplementary: None,
    };
    let root = if flags & LITERAL != 0 {
        let items: Vec<Node> = cp.iter().map(|&c| p.slice_char(c)).collect();
        Node::Seq(items)
    } else {
        p.cp = if cp.windows(2).any(|w| w == [b'\\' as u32, b'Q' as u32]) {
            unquote(&cp)
        } else {
            cp
        };
        p.last_supplementary = p.cp.iter().rposition(|&c| c >= 0x10000 || is_surrogate(c));
        let root = p.alternation()?;
        if p.pos < p.cp.len() {
            // Only an unmatched `)` stops the top level early.
            return Err(p.error("Unmatched closing ')'", p.pos as isize - 1));
        }
        root
    };
    Ok(Parsed {
        root,
        tests: p.tests,
        groups: p.groups,
        names: p.names,
        supplementary,
        wide: p.wide,
    })
}

impl Parser<'_> {
    fn error(&self, desc: &str, index: isize) -> Exc {
        syntax_error(self.original, desc, index)
    }

    fn error_at(&self, desc: &str, index: usize) -> Exc {
        self.error(desc, index as isize)
    }

    fn has(&self, flag: i32) -> bool {
        self.flags & flag != 0
    }

    fn at(&self, i: usize) -> Option<u32> {
        self.cp.get(i).copied()
    }

    fn is(&self, i: usize, c: u8) -> bool {
        self.at(i) == Some(c as u32)
    }

    /// Under `COMMENTS`, steps over white space and `#` comments.
    fn skip_space(&mut self) {
        if !self.has(COMMENTS) {
            return;
        }
        while let Some(c) = self.at(self.pos) {
            if matches!(c, 0x20 | 0x09..=0x0D) {
                self.pos += 1;
            } else if c == b'#' as u32 {
                let unix = self.has(UNIX_LINES);
                while let Some(c) = self.at(self.pos) {
                    let ends = if unix {
                        c == 0x0A
                    } else {
                        super::charset::is_line_terminator(c)
                    };
                    if ends {
                        break;
                    }
                    self.pos += 1;
                }
            } else {
                break;
            }
        }
    }

    fn peek(&mut self) -> Option<u32> {
        self.skip_space();
        self.at(self.pos)
    }

    fn peek_is(&mut self, c: u8) -> bool {
        self.peek() == Some(c as u32)
    }

    /// Reads the next character (`None` at the end) and its position.
    fn take(&mut self) -> (Option<u32>, usize) {
        self.skip_space();
        let i = self.pos;
        self.pos += 1;
        (self.at(i), i)
    }

    fn enter(&mut self) -> Result<(), Exc> {
        self.nesting += 1;
        if self.nesting > MAX_NESTING {
            return Err(not_supported(&format!(
                "nesting more than {MAX_NESTING} groups or classes"
            )));
        }
        Ok(())
    }

    fn test(&mut self, pred: Pred) -> Node {
        self.wide |= pred.is_wide();
        self.push_test(pred)
    }

    fn push_test(&mut self, pred: Pred) -> Node {
        self.tests.push(CharTest::new(pred));
        Node::Char(self.tests.len() - 1)
    }

    fn single_char(&mut self, c: u32) -> Node {
        let p = single(c, self.has(CASE_INSENSITIVE), self.has(UNICODE_CASE));
        // Unlike one in a class, a lone character compared by Unicode
        // case always counts as wide.
        self.wide |= matches!(p, Pred::UnicodeCase(_));
        self.test(p)
    }

    /// A character of a run of literals, which Java compares as a slice:
    /// under `UNICODE_CASE` always by folded case.
    fn slice_char(&mut self, c: u32) -> Node {
        if self.has(CASE_INSENSITIVE) && self.has(UNICODE_CASE) {
            let folded = crate::case_mapping::lower(crate::case_mapping::upper(c));
            self.push_test(Pred::UnicodeCase(folded))
        } else {
            // The characters of a run never make the pattern wide.
            let p = single(c, self.has(CASE_INSENSITIVE), self.has(UNICODE_CASE));
            self.push_test(p)
        }
    }

    fn alternation(&mut self) -> Result<Node, Exc> {
        let mut alts = vec![self.sequence()?];
        while self.peek_is(b'|') {
            self.pos += 1;
            alts.push(self.sequence()?);
        }
        Ok(if alts.len() == 1 {
            alts.pop().unwrap()
        } else {
            Node::Alt(alts)
        })
    }

    fn flush(&mut self, run: &mut Vec<(u32, i32)>, items: &mut Vec<Node>) {
        let saved = self.flags;
        let slice = run.len() > 1;
        for (c, flags) in run.drain(..) {
            self.flags = flags;
            let node = if slice {
                self.slice_char(c)
            } else {
                self.single_char(c)
            };
            items.push(node);
        }
        self.flags = saved;
    }

    fn sequence(&mut self) -> Result<Node, Exc> {
        let mut items = Vec::new();
        // Literal characters not yet turned into nodes, with the flags
        // in force for each.
        let mut run: Vec<(u32, i32)> = Vec::new();
        while let Some(c) = self.peek() {
            let atom: Result<u32, Node> = match char::from_u32(c).unwrap_or('\u{FFFD}') {
                '|' | ')' => break,
                '(' => {
                    self.flush(&mut run, &mut items);
                    match self.group()? {
                        Some(node) => Err(node),
                        None => continue,
                    }
                }
                '[' => {
                    let p = self.class()?;
                    Err(self.test(p))
                }
                '\\' => match self.escape(false)? {
                    Escaped::Char(c) => Ok(c),
                    Escaped::Class(p) => Err(self.test(p)),
                    Escaped::Node(n) => Err(n),
                },
                '^' => {
                    self.pos += 1;
                    Err(Node::Assert(if self.has(MULTILINE) {
                        Assert::LineStart {
                            unix: self.has(UNIX_LINES),
                        }
                    } else {
                        Assert::Begin
                    }))
                }
                '$' => {
                    self.pos += 1;
                    Err(Node::Assert(Assert::Dollar {
                        multiline: self.has(MULTILINE),
                        unix: self.has(UNIX_LINES),
                    }))
                }
                '.' => {
                    self.pos += 1;
                    let p = if self.has(DOTALL) {
                        Pred::Range(0, 0x10FFFF)
                    } else {
                        Pred::Named(super::charset::Named::Dot {
                            unix: self.has(UNIX_LINES),
                        })
                    };
                    // `.` never makes the pattern wide, even under DOTALL.
                    Err(self.push_test(p))
                }
                '?' | '*' | '+' => {
                    // Java reports the index before the next token: after
                    // any white space that COMMENTS skips.
                    let ch = char::from_u32(c).unwrap();
                    self.pos += 1;
                    self.skip_space();
                    let index = self.pos - 1;
                    return Err(self.error_at(&format!("Dangling meta character '{ch}'"), index));
                }
                // A quantifier with nothing before it quantifies nothing.
                '{' => Err(Node::Empty),
                _ => {
                    self.pos += 1;
                    Ok(c)
                }
            };
            let quantifier = self.quantifier()?;
            let node = match (atom, quantifier) {
                (Ok(c), None) => {
                    run.push((c, self.flags));
                    continue;
                }
                (Ok(c), Some(q)) => {
                    self.flush(&mut run, &mut items);
                    (self.single_char(c), Some(q))
                }
                (Err(node), q) => {
                    self.flush(&mut run, &mut items);
                    (node, q)
                }
            };
            items.push(match node {
                (node, None) => node,
                (node, Some((min, max, kind, ques))) => Node::Repeat {
                    node: Box::new(node),
                    min,
                    max,
                    kind,
                    ques,
                },
            });
        }
        self.flush(&mut run, &mut items);
        Ok(match items.len() {
            0 => Node::Empty,
            1 => items.pop().unwrap(),
            _ => Node::Seq(items),
        })
    }

    fn quantifier(&mut self) -> Result<Option<(i32, i32, Kind, bool)>, Exc> {
        let Some(c) = self.peek() else {
            return Ok(None);
        };
        let (min, max, ques) = match c {
            0x3F => {
                self.pos += 1;
                (0, 1, true)
            }
            0x2A => {
                self.pos += 1;
                (0, MAX_REPS, false)
            }
            0x2B => {
                self.pos += 1;
                (1, MAX_REPS, false)
            }
            0x7B => {
                // Java reads `{0,1}` as `?`.
                let (min, max) = self.counted()?;
                (min, max, min == 0 && max == 1)
            }
            _ => return Ok(None),
        };
        let kind = if self.peek_is(b'?') {
            self.pos += 1;
            Kind::Lazy
        } else if self.peek_is(b'+') {
            self.pos += 1;
            Kind::Possessive
        } else {
            Kind::Greedy
        };
        Ok(Some((min, max, kind, ques)))
    }

    /// `{n}`, `{n,}` or `{n,m}`, at the `{`.
    fn counted(&mut self) -> Result<(i32, i32), Exc> {
        let open = self.pos;
        if !is_digit(self.at(open + 1)) {
            return Err(self.error_at("Illegal repetition", open + 1));
        }
        self.pos = open + 1;
        let first = self.take();
        let (min, mut c) = self.number(first)?;
        let mut max = min;
        if c.0 == Some(b',' as u32) {
            c = self.take();
            max = MAX_REPS as i64;
            if c.0 != Some(b'}' as u32) {
                let (m, next) = self.number(c)?;
                max = m;
                c = next;
            }
        }
        if c.0 != Some(b'}' as u32) {
            return Err(self.error_at("Unclosed counted closure", c.1));
        }
        if max < min {
            return Err(self.error_at("Illegal repetition range", c.1));
        }
        Ok((min as i32, max as i32))
    }

    /// The digits of a repetition count from `first` on, and what follows.
    fn number(&mut self, first: (Option<u32>, usize)) -> Result<(i64, (Option<u32>, usize)), Exc> {
        let mut n: i64 = 0;
        let mut c = first;
        while is_digit(c.0) {
            n = n * 10 + (c.0.unwrap() - b'0' as u32) as i64;
            if n > i32::MAX as i64 {
                return Err(self.error_at("Illegal repetition range", c.1));
            }
            c = self.take();
        }
        Ok((n, c))
    }

    /// A group, at its `(`; `None` for a flag change like `(?i)`.
    fn group(&mut self) -> Result<Option<Node>, Exc> {
        self.enter()?;
        let by_code_point = self.last_supplementary.is_some_and(|last| last >= self.pos);
        self.pos += 1;
        let saved = self.flags;
        enum Open {
            Capture(usize),
            Plain,
            Atomic,
            Look { behind: bool, negate: bool },
        }
        let open = if self.peek_is(b'?') {
            self.pos += 1;
            let (c, i) = self.take();
            match c.and_then(char::from_u32) {
                Some(':') => Open::Plain,
                Some('=') => Open::Look {
                    behind: false,
                    negate: false,
                },
                Some('!') => Open::Look {
                    behind: false,
                    negate: true,
                },
                Some('>') => Open::Atomic,
                Some('$' | '@') => return Err(self.error_at("Unknown group type", i)),
                Some('<') => {
                    let (c, i) = self.take();
                    match c.and_then(char::from_u32) {
                        Some('=') => Open::Look {
                            behind: true,
                            negate: false,
                        },
                        Some('!') => Open::Look {
                            behind: true,
                            negate: true,
                        },
                        _ => {
                            let (name, close) = self.group_name(c, i)?;
                            if self.names.iter().any(|(n, _)| *n == name) {
                                return Err(self.error_at(
                                    &format!("Named capturing group <{name}> is already defined"),
                                    close,
                                ));
                            }
                            let index = self.groups;
                            self.groups += 1;
                            self.names.push((name, index));
                            Open::Capture(index)
                        }
                    }
                }
                _ => {
                    self.pos = i;
                    self.inline_flags()?;
                    let (c, i) = self.take();
                    match c {
                        Some(0x29) => {
                            // `(?flags)`: the flags hold to the end of the
                            // enclosing group.
                            self.nesting -= 1;
                            return Ok(None);
                        }
                        Some(0x3A) => Open::Plain,
                        _ => return Err(self.error_at("Unknown inline modifier", i)),
                    }
                }
            }
        } else {
            let index = self.groups;
            self.groups += 1;
            Open::Capture(index)
        };
        let body = self.alternation()?;
        if let Open::Look { behind: true, .. } = open {
            let info = super::study::study(&body);
            if !info.max_valid {
                return Err(self.error(
                    "Look-behind group does not have an obvious maximum length",
                    self.pos as isize - 1,
                ));
            }
        }
        let (c, i) = self.take();
        if c != Some(b')' as u32) {
            return Err(self.error_at("Unclosed group", i));
        }
        self.flags = saved;
        self.nesting -= 1;
        let body = Box::new(body);
        Ok(Some(match open {
            Open::Capture(index) => Node::Group(Some(index), body),
            Open::Plain => Node::Group(None, body),
            Open::Atomic => Node::Atomic(body),
            Open::Look { behind, negate } => Node::Look {
                behind,
                negate,
                by_code_point,
                node: body,
            },
        }))
    }

    /// A group name from its first character on, through the `>`; with
    /// the position of the `>`.
    fn group_name(&mut self, first: Option<u32>, at: usize) -> Result<(String, usize), Exc> {
        if !is_ascii_letter(first) {
            return Err(self.error_at(
                "capturing group name does not start with a Latin letter",
                at,
            ));
        }
        let mut name = String::new();
        let mut c = (first, at);
        while c
            .0
            .is_some_and(|ch| ch < 128 && (ch as u8).is_ascii_alphanumeric())
        {
            name.push(c.0.unwrap() as u8 as char);
            c = self.take();
        }
        if c.0 != Some(b'>' as u32) {
            return Err(self.error_at("named capturing group is missing trailing '>'", c.1));
        }
        Ok((name, c.1))
    }

    /// The letters of `(?idmsux-idmsux)`, up to the character after them.
    fn inline_flags(&mut self) -> Result<(), Exc> {
        let mut adding = true;
        loop {
            let Some(c) = self.peek() else { return Ok(()) };
            let flag = match char::from_u32(c) {
                Some('i') => CASE_INSENSITIVE,
                Some('m') => MULTILINE,
                Some('s') => DOTALL,
                Some('d') => UNIX_LINES,
                Some('u') => UNICODE_CASE,
                Some('x') => COMMENTS,
                Some('c') if adding => return Err(not_supported("the CANON_EQ flag")),
                Some('U') if adding => {
                    return Err(not_supported("the UNICODE_CHARACTER_CLASS flag"));
                }
                // Turning UNICODE_CHARACTER_CLASS off turns off the Unicode
                // case it implies, even one set on its own.
                Some('U') => UNICODE_CASE,
                Some('c') => 0,
                Some('-') if adding => {
                    adding = false;
                    self.pos += 1;
                    continue;
                }
                _ => return Ok(()),
            };
            if adding {
                self.flags |= flag;
            } else {
                self.flags &= !flag;
            }
            self.pos += 1;
        }
    }

    /// A class, at its `[`.
    fn class(&mut self) -> Result<Pred, Exc> {
        self.enter()?;
        self.pos += 1;
        let negate = self.is(self.pos, b'^');
        if negate {
            self.pos += 1;
        }
        let p = self.class_items(true)?.expect("a closed class has items");
        self.nesting -= 1;
        Ok(if negate { Pred::Not(Box::new(p)) } else { p })
    }

    fn unclosed_class(&self) -> Exc {
        self.error("Unclosed character class", self.cp.len() as isize - 1)
    }

    /// The items of a class up to its `]` (taken if `close`) or up to an
    /// `&&` of the class around: their union, intersected at each `&&`.
    fn class_items(&mut self, close: bool) -> Result<Option<Pred>, Exc> {
        fn add(acc: &mut Option<Pred>, p: Pred) {
            *acc = Some(match acc.take() {
                None => p,
                Some(Pred::Union(mut items)) => {
                    items.push(p);
                    Pred::Union(items)
                }
                Some(q) => Pred::Union(vec![q, p]),
            });
        }
        let mut acc: Option<Pred> = None;
        loop {
            let Some(c) = self.peek() else {
                return Err(self.unclosed_class());
            };
            match c {
                0x5B => {
                    let p = self.class()?;
                    add(&mut acc, p);
                    continue;
                }
                0x26 => {
                    let amp = self.pos;
                    self.pos += 1;
                    if self.peek_is(b'&') {
                        let second = self.pos;
                        self.pos += 1;
                        let mut right: Option<Pred> = None;
                        loop {
                            match self.peek() {
                                Some(0x5D) | Some(0x26) => break,
                                Some(0x5B) => {
                                    let p = self.class()?;
                                    add(&mut right, p);
                                }
                                _ => {
                                    if let Some(p) = self.class_items(false)? {
                                        add(&mut right, p);
                                    }
                                }
                            }
                        }
                        acc = match (acc, right) {
                            (None, None) => {
                                return Err(self.error_at("Bad class syntax", second));
                            }
                            (None, Some(r)) => Some(r),
                            (Some(a), None) => Some(a),
                            (Some(a), Some(r)) => Some(Pred::And(Box::new(a), Box::new(r))),
                        };
                        continue;
                    }
                    self.pos = amp;
                }
                0x5D if acc.is_some() => {
                    if close {
                        self.pos += 1;
                    }
                    return Ok(acc);
                }
                _ => {}
            }
            let p = self.class_range()?;
            add(&mut acc, p);
        }
    }

    /// A character, a range or an escape inside a class.
    fn class_range(&mut self) -> Result<Pred, Exc> {
        let ci = self.has(CASE_INSENSITIVE);
        let uc = self.has(UNICODE_CASE);
        let first = if self.peek_is(b'\\') {
            match self.escape(true)? {
                Escaped::Char(c) => c,
                Escaped::Class(p) => return Ok(p),
                Escaped::Node(_) => unreachable!("escapes in a class give no nodes"),
            }
        } else {
            let (c, _) = self.take();
            c.expect("not at the end")
        };
        if self.peek_is(b'-') {
            let dash = self.pos;
            match self.at(dash + 1) {
                Some(0x5B) | Some(0x5D) => {}
                _ => {
                    self.pos = dash + 1;
                    if self.peek_is(b'\\') && self.at(self.pos + 1).is_none() {
                        return Err(self.error_at("Illegal character range", self.cp.len()));
                    }
                    if self.peek_is(b'\\') && matches!(self.at(self.pos + 1), Some(0x70 | 0x50)) {
                        // A property cannot end a range.
                        return Err(
                            self.error_at("Illegal/unsupported escape sequence", self.pos + 1)
                        );
                    }
                    let last = if self.peek_is(b'\\') {
                        match self.escape(true)? {
                            Escaped::Char(c) => Some(c),
                            _ => None,
                        }
                    } else {
                        let (c, _) = self.take();
                        Some(c.unwrap_or(0))
                    };
                    return match last {
                        Some(last) if last >= first => Ok(range(first, last, ci, uc)),
                        _ => Err(self.error("Illegal character range", self.pos as isize - 1)),
                    };
                }
            }
        }
        Ok(single(first, ci, uc))
    }

    /// An escape, at its backslash.
    fn escape(&mut self, in_class: bool) -> Result<Escaped, Exc> {
        let slash = self.pos;
        let Some(c) = self.at(slash + 1) else {
            // Inside a class or a group, Java takes the end of the pattern
            // as the escaped character and then misses the closing bracket.
            let len = self.cp.len();
            return Err(if in_class {
                self.error_at("Unclosed character class", len)
            } else if self.nesting > 0 {
                self.error_at("Unclosed group", len + 1)
            } else {
                self.error_at("Unescaped trailing backslash", slash + 1)
            });
        };
        let letter = slash + 1;
        self.pos = slash + 2;
        let illegal = |p: &Parser| p.error_at("Illegal/unsupported escape sequence", letter);
        let node = |n: Node| Ok(Escaped::Node(n));
        let ch = match char::from_u32(c) {
            Some(ch) if ch.is_ascii_alphanumeric() => ch,
            // Anything else stands for itself.
            _ => return Ok(Escaped::Char(c)),
        };
        if in_class
            && matches!(
                ch,
                '1'..='9' | 'b' | 'B' | 'A' | 'z' | 'Z' | 'G' | 'R' | 'X' | 'k'
            )
        {
            return Err(illegal(self));
        }
        let ci = self.has(CASE_INSENSITIVE);
        let char_ = |c: u32| Ok(Escaped::Char(c));
        match ch {
            '0' => self.octal(),
            '1'..='9' => {
                let mut group = c - b'0' as u32;
                loop {
                    let d = self.peek();
                    if !is_digit(d) {
                        break;
                    }
                    let d = d.unwrap();
                    let longer = group * 10 + (d - b'0' as u32);
                    if longer as usize >= self.groups {
                        break;
                    }
                    group = longer;
                    self.pos += 1;
                }
                node(self.back_ref(group as usize))
            }
            'a' => char_(7),
            'e' => char_(0x1B),
            'f' => char_(0x0C),
            'n' => char_(0x0A),
            'r' => char_(0x0D),
            't' => char_(0x09),
            'b' => {
                if self.is(self.pos, b'{') && self.is(self.pos + 1, b'g') {
                    if self.is(self.pos + 2, b'}') {
                        return Err(not_supported("\\b{g}"));
                    }
                    return Err(self.error_at("Illegal/unsupported escape sequence", self.pos + 2));
                }
                node(Node::Assert(Assert::WordBoundary))
            }
            'B' => node(Node::Assert(Assert::NotWordBoundary)),
            'A' => node(Node::Assert(Assert::Begin)),
            'z' => node(Node::Assert(Assert::End)),
            'Z' => node(Node::Assert(Assert::Dollar {
                multiline: false,
                unix: self.has(UNIX_LINES),
            })),
            'G' => node(Node::Assert(Assert::LastMatch)),
            'R' => node(Node::LineBreak),
            'X' => Err(not_supported("\\X")),
            'N' => Err(not_supported("\\N{…}")),
            'c' => {
                let (c, _) = self.take();
                match c {
                    Some(c) => char_(c ^ 64),
                    None => Err(self.error_at("Illegal control escape sequence", letter)),
                }
            }
            'd' | 'D' | 's' | 'S' | 'w' | 'W' | 'h' | 'H' | 'v' | 'V' => {
                let p = escape_class(ch.to_ascii_lowercase() as u8);
                Ok(Escaped::Class(if ch.is_ascii_uppercase() {
                    Pred::Not(Box::new(p))
                } else {
                    p
                }))
            }
            'p' | 'P' => Ok(Escaped::Class(self.family(ch == 'P', ci)?)),
            'u' => self.unicode_escape(),
            'x' => self.hex_escape(),
            'k' => {
                let (c, i) = self.take();
                if c != Some(b'<' as u32) {
                    return Err(
                        self.error_at("\\k is not followed by '<' for named capturing group", i)
                    );
                }
                let (c, i) = self.take();
                let (name, close) = self.group_name(c, i)?;
                let Some(&(_, group)) = self.names.iter().find(|(n, _)| *n == name) else {
                    return Err(self.error_at(
                        &format!("named capturing group <{name}> does not exist"),
                        close,
                    ));
                };
                node(self.back_ref(group))
            }
            _ => Err(illegal(self)),
        }
    }

    fn back_ref(&self, group: usize) -> Node {
        Node::BackRef {
            group,
            case: self.has(CASE_INSENSITIVE).then(|| self.has(UNICODE_CASE)),
        }
    }

    fn octal(&mut self) -> Result<Escaped, Exc> {
        let octal = |c: Option<u32>| c.filter(|c| (b'0' as u32..=b'7' as u32).contains(c));
        let (c, i) = self.take();
        let Some(n) = octal(c) else {
            return Err(self.error_at("Illegal octal escape sequence", i));
        };
        let mut value = n - b'0' as u32;
        let save = self.pos;
        let (c, _) = self.take();
        if let Some(m) = octal(c) {
            value = value * 8 + (m - b'0' as u32);
            let save = self.pos;
            let (c, _) = self.take();
            match octal(c) {
                Some(o) if n <= b'3' as u32 => value = value * 8 + (o - b'0' as u32),
                _ => self.pos = save,
            }
        } else {
            self.pos = save;
        }
        Ok(Escaped::Char(value))
    }

    fn four_hex(&mut self) -> Result<u32, Exc> {
        let mut n = 0;
        for _ in 0..4 {
            let (c, i) = self.take();
            let Some(d) = hex_value(c) else {
                return Err(self.error_at("Illegal Unicode escape sequence", i));
            };
            n = n * 16 + d;
        }
        Ok(n)
    }

    fn unicode_escape(&mut self) -> Result<Escaped, Exc> {
        let n = self.four_hex()?;
        if (0xD800..0xDC00).contains(&n) {
            // A high surrogate joins a `\u` low surrogate after it.
            let save = self.pos;
            let (a, _) = self.take();
            let (b, _) = self.take();
            if a == Some(b'\\' as u32) && b == Some(b'u' as u32) {
                let m = self.four_hex()?;
                if (0xDC00..0xE000).contains(&m) {
                    return Ok(Escaped::Char(0x10000 + ((n - 0xD800) << 10) + (m - 0xDC00)));
                }
            }
            self.pos = save;
        }
        Ok(Escaped::Char(n))
    }

    fn hex_escape(&mut self) -> Result<Escaped, Exc> {
        let (c, i) = self.take();
        if let Some(h) = hex_value(c) {
            let (c, j) = self.take();
            return match hex_value(c) {
                Some(l) => Ok(Escaped::Char(h * 16 + l)),
                None => Err(self.error_at("Illegal hexadecimal escape sequence", j)),
            };
        }
        if c == Some(b'{' as u32) && hex_value(self.peek()).is_some() {
            let mut n: u32 = 0;
            loop {
                let (c, j) = self.take();
                let Some(d) = hex_value(c) else {
                    if c != Some(b'}' as u32) {
                        return Err(self.error_at("Unclosed hexadecimal escape sequence", j));
                    }
                    return Ok(Escaped::Char(n));
                };
                n = (n << 4) + d;
                if n > 0x10FFFF {
                    return Err(self.error_at("Hexadecimal codepoint is too big", j));
                }
            }
        }
        Err(self.error_at("Illegal hexadecimal escape sequence", i))
    }

    /// `\p…` or `\P…`, after the letter.
    fn family(&mut self, complement: bool, ci: bool) -> Result<Pred, Exc> {
        let name: String;
        let end: usize;
        let (c, i) = self.take();
        if c == Some(b'{' as u32) {
            let mut chars = String::new();
            loop {
                // COMMENTS skips white space before the name only.
                let (c, j) = if !chars.is_empty() {
                    self.pos += 1;
                    (self.at(self.pos - 1), self.pos - 1)
                } else {
                    self.take()
                };
                match c {
                    None => return Err(self.error_at("Unclosed character family", j)),
                    Some(0x7D) => {
                        end = j;
                        break;
                    }
                    Some(c) => chars.push(char::from_u32(c).unwrap_or('\u{FFFD}')),
                }
            }
            if chars.is_empty() {
                return Err(self.error_at("Empty character family", end));
            }
            name = chars;
        } else {
            name = char::from_u32(c.unwrap_or(0))
                .unwrap_or('\u{FFFD}')
                .to_string();
            end = i;
        }
        let unknown = |p: &Parser, desc: String| p.error_at(&desc, end);
        let pred = if let Some(eq) = name.find('=') {
            // Java lower-cases the key by Unicode's rules (the Kelvin sign
            // becomes `k`).
            let key = crate::strings::change_case(
                &crate::strings::to_utf16(&name[..eq]),
                false,
                usize::MAX,
            )
            .map_or_else(String::new, |k| crate::strings::to_rust(&k));
            let value = &name[eq + 1..];
            let found = match key.as_str() {
                "sc" | "script" | "blk" | "block" => {
                    return Err(not_supported(&format!("the property \\p{{{name}}}")));
                }
                "gc" | "general_category" => property(value, ci)?,
                _ => None,
            };
            found.ok_or_else(|| {
                unknown(
                    self,
                    format!("Unknown Unicode property {{name=<{key}>, value=<{value}>}}"),
                )
            })?
        } else if name.starts_with("In") {
            return Err(not_supported(&format!("the block \\p{{{name}}}")));
        } else if let Some(short) = name.strip_prefix("Is") {
            if is_binary_property(short) {
                return Err(not_supported(&format!("the property \\p{{{name}}}")));
            }
            match property(short, ci)? {
                Some(p) => p,
                None => return Err(not_supported(&format!("the script \\p{{{name}}}"))),
            }
        } else {
            property(&name, ci)?.ok_or_else(|| {
                unknown(self, format!("Unknown character property name {{{name}}}"))
            })?
        };
        Ok(if complement {
            Pred::Not(Box::new(pred))
        } else {
            pred
        })
    }
}

enum Escaped {
    Char(u32),
    Class(Pred),
    Node(Node),
}
