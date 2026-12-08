//! The compiled form of a pattern and the backtracking machine that runs
//! it.
//!
//! The syntax tree becomes blocks of instructions: block 0 is the
//! pattern, the others are the bodies of what Java matches as a unit
//! (atomic groups, look-arounds and the iterations of most repetitions).
//! A block runs on an explicit stack of choice points and undo records.
//! When a unit succeeds, the records it pushed are dropped, so captures
//! made inside it stay even if what follows fails: Java keeps those too.

use crate::case_mapping::{Gc, general_category};
use crate::value::{Exc, STACK_OVERFLOW};

use super::charset::{CharTest, is_letter_or_digit, is_word_char, same_ignoring_case};
use super::parse::{Assert, Kind, Node, Parsed};
use super::study::{RepeatForm, repeat_form, study};

/// How many iterations of repeated groups that backtrack may be pending
/// at once before matching raises `StackOverflowError`, where Java runs
/// out of stack (`docs/deviations.md`, D11).
pub(super) const MAX_PENDING_ITERATIONS: usize = 3_000;

#[derive(Debug, Clone, Copy)]
enum Body {
    /// A single character test, matched without running a block.
    Char(usize),
    Block(usize),
}

#[derive(Debug, Clone, Copy)]
enum Sub {
    Atomic(usize),
    Ahead {
        block: usize,
        negate: bool,
    },
    Behind {
        block: usize,
        negate: bool,
        by_code_point: bool,
        min: i32,
        max: i32,
    },
    /// A repetition whose iterations are each matched once.
    Repeat {
        body: Body,
        min: i32,
        max: i32,
        kind: Kind,
        /// Written `?`: a lazy one may also take an empty iteration.
        optional: bool,
        /// `x*` of one character: backing off steps over whole surrogate
        /// pairs, stopping at the starting point, as Java's does.
        char_run: bool,
    },
    /// A repeated group that matches in one way only: whole iterations
    /// are given back, and the group holds the last one kept.
    DeterministicGroup {
        block: usize,
        group: Option<usize>,
        min: i32,
        max: i32,
        lazy: bool,
    },
}

#[derive(Debug, Clone, Copy)]
enum Inst {
    Char(usize),
    Split(usize, usize),
    Jump(usize),
    GroupStart(usize),
    GroupEnd(usize),
    Assert(Assert),
    BackRef {
        group: usize,
        case: Option<bool>,
    },
    LineBreak,
    /// The start of a repeated group that backtracks into its iterations.
    Loop(usize),
    LoopEnd(usize),
    Sub(Sub),
    /// The end of the pattern.
    Accept,
    /// The end of a block.
    Done,
    /// The end of a look-behind's block, which must reach where the
    /// look-behind stands.
    DoneBehind,
}

#[derive(Debug, Clone, Copy)]
struct LoopInfo {
    body: usize,
    exit: usize,
    min: i32,
    max: i32,
    greedy: bool,
}

#[derive(Debug)]
pub(super) struct Program {
    blocks: Vec<Vec<Inst>>,
    loops: Vec<LoopInfo>,
    tests: Vec<CharTest>,
    supplementary: bool,
    wide: bool,
}

pub(super) fn compile(parsed: Parsed) -> Program {
    let mut c = Compiler {
        blocks: vec![Vec::new()],
        loops: Vec::new(),
    };
    let mut main = Vec::new();
    c.emit(&parsed.root, &mut main);
    main.push(Inst::Accept);
    c.blocks[0] = main;
    Program {
        blocks: c.blocks,
        loops: c.loops,
        tests: parsed.tests,
        supplementary: parsed.supplementary,
        wide: parsed.wide,
    }
}

struct Compiler {
    blocks: Vec<Vec<Inst>>,
    loops: Vec<LoopInfo>,
}

