//! Programs of several modules: the module table, and the names that reach
//! another module, such as `Module2.X` (`docs/spec/level1.md`, "Modules").

use super::*;

/// What another module may do with a module variable.
#[derive(Debug, Clone)]
pub(super) enum Access {
    /// Declared by `Public` or `Dim` (recording run 25:
    /// `main_globals_read_module`, `module_dim_public`).
    Public,
    /// Declared by `Private`: B4J answers "Unknown member" (recording run
    /// 25: `module_private_field`).
    Private,
    /// Not recorded: what the variable is, for the refusal.
    Open(String),
}

/// A module of the program, as the others see it.
#[derive(Debug, Clone)]
pub(super) struct ModuleEntry {
    pub(super) name: String,
    /// Its Subs, by lower-case name: whether each is public, as a Sub
    /// without `Private` is (recording run 25: `module_private_sub`).
    pub(super) subs: HashMap<String, (SubId, bool)>,
    /// Its module variables, by lower-case name.
    pub(super) globals: HashMap<String, (GlobalId, Access)>,
    /// Its `Process_Globals` and, in the main module, `AppStart`: Subs only
    /// the program's start calls.
    pub(super) started: Vec<SubId>,
    /// A class module (it has `Class_Globals`), which arrives at Level 1.
    pub(super) is_class: bool,
}

impl ModuleEntry {
    /// A module known so far only by its name and kind.
    fn named(name: &str, root: &SyntaxNode) -> ModuleEntry {
        let is_class = root
            .children()
            .filter(|n| n.kind() == SUB_DECL)
            .any(|n| child(&n, NAME).is_some_and(|n| key(&name_of(&n)) == "class_globals"));
        ModuleEntry {
            name: name.to_string(),
            subs: HashMap::new(),
            globals: HashMap::new(),
            started: Vec::new(),
            is_class,
        }
    }
}

/// Lowers a program: its main module first, then its other code modules,
/// each with its name. Every phase runs over every module before the next
/// one, so a module's Subs and variables exist before any body names them.
pub fn lower_program(sources: &[(&str, &SyntaxNode)]) -> (Module, Vec<Diagnostic>) {
    let mut shared = Module::default();
    let mut lowerers: Vec<Lowerer> = (0..sources.len())
        .map(|i| Lowerer {
            module_index: i as u32,
            ..Lowerer::default()
        })
        .collect();
    let root = |i: usize| sources[i].1;
    // The modules' names and kinds first, for the types the declarations
    // name; their members once those are declared.
    let names: Rc<Vec<ModuleEntry>> = Rc::new(
        sources
            .iter()
            .map(|(name, root)| ModuleEntry::named(name, root))
            .collect(),
    );
    each(&mut lowerers, &mut shared, |l, i| {
        l.table = Rc::clone(&names);
        l.prelude(root(i));
    });
    each(&mut lowerers, &mut shared, |l, i| {
        l.declare_record_names(root(i))
    });
    share_records(&mut lowerers, &mut shared);
    each(&mut lowerers, &mut shared, |l, _| l.declare_record_fields());
    each(&mut lowerers, &mut shared, |l, i| l.declare_subs(root(i)));
    each(&mut lowerers, &mut shared, |l, _| {
        l.declare_module_variables()
    });
    let table: Vec<ModuleEntry> = lowerers
        .iter_mut()
        .enumerate()
        .map(|(i, l)| {
            std::mem::swap(&mut l.module, &mut shared);
            let entry = l.entry(&names[i]);
            std::mem::swap(&mut l.module, &mut shared);
            entry
        })
        .collect();
    let table = Rc::new(table);
    each(&mut lowerers, &mut shared, |l, _| {
        l.table = Rc::clone(&table);
        l.refuse_names_of_modules();
    });
    each(&mut lowerers, &mut shared, |l, _| l.lower_pending_bounds());
    each(&mut lowerers, &mut shared, |l, _| l.lower_bodies());
    each(&mut lowerers, &mut shared, |l, i| l.require_subs(root(i)));
    shared.process_globals = lowerers[0].process_globals;
    shared.app_start = lowerers[0].app_start;
    shared.modules = lowerers
        .iter()
        .zip(sources)
        .map(|(l, (name, _))| ModuleInfo {
            name: name.to_string(),
            process_globals: l.process_globals,
        })
        .collect();
    let mut diags: Vec<Diagnostic> = lowerers.into_iter().flat_map(|l| l.diags).collect();
    diags.sort_by(|a, b| {
        (a.module, a.range.start(), &a.message).cmp(&(b.module, b.range.start(), &b.message))
    });
    diags.dedup();
    (shared, diags)
}

/// Runs one phase over every module, each lowering into the program's
/// shared tree.
fn each(lowerers: &mut [Lowerer], shared: &mut Module, mut phase: impl FnMut(&mut Lowerer, usize)) {
    for (i, l) in lowerers.iter_mut().enumerate() {
        std::mem::swap(&mut l.module, shared);
        phase(l, i);
        std::mem::swap(&mut l.module, shared);
    }
}

