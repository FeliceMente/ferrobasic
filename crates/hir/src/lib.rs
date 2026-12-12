//! Name resolution and type checking for Level 0 (`docs/spec/level0.md`).
//!
//! [`check`] parses nothing itself: it takes a syntax tree without syntax
//! errors and returns the typed [`Module`] plus the semantic diagnostics.
//! The module is only meant to run when there are no diagnostics.

pub mod builtins;
pub mod hir;
mod lower;
pub mod ty;

pub use hir::Module;
pub use ty::Ty;

use ferro_syntax::{SyntaxNode, TextRange};

/// A semantic error, with its location in the source text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// The module it is in: its index in what [`check_program`] was given;
    /// always 0 from [`check`].
    pub module: usize,
    pub range: TextRange,
    pub message: String,
}

/// Resolves names and types of a parsed module.
pub fn check(root: &SyntaxNode) -> (Module, Vec<Diagnostic>) {
    lower::lower(root)
}

/// A parsed module of a program, for [`check_program`].
#[derive(Debug, Clone, Copy)]
pub struct Source<'a> {
    /// Its name: `Main` for the main module, else its file's or its
    /// `Module<n>` line's (names are case-insensitive).
    pub name: &'a str,
    pub root: &'a SyntaxNode,
}

/// Resolves names and types of a program: its main module first, then its
/// other code modules, in the project's `Module<n>` order. Every tree is
/// free of syntax errors. Panics on an empty list.
///
/// A module reaches another's public Subs and module variables through its
/// name (`Module2.F`), and every module's Types by their bare names
/// (`docs/spec/level1.md`, "Modules"). A main module alone is checked as
/// [`check`] checks it.
pub fn check_program(modules: &[Source<'_>]) -> (Module, Vec<Diagnostic>) {
    match modules {
        [main] => check(main.root),
        [] => panic!("check_program needs at least the main module"),
        _ => {
            let sources: Vec<(&str, &SyntaxNode)> =
                modules.iter().map(|m| (m.name, m.root)).collect();
            lower::lower_program(&sources)
        }
    }
}

#[cfg(test)]
mod tests;

/// Persistent bindings for fragment compilation; ordinary checking starts empty.
pub use lower::SessionBindings;

/// Checks a synthetic REPL module against previously accepted bindings.
/// Only adopt the returned bindings when diagnostics are empty.
pub fn check_session(
    root: &SyntaxNode,
    bindings: &SessionBindings,
) -> (Module, Vec<Diagnostic>, SessionBindings) {
    lower::lower_session(root, bindings)
}
