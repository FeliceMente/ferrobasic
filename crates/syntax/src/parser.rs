//! Recursive-descent parser building the lossless CST (`docs/spec/level0.ebnf`).
//!
//! Every token, trivia included, ends up in the tree, so the tree's text is
//! the input. Errors never stop the parse: the offending tokens go into an
//! `ERROR` node and parsing resumes at the next statement separator.

use rowan::{Checkpoint, GreenNode, GreenNodeBuilder, TextRange, TextSize};

use crate::SyntaxKind::{self, *};
use crate::lexer::{self, Token};
use crate::{SyntaxError, SyntaxNode};

/// The result of parsing: a tree and the syntax errors found.
#[derive(Debug, Clone)]
pub struct Parse {
    green: GreenNode,
    errors: Vec<SyntaxError>,
}

impl Parse {
    pub fn syntax(&self) -> SyntaxNode {
        SyntaxNode::new_root(self.green.clone())
    }

    pub fn errors(&self) -> &[SyntaxError] {
        &self.errors
    }
}

/// Parses a module: optional header, then members.
pub fn parse(text: &str) -> Parse {
    parse_mode(text, false, false).0
}

/// How a REPL fragment is interpreted. Assignment takes precedence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FragmentKind {
    Statements,
    Expression,
    Sub,
    Type,
}

/// A fragment's completeness, without relying on diagnostic wording.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Completeness {
    Complete,
    Incomplete,
    Invalid,
}

/// Parses one REPL submission with the same productions as module parsing.
pub fn parse_fragment(text: &str) -> (Parse, FragmentKind, Completeness) {
    let (statements, status) = parse_mode(text, true, false);
    let root = statements.syntax();
    let nodes: Vec<_> = root.children().collect();
    let kind = if nodes.len() == 1 && nodes[0].kind() == SUB_DECL {
        FragmentKind::Sub
    } else if nodes.len() == 1 && nodes[0].kind() == TYPE_DECL {
        FragmentKind::Type
    } else if nodes.len() == 1 && nodes[0].kind() == EXPR_STMT {
        FragmentKind::Expression
    } else {
        FragmentKind::Statements
    };
    if status == Completeness::Complete {
        return (statements, kind, status);
    }
    if kind != FragmentKind::Sub
        && !nodes.iter().any(|n| {
            matches!(
                n.kind(),
                DIM_STMT
                    | TYPE_DECL
                    | ASSIGN_STMT
                    | IF_STMT
                    | FOR_STMT
                    | FOR_EACH_STMT
                    | DO_STMT
                    | TRY_STMT
                    | SELECT_STMT
            )
        })
    {
        let (expression, expression_status) = parse_mode(text, true, true);
        if expression_status != Completeness::Invalid {
            return (expression, FragmentKind::Expression, expression_status);
        }
    }
    (statements, kind, status)
}

fn parse_mode(text: &str, fragment: bool, expression: bool) -> (Parse, Completeness) {
    let (tokens, lex_errors, open_string) = lexer::lex_fragment(text);
    let lexical_errors = lex_errors.len();
    let invalid_lexical = lex_errors.iter().any(|e| !e.incomplete);
    let mut starts = Vec::with_capacity(tokens.len() + 1);
    let mut offset = 0u32;
    for token in &tokens {
        starts.push(offset);
        offset += token.len;
    }
    starts.push(offset);
    let mut parser = Parser {
        text,
        tokens,
        starts,
        pos: 0,
        builder: GreenNodeBuilder::new(),
        depth: 0,
        too_deep: false,
        eof_errors: 0,
        errors: lex_errors
            .into_iter()
            .map(|e| SyntaxError {
                range: TextRange::empty(TextSize::from(e.offset)),
                message: e.message,
            })
            .collect(),
    };
    if fragment {
        parser.builder.start_node(SOURCE_FILE.into());
        if expression {
            parser.start(EXPR_STMT);
            parser.expr();
            parser.finish();
            while matches!(parser.current(), Some(NEWLINE | COLON)) {
                parser.bump();
            }
            if parser.current().is_some() {
                parser.error_and_recover("expected end of expression");
            }
        } else {
            while parser.current().is_some() {
                let before = parser.pos;
                if matches!(parser.current(), Some(NEWLINE | COLON)) {
                    parser.bump();
                } else if parser.at_sub_start() {
                    parser.sub_decl();
                } else {
                    parser.statement();
                    parser.expect_sep();
                }
                if parser.pos == before {
                    parser.error("unexpected block terminator");
                    parser.bump();
                }
            }
        }
        parser.eat_trivia();
        parser.finish();
    } else {
        parser.source_file();
    }
    let continuation = parser
        .tokens
        .iter()
        .rev()
        .find(|t| !matches!(t.kind, WHITESPACE | COMMENT | NEWLINE))
        .is_some_and(|t| t.kind == LINE_CONTINUATION);
    let status = if parser.errors.is_empty() && !continuation {
        Completeness::Complete
    } else if !invalid_lexical
        && !parser.too_deep
        && (open_string || continuation || parser.eof_errors > 0)
        && parser.errors.len() == parser.eof_errors + lexical_errors
        && (lexical_errors == 0 || open_string)
    {
        Completeness::Incomplete
    } else {
        Completeness::Invalid
    };
    let mut errors = parser.errors;
    errors.sort_by_key(|e| e.range.start());
    (
        Parse {
            green: parser.builder.finish(),
            errors,
        },
        status,
    )
}