/// Every module sees every Type by its bare name (recording run 25:
/// `module_type_unqualified`). Two modules' Types of one name are not
/// recorded: the later one is refused.
fn share_records(lowerers: &mut [Lowerer], shared: &mut Module) {
    let mut all: HashMap<String, RecordId> = HashMap::new();
    for l in lowerers.iter_mut() {
        let mut own: Vec<(String, RecordId)> = l.records.drain().collect();
        own.sort_by_key(|(_, id)| id.0);
        for (k, id) in own {
            if let std::collections::hash_map::Entry::Vacant(slot) = all.entry(k) {
                slot.insert(id);
            } else {
                let record = &shared.records[id.0 as usize];
                let message = Refusal::open(
                    format!("`{}` is a Type of another module too", record.name),
                    "two modules may declare Types of one name",
                    "use another name",
                )
                .message();
                let at = record.range;
                l.error(at, message);
            }
        }
    }
    for l in lowerers.iter_mut() {
        l.records = all.clone();
    }
}

impl Lowerer {
    /// This module as the others see it, named `name`.
    fn entry(&self, named: &ModuleEntry) -> ModuleEntry {
        let name = &named.name;
        let subs = self
            .subs
            .iter()
            .map(|(k, &id)| {
                let private =
                    tokens(&self.sub_node(id)).next().map(|t| t.kind()) == Some(PRIVATE_KW);
                (k.clone(), (id, !private))
            })
            .collect();
        // How each `Dim` of `Process_Globals` declares its names: `true`
        // for `Private`.
        let mut private: HashMap<String, Vec<bool>> = HashMap::new();
        if let Some(id) = self.process_globals {
            for dim in self
                .sub_node(id)
                .descendants()
                .filter(|n| n.kind() == DIM_STMT)
            {
                let is_private = tokens(&dim).next().map(|t| t.kind()) == Some(PRIVATE_KW);
                for decl in dim.descendants().filter(|n| n.kind() == DECLARATOR) {
                    if let Some(n) = child(&decl, NAME) {
                        private
                            .entry(key(&name_of(&n)))
                            .or_default()
                            .push(is_private);
                    }
                }
            }
        }
        let globals = self
            .globals
            .iter()
            .map(|(k, &id)| {
                let var = self.module.global(id);
                let origin = self.global_origins.get(k).copied();
                let kinds = private.get(k).map(Vec::as_slice).unwrap_or(&[]);
                let access = if var.ty == Ty::Error {
                    Access::Public
                } else if var.is_const || origin == Some(Origin::Const) {
                    Access::Open(format!("`{}` is a `Const` of `{name}`", var.name))
                } else if origin != Some(Origin::Dim) || kinds.is_empty() {
                    Access::Open(format!(
                        "`{}` is declared by a loop or an assignment of `{name}`",
                        var.name
                    ))
                } else if kinds.iter().all(|&p| p) {
                    Access::Private
                } else if kinds.iter().all(|&p| !p) {
                    Access::Public
                } else {
                    Access::Open(format!(
                        "`{}` is declared both `Private` and `Public` in `{name}`",
                        var.name
                    ))
                };
                (k.clone(), (id, access))
            })
            .collect();
        let started = self
            .process_globals
            .into_iter()
            .chain(self.app_start)
            .collect();
        ModuleEntry {
            name: name.clone(),
            subs,
            globals,
            started,
            is_class: named.is_class,
        }
    }

    /// A use of the class module `name`: classes arrive at Level 1.
    pub(super) fn class_use(&mut self, at: TextRange, name: &str) {
        self.error(
            at,
            format!("`{name}` is a class module: classes arrive at Level 1"),
        );
    }

    /// The index of the module named `name`, if the program has one.
    pub(super) fn module_named(&self, name: &str) -> Option<usize> {
        self.table
            .iter()
            .position(|m| m.name.eq_ignore_ascii_case(name))
    }

