//! Regular expressions with `java.util.regex`'s behaviour, for jCore's
//! `Regex` and `Matcher` (B4J profile).
//!
//! This engine is FerroBASIC's own: a parser to a syntax tree
//! (`parse.rs`), Java's study of lengths and determinism (`study.rs`),
//! character tests (`charset.rs`) and a backtracking machine with an
//! explicit stack (`exec.rs`). What it reproduces is Java's observable
//! behaviour, checked against a JDK: which text matches, what each group
//! captures, the order alternatives are tried in, the error messages and
//! positions of `PatternSyntaxException`, and Java's quirks (captures
//! made inside an atomic group, a look-around or a repetition that is
//! matched once per iteration stay set when what follows fails). Positions
//! count UTF-16 code units.
//!
//! What is not reproduced yet refuses with `ferro.NotSupportedError` when
//! the pattern is compiled: the `CANON_EQ` and `UNICODE_CHARACTER_CLASS`
//! flags, Unicode scripts, blocks and binary properties, the `java…`
//! properties that need more than the general category, `\N{name}`,
//! `\X` and `\b{g}`. Matching that would leave more than
//! [`exec::MAX_PENDING_ITERATIONS`] iterations of a backtracking group
//! pending raises `java.lang.StackOverflowError`, where Java's limit
//! depends on the thread's stack (`docs/deviations.md`, D11).

mod charset;
mod exec;
mod parse;
mod study;

use std::rc::Rc;