/// Binding powers of the binary operators, lowest first, as recorded from
/// B4J (`And` above `Or`, comparisons below `&`). B4J also refuses `+`, `-`,
/// `*` or a negation next to `&` without parentheses; the parser still
/// builds those, so that tools see their tree, and `hir` reports them.
fn infix_binding_power(kind: SyntaxKind) -> Option<(u8, u8)> {
    Some(match kind {
        OR_KW => (1, 2),
        AND_KW => (3, 4),
        EQ | NEQ | LT | GT | LT_EQ | GT_EQ => (5, 6),
        AMP => (7, 8),
        PLUS | MINUS => (9, 10),
        STAR | SLASH | MOD_KW => (11, 12),
        _ => return None,
    })
}

/// Binding power of unary minus.
const PREFIX_BINDING_POWER: u8 = 13;

/// Deepest nesting of statements and expressions the parser accepts. Every
/// later stage walks the tree recursively, so an unbounded depth would
/// overflow their stacks (`docs/deviations.md`). Real code stays far below:
/// a 900-term `&` chain still parses.
const MAX_NESTING: u32 = 1000;

/// Contextual keywords accepted as names in declarations, parameters,
/// Sub names and loop variables (recordings `contextual_in`,
/// `keyword_name_each`, and run 22's `keyword_name_in_*` and
/// `keyword_name_each_*`). The parser treats `For Each` as the start of
/// a collection loop. B4J never accepts `Each` as a counted-loop variable:
/// untyped (run 22) or typed (run 23), it reports reading `Each` in the
/// body as undeclared, and after `Dim Each` it reports a syntax error at
/// `=` (run 23). FerroBASIC refuses all three with syntax errors.
/// Every other keyword is refused as a name. Of those, B4J is recorded
/// refusing `Step`, `To`, `Type` and `Until` (`keyword_name_step` and the
/// others), and `Case`, `Continue`, `Else`, `End`, `Exit`, `Next`,
/// `Private`, `Public`, `Return` and `Select` (run 24: `keyword_name_case`
/// and the others) as local variables. Seven of those B4J refuses only
/// where the program reads them, and a `Dim` alone of five builds
/// (recording run 25: `keyword_name_case_dim_only` and the others; of
/// `Private` and `Public` it does not): see [`DIM_ONLY_KEYWORDS`].
const CONTEXTUAL_KEYWORDS: &[SyntaxKind] = &[IN_KW, EACH_KW];

/// Keywords that name a local variable in a `Dim … As` of its own line:
/// B4J builds `Dim Case As Int = 4` when nothing reads `Case` (recording
/// run 25: `keyword_name_case_dim_only`, `_continue_dim_only`,
/// `_else_dim_only`, `_exit_dim_only`, `_return_dim_only`). Any read of it
/// is refused, as B4J refuses it (run 24: `keyword_name_case` and the
/// others); the checker refuses the other positions, which no recording
/// shows.
const DIM_ONLY_KEYWORDS: &[SyntaxKind] = &[CASE_KW, CONTINUE_KW, ELSE_KW, EXIT_KW, RETURN_KW];

fn is_name_token(kind: SyntaxKind) -> bool {
    kind == IDENT || CONTEXTUAL_KEYWORDS.contains(&kind)
}

