# Language specification — Level 1 and Level 2

**November 2026; recording run 25, December 2026.** Only
[Modules](#modules) is implemented (task F of
[#146](https://github.com/FeliceMente/ferrobasic/issues/146), "several
modules"); its rules marked *(open)* are refused as not known yet. This page states what the public sources say about what
Levels 1 and 2 add to [Level 0](level0.md), and what B4J 10.70 printed for
the probes of its questions in recording run 25
([report](../research/recording-run-25.md)), so that the M2 work
([roadmap](../roadmap.md#m2-task-breakdown)) has a plan. Only the rules
still marked *(open)* are a draft. A recording always overrides the
sources.

- Level 1: several modules, code modules and classes (`Class_Globals`,
  `Initialize`, `Me`, `IsInitialized`), name-bound events, `Sender`,
  `Timer` and the message loop.
- Level 2: resumable subs (`Sleep`, `Wait For`, `ResumableSub`),
  `CallSub*`, `CallSubDelayed*` and `SubExists`.

Everything Level 0 says still holds, inside every module. The library
members Level 1 adds (`DateTime`, `Regex`, `BytesToString`,
`CharsToString`, `GetEnvironmentVariable` and friends) are researched
separately (task C of
[#146](https://github.com/FeliceMente/ferrobasic/issues/146)) and are not
specified here.

## Sources and labels

Every rule says where it comes from, with the labels of
[research/level0-semantics.md](../research/level0-semantics.md#sources):

- **source**: read in the open-source jCore runtime, Apache-2.0,
  [AnywhereSoftware/B4J](https://github.com/AnywhereSoftware/B4J) at commit
  `e26e645a611dd24c2034fbbeaf11ba26b70dee8b` (its `Common` is marked
  `@Version(10.70f)`, the version the corpus is recorded with). It settles
  what the runtime does once it is called; it does not say how the compiler
  calls it.
- **generated**: seen in Java produced by the B4X compiler, in the
  `Objects/src` folders of the example projects in
  [Booklets.zip](https://www.b4x.com/android/files/Booklets.zip). The only
  such code for this level is **B4A**'s
  (`B4R/B4RExamplesSourceCode/HC05/B4A/New/HC05LedOnOff/Objects/src/b4a/HC05LedOnOff/`,
  `main.java` and the class `bluetoothasynchstream.java`), so these rules
  are labelled **generated (B4A)**: B4J's compiler may differ, and each
  one is also a question for a probe. Used locally, never committed.
- **docs**: the *B4X Language* booklet v2.5 and the *B4X CustomViews*
  booklet v2.5, both in
  [Booklets.zip](https://www.b4x.com/android/files/Booklets.zip), cited by
  section (`Language §4.7.3`), and the jCore Javadoc that the
  [Core reference](https://www.b4x.com/b4j/help/core.html) is built from.
- **forum**: answers by Erel (Anywhere Software) on the B4X forum, linked
  per rule. Some are tutorials written for B4A; Erel's
  [B4J tutorial for B4A developers](https://www.b4x.com/android/forum/threads/b4j-tutorial-for-basic4android-developers.34659/#post-203112)
  says B4J's classes "are identical to B4A classes", so those apply to B4J
  classes, and are marked "(B4A tutorial)".
- **recorded**: B4J 10.70's output for the probe named, in recording
  run 25 (2026-12-06). A refusal names B4J's message; its probe is a
  negative test.
- *(open)*: no source settles it, or the sources disagree. It is a
  question for a probe, listed in [Questions for probes](#questions-for-probes)
  by its number (Q1, Q2, …).

As in [level0.md](level0.md), a rule marked *(open)* is implemented as
stated (usually as a refusal with a "not known yet" diagnostic), kept in
one place so a recording can change it, and tested only by pending tests.

jCore links are to files under
`https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/`,
listed at the [end of the page](#jcore-references).

## Modules

### Kinds of module

- A project has one main module and any number of other modules, each a
  `.bas` file named in the project file
  ([project-files.md](project-files.md)). A module's header says its kind:
  `Type=StaticCode` for a code module, `Type=Class` for a class (Level 0's
  reader already reads both; `Type=Class` is refused today).
- In B4J there are two kinds of module, code modules and classes, and
  "code modules are similar to B4A modules however they are more powerful
  as they can handle events. A code module can be considered as a class
  with exactly one instance" (forum:
  [B4J tutorial for B4A developers](https://www.b4x.com/android/forum/threads/b4j-tutorial-for-basic4android-developers.34659/#post-203112)).
  B4A's limitation that code modules cannot handle events "is not the case
  in B4J and B4i" (forum:
  [Erel](https://www.b4x.com/android/forum/threads/allow-wait-for-in-code-modules.116499/#post-727884)).
  The B4X Language booklet says the opposite, for every product: "it is
  impossible to handle events or use CallSub with code modules"
  (docs: Language §4.16.1). The forum answers are B4J-specific and later,
  so FerroBASIC follows them. A code module's `Me`, used with `CallSub`,
  reaches the module (recorded: `level1/me_callsub_code_module`, Q14), and
  so does its name as a `Component` (recorded:
  `level1/module_component_callsub`, Q30).
- The main module of a B4J console program is a code module: the Level 0
  program (spec: [level0.md](level0.md#program-structure)).

### Process_Globals of every module

- Every code module may have a `Sub Process_Globals`. "This sub is called
  once when the process starts (this is true for all modules, not just the
  main module)" (docs: Language §2.6.1). Every code module must have one:
  B4J refuses a module without it, "Sub process_globals is missing."
  (recorded: `level1/module_missing_process_globals`, Q3).
- Main's `Process_Globals` runs first, then each other code module's, then
  `AppStart`: `main globals`, `module2 globals`, `appstart` (recorded:
  `level1/process_globals_order`, Q1), as B4A's generated code does
  (generated (B4A): `main.initializeProcessGlobals`). A module nothing uses
  is set up all the same (recorded: `level1/process_globals_unused`). So a
  module's `Process_Globals` sees Main's variables initialised (recorded:
  `level1/module_globals_read_main`, `5`), and Main's sees another
  module's at their defaults (recorded: `level1/main_globals_read_module`,
  `0`) (Q2).
- With two other modules or more, their order is *(open)* (Q36):
  FerroBASIC runs them in the project's `Module<n>` order. The recordings
  have Main and one module only, and the recorder names a test's modules
  in name order, so no recording can tell name order from `Module<n>`
  order yet.
- Process variables are the only variables other modules can reach. `Dim`
  and `Public` declare a public one; `Private` one that only its own module
  sees (docs: Language §2.6.1; forum:
  [Variables and subs visibility](https://www.b4x.com/android/forum/threads/variables-and-subs-visibility.18628/#post-106839),
  B4A tutorial); `Dim` is public (recorded: `level1/module_dim_public`).
  Reading another module's private variable is a compile error, "Unknown
  member: p" (recorded: `level1/module_private_field`, Q5).

### Names across modules

- Another module's process variable is written with its module's name as
  a prefix: `MyModule.MyVar = "Text"`; inside `MyModule` it is `MyVar`
  (docs: Language §2.6.1). Reading one builds (recorded:
  `level1/main_globals_read_module`, `level1/module_globals_read_main`);
  assigning one is *(open)* (Q37), and so is reading one a `Const`
  declares (Q38), one only a loop or an assignment of `Process_Globals`
  declares (Q39), and one declared both `Private` and `Public` (Q48).
- A module's own name as a prefix of its own member, `Main.F` inside Main,
  is *(open)* (Q40), and so is calling another module's
  `Process_Globals`, or Main's `AppStart`, which only the program's start
  calls (Q44).
- A Sub of a code module is called from another module with the module's
  name as a prefix, `MyModule.CalcInterest(1234, 5.2)`, "instead of"
  `CalcInterest(1234, 5.2)` (docs: Language §4.6.3). The unprefixed call,
  when no Sub of the calling module has that name, is refused as an
  undeclared variable: "Undeclared variable 'f' is used before it was
  assigned any value." (recorded: `level1/module_unprefixed_call`, Q4).
- Subs of code modules and classes are public by default; `Private Sub`
  hides one from other modules (forum:
  [Variables and subs visibility](https://www.b4x.com/android/forum/threads/variables-and-subs-visibility.18628/#post-106839),
  B4A tutorial). Calling another module's private Sub directly is a
  compile error, "Unknown member: g" (recorded:
  `level1/module_private_sub`, Q5).
- Two Subs of one module cannot share a name (docs: Language §4.6.4).
  Two modules may each have a Sub `F`: each module is its own namespace
  (recorded: `level1/module_same_sub_name`, Q6).
- Names are case-insensitive (docs: Language §2.2), module names included:
  `module2.f` calls `Module2.F` (recorded: `level1/module_name_case`, Q6).
- A module's name as a value is `Null`: `Log(Module2)` prints `null`
  (recorded: `level1/module_component_log`, Q30). Anywhere else but as
  `Log`'s argument, the value is *(open)* (Q41), and so is the bare name
  as a statement or with arguments, also beside a Sub of its name (Q47).
  It is passed as the
  `Component` of `CallSub*`, `CallSubDelayed*` and `SubExists` (docs:
  Language §4.2, `CallSub(Main, "RefreshData")`), where it reaches the
  module ([below](#callsub-callsubdelayed-and-subexists)).
- Names that collide with a module (Q7): a local variable named like a
  module is refused, "Current declaration does not match previous one."
  (recorded: `level1/module_name_local`); a parameter named like one wins
  inside its Sub (recorded: `level1/module_name_parameter`, `8`); and a
  Sub named like one builds, but the bare name is still the module:
  `Log(Module2)` prints `null`, not the Sub's value (recorded:
  `level1/module_name_sub`). A module variable or a `Type` named like a
  module (Q43), a loop variable named like one (Q46), a parameter named
  like one before a `.` (Q45), and a module named like a keyword, are
  *(open)*; FerroBASIC refuses them meanwhile.
- A module's `Type`s are used from another module unprefixed: `Dim p As
  Pt` builds, and its Java class is the declaring module's,
  `b4j.example.module2$_pt` (recorded: `level1/module_type_unqualified`).
  `Module2.Pt` is refused, "Unknown type: module2" (recorded:
  `level1/module_type_qualified`) (Q8). Two modules' `Type`s of one name
  are *(open)* (Q42).
- A runtime error names the module of the statement that raised it, as
  B4J's log does, and FerroBASIC gives that statement's line in the
  module's file: `Error occurred on line: 14 (Zeta)`.

## Classes

### Structure

- A class module has `Sub Class_Globals` and `Sub Initialize` (docs:
  Language §4.16.2.1; forum:
  [Classes tutorial](https://www.b4x.com/android/forum/threads/classes-tutorial.18626/#post-106825),
  B4A tutorial: "Classes must have the following two subs"). B4J refuses a
  class without `Class_Globals`, "Sub class_globals is missing." (recorded:
  `level1/class_missing_class_globals`), but builds one without
  `Initialize`: an instance declared and never initialized reads a field's
  default (recorded: `level1/class_missing_initialize`, `declared`, `0`).
  Whether a call to the missing `Initialize` builds, and runs
  `Class_Globals`, is *(open)*: pending probe
  `level1/class_missing_initialize_call` (Q9).
- `Class_Globals` declares the instance variables. `Public`, `Private` and
  `Dim` follow the rules of `Process_Globals`: `Dim` is public, as `Public`
  is (docs: Language §2.6.1). Other modules read and write a public one as
  `instance.Name`.
- `Initialize` may take any parameters: "you can modify this sub signature
  and add arguments as needed" (docs: Language §4.16.2.1).
- Each instance has its own copy of the `Class_Globals` variables
  (docs: Language §4.16.1: classes are templates, "you can instantiate any
  number of objects").
- A class's Subs are called on an instance, `p.GetName`; inside the class,
  directly, `GetName`. A `Private Sub` of a class cannot be called from
  outside it (forum:
  [Variables and subs visibility](https://www.b4x.com/android/forum/threads/variables-and-subs-visibility.18628/#post-106839),
  B4A tutorial).
- A class may also have a `Process_Globals`, which builds but does not run:
  `appstart`, `initialize` (recorded: `level1/class_process_globals`, Q9).
- `Class_Globals` follows Level 0's rules for `Process_Globals` (Q10): a
  `Dim` with a Sub's name is refused, "Variable name cannot be the same as
  a sub name (value)." (recorded: `level1/class_globals_sub_name`); a
  statement runs, at `Initialize`, before its body (recorded:
  `level1/class_globals_statement`, `cg`, `initialize`); and so does a
  `For` over a variable declared with `Dim` (recorded:
  `level1/class_globals_for`, `6`).

### Properties

Classes support properties: one or two Subs named `get<Prop>` and
`set<Prop>`, with `get` and `set` in lower case, are a property `Prop` that
other modules read and assign like a field: `c1.Text = "abc"`,
`Log(c1.Text)`. A property may be read-only or write-only; the get Sub's
return type and the set Sub's parameter type must be the same; inside the
class the Subs are called directly; a property cannot have a global
variable's name (forum:
[Classes tutorial](https://www.b4x.com/android/forum/threads/classes-tutorial.18626/#post-106825),
"Properties", B4A tutorial). Recorded (Q11): `getText` and `setText` make a
property `Text` that reads and assigns (`level1/class_property_read_write`,
`a`); assigning one with no `set` Sub is refused, "Property: _text is
readonly." (`level1/class_property_readonly_write`); `GetText`, with a
capital `G`, is no property: `p.Text` is refused, "Unknown member: text"
(`level1/class_property_uppercase_get`); and a property named like a
`Class_Globals` variable builds, the variable winning
(`level1/class_property_field_collision`, `field`).

### Instances, `Initialize` and `IsInitialized`

- `Dim p As Person` gives `p` a new, uninitialised instance: B4A compiles
  it to `new bluetoothasynchstream()` (generated (B4A)). The instance has
  no context yet: jCore's `IsInitialized` on a class instance is
  `ba != null` (source: [`B4AClass.ImplB4AClass`](#jcore-references)).
- `p.Initialize(…)` first gives the instance its context, then runs
  `Class_Globals`, then `Initialize`'s own body: B4A compiles `Initialize`
  to `innerInitialize(_ba)` followed by the body, and `innerInitialize`
  raises `class_globals` (generated (B4A)). So the `Class_Globals`
  variables hold their declared values only once `Initialize` has been
  called. Before, they hold their type's default: a String declared `= "x"`
  reads as an empty string (recorded: `level1/class_before_initialize_field`),
  and `IsInitialized` is `False` (recorded:
  `level1/class_before_initialize_flag`) (Q12).
- `innerInitialize` creates the context only once, but runs
  `Class_Globals` at every call (generated (B4A)): calling `Initialize`
  again on the same instance resets its variables, in B4J too (recorded:
  `level1/class_initialize_twice`, `1`, Q13).
- "A class object must be initialized before you can call any other sub"
  (docs: Language §4.16.2.1), but B4J runs one called on an uninitialised
  instance (recorded: `level1/class_before_initialize_sub`, `hello`, Q12).
- Instances are references: after `p2 = p`, "both variables now point to
  the same Person object", and `p2` needs no `Initialize` (docs: Language
  §4.16.2.1).
- "Classes store a reference to the context of the module that called the
  Initialize sub" (docs: Language §4.16.1). The events of the objects a
  class initialises go to the class: in B4A, `Admin.Initialize("Admin")`
  inside a class compiles to `_admin.Initialize(ba, "Admin")`, with the
  class's own context (generated (B4A)).
- `p.IsInitialized` is `True` once `Initialize` has run (source:
  `ImplB4AClass.IsInitialized`). jCore 10.70 also has the keywords
  `Initialized(o)` and `NotInitialized(o)`, which test a class instance the
  same way and are `False`/`True` for `Null` (source:
  [`Common.NotInitialized`](#jcore-references)); they belong to the Level 1
  library work (task C).
- `Log(p)` and `p` converted to a String give `BA.TypeToString(p, true)`:
  `[name=value, name=value, …]`, one entry per instance variable, whose
  name is its Java field's without the leading `_` (so lower case, if the
  compiler lower-cases it as B4A does), with a line break after every third
  entry (source: [`BA.TypeToString`](#jcore-references), called by
  `ImplB4AClass.toString`). B4J 10.70 prints the variables in declaration
  order, private ones included, then `main`, with a line break after the
  third: `[zebra=7, apple=x, middle=true`, then `, hidden=9, main=null]`,
  and the defaults before `Initialize` (recorded: `level1/class_log_instance`,
  `level1/class_string_instance`, Q15).
- `GetType(p)` is the instance's Java class name (source:
  [`Common.GetType`](#jcore-references)): the module's name in lower case,
  in the project's package, `b4j.example.person`, before `Initialize` too
  (recorded: `level1/class_get_type`, Q15), as B4A names it (generated
  (B4A)).
- `=` on two instances compares identity: `True` for two aliases, `False`
  for two instances (recorded: `level1/class_equal_alias`,
  `level1/class_equal_distinct`); an uninitialised instance is not `Null`
  (recorded: `level1/class_equal_null`, `false`) (Q16).
- Polymorphism is duck typing: an `Object` holding any instance can be
  called with `CallSub*` by Sub name, and `SubExists` tests for a Sub
  (docs: Language §4.16.1.2). `x Is Person` tests a class (docs: the
  same); type tests are not part of any level yet
  ([level0.md](level0.md#program-structure)).

### Me

- "For classes: returns a reference to the current instance. For
  activities and services: returns a reference to an object that can be
  used with CallSub, CallSubDelayed and SubExists keywords. Cannot be used
  in code modules." (docs: jCore Javadoc of
  [`Common.Me`](#jcore-references), and Language §4.2 and §4.16.1.3.)
- In B4J the main module of a console program uses `Me` all the same:
  Erel's console tutorial calls `j.Initialize("j", Me)` in `AppStart`
  (forum: [Non-UI applications](https://www.b4x.com/android/forum/threads/non-ui-applications.34657/#post-203099)),
  and the booklet's resumable-sub example calls
  `CallSubDelayed(Me, "SecondSub_Complete")` (docs: Language §4.7.4). The
  sources disagree for code modules. In B4J, `Me` in a code module is the
  module's Java class: `Log(Me)` prints `class b4j.example.main` in Main
  and `class b4j.example.module2` in Module2 (recorded: `level1/me_in_main`,
  `level1/me_in_code_module`), and `CallSub(Me, "F")` calls the module's
  own `F` (recorded: `level1/me_callsub_code_module`) (Q14).
- Inside a class, `Me` is the instance: `Shapes.Add(Me)` adds this object
  (docs: Language §4.16.1.3). `Me` is typed `Object`: `Me.N` is refused,
  "Unknown type: Object" (recorded: `level1/class_me_field`, Q16).
  `Log(Me = Other)` is refused too, "Missing parameter." (recorded:
  `level1/class_me_identity`); whether `Me` held in an `Object` compares
  equal to the instance is *(open)* (Q16, probe
  `level1/class_me_identity_object`).

## Events

### Name-bound event Subs

- An object that raises events is initialised with an event name (a
  prefix). Its event `Ev` calls the Sub `<prefix>_<Ev>` of the module or
  instance that called `Initialize` (docs: Language §4.12, §4.16.1;
  source: [`Timer.Initialize`](#jcore-references) keeps
  `EventName.toLowerCase(Locale.US) + "_tick"`).
- The binding is by name and case-insensitive: jCore looks the Sub up in a
  table of the module's Subs keyed by their lower-cased names, and the
  event name is lower-cased too (source:
  [`BA.loadHtSubs`](#jcore-references), [`BA.raiseEvent2`](#jcore-references)).
  It is done at run time, when the event is raised; FerroBASIC may resolve
  it at compile time when it can
  ([architecture.md](../architecture.md#semantics-summary)), with the same
  result.
- When there is no such Sub, `raiseEvent2` does nothing, unless the caller
  asks for an error: then it raises `Exception: Sub <name> was not found.`
  (source). `Timer` asks for one (source: `Timer.TickTack`); `CallSub*` on
  a class instance asks for one (source: `Common.CallSub4`). B4J's compiler
  does not check first: a `Timer` with no `_Tick` Sub builds, and the
  program ends at the first tick on an uncaught `RuntimeException`
  wrapping "Sub timer1_tick was not found." (recorded:
  `level1/timer_missing_tick`, Q19).
- When the Sub's parameters do not match, `raiseEvent2` raises
  `Exception: Sub <name> signature does not match expected signature.`
  (source). The compiler does not check the signature either: the program
  ends at the first tick on that error, wrapped in an uncaught
  `RuntimeException` (recorded: `level1/timer_bad_tick_signature`, Q20).
- A class raises its own events by calling a Sub of the object that
  initialised it: it keeps the caller (passed as `Me`) and the event name,
  and calls `CallSub*(mCallback, mEventName & "_Ev", …)`, or
  `CallSubDelayed*` (docs: CustomViews §4.2.1 and §4.5;
  generated (B4A): `CallSubDelayed2(mParent, mEventName & "_NewText", …)`).
  `#Event:` and `#RaisesSynchronousEvents:` lines declare the events for
  the IDE ("important for intellisense") (docs: CustomViews §4.2.1). They
  change nothing at run time: `CallSub2` reaches the receiver with or
  without the line, and an `#Event` with no handler builds (recorded:
  `level1/event_declared_callback`, `level1/event_undeclared_callback`,
  `level1/event_declaration_no_handler`, Q21).

### Sender

- `Sender` "returns the object that raised the event. Only valid while
  inside the event sub and before calls to Sleep or Wait For" (docs: jCore
  Javadoc of [`Common.Sender`](#jcore-references); Language §4.2 without
  the last clause).
- jCore keeps it in a thread-local that `raiseEvent2` sets to the sender
  before calling the Sub and sets to `Null` when the Sub returns, without
  restoring the previous one (source: [`BA.raiseEvent2`](#jcore-references)).
  For a `Timer`, the sender is the `Timer` object itself (source:
  `Timer.TickTack`). For a Sub called by `CallSub*`, it is the calling
  module's or instance's events target (source:
  [`Common.CallSub4`](#jcore-references)).
- So, by the source, `Sender` read in an event Sub after a nested
  `CallSub` is `Null`, and in a Sub called directly from an event Sub it is
  the event's sender. B4J does that: in a `Tick`, `Sender` is the `Timer`;
  after a nested `CallSub` it is `Null`; in a Sub called directly from the
  `Tick` it is the `Timer`; in `AppStart` it is `Null` (recorded:
  `level1/sender_timer_tick`, `level1/sender_after_callsub`,
  `level1/sender_in_direct_sub`, `level1/sender_in_appstart`, Q22); and
  after a `Sleep` it is `Null` (recorded: `level1/sender_after_sleep`,
  Q23).

### Timer

- `Timer.Initialize(EventName, Interval)` with `Interval` in milliseconds
  (a `Long`); `Enabled`, `False` by default; `Interval`; one event, `Tick`
  (docs: Language §4.12; source: [`Timer`](#jcore-references)).
- Setting `Enabled = True` with an `Interval` of 0 or less raises
  `IllegalStateException: Interval must be larger than 0.` (source:
  `Timer.setEnabled`). Setting `Enabled` to the value it has does nothing
  (source).
- Each enabled timer has a daemon thread that sleeps `Interval`
  milliseconds, then posts a tick to the message loop of the module that
  initialised it, and repeats; ticks only run when the loop runs them, so a
  busy main thread delays them (source: `Timer.TickTack`; docs: Language
  §4.12: "timer events will not fire while the UI thread is busy").
  Disabling, or changing `Interval` while enabled, discards the ticks
  already posted (source: the `relevantTimer` counter).
- `IsInitialized` is `True` after `Initialize` (source:
  `Timer.IsInitialized`).
- The booklet's B4J example writes `Timer1.Initialize("Timer1_Tick", 1000)`
  for a Sub `Timer1_Tick` (docs: Language §4.12), which by the source would
  look for `timer1_tick_tick`. The source settles it: the event name is the
  prefix only.

### The message loop

- A console program "will end after this sub [`AppStart`] unless you call
  StartMessageLoop. Calling StartMessageLoop means that the main thread is
  now handling an internal message queue" (forum:
  [Non-UI applications](https://www.b4x.com/android/forum/threads/non-ui-applications.34657/#post-203099)).
- `StartMessageLoop` runs the messages of the main thread's queue in the
  order they were posted, until it takes the stop message; then it returns,
  and the statement after it runs (source:
  [`SimpleMessageLoop.runMessageLoop`](#jcore-references),
  [`StandardBA.startMessageLoop`](#jcore-references)).
  Called from another thread it raises
  `RuntimeException: StartMessageLoop called from wrong thread.` (source).
- `StopMessageLoop` posts the stop message at the end of the queue: what
  was posted before it still runs, what is posted after it does not (source:
  `StandardBA.stopMessageLoop`). Called with no loop running, the stop
  message waits in the queue for the next `StartMessageLoop`, which returns
  at once (source). Recorded: `A`, `after` when the stop is posted between
  two posts, and `after` alone when it is posted before any
  (`level1/message_loop_stop_between_posts`,
  `level1/message_loop_stop_before_posts`, Q24).
- Without `ExitApplication` or `StopMessageLoop`, a program whose loop has
  nothing left to do "will just hang" (forum:
  [Non-UI applications](https://www.b4x.com/android/forum/threads/non-ui-applications.34657/#post-203099)).
  FerroBASIC does the same: it never ends a program B4J would leave
  running. A test of such a program is impossible to record; the
  conformance tests always stop their loop.
- When `AppStart` returns, the program ends: the threads of timers and of
  `Sleep` are daemon threads (source: `Timer.startTicking`,
  [`Common.Sleep`](#jcore-references); forum: Non-UI applications). The
  exit code is 0 *(open, as at Level 0)*.
- An error that a Sub run from the loop does not catch ends the program:
  `raiseEvent2` prints it and calls `ExitApplication2(1)` (source:
  [`BA.raiseEvent2`](#jcore-references)), unless the main module has
  `Application_Error (Error As Exception, StackTrace As String) As Boolean`,
  which is called first: returning `False` ignores the error, `True` lets it
  end the program (source: `BA.handleUncaughtException`; docs: Language
  §3.4 shows the Sub in the UI template). A console program's
  `Application_Error` is called: returning `False`, the loop goes on
  (recorded: `level1/event_error_with_handler`, `handled`, `next`).
  Without it, the program ends on an uncaught `RuntimeException` wrapping
  the error, before the next posted Sub runs (recorded:
  `level1/event_error_without_handler`, no stdout) (Q25).

## Resumable subs (Level 2)

### Sleep and Wait For

- "Any sub with one or more calls to Sleep or Wait For is a resumable sub"
  (docs: Language §4.7; forum:
  [Resumable subs](https://www.b4x.com/android/forum/threads/b4x-resumable-subs-sleep-wait-for.78601/#post-498072)).
  It is "a variant of stackless coroutines" (same sources): FerroBASIC
  compiles it to a state machine with a heap frame
  ([architecture.md](../architecture.md#semantics-summary)), as B4A does
  (generated (B4A): a `ResumableSub_<name>` class whose `resume` method is a
  `switch` on `state`, with the Sub's locals and parameters as fields).
- "Whenever Sleep or Wait For are called, the current sub is paused. This
  is equivalent to calling Return": the caller continues at once (docs:
  Language §4.7.3; forum: Resumable subs). The booklet's example prints
  `S1: A`, `S2: A`, `S1: B`, `S2: B`.
- `Sleep(ms)` resumes the Sub after `ms` milliseconds, through the message
  loop: a scheduler thread waits, then posts the resumption to the loop of
  the Sub's module (source: [`Common.Sleep`](#jcore-references)).
  `Sleep(0)` is "the shortest pause" (docs: Language §4.7.1).
- "Each call to a resumable sub creates a different instance which is not
  affected by other calls" (forum: Resumable subs); its locals keep their
  values across the pause (generated (B4A): they are fields of the
  instance).
- `Wait For <prefix>_<Event> (params)` pauses until the event is raised,
  then binds its parameters and continues; "if the event is never raised
  then the sub will never be resumed" (docs: Language §4.7.2). The event
  name is lower-cased, and the parameters are taken from the event's
  arguments by position and cast to their declared types (generated (B4A):
  `Common.WaitFor("activity_permissionresult", …)`, then
  `_permission = (String) result[0]`). A mismatched argument type is not
  converted: a `String` `"5"` or a `Double` for an `Int` parameter raises a
  class-cast error (recorded: `level1/wait_for_string_argument`,
  `level1/wait_for_double_argument`, Q29). The event name is matched
  whatever its case, and the waiting Sub takes the event instead of the
  regular Sub (recorded: `level1/wait_for_event_case`, `wait: 5`).
- `Wait For (<sender>) <event>` waits only for the event raised by that
  sender, compared by identity (docs: Language §4.7.2; source:
  [`BA.checkAndRunWaitForEvent`](#jcore-references)).
- A `Wait For` of an event that another paused instance waits for, with
  the same sender filter or none, replaces it: the earlier one is never
  resumed (docs: Language §4.7.2; source: [`Common.WaitFor`](#jcore-references)).
  Waits with a sender filter are checked before those without (source).
- Mixing the two kinds for one event in one module (Q34) behaves as the
  source says (recorded: `level1/wait_for_unfiltered_first` raises the
  `NullPointerException` when `B` registers after `A`;
  `level1/wait_for_filtered_first` registers both, and `B: 1`, `A: 2`). In
  the source, a `Wait For (sender) E` registered while an unfiltered
  `Wait For E` already waits, with no matching filtered wait before it,
  compares the sender with the unfiltered entry's missing filter and raises
  `NullPointerException`; the other order, the filtered wait first,
  registers both (source: `Common.WaitFor` reads `wfe.senderFilter.get()`
  on an entry whose `senderFilter` is null; reproduced in review by
  calling this jCore commit directly). That is evidence for the probe, not
  a rule to implement before it was recorded; until task F implements the
  recording, FerroBASIC refuses a module
  that has both a filtered and an unfiltered `Wait For` of the same event,
  with a "not known yet" diagnostic, as
  [below](#what-ferrobasic-refuses-meanwhile).
- "Wait For events handlers precede the regular event handlers" (docs:
  Language §4.7.10): when a waiting Sub takes an event, the event's own Sub
  is not called (source: `raiseEvent2` returns after
  `checkAndRunWaitForEvent`). The event can come from a library object,
  `CallSub*` or `CallSubDelayed*` (source: all go through `raiseEvent2`).
- Resumable subs rely on the message loop: "there is no message queue in
  console apps, unless we call StartMessageLoop", so a `Sleep` or `Wait For`
  in `AppStart` ends `AppStart`, and the program, there; the pause belongs
  in a Sub that `AppStart` calls before `StartMessageLoop` (forum:
  [Erel, 2026](https://www.b4x.com/android/forum/threads/resumable-subs-in-console-non-ui-apps.171462/#post-1048618)).
- Resumable subs "do not create additional threads": the main thread runs
  them (docs: Language §4.7.10).
- An error raised after a resumption is not caught by the caller, which has
  returned: the loop's runnable rethrows it wrapped in a `RuntimeException`
  (source: `Common.Sleep`). A `Try` around `StartMessageLoop` catches it
  (recorded: `level1/resumable_error_after_pause`, `caught`, `after`, Q27).
  A `Try` whose block contains a `Sleep` catches an error raised after the
  pause (recorded: `level1/resumable_try_sleep`, `caught`, Q28): jCore's
  `ResumableSub` has a `catchState` field for it (source:
  [`BA.ResumableSub`](#jcore-references)).
- The order of resumptions due at nearly the same time (a `Sleep(0)`
  against a `CallSubDelayed` posted just after it, two timers) depends on
  the scheduler thread, so it is not deterministic in B4J (source: the
  scheduler posts to the loop from its own thread). Conformance tests must
  not depend on it; how FerroBASIC orders them is an owner decision
  ([roadmap](../roadmap.md#m2-owner-decisions)).

### Returning a value: ResumableSub

- A resumable sub cannot simply return a value, since its caller has
  continued (docs: Language §4.7.5; forum:
  [ResumableSub](https://www.b4x.com/android/forum/threads/b4x-resumable-subs-that-return-values-resumablesub.82670/#post-523409)).
  B4J refuses a resumable sub declared with another return type,
  "Resumable subs return type must be ResumableSub (or none)." (recorded:
  `level1/resumable_as_int`, Q26).
- Declared `As ResumableSub`, it returns a `ResumableSub` object to its
  caller at its first pause; its `Return x` completes it. A caller waits for
  it with `Wait For (rs) Complete (Result As T)`, or in one line
  `Wait For (Sum(1, 2)) Complete (Result As Int)` (docs: Language §4.7.5;
  forum: ResumableSub). The `Result` name is free; "if you don't need to
  return a value … return Null … and set the type in the calling sub to
  Object"; "you can wait for resumable subs in other modules" (same).
- The completion is delivered through the message loop: `Return` posts it,
  and it raises `Complete` with the `ResumableSub` as sender (source:
  [`Common.ReturnFromResumableSub`](#jcore-references)). So a caller that
  calls `Wait For (rs) Complete` right after the call receives it even when
  the Sub returned without pausing (recorded:
  `level1/resumable_immediate_complete`, `3`, Q26).
- `rs.Completed` is `True` once it has completed (source:
  `ResumableSubWrapper.getCompleted`): `False` when the Sub has returned,
  `True` once the loop has run the completion (recorded:
  `level1/resumable_completed_flag`). `Wait For (rs)` on a completed one
  raises `RuntimeException: Resumable sub already completed` (source:
  `Common.WaitFor`; recorded: `level1/resumable_second_wait`).

### CallSub, CallSubDelayed and SubExists

- `CallSub(Component, Sub)`, `CallSub2(Component, Sub, Arg)` and
  `CallSub3(Component, Sub, Arg1, Arg2)` call a Sub by its name, at once,
  and return its value as an `Object` (docs: jCore Javadoc and Language
  §4.2; source: [`Common.CallSub4`](#jcore-references)). The name is
  case-insensitive (source: lower-cased). "CallSub is mostly not required
  in B4J as you can directly call methods of other classes or code modules"
  (forum: [B4J tutorial for B4A developers](https://www.b4x.com/android/forum/threads/b4j-tutorial-for-basic4android-developers.34659/#post-203112)).
- `Component` is an instance, a module, or `Me` (docs: Language §4.2,
  §4.16.1.2). On a class instance, a missing Sub raises
  `Sub <name> was not found.`; on a module's context it returns `Null`
  (source: `CallSub4` asks for the error only for a class). Any other
  non-null `Component` (an `Object` that is not an instance, a `List`, a
  `String` that names no module) goes to `getComponentBA`, which casts it to
  `String` and looks up a module of that name, so it raises
  (`ClassCastException`, or a `ClassNotFoundException`, wrapped in a
  `RuntimeException`) rather than returning `Null` (source). B4J does
  that: a plain `Object` and a `List` raise the class-cast error, a
  `String` naming no module the class-not-found error (recorded:
  `level1/callsub_plain_object`, `level1/callsub_list`,
  `level1/callsub_unknown_module`, Q35); an `Object` holding an instance
  calls it (recorded: `level1/callsub_boxed_instance`). On an uninitialised
  instance it calls nothing and returns `Null` (recorded:
  `level1/callsub_missing_uninitialized`), and `Null` or `""` as
  `Component` means the calling module (source:
  [`Common.getComponentBA`](#jcore-references)). A module's name reaches
  the module: `CallSub(Module2, "F")` calls it (recorded:
  `level1/module_component_callsub`, Q30), and a missing Sub of a module
  returns `Null` (recorded: `level1/callsub_missing_module`), where one of
  an initialised instance raises "was not found" (recorded:
  `level1/callsub_missing_initialized`, Q31).
- `CallSub*` can call private Subs as well as public ones (forum:
  [Variables and subs visibility](https://www.b4x.com/android/forum/threads/variables-and-subs-visibility.18628/#post-106839),
  B4A tutorial; source: the table holds every Sub), in B4J too (recorded:
  `level1/callsub_private_instance`, Q31).
- An error raised in the called Sub: `raiseEvent2` wraps it in a
  `RuntimeException`, and when no other event is running it prints it and
  ends the program with exit code 1 (source: `raiseEvent2`'s `nestLevel`).
  `AppStart` counts as a running event: a `Try` around a `CallSub` in
  `AppStart` catches the error, and so does one in a `CallSubDelayed` Sub
  (recorded: `level1/callsub_error_appstart`,
  `level1/callsub_error_in_event`, `caught`, `after`, Q32).
- `CallSubDelayed(Component, Sub)`, `CallSubDelayed2` and
  `CallSubDelayed3` post the call to the message loop and return at once;
  "the sub will be called after the current code execution completes"
  (docs: jCore Javadoc; source:
  [`Common.CallSubDelayed4`](#jcore-references)). Posted calls run in the
  order they were posted (source: a FIFO queue). On an uninitialised
  instance it fails at once, as `getComponentBA` gives no context (source),
  with a `NullPointerException` (recorded:
  `level1/callsub_delayed_uninitialized`, Q33). On a module's name it
  posts the call to the module (recorded:
  `level1/module_component_delayed`, Q30).
- "It is safer to use CallSubDelayed than CallSub" to signal the end of a
  resumable sub: `CallSub` "will fail if the second sub is never paused"
  (docs: Language §4.7.4).
- `SubExists(Object, Sub)` "tests whether the object includes the
  specified method. Returns false if the object was not initialized or not
  an instance of a user class" (docs: jCore Javadoc and Language §4.2). It is
  case-insensitive, `False` for `Null` and for an uninitialised instance
  (source: [`Common.SubExists`](#jcore-references)). The documentation and
  the source disagree on objects that are not instances: `SubExists` passes
  every non-null object to `getComponentBA`, which casts it to `String`, so
  `SubExists(o, "F")` on a plain `Object` raises `ClassCastException`
  (source; reproduced in review by calling this jCore commit directly)
  where the Javadoc says `False`. B4J follows the source: a plain `Object`
  and a `List` raise the class-cast error, a `String` naming no module the
  class-not-found error, and an `Object` holding an instance finds its Sub
  (recorded: `level1/subexists_plain_object`, `level1/subexists_list`,
  `level1/subexists_unknown_module`, `level1/subexists_boxed_instance`,
  Q35). A module's name searches the module's Subs (recorded:
  `level1/module_component_subexists`, `true`, `false`, Q30).

## What FerroBASIC refuses meanwhile

FerroBASIC builds several code modules ([Modules](#modules)), and none of
the rest of Level 1 or 2 yet: every other construct is refused
with a diagnostic naming its level, and the recorded tests count as
pending until task F of
[#146](https://github.com/FeliceMente/ferrobasic/issues/146) implements
them ([later level](../compatibility-testing.md#recorded-tests-of-a-later-level)).
Recording run 25 settles what follows; task F implements the recordings,
and B4J's refusals stay refused. Before run 25 the plan was this, and it
still holds for what stays *(open)*: every construct whose behaviour is
*(open)* gets a precise "not known yet" diagnostic until a recording
settles it, and a ❌ or 🟡 row in
[language-support.md](../language-support.md). In particular, until
their probes were recorded: a module's name used as a value, `Me` in a code
module other than the main one, `Sender` outside an event Sub, a `Try`
around a `Sleep` or `Wait For`, a resumable sub with a return type other
than `ResumableSub`, an event Sub whose signature does not match the
event, a filtered and an unfiltered `Wait For` of the same event in one
module (Q34), and a `SubExists`, `CallSub*` or `CallSubDelayed*` whose
`Component` is statically a module's name, a `String` (other than the
literal `""`), a `List` or any other type that is neither a class nor
`Object` (Q30, Q35). An `Object` `Component` cannot be judged before run
time, so the check is made when the call runs. The values the source
settles behave as the rules above say, whatever the variable's type: an
instance (`getComponentBA` tests `B4AClass` first), so the duck-typing use
(`CallSub2(Shapes.Get(i), "Draw", …)`) and a class's
`CallSub(mCallback, …)` work; `Null`, for which `SubExists` is `False`;
and `Null` or `""` for `CallSub*` and `CallSubDelayed*`, meaning the
calling module (source: `Common.SubExists` tests `Null` before
`getComponentBA`, which returns the caller for `Null` and `""`). Holding
anything else, the call stops the program with FerroBASIC's own "not
known yet" runtime error, never an imitation of jCore's, until Q35 is
recorded.

Reproducing what the source does is not a way to accept an open construct:
a runtime error that matches jCore still means the program was accepted,
and that needs a recording (`AGENTS.md`, "Before closing a task").

## Questions for probes

Each question is meant to be answered by one small program's printed
output (task D of [#146](https://github.com/FeliceMente/ferrobasic/issues/146)
turned them into probes). Recording run 25 answers all but Q16's
`Me = Other` and Q9's call to a missing `Initialize`, which new probes ask
again; each question ends with B4J 10.70's answers. Q36 to Q48 came after
it, with the module table ([below](#modules-after-run-25)). "Module2" is a
code module, "Person" a class, unless the question says otherwise. Programs that use the message
loop end it with `StopMessageLoop` or `ExitApplication`, so every probe
terminates.

### Modules

1. **Order of `Process_Globals`.** Main and Module2 each `Log` a label in
   `Process_Globals`, and `AppStart` logs one: in what order do the three
   lines print? Does Module2's run at all when nothing uses Module2?
   Probes `level1/process_globals_order`, `level1/process_globals_unused`.
   Run 25: `process_globals_order`: Main's `Process_Globals` runs first,
   then Module2's, then `AppStart`: `main globals`, `module2 globals`,
   `appstart`, `module2 hello`; `process_globals_unused`: a code module
   starts before `AppStart` even when nothing uses it: `module2 globals`,
   `appstart`.
2. **Cross-module initialisation.** Module2's `Process_Globals` logs
   `Main.X`, declared `Public X As Int = 5` in Main: does it print `5` or
   `0`? And the other way round?
   Probes `level1/module_globals_read_main`, `level1/main_globals_read_module`.
   Run 25: `module_globals_read_main`: Module2's `Process_Globals` sees
   Main's initializer, before `AppStart`: `5`, `appstart`, `module2 used`;
   `main_globals_read_module`: Main's `Process_Globals`, which runs first,
   sees Module2's variable at its default: `0`.
3. **Missing `Process_Globals`.** Does B4J build a code module with no
   `Process_Globals`, and a call to its Sub print as usual?
   Probe `level1/module_missing_process_globals`.
   Run 25: `module_missing_process_globals`: refused, "Sub process_globals
   is missing." (a negative test).
4. **Unprefixed call.** Main calls `F` where only Module2 has a Sub `F`:
   does B4J build it (and print `F`'s output) or refuse it, with which
   message?
   Probe `level1/module_unprefixed_call`.
   Run 25: `module_unprefixed_call`: refused, "Undeclared variable 'f' is
   used before it was assigned any value." (a negative test).
5. **Private members.** Main reads `Module2.P`, declared `Private`, and
   calls `Module2.G`, a `Private Sub`: refused, with which messages? Does
   `Dim` in `Process_Globals` make a variable public (`Module2.D` read from
   Main prints its value)?
   Probes `level1/module_private_field`, `level1/module_private_sub`,
   `level1/module_dim_public`.
   Run 25: `module_private_field`: refused, "Unknown member: p" (a negative
   test); `module_private_sub`: refused, "Unknown member: g" (a negative
   test); `module_dim_public`: a `Dim` of `Process_Globals` declares a
   public variable: `8`.
6. **Same names in two modules.** Main and Module2 each have a Sub `F`
   printing its module: does `F` in Main call Main's and `Module2.F`
   Module2's? Does `module2.f` (other case) call it too?
   Probes `level1/module_same_sub_name`, `level1/module_name_case`.
   Run 25: `module_same_sub_name`: each module has its own `F`: `main f`,
   `module2 f`; `module_name_case`: `module2.f` reaches `Module2.F`:
   `module2 f`.
7. **Names that collide with a module.** A local `Dim Module2 As Int`, a
   parameter named `Module2`, and a Sub named `Module2` in Main: does each
   build, and what does `Log(Module2)` print?
   Probes `level1/module_name_local`, `level1/module_name_parameter`,
   `level1/module_name_sub`.
   Run 25: `module_name_local`: refused, "Current declaration does not match
   previous one." (a negative test); `module_name_parameter`: the parameter
   wins: `8`; `module_name_sub`: the module wins over the Sub, and a
   module's name as a value is Null: `null` (as
   `level1/module_component_log`).
8. **Types across modules.** Module2 declares `Type Pt (X As Int)`: does
   Main's `Dim p As Pt` build, and `Dim p As Module2.Pt`? What does
   `Log(p)` print (its class name in the output)?
   Probes `level1/module_type_unqualified`, `level1/module_type_qualified`.
   Run 25: `module_type_unqualified`: the bare name builds:
   `[IsInitialized=true, X=7]`, `b4j.example.module2$_pt`;
   `module_type_qualified`: refused, "Unknown type: module2" (a negative
   test).

### Classes

9. **Class structure.** A class with no `Initialize`, one with no
   `Class_Globals`, and one with a `Process_Globals`: which does B4J build,
   and what does each print when used?
   Probes `level1/class_missing_initialize`,
   `level1/class_missing_class_globals`, `level1/class_process_globals`.
   Run 25: `class_missing_initialize`: builds, and the field of an instance
   never initialized reads its default: `declared`, `0` (whether a call to
   the missing `Initialize` builds is pending:
   `level1/class_missing_initialize_call`); `class_missing_class_globals`: refused, "Sub
   class_globals is missing." (a negative test); `class_process_globals`:
   builds, and the class's `Process_Globals` does not run: `appstart`,
   `initialize`.
10. **`Class_Globals` rules.** In `Class_Globals`: a `Dim` with a Sub's name;
    a statement such as `Log("cg")`; a `For` over a variable declared with
    `Dim`: which build, and when does the `Log` print relative to the
    `Initialize` body?
    Probes `level1/class_globals_sub_name`, `level1/class_globals_statement`,
    `level1/class_globals_for`.
    Run 25: `class_globals_sub_name`: refused, "Variable name cannot be the
    same as a sub name (value)." (a negative test);
    `class_globals_statement`: the statement runs, before `Initialize`'s
    body: `cg`, `initialize`; `class_globals_for`: the loop runs before
    `Initialize`'s body: `6`.
11. **Properties.** With `getText`/`setText`, does `c.Text = "a"` then
    `Log(c.Text)` print `a`? With only `getText`, is `c.Text = "a"`
    refused? With `GetText` (capital `G`), is `c.Text` refused? Is a
    property named like a `Class_Globals` variable refused?
    Probes `level1/class_property_read_write`,
    `level1/class_property_readonly_write`,
    `level1/class_property_uppercase_get`,
    `level1/class_property_field_collision`.
    Run 25: `class_property_read_write`: the assignment calls `setText` and
    the read `getText`: `a`; `class_property_readonly_write`: refused,
    "Property: _text is readonly." (a negative test);
    `class_property_uppercase_get`: refused, "Unknown member: text": only
    the lower-case `get`/`set` prefixes make a property (a negative test);
    `class_property_field_collision`: the field wins over the getter:
    `field`.
12. **Before `Initialize`.** On `Dim p As Person`, without `Initialize`:
    what do `p.IsInitialized`, `Log(p.Name)` (a public `Class_Globals`
    variable declared `= "x"`) and a call `p.Hello` (which logs) print, or
    which error kind is raised?
    Probes `level1/class_before_initialize_flag`,
    `level1/class_before_initialize_field`,
    `level1/class_before_initialize_sub`.
    Run 25: `class_before_initialize_flag`: `false`;
    `class_before_initialize_field`: a String field reads empty, not its
    declared value: a blank line; `class_before_initialize_sub`: the Sub
    runs: `hello`.
13. **`Initialize` twice.** `Class_Globals` has `Public N As Int = 1`; the
    program sets `p.N = 5`, calls `p.Initialize` again, and logs `p.N`: `1`
    (Class_Globals ran again) or `5`?
    Probe `level1/class_initialize_twice`.
    Run 25: `class_initialize_twice`: `Class_Globals` runs again: `1`.
14. **`Me` in code modules.** Does B4J build `Log(Me)` in Main's `AppStart`
    and in a Sub of Module2, and what do they print? Does
    `CallSub(Me, "F")` in Module2 call Module2's `F`?
    Probes `level1/me_in_main`, `level1/me_in_code_module`,
    `level1/me_callsub_code_module`.
    Run 25: `me_in_main`: `Me` is the module's Java class: `class
    b4j.example.main`; `me_in_code_module`: `Me` is the module's Java class:
    `class b4j.example.module2`; `me_callsub_code_module`: the call
    dispatches to Module2: `module2 f`.
15. **Printing an instance.** A class with three public and one private
    `Class_Globals` variables: what do `Log(p)`, `Log("" & p)` and
    `Log(GetType(p))` print, before and after `Initialize` (field names,
    case, order, line breaks)?
    Probes `level1/class_log_instance`, `level1/class_string_instance`,
    `level1/class_get_type`.
    Run 25: `class_log_instance`: before `Initialize`, `[zebra=0, apple=,
    middle=false`, a line break, `, hidden=0, main=null]`; after it the same
    with `7`, `x`, `true` and `9`. Fields print lower-cased, in declaration
    order, private ones included, followed by `main`;
    `class_string_instance`: the same text as `Log`
    (`level1/class_log_instance`), before and after `Initialize`;
    `class_get_type`: `b4j.example.person`, before and after `Initialize`.
16. **Identity and `Me`.** `p2 = p`, then `Log(p2 = p)`, `Log(p = q)` for
    another instance, `Log(p = Null)` on an uninitialised `p`; inside the
    class, `Log(Me = Other)` where `Other` is the instance passed in, and
    `Me.N` reading a `Class_Globals` variable: which build, what do they
    print?
    Probes `level1/class_equal_alias`, `level1/class_equal_distinct`,
    `level1/class_equal_null`, `level1/class_me_identity`,
    `level1/class_me_field`.
    Run 25: `class_equal_alias`: `true`; `class_equal_distinct`: `false`:
    `=` compares identity; `class_equal_null`: an uninitialised instance is
    not Null: `false`; `class_me_identity`: refused, "Missing parameter."
    (still open; probe `level1/class_me_identity_object` for the next run);
    `class_me_field`: refused, "Unknown type: Object": `Me` is an Object (a
    negative test).
17. **Instances in other modules.** Module2's `Process_Globals` declares
    `Public P As Person`; Main initialises `Module2.P` and calls
    `Module2.P.Hello`: does it build and print? Does `Log(Module2.P.N)` read
    the instance's variable?
    Probes `level1/module_instance_call`, `level1/module_instance_field`.
    Run 25: `module_instance_call`: both qualified calls build: `hello`;
    `module_instance_field`: `Module2.P` reaches the field: `7`.
18. **A class's events.** A class creates a `Timer` in `Initialize` with
    its own `Timer1_Tick` Sub, and Main also has a `Timer1_Tick`: which Sub
    runs (each logs its module)?
    Probe `level1/class_timer_target`.
    Run 25: `class_timer_target`: the event goes to the instance: `person
    tick`.

### Events

19. **Timer without a Tick Sub.** A program enables a `Timer` with no
    matching Sub, waits for two intervals in the message loop (a second
    timer stops it), then logs `end`: does B4J refuse it, print `end`, or
    end with an error (which kind, which exit code)?
    Probe `level1/timer_missing_tick`.
    Run 25: `timer_missing_tick`: builds, and ends at the first tick on an
    uncaught `java.lang.RuntimeException` ("Sub timer1_tick was not
    found."), with no stdout.
20. **Event Sub signature.** `Sub Timer1_Tick (X As Int)`: refused, or an
    error at the first tick (which kind)?
    Probe `level1/timer_bad_tick_signature`.
    Run 25: `timer_bad_tick_signature`: builds, and ends at the first tick
    on an uncaught `java.lang.RuntimeException` ("Sub timer1_tick signature
    does not match expected signature."), with no stdout.
21. **`#Event` lines.** A class with `#Event: Done (V As Int)` that raises
    `Done` with `CallSub2`: does the output differ from the same class
    without the line? Is `#Event` with no matching Sub refused?
    Probes `level1/event_declared_callback`,
    `level1/event_undeclared_callback`, `level1/event_declaration_no_handler`.
    Run 25: `event_declared_callback`: CallSub2 reaches the receiver: `done:
    7`, `after`; `event_undeclared_callback`: CallSub2 reaches the receiver
    without `#Event` too: `done: 7`, `after`;
    `event_declaration_no_handler`: builds: `initialized`.
22. **Sender.** In a `Timer1_Tick`, `Log(Sender = Timer1)`; then after a
    `CallSub(Me, "G")`, `Log(Sender = Null)`; in a Sub called directly from
    the tick, `Log(Sender = Timer1)`; and in `AppStart`, `Log(Sender = Null)`:
    what does each print, and which does B4J refuse?
    Probes `level1/sender_timer_tick`, `level1/sender_after_callsub`,
    `level1/sender_in_direct_sub`, `level1/sender_in_appstart`.
    Run 25: `sender_timer_tick`: `Sender` is Timer1: `true`;
    `sender_after_callsub`: `nested`, then `true`: `Sender` is Null after
    the nested CallSub; `sender_in_direct_sub`: a Sub called directly from
    the Tick sees Timer1: `true`; `sender_in_appstart`: `Sender` is Null:
    `true`.
23. **Sender after Sleep.** In a tick Sub, `Sleep(0)`, then
    `Log(Sender = Null)`: refused, `true`, or `false`?
    Probe `level1/sender_after_sleep`.
    Run 25: `sender_after_sleep`: `Sender` is Null after `Sleep`: `true`.
24. **Message loop order.** `CallSubDelayed(Me, "A")`, then
    `StopMessageLoop`, then `CallSubDelayed(Me, "B")`, then
    `StartMessageLoop` and `Log("after")`: is the output `A`, `after` (B
    never runs)? And with `StopMessageLoop` called before any message is
    posted, does `StartMessageLoop` return at once?
    Probes `level1/message_loop_stop_between_posts`,
    `level1/message_loop_stop_before_posts`.
    Run 25: `message_loop_stop_between_posts`: the stop is queued between
    the posts: `A`, `after`; `message_loop_stop_before_posts`: the stop is
    queued first: `after`.
25. **Errors in events.** A `CallSubDelayed` Sub raises an error not
    caught; Main has `Application_Error` that logs `handled` and returns
    `False`: does the program print `handled` and continue (a later
    `CallSubDelayed` logs `next`)? Without `Application_Error`, which exit
    code and which stdout?
    Probes `level1/event_error_with_handler`,
    `level1/event_error_without_handler`.
    Run 25: `event_error_with_handler`: the handler runs and the loop goes
    on: `handled`, `next`; `event_error_without_handler`: the program ends
    on an uncaught `java.lang.RuntimeException` wrapping the
    `ArithmeticException`, with no stdout (`next` never prints).

### Resumable subs

26. **Return types.** A resumable sub declared `As Int`: refused, with
    which message? One declared `As ResumableSub` that returns `3` without
    pausing (its `Sleep` is behind an `If False`): does
    `Wait For (F) Complete (R As Int)` print `3`? What do `rs.Completed`
    and a second `Wait For (rs)` on it print or raise?
    Probes `level1/resumable_as_int`, `level1/resumable_immediate_complete`,
    `level1/resumable_completed_flag`, `level1/resumable_second_wait`.
    Run 25: `resumable_as_int`: refused, "Resumable subs return type must be
    ResumableSub (or none)." (a negative test);
    `resumable_immediate_complete`: the waiter receives the queued
    completion: `3`; `resumable_completed_flag`: `Completed` changes when
    the loop processes the return: `false`, `true`; `resumable_second_wait`:
    `first: 3`, then `true`, `finished`: the second wait raises the
    already-completed error.
27. **Errors after a pause.** A Sub called before `StartMessageLoop` does
    `Sleep(0)`, then raises an error; `AppStart` has a `Try` around
    `StartMessageLoop` that logs `caught`: is `caught` printed, or does the
    program end with an error (which exit code)?
    Probe `level1/resumable_error_after_pause`.
    Run 25: `resumable_error_after_pause`: AppStart catches the resumed
    error: `caught`, `after`.
28. **Try around Sleep.** `Try`, `Sleep(0)`, an error, `Catch`,
    `Log("caught")`, `End Try`: refused, or does it print `caught`?
    Probe `level1/resumable_try_sleep`.
    Run 25: `resumable_try_sleep`: the `Try` survives the pause: `caught`.
29. **Wait For parameters.** `Wait For E (V As Int)` resumed by
    `CallSub2(Me, "E", "5")` and by `CallSub2(Me, "E", 5.5)`: what is `V`,
    or which error kind? Does `CallSub2(Me, "e", 5)` (another case) resume
    it, and is the Sub `E` (if there is one) not called?
    Probes `level1/wait_for_string_argument`,
    `level1/wait_for_double_argument`, `level1/wait_for_event_case`.
    Run 25: `wait_for_string_argument`: no conversion: `caught` with the
    class-cast predicate `true` (the others `false`), then `after`;
    `wait_for_double_argument`: no conversion: `caught` with the class-cast
    predicate `true` (the others `false`), then `after`;
    `wait_for_event_case`: the differently cased call resumes the wait,
    which takes precedence over the regular Sub: `wait: 5`, `after`.

### CallSub and SubExists

30. **Module names as components.** `CallSub(Module2, "F")`,
    `SubExists(Module2, "F")`, `SubExists(Module2, "Missing")`,
    `CallSubDelayed(Module2, "F")` and `Log(Module2)` from Main: which
    build, and what do they print?
    Probes `level1/module_component_callsub`,
    `level1/module_component_subexists`, `level1/module_component_delayed`,
    `level1/module_component_log`.
    Run 25: `module_component_callsub`: dispatch succeeds: `module2 f`, `7`;
    `module_component_subexists`: the module's Subs are searched: `true`,
    `false`; `module_component_delayed`: the queued call dispatches:
    `module2 f`, `finish`; `module_component_log`: `null`.
31. **Missing and private Subs.** `CallSub(p, "Missing")` on an initialised
    instance inside `Try` (logs `caught` and whether the message contains
    `was not found`); `CallSub(p, "Missing")` on an uninitialised one (logs
    the result `= Null`); `CallSub(p, "PrivateSub")`; and
    `CallSub(Module2, "Missing")`: what does each print?
    Probes `level1/callsub_missing_initialized`,
    `level1/callsub_missing_uninitialized`, `level1/callsub_private_instance`,
    `level1/callsub_missing_module`.
    Run 25: `callsub_missing_initialized`: raises the missing-Sub error:
    `caught`, `true`; `callsub_missing_uninitialized`: returns Null: `true`;
    `callsub_private_instance`: reaches the private Sub: `private`, `false`;
    `callsub_missing_module`: returns Null: `true`.
32. **Errors in a called Sub.** `Try`, `CallSub(Me, "Boom")` where `Boom`
    divides by zero with `Mod`, `Catch`, `Log("caught")`, then
    `Log("after")`, in `AppStart`: are both lines printed, or does the
    program end with exit code 1? The same from a `CallSubDelayed` Sub,
    inside the loop.
    Probes `level1/callsub_error_appstart`, `level1/callsub_error_in_event`.
    Run 25: `callsub_error_appstart`: AppStart catches it: `caught`,
    `after`; `callsub_error_in_event`: the delayed Sub catches it: `caught`,
    `after`.
33. **CallSubDelayed on an uninitialised instance.** `Try`,
    `CallSubDelayed(p, "Hello")` with `p` not initialised, `Catch`,
    `Log(LastException.Message.Contains("NullPointerException"))`: what is
    printed?
    Probe `level1/callsub_delayed_uninitialized`.
    Run 25: `callsub_delayed_uninitialized`: a null-pointer error: `caught`,
    `true`.

### Found in review

34. **Mixed sender filters.** `x` is an instance of a class whose Sub
    `Fire` calls `CallSub2(Caller, "E", 1)` on the module that passed itself
    as `Caller`. In Main, before `StartMessageLoop`: Sub `A` runs
    `Wait For E (V As Int)` and logs `A`; Sub `B` runs
    `Wait For (x) E (V As Int)` and logs `B`; `AppStart` calls `A`, then
    `B` inside `Try`/`Catch` logging
    `LastException.Message.Contains("NullPointerException")`, then
    `CallSubDelayed(x, "Fire")` and `CallSubDelayed2(Me, "E", 2)`. A
    final posted Sub stops the running loop. A second probe calls `B`
    before `A`. Which call raises, and which waits resume, in what order?
    Probes `level1/wait_for_unfiltered_first`,
    `level1/wait_for_filtered_first`.
    Run 25: `wait_for_unfiltered_first`: `A registered`, then `B caught`
    with the null-pointer predicate `true`, then `A: 1`, `finished`: B's
    filtered `Wait For (x)`, registered after A's unfiltered one, raises a
    NullPointerException, and A gets the class's event;
    `wait_for_filtered_first`: `B registered`, `A registered`, `B: 1`, `A:
    2`, `finished`: each wait gets its own event.
35. **CallSub and SubExists on objects that are not instances.**
    `Dim o As Object`, then, each inside `Try`/`Catch`:
    `Log(SubExists(o, "F"))`, `CallSub(o, "F")`, the same on a `List` and on
    the `String` `"nomodule"`, logging `true`/`false` from the `Catch` for
    `ClassCastException` and for `ClassNotFoundException`: does each print
    `false`, return `Null`, or raise, and which? And with `o` holding an
    initialised instance whose class has `F`, do `SubExists(o, "F")` and
    `CallSub(o, "F")` print `true` and call it?
    Probes `level1/subexists_plain_object`, `level1/callsub_plain_object`,
    `level1/subexists_list`, `level1/callsub_list`,
    `level1/subexists_unknown_module`, `level1/callsub_unknown_module`,
    `level1/subexists_boxed_instance`, `level1/callsub_boxed_instance`.
    Run 25: `subexists_plain_object`: raises a class-cast error: `caught`,
    `true`, `false`; `callsub_plain_object`: raises a class-cast error:
    `caught`, `true`, `false`; `subexists_list`: raises a class-cast error:
    `caught`, `true`, `false`; `callsub_list`: raises a class-cast error:
    `caught`, `true`, `false`; `subexists_unknown_module`: raises a
    class-not-found error: `caught`, `false`, `true`;
    `callsub_unknown_module`: raises a class-not-found error: `caught`,
    `false`, `true`; `subexists_boxed_instance`: finds Person's `F`: `true`;
    `callsub_boxed_instance`: dispatches to the instance: `instance f`,
    `false`.

### Modules, after run 25

What FerroBASIC refuses as not known yet across modules since task F
builds them. Each probe has Main and a code module Module2, and is
refused by FerroBASIC until its recording; Q36 has no probe yet.

36. **Three modules or more.** In what order do the `Process_Globals` of
    two code modules run: by name, or in the project's `Module<n>` order?
    A probe needs modules whose `Module<n>` order is not their name order,
    which the recorder does not write yet.
37. **Assign another module's variable.** Main runs `Module2.X = 9`, then
    `Module2.Show` logs `X`: `9`, or a build refusal?
    Probe `level1/module_public_write`.
38. **Another module's `Const`.** `Log(Module2.C)`, with
    `Public Const C As Int = 3` in Module2: `3`, or a build refusal?
    Probe `level1/module_const_read`.
39. **A variable only a loop declares.** Module2's `Process_Globals` runs
    `For I = 1 To 2`: does `Log(Module2.I)` print `3`?
    Probe `level1/module_loop_global_read`.
40. **A module's own name as a prefix.** Main calls `Main.F`: does it call
    Main's `F`? Probe `level1/module_own_prefix`.
41. **A module's name as an `Object`.** `Dim o As Object = Module2`, then
    `Log(o = Null)`: `true`, `false`, or a build refusal?
    Probe `level1/module_value_object`.
42. **Two modules declare a Type of one name.** Main and Module2 each
    declare `Pt`: what does Main's `GetType` of a `Pt` print, Main's class
    or Module2's? Probe `level1/module_type_twice`.
43. **A module variable or a Type named like a module.** Main's
    `Process_Globals` declares `Dim Module2 As Int = 4`, then `AppStart`
    logs `Module2`: `4` or `null`? And a `Type Module2`, used by
    `Dim p As Module2`?
    Probes `level1/module_name_global`, `level1/module_name_type`.
44. **Calls only the start makes.** Main calls `Module2.Process_Globals`,
    and Module2 calls `Main.AppStart`: do they build and run again?
    Probes `level1/module_process_globals_call`,
    `level1/module_appstart_call`.
45. **A parameter named like a module, before a dot.** A Sub's `String`
    parameter `Module2` and Module2's `Public Length As Int = 5`: does
    `Module2.Length` give the parameter's length or Module2's variable?
    Probe `level1/module_name_parameter_member`.
46. **A loop variable named like a module.** `For Module2 = 1 To 2`, logging
    it: does it build, as a `Dim` of the name does not?
    Probe `level1/module_name_loop`.
47. **A module's name as a statement or with arguments.** Beside a Sub
    named `Module2`: does `Module2` alone call the Sub, and
    `Module2(3)`? Probes `level1/module_name_statement`,
    `level1/module_name_arguments`.
48. **A variable declared `Private`, then `Public`.** Can Main read
    `Module2.V`? Probe `level1/module_mixed_visibility`.

## jCore references

All at commit `e26e645a611dd24c2034fbbeaf11ba26b70dee8b`, under
`jCore/src/anywheresoftware/b4a/`:

| Name | Link |
| --- | --- |
| `B4AClass.ImplB4AClass` (`IsInitialized`, `toString`) | [B4AClass.java#L28-L44](https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/B4AClass.java#L28-L44) |
| `BA.subExists`, `BA.raiseEvent2` | [BA.java#L99-L153](https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/BA.java#L99-L153) |
| `BA.checkAndRunWaitForEvent` | [BA.java#L154-L169](https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/BA.java#L154-L169) |
| `BA.handleUncaughtException` (`Application_Error`) | [BA.java#L171-L198](https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/BA.java#L171-L198) |
| `BA.loadHtSubs` | [BA.java#L336-L344](https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/BA.java#L336-L344) |
| `BA.getSender` | [BA.java#L394-L396](https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/BA.java#L394-L396) |
| `BA.TypeToString` | [BA.java#L464-L503](https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/BA.java#L464-L503) |
| `BA.ResumableSub`, `BA.WaitForEvent` | [BA.java#L604-L635](https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/BA.java#L604-L635) |
| `StandardBA` (start, post, stop) | [StandardBA.java#L30-L54](https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/StandardBA.java#L30-L54) |
| `SimpleMessageLoop` | [keywords/SimpleMessageLoop.java#L25-L49](https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/keywords/SimpleMessageLoop.java#L25-L49) |
| `Common.StartMessageLoop`, `StopMessageLoop`, `Sender` | [keywords/Common.java#L178-L207](https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/keywords/Common.java#L178-L207) |
| `Common.GetType` | [keywords/Common.java#L400-L405](https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/keywords/Common.java#L400-L405) |
| `Common.CallSub*`, `CallSub4` | [keywords/Common.java#L457-L528](https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/keywords/Common.java#L457-L528) |
| `Common.CallSubDelayed*`, `getComponentBA` | [keywords/Common.java#L529-L588](https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/keywords/Common.java#L529-L588) |
| `Common.SubExists` | [keywords/Common.java#L590-L601](https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/keywords/Common.java#L590-L601) |
| `Common.Initialized`, `NotInitialized` | [keywords/Common.java#L606-L655](https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/keywords/Common.java#L606-L655) |
| `Common.Me` | [keywords/Common.java#L1073-L1080](https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/keywords/Common.java#L1073-L1080) |
| `Common.Sleep` | [keywords/Common.java#L1081-L1122](https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/keywords/Common.java#L1081-L1122) |
| `Common.WaitFor` | [keywords/Common.java#L1125-L1164](https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/keywords/Common.java#L1125-L1164) |
| `Common.ReturnFromResumableSub`, `ResumableSubWrapper` | [keywords/Common.java#L1165-L1201](https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/keywords/Common.java#L1165-L1201) |
| `Timer` | [objects/Timer.java#L33-L152](https://github.com/AnywhereSoftware/B4J/blob/e26e645a611dd24c2034fbbeaf11ba26b70dee8b/jCore/src/anywheresoftware/b4a/objects/Timer.java#L33-L152) |