use crate::value::{
    Exc, ILLEGAL_ARGUMENT, ILLEGAL_STATE, INDEX_OUT_OF_BOUNDS, NOT_SUPPORTED,
    STRING_INDEX_OUT_OF_BOUNDS,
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

/// The largest repetition count, and the bound of `*` and `+`.
const MAX_REPS: i32 = i32::MAX;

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

/// A compiled `java.util.regex.Pattern`.
#[derive(Debug)]
pub struct Pattern {
    program: exec::Program,
    /// The capturing groups, group 0 included.
    groups: usize,
    names: Vec<(String, usize)>,
}

/// The check `Pattern.compile` makes first, before it reads the pattern.
pub fn check_flags(flags: i32) -> Result<(), Exc> {
    if flags & !ALL_FLAGS != 0 {
        return Err(Exc::new(
            ILLEGAL_ARGUMENT,
            format!("Unknown flag 0x{flags:x}"),
        ));
    }
    Ok(())
}

/// `Pattern.compile(pattern, flags)`.
pub fn compile(pattern: &[u16], flags: i32) -> Result<Pattern, Exc> {
    check_flags(flags)?;
    if flags & UNICODE_CHARACTER_CLASS != 0 {
        return Err(not_supported("the UNICODE_CHARACTER_CLASS flag"));
    }
    if flags & CANON_EQ != 0 {
        return Err(not_supported("the CANON_EQ flag"));
    }
    let parsed = parse::parse(pattern, flags)?;
    let groups = parsed.groups;
    let names = parsed.names.clone();
    Ok(Pattern {
        program: exec::compile(parsed),
        groups,
        names,
    })
}

/// A `java.util.regex.Matcher` over its text.
#[derive(Debug, Clone)]
pub struct Matcher {
    pattern: Rc<Pattern>,
    text: Rc<Vec<u16>>,
    /// Start and end of each group; at least ten groups, as Java keeps,
    /// so that `\1` to `\9` of a missing group read "not set".
    groups: Vec<i32>,
    /// Where the last match started, or -1 after a failed one.
    first: i32,
    /// Where the last match ended.
    last: i32,
    /// Where `\G` matches.
    old_last: i32,
}

impl Matcher {
    pub fn new(pattern: Rc<Pattern>, text: Rc<Vec<u16>>) -> Matcher {
        let groups = vec![-1; pattern.groups.max(10) * 2];
        Matcher {
            pattern,
            text,
            groups,
            first: -1,
            last: 0,
            old_last: -1,
        }
    }

    /// One attempt from `from`: at `from` only for `matches`, else at
    /// each start from there on.
    fn search(&mut self, from: usize, whole: bool) -> Result<bool, Exc> {
        self.groups.iter_mut().for_each(|g| *g = -1);
        if self.old_last < 0 {
            self.old_last = from as i32;
        }
        let pattern = self.pattern.clone();
        let text = self.text.clone();
        let mut exec = exec::Exec::new(
            &pattern.program,
            &text,
            &mut self.groups,
            self.old_last,
            whole,
        );
        let found = if whole {
            exec.match_at(from)?.map(|end| (from, end))
        } else {
            let by_code_point = exec.steps_by_code_point();
            let mut start = from;
            loop {
                if let Some(end) = exec.match_at(start)? {
                    break Some((start, end));
                }
                if start >= text.len() {
                    break None;
                }
                let pair = by_code_point
                    && (0xD800..0xDC00).contains(&text[start])
                    && start + 1 < text.len()
                    && (0xDC00..0xE000).contains(&text[start + 1]);
                start += if pair { 2 } else { 1 };
            }
        };
        match found {
            Some((start, end)) => {
                self.first = start as i32;
                self.last = end as i32;
                self.groups[0] = self.first;
                self.groups[1] = self.last;
            }
            None => self.first = -1,
        }
        self.old_last = self.last;
        Ok(found.is_some())
    }

    /// `Matcher.matches`.
    pub fn matches(&mut self) -> Result<bool, Exc> {
        self.search(0, true)
    }

    /// `Matcher.find`.
    pub fn find(&mut self) -> Result<bool, Exc> {
        let mut next = self.last;
        if next == self.first {
            next += 1;
        }
        let next = next.max(0);
        if next as usize > self.text.len() {
            self.groups.iter_mut().for_each(|g| *g = -1);
            return Ok(false);
        }
        self.search(next as usize, false)
    }

    /// `Matcher.groupCount`.
    pub fn group_count(&self) -> i32 {
        self.pattern.groups as i32 - 1
    }

    fn slot(&self, group: i32, no_match: &str) -> Result<usize, Exc> {
        if self.first < 0 {
            return Err(Exc::new(ILLEGAL_STATE, no_match));
        }
        if group < 0 || group > self.group_count() {
            return Err(Exc::new(INDEX_OUT_OF_BOUNDS, format!("No group {group}")));
        }
        Ok(group as usize * 2)
    }

    /// `Matcher.group(int)`: `None` for a group that did not take part.
    pub fn group(&self, group: i32) -> Result<Option<Vec<u16>>, Exc> {
        let slot = self.slot(group, "No match found")?;
        let (start, end) = (self.groups[slot], self.groups[slot + 1]);
        if start == -1 || end == -1 {
            return Ok(None);
        }
        if start > end {
            return Err(Exc::new(
                STRING_INDEX_OUT_OF_BOUNDS,
                format!("begin {start}, end {end}, length {}", self.text.len()),
            ));
        }
        Ok(Some(self.text[start as usize..end as usize].to_vec()))
    }

    /// `Matcher.start(int)`.
    pub fn start(&self, group: i32) -> Result<i32, Exc> {
        let slot = self.slot(group, "No match available")?;
        Ok(self.groups[slot])
    }

    /// `Matcher.end(int)`.
    pub fn end(&self, group: i32) -> Result<i32, Exc> {
        let slot = self.slot(group, "No match available")?;
        Ok(self.groups[slot + 1])
    }

    /// The replacement text for the current match: `$n` and `${name}`
    /// stand for groups, a backslash takes the next character as it is.
    fn expand(&self, template: &[u16], out: &mut Vec<u16>) -> Result<(), Exc> {
        let illegal = |m: &str| Exc::new(ILLEGAL_ARGUMENT, m);
        let digit = |u: u16| {
            (b'0' as u16..=b'9' as u16)
                .contains(&u)
                .then(|| (u - b'0' as u16) as i32)
        };
        let mut i = 0;
        while i < template.len() {
            let u = template[i];
            i += 1;
            if u == b'\\' as u16 {
                let Some(&escaped) = template.get(i) else {
                    return Err(illegal("character to be escaped is missing"));
                };
                out.push(escaped);
                i += 1;
                continue;
            }
            if u != b'$' as u16 {
                out.push(u);
                continue;
            }
            let Some(&first) = template.get(i) else {
                return Err(illegal("Illegal group reference: group index is missing"));
            };
            let group = if first == b'{' as u16 {
                i += 1;
                let mut name = String::new();
                while let Some(&c) = template.get(i) {
                    if c < 128 && (c as u8).is_ascii_alphanumeric() {
                        name.push(c as u8 as char);
                        i += 1;
                    } else {
                        break;
                    }
                }
                if name.is_empty() {
                    return Err(illegal("named capturing group has 0 length name"));
                }
                if template.get(i) != Some(&(b'}' as u16)) {
                    return Err(illegal("named capturing group is missing trailing '}'"));
                }
                i += 1;
                if name.as_bytes()[0].is_ascii_digit() {
                    return Err(illegal(&format!(
                        "capturing group name {{{name}}} starts with digit character"
                    )));
                }
                match self.pattern.names.iter().find(|(n, _)| *n == name) {
                    Some(&(_, g)) => g as i32,
                    None => return Err(illegal(&format!("No group with name {{{name}}}"))),
                }
            } else {
                let Some(mut g) = digit(first) else {
                    return Err(illegal("Illegal group reference"));
                };
                i += 1;
                // The longest number that names an existing group.
                while let Some(d) = template.get(i).and_then(|&u| digit(u)) {
                    let longer = g * 10 + d;
                    if longer > self.group_count() {
                        break;
                    }
                    g = longer;
                    i += 1;
                }
                g
            };
            let (start, end) = (self.start(group)?, self.end(group)?);
            if start > end && end != -1 {
                // A capture left behind by a look-around or an atomic
                // group can end before it starts.
                return Err(Exc::new(
                    INDEX_OUT_OF_BOUNDS,
                    format!("start {start}, end {end}, length {}", self.text.len()),
                ));
            }
            if start != -1 && end != -1 {
                out.extend_from_slice(&self.text[start as usize..end as usize]);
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
    let mut out = Vec::new();
    let mut copied = 0usize;
    let mut any = false;
    while m.find()? {
        any = true;
        let mut piece = Vec::new();
        m.expand(replacement, &mut piece)?;
        out.extend_from_slice(&text[copied..(m.first as usize).max(copied)]);
        out.extend_from_slice(&piece);
        copied = m.last as usize;
    }
    if !any {
        return Ok(text.to_vec());
    }
    out.extend_from_slice(&text[copied..]);
    Ok(out)
}

/// `pattern.split(text)`, whose limit is 0: no empty leading piece for a
/// match of nothing at the start, and no empty trailing pieces.
pub fn split(pattern: Rc<Pattern>, text: Rc<Vec<u16>>) -> Result<Vec<Vec<u16>>, Exc> {
    let mut pieces: Vec<Vec<u16>> = Vec::new();
    let mut index = 0usize;
    let mut m = Matcher::new(pattern, text.clone());
    while m.find()? {
        let (start, end) = (m.first as usize, m.last as usize);
        if index == 0 && start == 0 && end == 0 {
            continue;
        }
        pieces.push(text[index..start.max(index)].to_vec());
        index = end;
    }
    if index == 0 {
        return Ok(vec![text.to_vec()]);
    }
    pieces.push(text[index..].to_vec());
    while pieces.last().is_some_and(|p| p.is_empty()) {
        pieces.pop();
    }
    Ok(pieces)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::strings::{to_rust, to_utf16};
    use crate::value::{PATTERN_SYNTAX, STACK_OVERFLOW};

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
        // A trailing backslash inside a group or a class.
        assert_eq!(
            syntax_error("(a\\"),
            format!("Unclosed group near index 4{nl}(a\\")
        );
        assert_eq!(
            syntax_error("[a\\"),
            format!("Unclosed character class near index 3{nl}[a\\")
        );
        assert_eq!(
            syntax_error("[a-\\"),
            format!("Illegal character range near index 4{nl}[a-\\")
        );
        // COMMENTS skips white space before a property name only.
        assert!(compile(&to_utf16("\\p{ L}"), COMMENTS).is_ok());
        let e = compile(&to_utf16("\\p{L }"), COMMENTS).unwrap_err();
        assert!(
            e.message
                .unwrap()
                .starts_with("Unknown character property name {L } ")
        );
    }

    #[test]
    fn review_regressions() {
        // Look-behind lengths wrap as Java's 32-bit arithmetic does.
        assert_eq!(finds("(?<=(?>a+)*)b", 0, "aab"), "2-3");
        assert_eq!(finds("(?<=x|(?>a+)*)b", 0, "aab"), "2-3");
        // `-U` turns off the Unicode case it implies.
        assert!(!is_match("(?iu-U)k", "\u{212A}"));
        assert!(is_match("(?iu)k", "\u{212A}"));
        // A greedy repetition gives back every optional iteration.
        assert_eq!(finds("(?>.){1,}ab", 0, "kab"), "0-3");
        assert_eq!(finds("(?:ab|c){2,}abx", 0, "ababababx"), "0-9");
        // A repeated group that kept more than its minimum sets its capture
        // again once what follows succeeds: the first pass wins.
        assert_eq!(finds("(?:(a)+b){2}", 0, "aabab"), "0-5:a");
        let mut m = Matcher::new(pat("(?:(a)+b){2}", 0), text("aabab"));
        assert!(m.find().unwrap());
        assert_eq!((m.start(1).unwrap(), m.end(1).unwrap()), (1, 2));
        let mut m = Matcher::new(pat("(?:(a)+ab){2}", 0), text("aabaab"));
        assert!(m.find().unwrap());
        assert_eq!(m.start(1).unwrap(), 3);
        // A case-insensitive back reference compares surrogate pairs whole.
        assert!(
            matches(
                pat("(\\x{1F600})?+G|\\1", CASE_INSENSITIVE),
                text("\u{1F600}")
            )
            .unwrap()
        );
        // A property cannot end a class range.
        assert!(
            syntax_error("[a-\\p{L}]")
                .starts_with("Illegal/unsupported escape sequence near index 4")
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