struct Parser<'t> {
    text: &'t str,
    tokens: Vec<Token>,
    /// Byte offset of each token, plus the end of the text.
    starts: Vec<u32>,
    /// Index of the next token to put in the tree.
    pos: usize,
    builder: GreenNodeBuilder<'static>,
    errors: Vec<SyntaxError>,
    /// Levels of statements and expressions around the current position.
    /// With the height of each finished expression subtree (returned by the
    /// expression functions) it bounds the depth of the tree: a left-folded
    /// chain (`1 + 1 + ...`, `s.Trim.Trim...`) is built in a loop, and an
    /// operator may wrap a subtree that is already deep, so heights count.
    depth: u32,
    /// The current Sub went past `MAX_NESTING`: the rest of it is one error
    /// node, and the errors of the unwinding levels are not reported.
    too_deep: bool,
    eof_errors: usize,
}

// Token access and tree building.
impl Parser<'_> {
    /// Index of the `n`-th significant token from `pos`.
    fn nth_index(&self, n: usize) -> Option<usize> {
        (self.pos..self.tokens.len())
            .filter(|&i| !self.tokens[i].kind.is_trivia())
            .nth(n)
    }

    fn nth(&self, n: usize) -> Option<SyntaxKind> {
        self.nth_index(n).map(|i| self.tokens[i].kind)
    }

    fn current(&self) -> Option<SyntaxKind> {
        self.nth(0)
    }

    fn at(&self, kind: SyntaxKind) -> bool {
        self.current() == Some(kind)
    }

    fn current_text(&self) -> &str {
        match self.nth_index(0) {
            Some(i) => &self.text[self.starts[i] as usize..self.starts[i + 1] as usize],
            None => "",
        }
    }

    /// Whether the current token is the name `word` (any case): `Const`,
    /// `Is` and `Wait` are recognised by their place, not as keywords.
    fn at_word(&self, word: &str) -> bool {
        self.at(IDENT) && self.current_text().eq_ignore_ascii_case(word)
    }

    /// End of a statement: line break, `:` or end of input.
    fn at_sep(&self) -> bool {
        matches!(self.current(), None | Some(NEWLINE | COLON))
    }

    fn push_token(&mut self) {
        let i = self.pos;
        let text = &self.text[self.starts[i] as usize..self.starts[i + 1] as usize];
        self.builder.token(self.tokens[i].kind.into(), text);
        self.pos += 1;
    }

    fn eat_trivia(&mut self) {
        while self.pos < self.tokens.len() && self.tokens[self.pos].kind.is_trivia() {
            self.push_token();
        }
    }

    /// Adds the current significant token (and the trivia before it).
    fn bump(&mut self) {
        self.eat_trivia();
        if self.pos < self.tokens.len() {
            self.push_token();
        }
    }

    fn eat(&mut self, kind: SyntaxKind) -> bool {
        let found = self.at(kind);
        if found {
            self.bump();
        }
        found
    }

    fn expect(&mut self, kind: SyntaxKind, what: &str) -> bool {
        let found = self.eat(kind);
        if !found {
            self.error(format!("expected {what}"));
        }
        found
    }

    fn start(&mut self, kind: SyntaxKind) {
        self.eat_trivia();
        self.builder.start_node(kind.into());
    }

    fn checkpoint(&mut self) -> Checkpoint {
        self.eat_trivia();
        self.builder.checkpoint()
    }

    fn start_at(&mut self, checkpoint: Checkpoint, kind: SyntaxKind) {
        self.builder.start_node_at(checkpoint, kind.into());
    }

    fn finish(&mut self) {
        self.builder.finish_node();
    }

    /// Reports an error at the current token.
    fn error(&mut self, message: impl Into<String>) {
        if self.too_deep {
            return;
        }
        let range = match self.nth_index(0) {
            Some(i) => TextRange::new(self.starts[i].into(), self.starts[i + 1].into()),
            None => TextRange::empty((*self.starts.last().unwrap()).into()),
        };
        if self.current().is_none() {
            self.eof_errors += 1;
        }
        self.errors.push(SyntaxError {
            range,
            message: message.into(),
        });
    }

    /// Puts the rest of the statement into an `ERROR` node.
    fn recover_to_sep(&mut self) {
        // After a too-deep error the parser sits at `End Sub`: keep it.
        if self.at_sep() || self.too_deep {
            return;
        }
        self.start(ERROR);
        while !self.at_sep() {
            self.bump();
        }
        self.finish();
    }

    /// Reports an error and skips to the end of the statement.
    fn error_and_recover(&mut self, message: impl Into<String>) {
        self.error(message);
        self.recover_to_sep();
    }

    /// Expects the end of a statement (without consuming it).
    fn expect_sep(&mut self) {
        if !self.at_sep() {
            self.error_and_recover("expected end of statement");
        }
    }

    /// `End <second>`.
    fn expect_end(&mut self, second: SyntaxKind, what: &str) {
        if self.at(END_KW) && self.nth(1) == Some(second) {
            self.bump();
            self.bump();
        } else {
            self.error(format!("expected `End {what}`"));
        }
    }

    /// Enters one nesting level. Past `MAX_NESTING` it reports the error
    /// once, puts the rest of the Sub into an `ERROR` node and returns
    /// `false`: the caller then stops descending and unwinds, and every loop
    /// stops at the `End Sub` (or end of input) left in front of it.
    fn enter(&mut self) -> bool {
        if self.too_deep {
            return false;
        }
        if self.depth >= MAX_NESTING {
            self.bail_too_deep();
            return false;
        }
        self.depth += 1;
        true
    }

    /// Whether a subtree of `height` levels fits below the current levels;
    /// if not, reports it as [`enter`](Self::enter) does.
    fn fits(&mut self, height: u32) -> bool {
        if self.too_deep {
            return false;
        }
        if self.depth + height > MAX_NESTING {
            self.bail_too_deep();
            return false;
        }
        true
    }

    fn bail_too_deep(&mut self) {
        self.error(format!(
            "nested too deeply (more than {MAX_NESTING} levels of statements and \
             expressions): split it into several statements"
        ));
        self.too_deep = true;
        self.start(ERROR);
        while self.current().is_some()
            && !self.at_sub_start()
            && !(self.at(END_KW) && self.nth(1) == Some(SUB_KW))
        {
            self.bump();
        }
        self.finish();
    }

    fn leave(&mut self, levels: u32) {
        self.depth -= levels;
    }

    fn at_sub_start(&self) -> bool {
        match self.current() {
            Some(SUB_KW) => true,
            Some(PRIVATE_KW | PUBLIC_KW) => self.nth(1) == Some(SUB_KW),
            _ => false,
        }
    }
}