impl Compiler {
    fn block(&mut self, node: &Node, end: Inst) -> usize {
        let id = self.blocks.len();
        self.blocks.push(Vec::new());
        let mut code = Vec::new();
        self.emit(node, &mut code);
        code.push(end);
        self.blocks[id] = code;
        id
    }

    fn emit(&mut self, node: &Node, code: &mut Vec<Inst>) {
        match node {
            Node::Empty => {}
            Node::Char(t) => code.push(Inst::Char(*t)),
            Node::Seq(items) => items.iter().for_each(|n| self.emit(n, code)),
            Node::Alt(alts) => {
                let mut jumps = Vec::new();
                for (k, alt) in alts.iter().enumerate() {
                    if k + 1 < alts.len() {
                        let split = code.len();
                        code.push(Inst::Split(0, 0));
                        self.emit(alt, code);
                        jumps.push(code.len());
                        code.push(Inst::Jump(0));
                        code[split] = Inst::Split(split + 1, code.len());
                    } else {
                        self.emit(alt, code);
                    }
                }
                let end = code.len();
                for j in jumps {
                    code[j] = Inst::Jump(end);
                }
            }
            Node::Group(index, inner) => {
                if let Some(g) = index {
                    code.push(Inst::GroupStart(*g));
                }
                self.emit(inner, code);
                if let Some(g) = index {
                    code.push(Inst::GroupEnd(*g));
                }
            }
            Node::Atomic(inner) => {
                let block = self.block(inner, Inst::Done);
                code.push(Inst::Sub(Sub::Atomic(block)));
            }
            Node::Look {
                behind: false,
                negate,
                node,
                ..
            } => {
                let block = self.block(node, Inst::Done);
                code.push(Inst::Sub(Sub::Ahead {
                    block,
                    negate: *negate,
                }));
            }
            Node::Look {
                behind: true,
                negate,
                by_code_point,
                node,
            } => {
                let info = study(node);
                let block = self.block(node, Inst::DoneBehind);
                code.push(Inst::Sub(Sub::Behind {
                    block,
                    negate: *negate,
                    by_code_point: *by_code_point,
                    min: info.min,
                    max: info.max,
                }));
            }
            Node::BackRef { group, case } => code.push(Inst::BackRef {
                group: *group,
                case: *case,
            }),
            Node::Assert(a) => code.push(Inst::Assert(*a)),
            Node::LineBreak => code.push(Inst::LineBreak),
            Node::Repeat {
                node,
                min,
                max,
                kind,
                ques,
            } => self.repeat(node, *min, *max, *kind, *ques, code),
        }
    }

    fn repeat(
        &mut self,
        node: &Node,
        min: i32,
        max: i32,
        kind: Kind,
        ques: bool,
        code: &mut Vec<Inst>,
    ) {
        match repeat_form(node, max, kind, ques) {
            RepeatForm::GroupOptional => {
                let split = code.len();
                code.push(Inst::Split(0, 0));
                self.emit(node, code);
                let (take, skip) = (split + 1, code.len());
                code[split] = if kind == Kind::Lazy {
                    Inst::Split(skip, take)
                } else {
                    Inst::Split(take, skip)
                };
            }
            RepeatForm::Loop => {
                let id = self.loops.len();
                self.loops.push(LoopInfo {
                    body: 0,
                    exit: 0,
                    min,
                    max,
                    greedy: kind == Kind::Greedy,
                });
                code.push(Inst::Loop(id));
                let body = code.len();
                self.emit(node, code);
                code.push(Inst::LoopEnd(id));
                self.loops[id].body = body;
                self.loops[id].exit = code.len();
            }
            RepeatForm::DeterministicGroup => {
                let Node::Group(group, inner) = node else {
                    unreachable!("a deterministic repetition repeats a group")
                };
                let block = self.block(inner, Inst::Done);
                code.push(Inst::Sub(Sub::DeterministicGroup {
                    block,
                    group: *group,
                    min,
                    max,
                    lazy: kind == Kind::Lazy,
                }));
            }
            form @ (RepeatForm::Optional | RepeatForm::CharRun | RepeatForm::Counted) => {
                let body = match node {
                    Node::Char(t) => Body::Char(*t),
                    _ => Body::Block(self.block(node, Inst::Done)),
                };
                code.push(Inst::Sub(Sub::Repeat {
                    body,
                    min,
                    max,
                    kind,
                    optional: form == RepeatForm::Optional,
                    char_run: form == RepeatForm::CharRun,
                }));
            }
        }
    }
}

