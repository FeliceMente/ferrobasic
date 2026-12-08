//! What Java's pattern study works out for a look-behind and for a
//! repeated group: the shortest and longest match (in characters, with
//! Java's 32-bit arithmetic, wrapping included) and whether a group can
//! match in only one way.

use super::MAX_REPS;
use super::parse::{Kind, Node};

#[derive(Debug, Clone, Copy)]
pub(super) struct Info {
    pub(super) min: i32,
    pub(super) max: i32,
    pub(super) max_valid: bool,
    pub(super) deterministic: bool,
}

impl Info {
    fn new() -> Info {
        Info {
            min: 0,
            max: 0,
            max_valid: true,
            deterministic: true,
        }
    }
}

pub(super) fn study(node: &Node) -> Info {
    let mut info = Info::new();
    walk(vec![node], &mut info);
    info
}

/// How a repetition matches, which depends on what it repeats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RepeatForm {
    /// `(…)?`: two alternatives, the group or nothing.
    GroupOptional,
    /// A group that can match in only one way: each iteration is
    /// matched once, and backtracking gives back whole iterations.
    DeterministicGroup,
    /// Any other group: full backtracking into every iteration.
    Loop,
    /// `x?`, `x??`, `x?+` of anything but a group (and `(…)?+`).
    Optional,
    /// A single character repeated greedily without an upper bound.
    CharRun,
    /// Anything else: each iteration matched once.
    Counted,
}

pub(super) fn repeat_form(node: &Node, max: i32, kind: Kind, ques: bool) -> RepeatForm {
    let group = match node {
        Node::Group(_, content) if kind != Kind::Possessive => Some(content),
        _ => None,
    };
    match group {
        Some(_) if ques => RepeatForm::GroupOptional,
        Some(content) if study(content).deterministic => RepeatForm::DeterministicGroup,
        Some(_) => RepeatForm::Loop,
        None if ques => RepeatForm::Optional,
        None if matches!(node, Node::Char(_)) && kind == Kind::Greedy && max == MAX_REPS => {
            RepeatForm::CharRun
        }
        None => RepeatForm::Counted,
    }
}

/// Studies `todo` (a stack: the next node last) into `info`. What a
/// repetition, an atomic group or an alternative repeats is studied on its
/// own; what follows an alternation is studied from scratch and then added,
/// as Java does, which matters once the lengths wrap.
fn walk(mut todo: Vec<&Node>, info: &mut Info) {
    while let Some(node) = todo.pop() {
        match node {
            Node::Empty | Node::Look { .. } | Node::Assert(_) => {}
            Node::Char(_) => {
                info.min = info.min.wrapping_add(1);
                info.max = info.max.wrapping_add(1);
            }
            Node::LineBreak => {
                info.min = info.min.wrapping_add(1);
                info.max = info.max.wrapping_add(2);
            }
            Node::BackRef { .. } => info.max_valid = false,
            Node::Seq(items) => todo.extend(items.iter().rev()),
            Node::Group(_, n) => todo.push(n),
            Node::Atomic(n) => walk(vec![n], info),
            Node::Alt(alts) => return branch(alts.iter(), todo, info),
            Node::Repeat {
                node,
                min,
                max,
                kind,
                ques,
            } => match repeat_form(node, *max, *kind, *ques) {
                RepeatForm::GroupOptional => {
                    return branch([&**node, &Node::Empty].into_iter(), todo, info);
                }
                RepeatForm::Optional => {
                    let min = info.min;
                    walk(vec![node], info);
                    info.min = min;
                    info.deterministic = false;
                }
                RepeatForm::Loop => {
                    info.max_valid = false;
                    info.deterministic = false;
                    return;
                }
                RepeatForm::CharRun => {
                    info.min = info.min.wrapping_add(*min);
                    if info.max_valid {
                        info.max = info.max.wrapping_add(MAX_REPS);
                    }
                    info.deterministic = false;
                }
                RepeatForm::DeterministicGroup | RepeatForm::Counted => {
                    let before = *info;
                    let inner = study(node);
                    let total = inner.min.wrapping_mul(*min).wrapping_add(before.min);
                    info.min = if total < before.min {
                        0x0FFF_FFFF
                    } else {
                        total
                    };
                    if before.max_valid && inner.max_valid {
                        // Wrapping, and invalid only when the total ends
                        // below what came before.
                        let total = inner.max.wrapping_mul(*max).wrapping_add(before.max);
                        info.max = total;
                        info.max_valid = total >= before.max;
                    } else {
                        info.max_valid = false;
                    }
                    info.deterministic = inner.deterministic && min == max && before.deterministic;
                }
            },
        }
    }
}

/// An alternation, then `rest`, what follows it, studied on its own.
fn branch<'a>(alts: impl Iterator<Item = &'a Node>, rest: Vec<&'a Node>, info: &mut Info) {
    let mut min = i32::MAX;
    let mut max = -1;
    let mut valid = info.max_valid;
    for alt in alts {
        let i = study(alt);
        min = min.min(i.min);
        max = max.max(i.max);
        valid &= i.max_valid;
    }
    let mut after = Info::new();
    walk(rest, &mut after);
    info.min = after.min.wrapping_add(info.min.wrapping_add(min));
    info.max = after.max.wrapping_add(info.max.wrapping_add(max));
    info.max_valid = after.max_valid && valid;
    info.deterministic = false;
}