// Module level.
impl Parser<'_> {
    fn source_file(&mut self) {
        self.builder.start_node(SOURCE_FILE.into());
        if self.at(HEADER) {
            self.bump();
        }
        loop {
            match self.current() {
                None => break,
                Some(NEWLINE | COLON) => self.bump(),
                Some(DIRECTIVE) => self.directive_line(),
                Some(INLINE_JAVA) => self.inline_java(),
                _ if self.at_sub_start() => self.sub_decl(),
                _ => self.error_and_recover("expected `Sub` or a `#` attribute"),
            }
        }
        // Trailing trivia, e.g. a final comment without a line break.
        self.eat_trivia();
        self.finish();
    }

    fn inline_java(&mut self) {
        self.start(INLINE_JAVA_BLOCK);
        self.bump();
        self.finish();
    }

    fn directive_line(&mut self) {
        let text = self.current_text()[1..].trim_start().to_ascii_lowercase();
        let words: Vec<&str> = text.split_whitespace().collect();
        let is_region = words.first() == Some(&"region")
            || (words.first() == Some(&"end") && words.get(1) == Some(&"region"));
        let is_attribute = {
            let name_len = text
                .bytes()
                .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
                .count();
            name_len > 0 && text[name_len..].trim_start().starts_with(':')
        };
        let kind = if is_region {
            REGION
        } else if is_attribute {
            ATTRIBUTE
        } else {
            DIRECTIVE_LINE
        };
        self.start(kind);
        self.bump();
        self.finish();
    }

    fn sub_decl(&mut self) {
        self.too_deep = false;
        self.depth = 0;
        self.start(SUB_DECL);
        if !self.eat(PRIVATE_KW) {
            self.eat(PUBLIC_KW);
        }
        self.expect(SUB_KW, "`Sub`");
        self.name();
        if self.at(L_PAREN) {
            self.param_list();
        }
        if self.eat(AS_KW) {
            self.type_ref();
        }
        // A `Sub` header must end its line: `Sub A : ... : End Sub` is rejected.
        if self.at(COLON) {
            self.error("a `Sub` declaration must be followed by a line break");
        } else {
            self.expect_sep();
        }
        self.block();
        self.expect_end(SUB_KW, "Sub");
        self.too_deep = false;
        self.finish();
    }

    fn at_name(&self) -> bool {
        self.current().is_some_and(is_name_token)
    }

    fn name(&mut self) {
        if self.at_name() {
            self.start(NAME);
            self.bump();
            self.finish();
        } else {
            self.error("expected a name");
        }
    }

    fn param_list(&mut self) {
        self.start(PARAM_LIST);
        self.bump();
        if !self.at(R_PAREN) {
            loop {
                self.param();
                if !self.eat(COMMA) {
                    break;
                }
            }
        }
        self.expect(R_PAREN, "`)`");
        self.finish();
    }

    fn param(&mut self) {
        self.start(PARAM);
        self.name();
        if self.at(L_PAREN) && self.nth(1) == Some(R_PAREN) {
            self.bump();
            self.bump();
        }
        if self.eat(AS_KW) {
            self.type_ref();
        }
        self.finish();
    }

    /// `Name{.Name}`, optionally followed by `()` for an array type.
    fn type_ref(&mut self) {
        self.type_ref_with(true);
    }

    fn type_ref_with(&mut self, array_suffix: bool) {
        self.start(TYPE_REF);
        if self.expect(IDENT, "a type name") {
            while self.at(DOT) && self.nth(1) == Some(IDENT) {
                self.bump();
                self.bump();
            }
            if array_suffix && self.at(L_PAREN) && self.nth(1) == Some(R_PAREN) {
                self.bump();
                self.bump();
            }
        }
        self.finish();
    }
}