fn is_high(u: u16) -> bool {
    (0xD800..0xDC00).contains(&u)
}

fn is_low(u: u16) -> bool {
    (0xDC00..0xE000).contains(&u)
}

/// The code point at `i` and how many units it takes.
fn code_point_at(text: &[u16], i: usize) -> (u32, usize) {
    let u = text[i];
    if is_high(u) && i + 1 < text.len() && is_low(text[i + 1]) {
        let c = 0x10000 + ((u as u32 - 0xD800) << 10) + (text[i + 1] as u32 - 0xDC00);
        (c, 2)
    } else {
        (u as u32, 1)
    }
}

/// The code point before `i` and how many units it takes.
fn code_point_before(text: &[u16], i: usize) -> (u32, usize) {
    let u = text[i - 1];
    if is_low(u) && i >= 2 && is_high(text[i - 2]) {
        code_point_at(text, i - 2)
    } else {
        (u as u32, 1)
    }
}

/// Java's `Pattern.countChars`: how many units `n` code points take from
/// `index`, forwards for a positive `n` and backwards for a negative one.
fn count_chars(text: &[u16], index: usize, n: i32) -> usize {
    if n >= 0 {
        let mut x = index;
        let mut i = 0;
        while x < text.len() && i < n {
            x += 1;
            if is_high(text[x - 1]) && x < text.len() && is_low(text[x]) {
                x += 1;
            }
            i += 1;
        }
        x - index
    } else {
        // `i32::MIN`, a look-behind maximum that wrapped, counts nothing.
        let len = n.wrapping_neg();
        let mut x = index;
        let mut i = 0;
        while x > 0 && i < len {
            x -= 1;
            if is_low(text[x]) && x > 0 && is_high(text[x - 1]) {
                x -= 1;
            }
            i += 1;
        }
        index - x
    }
}

#[derive(Debug)]
enum Frame {
    /// A choice point: carry on at this instruction and position.
    Resume(usize, usize),
    Group(usize, i32),
    Start(usize, i32),
    Count(usize, i32),
    Begin(usize, i32),
    Depth,
    /// A lazy group loop that may take one more iteration here.
    LoopIteration {
        id: usize,
        pos: usize,
    },
    /// A greedy repetition of one character, backing off one at a time.
    CharBack {
        next: usize,
        start: usize,
        pos: usize,
        count: i32,
        min: i32,
        char_run: bool,
    },
    /// A greedy repetition, backing off through the ends of its iterations.
    Back {
        next: usize,
        /// Where each optional iteration ends, after where the required
        /// ones end.
        ends: Vec<usize>,
    },
    /// A lazy repetition that may take one more iteration here.
    Lazy {
        next: usize,
        body: Body,
        pos: usize,
        count: i32,
        max: i32,
        optional: bool,
    },
    DeterministicBack {
        next: usize,
        ends: Vec<usize>,
        min: i32,
        group: Option<usize>,
        saved: (i32, i32),
    },
    DeterministicLazy {
        next: usize,
        block: usize,
        pos: usize,
        count: i32,
        max: i32,
        group: Option<usize>,
        saved: (i32, i32),
    },
}

/// One match attempt's state.
pub(super) struct Exec<'a> {
    prog: &'a Program,
    text: &'a [u16],
    pub(super) groups: &'a mut Vec<i32>,
    starts: Vec<i32>,
    counts: Vec<i32>,
    begins: Vec<i32>,
    old_last: i32,
    end_anchor: bool,
    stack: Vec<Frame>,
    pending: usize,
}