    /// A module variable or a Type with a module's name: not recorded.
    fn refuse_names_of_modules(&mut self) {
        let mut found: Vec<(TextRange, String, &'static str)> = Vec::new();
        for &id in self.globals.values() {
            let var = self.module.global(id);
            if self.module_named(&var.name).is_some() {
                found.push((var.range, var.name.clone(), "a module variable"));
            }
        }
        for &id in self.records.values() {
            let record = self.module.record(id);
            if record.module == self.module_index && self.module_named(&record.name).is_some() {
                found.push((record.range, record.name.clone(), "a Type"));
            }
        }
        for (at, name, what) in found {
            let message = Refusal::open(
                format!("`{name}` is a module"),
                format!("{what} may have its name"),
                "use another name",
            )
            .message();
            self.error(at, message);
        }
    }

    /// The locals of the current Sub with a module's name. B4J refuses a
    /// `Dim` of one: "Current declaration does not match previous one"
    /// (recording run 25: `module_name_local`); a parameter is a variable
    /// that hides the module (`module_name_parameter`). The other
    /// declarations are not recorded.
    pub(super) fn refuse_locals_named_like_modules(&mut self) {
        if self.table.is_empty() {
            return;
        }
        let found: Vec<(TextRange, String, bool)> = self.locals[self.params..]
            .iter()
            .filter(|v| self.module_named(&v.name).is_some())
            .map(|v| {
                let by_dim = self
                    .local_history
                    .get(&key(&v.name))
                    .is_some_and(|h| h.first == Origin::Dim);
                (v.range, v.name.clone(), by_dim)
            })
            .collect();
        for (at, name, by_dim) in found {
            let message = if by_dim {
                format!("a variable cannot have the name of a module: `{name}` is a module")
            } else {
                Refusal::open(
                    format!("`{name}` is a module"),
                    "a local declared this way may have its name",
                    "use another name",
                )
                .message()
            };
            self.error(at, message);
        }
    }

    /// The bare name of a module, `module`. As the value `Log` logs it is
    /// `Null` (recording run 25: `module_component_log`), also beside a
    /// Sub of its name (`module_name_sub`); anything else is not recorded.
    pub(super) fn module_value(
        &mut self,
        node: &SyntaxNode,
        name: &str,
        args: Option<&[SyntaxNode]>,
        full: TextRange,
    ) -> Expr {
        let at = range(node);
        if let Some(index) = self.module_named(name)
            && self.table[index].is_class
        {
            let name = self.table[index].name.clone();
            self.class_use(at, &name);
            return error_expr(full);
        }
        if args.is_none() && self.is_logged(node) {
            return Expr {
                kind: ExprKind::Literal(Literal::Null),
                ty: Ty::Null,
                range: at,
            };
        }
        let question = if args.is_some() {
            "its name may be followed by arguments"
        } else if node.parent().is_some_and(|p| p.kind() == EXPR_STMT) {
            "its name alone may be a statement"
        } else {
            "its name may be a value here"
        };
        let message = Refusal::asked(format!("`{name}` is a module"), question).message();
        self.error(at, message);
        error_expr(full)
    }

    /// `node` is the one argument of a call of the built-in `Log`.
    fn is_logged(&self, node: &SyntaxNode) -> bool {
        let Some(list) = node.parent().filter(|p| p.kind() == ARG_LIST) else {
            return false;
        };
        let Some(call) = list.parent().filter(|p| p.kind() == CALL_EXPR) else {
            return false;
        };
        let callee = call.children().next();
        exprs(&list).len() == 1
            && callee
                .is_some_and(|c| c.kind() == NAME_REF && name_of(&c).eq_ignore_ascii_case("Log"))
            && self.lookup_var("Log").is_none()
            && !self.subs.contains_key("log")
    }

    /// `Module.Name`, or `Module.Name(args)` when `args` is given, where
    /// the receiver names the program's module `index`.
    pub(super) fn module_member(
        &mut self,
        index: usize,
        node: &SyntaxNode,
        member: &SyntaxNode,
        args: Option<&[SyntaxNode]>,
        at: TextRange,
    ) -> Expr {
        let entry = Rc::clone(&self.table);
        let entry = &entry[index];
        let module = &entry.name;
        let name = name_of(member);
        let k = key(&name);
        if entry.is_class {
            self.class_use(range(node), module);
            return error_expr(at);
        }
        if index as u32 == self.module_index {
            let message = Refusal::open(
                format!("`{module}` is this module"),
                "its own members may be named through it",
                format!("write `{name}` without `{module}.`"),
            )
            .message();
            self.error(range(node), message);
            return error_expr(at);
        }
        if let Some((id, access)) = entry.globals.get(&k) {
            let ty = self.module.global(*id).ty.clone();
            if ty == Ty::Error {
                return error_expr(at);
            }
            match access {
                Access::Public => {
                    let var = Expr {
                        kind: ExprKind::Var(VarRef::Global(*id)),
                        ty,
                        range: range(node),
                    };
                    return match args {
                        None => var,
                        Some(args) => self.index(var, args, at),
                    };
                }
                Access::Private => {
                    // B4J: "Unknown member: p" (recording run 25).
                    self.error(
                        range(member),
                        format!(
                            "`{module}` has no member `{name}` for other modules: it is Private"
                        ),
                    );
                }
                Access::Open(subject) => {
                    let message = Refusal::open(
                        subject.clone(),
                        "another module may use it",
                        format!("declare it with `Public {name} As <type>`"),
                    )
                    .message();
                    self.error(range(member), message);
                }
            }
            return error_expr(at);
        }
        if let Some(&(id, public)) = entry.subs.get(&k) {
            let sub_name = self.module.sub(id).name.clone();
            if !public {
                // B4J: "Unknown member: g" (recording run 25).
                self.error(
                    range(member),
                    format!(
                        "`{module}` has no member `{name}` for other modules: `{sub_name}` is a \
                         Private Sub"
                    ),
                );
                return error_expr(at);
            }
            if entry.started.contains(&id) {
                let message = Refusal::asked(
                    format!("`{sub_name}` is called when the program starts"),
                    "another module may call it",
                )
                .message();
                self.error(range(member), message);
                return error_expr(at);
            }
            return self.sub_call(id, args.unwrap_or(&[]), at);
        }
        self.error(range(member), format!("`{module}` has no member `{name}`"));
        error_expr(at)
    }
}