// Statements.
impl Parser<'_> {
    fn at_block_end(&self) -> bool {
        match self.current() {
            None | Some(END_KW | ELSE_KW | CASE_KW | NEXT_KW | LOOP_KW | CATCH_KW) => true,
            _ => self.at_sub_start(),
        }
    }

    fn block(&mut self) {
        self.start(BLOCK);
        loop {
            if matches!(self.current(), Some(NEWLINE | COLON)) {
                self.bump();
                continue;
            }
            if self.at_block_end() {
                break;
            }
            self.statement();
            // A nested block left open by a missing `End`/`Next`/`Loop` stops
            // at the next Sub: leave that Sub to the module level.
            if self.at_sub_start() {
                break;
            }
            self.expect_sep();
        }
        self.finish();
    }

    fn statement(&mut self) {
        if !self.enter() {
            return;
        }
        self.statement_kind();
        self.leave(1);
    }

    fn statement_kind(&mut self) {
        match self.current() {
            Some(DIM_KW) => self.dim_stmt(true),
            Some(PRIVATE_KW | PUBLIC_KW) => self.dim_stmt(false),
            Some(TYPE_KW) => self.type_decl(),
            Some(IF_KW) => self.if_stmt(),
            Some(SELECT_KW) => self.select_stmt(),
            Some(FOR_KW) if self.nth(1) == Some(EACH_KW) => self.for_each_stmt(),
            Some(FOR_KW) => self.for_stmt(),
            Some(DO_KW) => self.do_stmt(),
            Some(TRY_KW) => self.try_stmt(),
            Some(DIRECTIVE) => self.directive_line(),
            Some(INLINE_JAVA) => self.inline_java(),
            _ => self.simple_statement(),
        }
    }

    /// Statements allowed after `Then` / `Else` of a single-line `If`.
    /// A statement on the same line after `Then`/`Else`; nests like a block.
    fn simple_statement(&mut self) {
        if !self.enter() {
            return;
        }
        self.simple_statement_kind();
        self.leave(1);
    }

    fn simple_statement_kind(&mut self) {
        match self.current() {
            Some(DIM_KW | PRIVATE_KW | PUBLIC_KW) => self.dim_stmt(false),
            Some(IF_KW) => self.if_stmt(),
            Some(RETURN_KW) => {
                self.start(RETURN_STMT);
                self.bump();
                if !self.at_sep() && !self.at(ELSE_KW) {
                    self.expr();
                }
                self.finish();
            }
            Some(EXIT_KW) => self.keyword_stmt(EXIT_STMT),
            Some(CONTINUE_KW) => self.keyword_stmt(CONTINUE_STMT),
            _ if self.at_word("wait") && self.nth(1) == Some(FOR_KW) => self.wait_for_stmt(),
            _ if self.at_expr_start() => self.assign_or_call(),
            Some(DO_KW | FOR_KW | SELECT_KW | TRY_KW) => {
                self.error_and_recover("block statements cannot follow `Then` on the same line")
            }
            _ => self.error_and_recover("expected a statement"),
        }
    }

    fn keyword_stmt(&mut self, kind: SyntaxKind) {
        self.start(kind);
        self.bump();
        self.finish();
    }

    /// `Wait For` and the rest of the statement, whatever its form
    /// (`Wait For gmap_Ready`, `Wait For (rs) Complete (Success As Boolean)`).
    fn wait_for_stmt(&mut self) {
        self.start(WAIT_FOR_STMT);
        while !self.at_sep() && !self.at(ELSE_KW) {
            self.bump();
        }
        self.finish();
    }

    /// A `Dim`, `Private` or `Public` statement. `keyword_names`: whether a
    /// declarator may have a name of [`DIM_ONLY_KEYWORDS`] (a `Dim` on a
    /// line of its own).
    fn dim_stmt(&mut self, keyword_names: bool) {
        self.start(DIM_STMT);
        self.bump();
        // `Private Const Size As Int = 10`; in `Dim Const As Int`, `Const`
        // is the variable.
        if self.at_word("const") && self.nth(1).is_some_and(is_name_token) {
            self.start(CONST_MODIFIER);
            self.bump();
            self.finish();
        }
        loop {
            self.declarator(keyword_names);
            if !self.eat(COMMA) {
                break;
            }
        }
        self.finish();
    }

    /// `x [(bounds)] [As T] [= e]` or `x [(bounds)] = e [As T]`.
    fn declarator(&mut self, keyword_names: bool) {
        self.start(DECLARATOR);
        if keyword_names
            && self
                .current()
                .is_some_and(|k| DIM_ONLY_KEYWORDS.contains(&k))
            && self.nth(1) == Some(AS_KW)
        {
            self.start(NAME);
            self.bump();
            self.finish();
        } else {
            self.name();
        }
        if self.at(L_PAREN) {
            self.array_bounds();
        }
        if self.eat(AS_KW) {
            self.type_ref();
            if self.eat(EQ) {
                self.expr();
            }
        } else if self.eat(EQ) {
            self.expr();
            if self.eat(AS_KW) {
                self.type_ref();
            }
        }
        self.finish();
    }

    fn array_bounds(&mut self) {
        self.start(ARRAY_BOUNDS);
        self.bump();
        if !self.at(R_PAREN) {
            self.expr_list();
        }
        self.expect(R_PAREN, "`)`");
        self.finish();
    }

    fn type_decl(&mut self) {
        self.start(TYPE_DECL);
        self.bump();
        self.name();
        if self.expect(L_PAREN, "`(`") {
            loop {
                self.start(FIELD);
                self.name();
                if self.at(L_PAREN) {
                    self.array_bounds();
                }
                if self.eat(AS_KW) {
                    self.type_ref();
                }
                self.finish();
                if !self.eat(COMMA) {
                    break;
                }
            }
            self.expect(R_PAREN, "`)`");
        }
        self.finish();
    }

    fn if_stmt(&mut self) {
        self.start(IF_STMT);
        self.bump();
        self.expr();
        self.expect(THEN_KW, "`Then`");
        if self.at_sep() {
            self.block();
            loop {
                if self.at(ELSE_KW) && self.nth(1) == Some(IF_KW) {
                    self.start(ELSE_IF_CLAUSE);
                    self.bump();
                    self.bump();
                    self.expr();
                    self.expect(THEN_KW, "`Then`");
                    self.expect_sep();
                    self.block();
                    self.finish();
                } else if self.at(ELSE_KW) {
                    self.start(ELSE_CLAUSE);
                    self.bump();
                    self.expect_sep();
                    self.block();
                    self.finish();
                    break;
                } else {
                    break;
                }
            }
            self.expect_end(IF_KW, "If");
        } else {
            self.simple_statement();
            if self.at(ELSE_KW) {
                self.start(ELSE_CLAUSE);
                self.bump();
                self.simple_statement();
                self.finish();
            }
        }
        self.finish();
    }

    fn select_stmt(&mut self) {
        self.start(SELECT_STMT);
        self.bump();
        // `Select Case x` is a synonym of `Select x` (recorded:
        // `select_case_synonym`).
        if self.at(CASE_KW) {
            self.bump();
        }
        self.expr();
        self.expect_sep();
        loop {
            if matches!(self.current(), Some(NEWLINE | COLON)) {
                self.bump();
                continue;
            }
            if !self.at(CASE_KW) {
                break;
            }
            self.start(CASE_CLAUSE);
            self.bump();
            if !self.eat(ELSE_KW) {
                self.expr_list();
            }
            if self.at(TO_KW) {
                self.error_and_recover("`Case` ranges (`To`) are not supported");
            }
            self.expect_sep();
            self.block();
            self.finish();
        }
        self.expect_end(SELECT_KW, "Select");
        self.finish();
    }

    fn for_stmt(&mut self) {
        self.start(FOR_STMT);
        self.bump();
        self.name();
        if self.eat(AS_KW) {
            self.type_ref();
        }
        self.expect(EQ, "`=`");
        self.expr();
        self.expect(TO_KW, "`To`");
        self.expr();
        if self.eat(STEP_KW) {
            self.expr();
        }
        self.expect_sep();
        self.block();
        self.expect(NEXT_KW, "`Next`");
        self.finish();
    }

    fn for_each_stmt(&mut self) {
        self.start(FOR_EACH_STMT);
        self.bump();
        self.bump();
        self.name();
        if self.eat(AS_KW) {
            self.type_ref();
        }
        self.expect(IN_KW, "`In`");
        self.expr();
        self.expect_sep();
        self.block();
        self.expect(NEXT_KW, "`Next`");
        self.finish();
    }

    fn do_stmt(&mut self) {
        self.start(DO_STMT);
        self.bump();
        if self.eat(WHILE_KW) || self.eat(UNTIL_KW) {
            self.expr();
        } else {
            self.error("expected `While` or `Until` after `Do`: `Do ... Loop` without a condition is not supported");
        }
        self.expect_sep();
        self.block();
        if self.expect(LOOP_KW, "`Loop`") && matches!(self.current(), Some(WHILE_KW | UNTIL_KW)) {
            self.error_and_recover(
                "`Loop While` / `Loop Until` are not supported: put the condition after `Do`",
            );
        }
        self.finish();
    }

    fn try_stmt(&mut self) {
        self.start(TRY_STMT);
        self.bump();
        self.expect_sep();
        self.block();
        self.start(CATCH_CLAUSE);
        if self.expect(CATCH_KW, "`Catch`") {
            self.expect_sep();
            self.block();
        }
        self.finish();
        self.expect_end(TRY_KW, "Try");
        self.finish();
    }

    /// `target = value`, or an expression used as a statement (a call).
    fn assign_or_call(&mut self) {
        let checkpoint = self.checkpoint();
        let target = self.postfix_expr();
        // Not inside `expr_bp`: check the finished target here.
        self.fits(target);
        if self.at(EQ) {
            self.start_at(checkpoint, ASSIGN_STMT);
            self.bump();
            self.expr();
        } else {
            self.start_at(checkpoint, EXPR_STMT);
        }
        self.finish();
    }
}