pub(super) fn stack_overflow() -> Exc {
    Exc::bare(STACK_OVERFLOW)
}

impl<'a> Exec<'a> {
    pub(super) fn new(
        prog: &'a Program,
        text: &'a [u16],
        groups: &'a mut Vec<i32>,
        old_last: i32,
        end_anchor: bool,
    ) -> Exec<'a> {
        let n = groups.len() / 2;
        Exec {
            prog,
            text,
            groups,
            starts: vec![-1; n],
            counts: vec![0; prog.loops.len()],
            begins: vec![-1; prog.loops.len()],
            old_last,
            end_anchor,
            stack: Vec::new(),
            pending: 0,
        }
    }

    /// Whether a search steps over surrogate pairs: when the pattern holds
    /// supplementary characters, or a test that can accept one.
    pub(super) fn steps_by_code_point(&self) -> bool {
        self.prog.supplementary || self.prog.wide
    }

    /// Matches the pattern at `pos`: where the match ends.
    pub(super) fn match_at(&mut self, pos: usize) -> Result<Option<usize>, Exc> {
        self.run(0, 0, pos, 0)
    }

    fn set_group(&mut self, slot: usize, value: i32) {
        self.stack.push(Frame::Group(slot, self.groups[slot]));
        self.groups[slot] = value;
    }

    fn set_count(&mut self, id: usize, value: i32) {
        self.stack.push(Frame::Count(id, self.counts[id]));
        self.counts[id] = value;
    }

    fn set_begin(&mut self, id: usize, value: i32) {
        self.stack.push(Frame::Begin(id, self.begins[id]));
        self.begins[id] = value;
    }

    /// Starts an iteration of a group loop: counted against the depth
    /// Java's recursion would reach.
    fn iterate(&mut self, id: usize, pos: usize, count: i32) -> Result<usize, Exc> {
        self.set_count(id, count);
        self.set_begin(id, pos as i32);
        self.stack.push(Frame::Depth);
        self.pending += 1;
        if self.pending > MAX_PENDING_ITERATIONS {
            return Err(stack_overflow());
        }
        Ok(self.prog.loops[id].body)
    }

    /// On success, Java's repeated group that kept more than its minimum
    /// of iterations sets its capture again to the last one it kept, after
    /// what followed it set it: the earliest such repetition wins.
    fn settle_groups(&mut self, base: usize) {
        let spans: Vec<(usize, (i32, i32))> = self.stack[base..]
            .iter()
            .rev()
            .filter_map(|f| match f {
                Frame::DeterministicBack {
                    ends,
                    min,
                    group: Some(g),
                    ..
                } if ends.len() as i32 - 1 > *min => {
                    let n = ends.len();
                    Some((*g, (ends[n - 2] as i32, ends[n - 1] as i32)))
                }
                _ => None,
            })
            .collect();
        for (g, span) in spans {
            self.capture(Some(g), span);
        }
    }

    fn capture(&mut self, group: Option<usize>, span: (i32, i32)) {
        if let Some(g) = group {
            self.groups[2 * g] = span.0;
            self.groups[2 * g + 1] = span.1;
        }
    }

    fn char_matches(&self, test: usize, pos: usize) -> Option<usize> {
        if pos >= self.text.len() {
            return None;
        }
        let (c, w) = code_point_at(self.text, pos);
        self.prog.tests[test].test(c).then_some(pos + w)
    }

    /// Runs a block from `pc`: where it ends, or `None`. On success the
    /// block's choice points and undo records are dropped.
    fn run(
        &mut self,
        block: usize,
        mut pc: usize,
        mut pos: usize,
        behind_to: usize,
    ) -> Result<Option<usize>, Exc> {
        let base = self.stack.len();
        let pending = self.pending;
        let prog = self.prog;
        let code = &prog.blocks[block];
        loop {
            let next: Option<(usize, usize)> = match code[pc] {
                Inst::Char(t) => self.char_matches(t, pos).map(|p| (pc + 1, p)),
                Inst::Split(a, b) => {
                    self.stack.push(Frame::Resume(b, pos));
                    Some((a, pos))
                }
                Inst::Jump(to) => Some((to, pos)),
                Inst::GroupStart(g) => {
                    self.stack.push(Frame::Start(g, self.starts[g]));
                    self.starts[g] = pos as i32;
                    Some((pc + 1, pos))
                }
                Inst::GroupEnd(g) => {
                    let start = self.starts[g];
                    self.set_group(2 * g, start);
                    self.set_group(2 * g + 1, pos as i32);
                    Some((pc + 1, pos))
                }
                Inst::Assert(a) => self.assert(a, pos).then_some((pc + 1, pos)),
                Inst::BackRef { group, case } => {
                    self.back_ref(group, case, pos).map(|p| (pc + 1, p))
                }
                Inst::LineBreak => self.line_break(pc, pos),
                Inst::Loop(id) => {
                    let info = prog.loops[id];
                    // The loop's registers as they were, for when this is
                    // backtracked over.
                    self.set_count(id, self.counts[id]);
                    self.set_begin(id, self.begins[id]);
                    if info.min > 0 {
                        Some((self.iterate(id, pos, 1)?, pos))
                    } else if info.max > 0 {
                        if info.greedy {
                            self.stack.push(Frame::Resume(info.exit, pos));
                            Some((self.iterate(id, pos, 1)?, pos))
                        } else {
                            self.stack.push(Frame::LoopIteration { id, pos });
                            Some((info.exit, pos))
                        }
                    } else {
                        Some((info.exit, pos))
                    }
                }
                Inst::LoopEnd(id) => {
                    let info = prog.loops[id];
                    let count = self.counts[id];
                    if pos as i32 > self.begins[id] {
                        if count < info.min {
                            Some((self.iterate(id, pos, count + 1)?, pos))
                        } else if count < info.max {
                            if info.greedy {
                                self.stack.push(Frame::Resume(info.exit, pos));
                                Some((self.iterate(id, pos, count + 1)?, pos))
                            } else {
                                self.stack.push(Frame::LoopIteration { id, pos });
                                Some((info.exit, pos))
                            }
                        } else {
                            Some((info.exit, pos))
                        }
                    } else {
                        Some((info.exit, pos))
                    }
                }
                Inst::Sub(sub) => self.sub(sub, pc, pos)?,
                Inst::Accept if self.end_anchor && pos != self.text.len() => None,
                Inst::DoneBehind if pos != behind_to => None,
                Inst::Accept | Inst::Done | Inst::DoneBehind => {
                    self.settle_groups(base);
                    self.stack.truncate(base);
                    self.pending = pending;
                    return Ok(Some(pos));
                }
            };
            match next {
                Some((p, q)) => {
                    pc = p;
                    pos = q;
                }
                None => match self.backtrack(base)? {
                    Some((p, q)) => {
                        pc = p;
                        pos = q;
                    }
                    None => return Ok(None),
                },
            }
        }
    }

    /// Unwinds to the latest choice point above `base`.
    fn backtrack(&mut self, base: usize) -> Result<Option<(usize, usize)>, Exc> {
        while self.stack.len() > base {
            match self.stack.pop().unwrap() {
                Frame::Resume(pc, pos) => return Ok(Some((pc, pos))),
                Frame::Group(slot, old) => self.groups[slot] = old,
                Frame::Start(g, old) => self.starts[g] = old,
                Frame::Count(id, old) => self.counts[id] = old,
                Frame::Begin(id, old) => self.begins[id] = old,
                Frame::Depth => self.pending -= 1,
                Frame::LoopIteration { id, pos } => {
                    let count = self.counts[id] + 1;
                    return Ok(Some((self.iterate(id, pos, count)?, pos)));
                }
                Frame::CharBack {
                    next,
                    start,
                    pos,
                    count,
                    min,
                    char_run,
                } => {
                    // A run steps back over whole surrogate pairs but never
                    // before its start, where it may then stay for several
                    // counts.
                    let pos = if char_run {
                        start.max(pos - code_point_before(self.text, pos).1)
                    } else if pos >= start + 2 {
                        pos - code_point_before(self.text, pos).1
                    } else {
                        pos - 1
                    };
                    if count - 1 > min {
                        self.stack.push(Frame::CharBack {
                            next,
                            start,
                            pos,
                            count: count - 1,
                            min,
                            char_run,
                        });
                    }
                    return Ok(Some((next, pos)));
                }
                Frame::Back { next, mut ends } => {
                    ends.pop();
                    let pos = *ends.last().unwrap();
                    // `ends` starts where the required iterations end.
                    if ends.len() > 1 {
                        self.stack.push(Frame::Back { next, ends });
                    }
                    return Ok(Some((next, pos)));
                }
                Frame::Lazy {
                    next,
                    body,
                    pos,
                    count,
                    max,
                    optional,
                } => {
                    if count >= max {
                        continue;
                    }
                    let Some(end) = self.body(body, pos)? else {
                        continue;
                    };
                    if end == pos && !optional {
                        continue;
                    }
                    self.stack.push(Frame::Lazy {
                        next,
                        body,
                        pos: end,
                        count: count + 1,
                        max,
                        optional,
                    });
                    return Ok(Some((next, end)));
                }
                Frame::DeterministicBack {
                    next,
                    mut ends,
                    min,
                    group,
                    saved,
                } => {
                    let count = ends.len() as i32 - 1;
                    if count <= min {
                        self.capture(group, saved);
                        continue;
                    }
                    ends.pop();
                    let n = ends.len();
                    let pos = ends[n - 1];
                    let span = if n >= 2 {
                        (ends[n - 2] as i32, pos as i32)
                    } else {
                        saved
                    };
                    self.capture(group, span);
                    self.stack.push(Frame::DeterministicBack {
                        next,
                        ends,
                        min,
                        group,
                        saved,
                    });
                    return Ok(Some((next, pos)));
                }
                Frame::DeterministicLazy {
                    next,
                    block,
                    pos,
                    count,
                    max,
                    group,
                    saved,
                } => {
                    let end = if count < max {
                        self.run(block, 0, pos, 0)?
                    } else {
                        None
                    };
                    match end {
                        Some(end) if end != pos => {
                            self.capture(group, (pos as i32, end as i32));
                            self.stack.push(Frame::DeterministicLazy {
                                next,
                                block,
                                pos: end,
                                count: count + 1,
                                max,
                                group,
                                saved,
                            });
                            return Ok(Some((next, end)));
                        }
                        _ => self.capture(group, saved),
                    }
                }
            }
        }
        Ok(None)
    }

    /// One iteration of a repetition's body at `pos`.
    fn body(&mut self, body: Body, pos: usize) -> Result<Option<usize>, Exc> {
        match body {
            Body::Char(t) => Ok(self.char_matches(t, pos)),
            Body::Block(b) => self.run(b, 0, pos, 0),
        }
    }

    fn sub(&mut self, sub: Sub, pc: usize, pos: usize) -> Result<Option<(usize, usize)>, Exc> {
        let next = pc + 1;
        Ok(match sub {
            Sub::Atomic(block) => self.run(block, 0, pos, 0)?.map(|end| (next, end)),
            Sub::Ahead { block, negate } => {
                let found = self.run(block, 0, pos, 0)?.is_some();
                (found != negate).then_some((next, pos))
            }
            Sub::Behind {
                block,
                negate,
                by_code_point,
                min,
                max,
            } => {
                let found = self.behind(block, pos, by_code_point, min, max)?;
                (found != negate).then_some((next, pos))
            }
            Sub::Repeat {
                body,
                min,
                max,
                kind,
                optional,
                char_run,
            } => {
                let start = pos;
                let mut pos = pos;
                for _ in 0..min {
                    match self.body(body, pos)? {
                        Some(end) => pos = end,
                        None => return Ok(None),
                    }
                }
                match kind {
                    Kind::Lazy => {
                        self.stack.push(Frame::Lazy {
                            next,
                            body,
                            pos,
                            count: min,
                            max,
                            optional,
                        });
                        Some((next, pos))
                    }
                    Kind::Greedy | Kind::Possessive => {
                        let mut count = min;
                        let mut ends = vec![pos];
                        while count < max {
                            match self.body(body, pos)? {
                                Some(end) if end != pos => {
                                    pos = end;
                                    count += 1;
                                    if matches!(body, Body::Block(_)) {
                                        ends.push(end);
                                    }
                                }
                                _ => break,
                            }
                        }
                        if kind == Kind::Greedy && count > min {
                            self.stack.push(match body {
                                Body::Char(_) => Frame::CharBack {
                                    next,
                                    start,
                                    pos,
                                    count,
                                    min,
                                    char_run,
                                },
                                Body::Block(_) => Frame::Back { next, ends },
                            });
                        }
                        Some((next, pos))
                    }
                }
            }
            Sub::DeterministicGroup {
                block,
                group,
                min,
                max,
                lazy,
            } => {
                let saved = match group {
                    Some(g) => (self.groups[2 * g], self.groups[2 * g + 1]),
                    None => (-1, -1),
                };
                let mut ends = vec![pos];
                let mut pos = pos;
                for _ in 0..min {
                    match self.run(block, 0, pos, 0)? {
                        Some(end) => {
                            self.capture(group, (pos as i32, end as i32));
                            pos = end;
                            ends.push(end);
                        }
                        None => {
                            self.capture(group, saved);
                            return Ok(None);
                        }
                    }
                }
                if lazy {
                    self.stack.push(Frame::DeterministicLazy {
                        next,
                        block,
                        pos,
                        count: min,
                        max,
                        group,
                        saved,
                    });
                    return Ok(Some((next, pos)));
                }
                let mut count = min;
                while count < max {
                    match self.run(block, 0, pos, 0)? {
                        Some(end) if end != pos => {
                            self.capture(group, (pos as i32, end as i32));
                            pos = end;
                            ends.push(end);
                            count += 1;
                        }
                        _ => break,
                    }
                }
                self.stack.push(Frame::DeterministicBack {
                    next,
                    ends,
                    min,
                    group,
                    saved,
                });
                Some((next, pos))
            }
        })
    }

    /// Whether the look-behind's block matches from some start before
    /// `pos` through `pos`, trying the nearest start first.
    fn behind(
        &mut self,
        block: usize,
        pos: usize,
        by_code_point: bool,
        min: i32,
        max: i32,
    ) -> Result<bool, Exc> {
        if by_code_point {
            let first = pos as isize - count_chars(self.text, pos, min.wrapping_neg()) as isize;
            let from = pos.saturating_sub(count_chars(self.text, pos, max.wrapping_neg()));
            let mut j = first;
            while j >= from as isize {
                if self.run(block, 0, j as usize, pos)?.is_some() {
                    return Ok(true);
                }
                let ju = j as usize;
                j -= if ju > from {
                    count_chars(self.text, ju, -1) as isize
                } else {
                    1
                };
            }
            return Ok(false);
        }
        let i = pos as i32;
        let from = i.wrapping_sub(max).max(0);
        let mut j = i.wrapping_sub(min).min(i);
        while j >= from {
            if self.run(block, 0, j as usize, pos)?.is_some() {
                return Ok(true);
            }
            j -= 1;
        }
        Ok(false)
    }

    fn line_break(&mut self, pc: usize, pos: usize) -> Option<(usize, usize)> {
        let u = *self.text.get(pos)?;
        match u {
            0x0A | 0x0B | 0x0C | 0x85 | 0x2028 | 0x2029 => Some((pc + 1, pos + 1)),
            0x0D => {
                if self.text.get(pos + 1) == Some(&0x0A) {
                    self.stack.push(Frame::Resume(pc + 1, pos + 1));
                    Some((pc + 1, pos + 2))
                } else {
                    Some((pc + 1, pos + 1))
                }
            }
            _ => None,
        }
    }

    fn back_ref(&self, group: usize, case: Option<bool>, pos: usize) -> Option<usize> {
        let (s, e) = (self.groups[2 * group], self.groups[2 * group + 1]);
        if s < 0 {
            return None;
        }
        let size = (e - s) as usize;
        let s = s as usize;
        let text = self.text;
        if pos + size > text.len() {
            return None;
        }
        match case {
            None => (text[pos..pos + size] == text[s..s + size]).then_some(pos + size),
            Some(unicode) => {
                // Character by character through the group's text.
                let (mut x, mut j) = (pos, s);
                while j < s + size {
                    if x >= text.len() {
                        return None;
                    }
                    let (c1, w1) = code_point_at(text, x);
                    let (c2, w2) = code_point_at(text, j);
                    if !same_ignoring_case(c1, c2, unicode) {
                        return None;
                    }
                    x += w1;
                    j += w2;
                }
                Some(pos + size)
            }
        }
    }

    fn assert(&self, a: Assert, pos: usize) -> bool {
        let text = self.text;
        let len = text.len();
        match a {
            Assert::Begin => pos == 0,
            Assert::End => pos == len,
            Assert::LastMatch => pos as i32 == self.old_last,
            Assert::LineStart { unix } => {
                if pos >= len {
                    return false;
                }
                if pos == 0 {
                    return true;
                }
                let before = text[pos - 1];
                if unix {
                    before == 0x0A
                } else {
                    super::charset::is_line_terminator(before as u32)
                        && !(before == 0x0D && text[pos] == 0x0A)
                }
            }
            Assert::Dollar { multiline, unix } => {
                if pos >= len {
                    return true;
                }
                let c = text[pos];
                if unix {
                    return c == 0x0A && (multiline || pos + 1 == len);
                }
                if !multiline {
                    if pos + 2 < len {
                        return false;
                    }
                    if pos + 2 == len {
                        return c == 0x0D && text[pos + 1] == 0x0A;
                    }
                }
                match c {
                    0x0A => !(pos > 0 && text[pos - 1] == 0x0D),
                    0x0D | 0x85 | 0x2028 | 0x2029 => true,
                    _ => false,
                }
            }
            Assert::WordBoundary => self.boundary(pos),
            Assert::NotWordBoundary => !self.boundary(pos),
        }
    }

    fn boundary(&self, pos: usize) -> bool {
        let text = self.text;
        let wordy = |c: u32, at: usize| {
            is_word_char(c) || (general_category(c) == Gc::Mn && self.has_base(at))
        };
        let left = pos > 0 && wordy(code_point_before(text, pos).0, pos - 1);
        let right = pos < text.len() && wordy(code_point_at(text, pos).0, pos);
        left != right
    }

    /// Whether the non-spacing marks ending at `i` follow a letter or a
    /// digit.
    fn has_base(&self, i: usize) -> bool {
        let mut x = i as isize;
        while x >= 0 {
            let c = code_point_at(self.text, x as usize).0;
            if is_letter_or_digit(c) {
                return true;
            }
            if general_category(c) != Gc::Mn {
                return false;
            }
            x -= 1;
        }
        false
    }
}