// Expressions.
impl Parser<'_> {
    fn at_expr_start(&self) -> bool {
        self.current().is_some_and(|kind| {
            is_name_token(kind)
                || matches!(
                    kind,
                    ME_KW
                        | L_PAREN
                        | INT
                        | REAL
                        | STRING
                        | TRUE_KW
                        | FALSE_KW
                        | NULL_KW
                        | SMART_STRING_START
                        | MINUS
                )
        })
    }

    /// Parses an expression and returns the height of its subtree.
    fn expr(&mut self) -> u32 {
        self.expr_bp(0)
    }

    /// The height of the tallest expression.
    fn expr_list(&mut self) -> u32 {
        let mut height = 0;
        loop {
            height = height.max(self.expr());
            if !self.eat(COMMA) {
                break;
            }
        }
        height
    }

    fn expr_bp(&mut self, min_bp: u8) -> u32 {
        if !self.enter() {
            return 0;
        }
        let checkpoint = self.checkpoint();
        let mut height = if self.at(MINUS) {
            self.start(PREFIX_EXPR);
            self.bump();
            let operand = self.expr_bp(PREFIX_BINDING_POWER);
            self.finish();
            operand + 1
        } else {
            self.postfix_expr()
        };
        loop {
            // `x Is Button`: after an operand, `Is` can only be the type
            // test, which binds like a comparison.
            if self.at_word("is") {
                let (left, _) = infix_binding_power(EQ).unwrap();
                if left < min_bp || !self.fits(height + 1) {
                    break;
                }
                self.start_at(checkpoint, IS_EXPR);
                self.bump();
                self.type_ref_with(false);
                self.finish();
                height += 1;
                continue;
            }
            let Some((left, right)) = self.current().and_then(infix_binding_power) else {
                break;
            };
            // Each operator wraps the tree so far: check its height first.
            if left < min_bp || !self.fits(height + 1) {
                break;
            }
            self.start_at(checkpoint, BIN_EXPR);
            self.bump();
            let rhs = self.expr_bp(right);
            self.finish();
            height = height.max(rhs) + 1;
        }
        // A call, `Array As` or `CreateMap` puts two levels around each
        // nested expression: check the finished subtree too.
        self.fits(height);
        self.leave(1);
        height
    }

    fn postfix_expr(&mut self) -> u32 {
        let checkpoint = self.checkpoint();
        let mut height = self.primary();
        loop {
            // A member access or call wraps the tree so far.
            if (self.at(DOT) || self.at(L_PAREN)) && !self.fits(height + 1) {
                break;
            }
            if self.at(DOT) {
                height += 1;
                self.start_at(checkpoint, MEMBER_EXPR);
                self.bump();
                // Member names may be spelled like keywords: `Bit.And`, `x.As(T)`.
                if self.current().is_some_and(|k| k == IDENT || k.is_keyword()) {
                    self.start(NAME_REF);
                    self.bump();
                    self.finish();
                } else {
                    self.error("expected a member name after `.`");
                }
                self.finish();
            } else if self.at(L_PAREN) {
                self.start_at(checkpoint, CALL_EXPR);
                let args = self.arg_list();
                self.finish();
                height = height.max(args) + 1;
            } else {
                break;
            }
        }
        height
    }

    /// `(args)`; returns the height of the `ARG_LIST` subtree.
    fn arg_list(&mut self) -> u32 {
        self.start(ARG_LIST);
        self.bump();
        let height = if self.at(R_PAREN) {
            0
        } else {
            self.expr_list()
        };
        self.expect(R_PAREN, "`)`");
        self.finish();
        height + 1
    }

    /// Parses a primary expression and returns the height of its subtree.
    fn primary(&mut self) -> u32 {
        match self.current() {
            Some(INT | REAL | STRING | TRUE_KW | FALSE_KW | NULL_KW) => {
                self.start(LITERAL);
                self.bump();
                self.finish();
                1
            }
            Some(IDENT)
                if self.current_text().eq_ignore_ascii_case("Array")
                    && self.nth(1) == Some(AS_KW) =>
            {
                self.start(ARRAY_EXPR);
                self.bump();
                self.bump();
                // The element type: `()` after it is the (possibly empty) value list.
                self.type_ref_with(false);
                let values = if self.at(L_PAREN) {
                    self.arg_list()
                } else {
                    self.error("expected `(` after `Array As <type>`");
                    0
                };
                self.finish();
                values.max(1) + 1
            }
            Some(IDENT)
                if self.current_text().eq_ignore_ascii_case("CreateMap")
                    && self.nth(1) == Some(L_PAREN) =>
            {
                self.create_map()
            }
            Some(kind) if is_name_token(kind) => {
                self.start(NAME_REF);
                self.bump();
                self.finish();
                1
            }
            Some(ME_KW) => {
                self.start(ME_EXPR);
                self.bump();
                self.finish();
                1
            }
            Some(L_PAREN) => {
                self.start(PAREN_EXPR);
                self.bump();
                let inner = self.expr();
                self.expect(R_PAREN, "`)`");
                self.finish();
                inner + 1
            }
            Some(SMART_STRING_START) => self.smart_string(),
            _ => {
                self.error("expected an expression");
                if !self.at_sep() && !self.at_block_end() {
                    self.start(ERROR);
                    self.bump();
                    self.finish();
                }
                1
            }
        }
    }

    /// `CreateMap(k1: v1, k2: v2)`; here `:` is not a statement separator.
    fn create_map(&mut self) -> u32 {
        self.start(CREATE_MAP_EXPR);
        self.bump();
        self.bump();
        let mut height = 0;
        if !self.at(R_PAREN) {
            loop {
                self.start(MAP_ENTRY);
                let key = self.expr();
                self.expect(COLON, "`:` between key and value");
                let value = self.expr();
                self.finish();
                height = height.max(key.max(value) + 1);
                if !self.eat(COMMA) {
                    break;
                }
            }
        }
        self.expect(R_PAREN, "`)`");
        self.finish();
        height + 1
    }

    /// Returns the height of the `SMART_STRING` subtree.
    fn smart_string(&mut self) -> u32 {
        self.start(SMART_STRING);
        self.bump();
        let mut height = 0;
        loop {
            match self.current() {
                Some(SMART_STRING_TEXT) => self.bump(),
                Some(PLACEHOLDER_START) => {
                    self.start(PLACEHOLDER);
                    self.bump();
                    height = height.max(self.expr() + 1);
                    // After a too-deep error the parser sits at `End Sub`:
                    // searching on for `}` would swallow the next Subs.
                    if !self.too_deep && !self.eat(PLACEHOLDER_END) {
                        self.error("expected `}` to close the placeholder");
                        while !matches!(
                            self.current(),
                            None | Some(PLACEHOLDER_END | SMART_STRING_END)
                        ) {
                            self.bump();
                        }
                        self.eat(PLACEHOLDER_END);
                    }
                    self.finish();
                }
                Some(SMART_STRING_END) => {
                    self.bump();
                    break;
                }
                // Unterminated: the lexer already reported it.
                _ => break,
            }
        }
        self.finish();
        height + 1
    }
}
