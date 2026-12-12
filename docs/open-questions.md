# Open questions

Unresolved points. Agents: do not guess answers to these. Add a pending test
and a new entry here instead. Close an entry by linking the recording or the
source that settled it.

## Language

Answers from public sources (runtime source code, official docs, forum) are in
[research/level0-semantics.md](research/level0-semantics.md). An entry checked
"answered" there is still unconfirmed until a recording agrees with it; the
related tests stay `pending-recording`.

Some pending probes inherit FerroBASIC's existing firm diagnostics instead of
the [new-probe skill's](../.claude/skills/new-probe/SKILL.md#the-metatoml)
"not known yet" convention: the keyword declarations, the `Process_Globals`
assignment and the read of a `Type`'s name before a loop over it, which
recording run 24 raised (syntax errors, undeclared-name errors, "is a type,
not a value"). These
diagnostics describe the current implementation; they do not establish B4J's
answer.

- [x] An operand of `&` that holds an arithmetic operator (`+`, `-`, `*`,
      `/`, `Mod`) or a negation outside parentheses is a syntax error, on
      either side and at any depth (`"x" & 1 + 2`, `1 + 2 & "x"`,
      `"x" & -1`, `"x" & 6 / 2`, `"x" & -6 / 2`); a comparison binds looser
      than `&` (`"a" & "b" = "ab"` is `True`). Recorded: `level0/concat_*`;
      FerroBASIC gives a precise error.
- [x] `And` binds tighter than `Or`: `True Or False And False` is `True`
      (recording: `level0/precedence_and_or`). Not stated in the official
      docs.
- [x] Comparisons bind tighter than `And` and `Or` (recording run 22,
      `level0/precedence_and_less`, `level0/precedence_or_equal`,
      `level0/precedence_logical_equal`).
- [x] Whether `Case` accepts ranges: no ([docs](research/level0-semantics.md#statements)).
- [x] `Select Case x` is accepted as a synonym of `Select x` (recording:
      `level0/select_case_synonym`).
- [x] `Do ... Loop While` / `Loop Until` and a bare `Do ... Loop` do not exist
      ([docs](research/level0-semantics.md#statements)).
- [x] Smart string formatters (`$1.2{x}`, `$xml{}`)
      ([source](research/level0-semantics.md#smart-strings-docs-forum-source)).
- [x] A smart string has no escape for `${` or `"$`: concatenation inside
      a placeholder writes them (recording run 24:
      `level0/smart_literal_open_concat` prints `L${5}R`,
      `level0/smart_literal_close_concat` prints `L"$R`). A backslash or a
      `$` before `${` is an ordinary character and the placeholder still
      interpolates (`level0/smart_literal_open_backslash` prints `L\5R`,
      `level0/smart_literal_open_dollars` prints `L$5R`). Doubled braces
      are refused ("Missing parameter.", `level0/smart_literal_open_double`),
      and the first `"$` always ends the string, so a doubled quote, a
      backslash or `$$` before it is refused ("Syntax error.",
      `level0/smart_literal_close_double`, `_close_backslash`,
      `_close_dollars`). FerroBASIC does the same.
- [x] `:` separates statements like a line break, also after a single-line `If`
      ([docs](research/level0-semantics.md#statements)).
- [x] `/` between two integers returns a Double
      ([forum, Erel](research/level0-semantics.md#division-forum-erel)).
- [x] Double-to-Int conversion on assignment truncates toward zero: 2.7,
      2.5 and 3.5 give 2, 2 and 3, -2.7 and -2.5 give -2 (recording:
      `level0/double_to_int_assign`).
- [x] A variable declared inside a block is visible in the whole Sub; the
      declaration is hoisted and re-running it resets the variable
      ([forum](research/level0-semantics.md#declarations-and-scope)).
- [x] `Map` iterates in insertion order (`LinkedHashMap`)
      ([source](research/level0-semantics.md#map-source)).
- [x] Number-to-string formatting: `Double.toString` without a trailing `.0`,
      Float widened to Double, JDK ≥ 19 rules
      ([source](research/level0-semantics.md#number-to-string-conversion-source)).
- [x] Numbers in `&` are converted with `BA.NumberToString`
      ([generated](research/level0-semantics.md#number-to-string-conversion-source)).
- [x] `Log(number)` uses `BA.NumberToString` too (generated code of
      `level0/number_parsing`); number-to-String assignments are still open.
- [x] `Null` converted to a `String` (assigned, passed, returned) is the
      text `"null"`: B4J compiles it with `BA.ObjectToString` (generated code
      and recording: `level0/number_parsing`).
- [x] A `String` holding `"null"` is not `Null` (`s = Null` is `False`);
      an unset `String` field is (recording: `level0/string_null_compare`).
- [x] B4J accepts `In` and `Each` as names for local or module variables,
      parameters, Subs, and typed or untyped `For Each` variables. `In` can also be a counted `For` variable.
      B4J refuses the `For Each = …` probe when its body reads an
      undeclared `Each` (recordings `level0/contextual_in`, `level0/keyword_name_each`,
      and run 22's `level0/keyword_name_in_*` and `level0/keyword_name_each_*`).
- [x] B4J refuses `Step`, `To`, `Type` and `Until` as local variable names
      (`level0/keyword_name_step`, `_to`, `_type`, `_until`), and, in
      recording run 24, `Case`, `Continue`, `Else`, `End`, `Exit`, `Next`,
      `Private`, `Public`, `Return` and `Select` too
      (`level0/keyword_name_case` and the others). Where it refuses them
      differs: `End` at the `Dim` ("end as is not a valid identifier."),
      `Next` at the `Dim` ("'end sub' is missing."), `Select` at `End Sub`
      (the `Dim` opens a `Select` block: "'end select' is missing."), and
      the other seven only at the read `Log(X + 1)` ("Missing parameter."
      for `Case`, `Continue`, `Else`, `Exit` and `Return`, "Syntax error."
      for `Private` and `Public`). FerroBASIC refuses `End`, `Next`,
      `Select`, `Private` and `Public` at the `Dim`, and the other five at
      the read, where B4J does, with its own syntax errors (run 25 shows
      that a `Dim` of them alone builds).
- [x] A local variable named `Private` or `Public` does not build even
      when it is declared but never read: B4J's generated Java fails
      ("javac: cannot find symbol", recording run 25, negative tests
      `level0/keyword_name_private_dim_only` and `_public_dim_only`).
      FerroBASIC refuses both.
- [x] A local variable named `Case`, `Continue`, `Else`, `Exit` or
      `Return` builds when it is declared but never read: `declared`
      (recording run 25: `level0/keyword_name_case_dim_only`,
      `_continue_dim_only`, `_else_dim_only`, `_exit_dim_only`,
      `_return_dim_only`), as FerroBASIC does for a `Dim … As` in a Sub.
      It refuses a read of one, as B4J does (run 24), with its own syntax
      errors.
- [ ] The same five in other shapes and positions: a `Dim` of several
      variables (pending: `level0/keyword_name_case_dim_multi_first`,
      `_dim_multi_second`), a `Dim Const` (`_dim_const`), a `Dim` without a
      value (`_dim_no_value`), a `Dim` without `As`, after a single-line
      `If … Then`, with `Private` or `Public`, a module variable of
      `Process_Globals`, a parameter, a Sub's name. Each probe prints
      `declared` (`declared 5` with two variables) if it builds.
      FerroBASIC refuses them meanwhile, as not known yet where it parses
      them.
- [x] A counted loop cannot use `Each`, with an explicit type or after
      `Dim Each As Int`. B4J reports a syntax error at `=` in
      `For Each = 1 To 2` after `Dim Each As Int = 9`, and an undeclared
      `each` at the body's read for `For Each As Int = 1 To 2` (recording
      run 23, negative tests `level0/keyword_name_each_for_predeclared` and
      `level0/keyword_name_each_for_typed`). FerroBASIC refuses both with
      syntax errors, as it parses `For Each` as the start of a collection loop.
- [x] A line break inside parentheses does not continue the line: B4J
      says "Invalid number of parentheses." (recording:
      `level0/paren_line_break`).
- [x] Chained comparisons do not compile: `Log(3 < 2 < 1)` gives ")
      expected" and `If a = b = c Then` "'Then' expected" (recordings:
      `level0/chained_comparison_less`, `level0/chained_comparison_equal`).
      `x = a = b` as a statement assigns the comparison `a = b`
      ([generated](research/level0-semantics.md#operators-and-precedence-docs-forum-recorded)).
- [x] A numeric literal stored as `Object` is an `Integer`, or a `Double`
      with a point, so `Int` 1 and `Double` 1.0 are different `Map` keys
      (recording: `level0/literal_boxed_type`).
- [x] `For` evaluates its limit and step once; after the loop the counter
      holds the first value past the limit, or the start when the loop never
      ran (recordings: `level0/for_limit_evaluated_once`,
      `level0/for_counter_after_loop`). A `Double` counter with a fractional
      step works (recording: `level0/for_double_counter`).
- [x] An assignment to a name nothing declared builds and declares it
      (recording: `level0/undeclared_variable`). FerroBASIC makes it a
      `String`, as old forum posts say, unless a `Dim` or a loop of the
      Sub declares the name, before or after (declarations are hoisted).
- [x] Such a variable is a `String`: `GetType` gives `java.lang.String`,
      and `+ 1` on it gives `6` (recording: `level0/undeclared_variable_type`).
- [x] A read of a name nothing declares or assigns does not build:
      "Undeclared variable 'missing' is used before it was assigned any
      value." in a Log expression, an initializer, a Return expression and
      `Process_Globals` alike (recording run 24: `level0/undeclared_read_log`,
      `level0/undeclared_read_initializer`, `level0/undeclared_read_return`,
      `level0/process_globals_undeclared_read`), as before a `For Each`
      without `As` that declares it (`level0/for_each_untyped_read_before`).
      FerroBASIC refuses it with B4J's words, naming the variable as written:
      "undeclared variable `Missing` is used before it was assigned any
      value".
- [x] A variable declared without `As` (`Dim x`, `Dim x = 5`) is a `String`
      (recording: `level0/dim_without_as`).
- [x] Two `Dim`s of the same name and type in one Sub are one variable,
      and the second resets it; with different types they are refused
      ("Current declaration does not match previous one"). In
      `Process_Globals` two `Dim`s of one name and type are one variable
      too, set by each in turn: to 0 by one without a value (recordings:
      `level0/dim_twice_same_type`, `level0/dim_twice_other_type`,
      `level0/process_globals_dim_twice`,
      `level0/process_globals_dim_twice_no_value`).
- [x] A typed Sub that ends without `Return` returns its type's default:
      0, or an empty `String` (recordings: `level0/typed_sub_without_return`,
      `level0/typed_string_sub_without_return`).
- [x] `<` / `>` compare numbers, also on Strings, which are parsed: `"a" <
      "b"` raises `NumberFormatException`, and `"10" < 9` is `False`
      (recordings: `level0/string_compare_less`,
      `level0/mixed_compare_string_left`).
- [x] Changing a `Map` while iterating it with `For Each`. A `List` that
      grows inside its `For Each` is iterated only over the items it had
      when the loop began (recording: `level0/list_modified_in_for_each`).
      Over a Map's `Keys` or `Values`, setting an existing key completes and
      the iteration sees the new value, while adding a key or removing an
      unseen one raises `ConcurrentModificationException` at the next item,
      `seen=a` then `cme=true` (recording run 24:
      `level0/map_keys_set_in_for_each`, `level0/map_values_set_in_for_each`,
      `level0/map_keys_add_in_for_each`, `level0/map_keys_remove_in_for_each`,
      `level0/map_values_add_in_for_each`,
      `level0/map_values_remove_in_for_each`): Java's iterator checks the
      map's `modCount`. FerroBASIC does the same.
- [x] Java's `modCount` rule holds beyond those six: a key added at the
      last item, after which no item follows, ends the loop over the items
      it had (`complete`), and `Clear` during the loop counts as a change
      (`cme=true`) (recording run 25:
      `level0/map_keys_add_at_last_in_for_each`,
      `level0/map_keys_clear_in_for_each`). FerroBASIC does the same.
- [x] Output and exit code of a B4J non-UI program that stops on an uncaught
      error: what it logged so far, then exit code 1, with the error on stderr
      (recording: `level0/uncaught_error`).
- [x] `AppType` value of a non-UI `.b4j` project: `StandardJava`
      ([public samples](spec/project-files.md#sources)).
- [x] `LogDebug` prints nothing in release mode (recording:
      `level0/log_debug`).
- [ ] Default JVM locale on the recording machine (affects `ToLowerCase` /
      `ToUpperCase` for Turkish, Azeri and Lithuanian locales). Recordings
      force `en-US`; the recorder also runs each test in the machine's own
      locale and keeps that output when it differs (`<name>.<locale>.expected`).
      The first recordings gave the same output in `it-IT` for every test,
      `NumberFormat` and number printing included. No test covers Turkish
      case mapping yet.
- [x] Standalone binaries on macOS: re-signing appended payload bytes does
      not work (`codesign`: "main executable failed strict validation", on
      Apple Silicon and Intel). The package is embedded with `libsui`
      instead (see `docs/spec/cli.md`).
- [ ] Planned CLI (`docs/spec/cli.md`, "Planned commands"): the final target
      names; whether `js` is its own backend or goes through `wasm`; the
      format and timing of a `ferro.toml` project file.

Runtime questions investigated in `crates/mir` and `crates/interp`. Checked
items link their evidence; unchecked parts still need investigation or probes.
After recording run 25 ([report](research/recording-run-25.md)) and the
module table of task F, 116
tests are pending and none has a provisional result: 64 recorded Level 1
and 2 tests FerroBASIC does not build yet (56 Level 1, 8 Level 2), 6
negative Level 1 and 2 tests it refuses only as a later level
([refusals](compatibility-testing.md#refusals)), and
46 probes for the next run: 11 Level 0
(`level0/process_globals_for_each_untyped_named_like_builtin_type_int`,
`_string` and `_map`, `level0/process_globals_undeclared_read_before_assign`,
`level0/exception_message_substring`, and
`level0/keyword_name_case_dim_const`, `_dim_multi_first`,
`_dim_multi_second` and `_dim_no_value`,
`level0/uninitialized_list_to_object` and
`level0/uninitialized_list_compare_null`) and 35 Level 1
(the fifteen module probes of Q37 to Q48 in [Level 1](#level-1),
`level1/class_me_identity`, `level1/class_me_identity_object`,
`level1/class_missing_initialize_call`, `level1/bytes_utf8_replacement`,
`level1/bytes_charset_names` and `level1/bytes_bounds_message`,
and `level1/system_property_set` and `level1/is_dev_tool`, which record
source-backed rules task F implements, the eight Regex probes of
L1L11 and the four DateTime probes of L1L12).

- [x] `For` evaluates the step, then the limit, then the start (recording:
      `level0/for_evaluation_order`). That the start is assigned after the
      limit is evaluated, so a limit reading the counter reads its old
      value, follows: `For i = 1 To i` with `i = 3` counts to 3 (recording:
      `level0/for_limit_reads_counter`).
- [ ] Call depth before `java.lang.StackOverflowError` (FerroBASIC: 10,000
      frames). The error is not caught by `Try`, as Java `Error`s escape the
      generated `catch (Exception e)`.
- [x] How deeply nested Lists can be compared or printed before Java's
      recursive `equals` / `toString` overflow: it depends on the JVM's
      stack; the recording machine compares 2000 levels and prints 5000
      (recordings: `level0/deep_equals`, `deep_printing`). FerroBASIC's fixed
      limits, 3000 and 7000, are deviation D2.
- [x] Whether a record whose List holds the record overflows when printed:
      B4J prints it 49 levels deep, then `[]`, as jCore's `BA.TypeToString`
      gives up once the Java stack is 150 frames deep (recording:
      `level0/self_printing_record`). FerroBASIC overflows: deviation D6.
- [ ] When B4J raises `java.lang.OutOfMemoryError` depends on the JVM's heap
      size, which a recording must state. FerroBASIC always says `Java heap
      space`; the JDK words an over-long String differently.
- [x] How a record prints: jCore's `BA.TypeToString`, `IsInitialized` first
      and a line break after every third field (recording:
      `level0/record_printing`).
- [x] `GetType` of a record: `<package>.main$_<name in lower case>`, e.g.
      `b4j.example.main$_point` (recording: `level0/record_get_type`).
- [ ] A project's package in `GetType` of a record: FerroBASIC takes it from
      the first build (`Build1=Default,<package>`) as written; the recorder's
      projects all use `b4j.example`, so no recording settles another
      package, or a build chosen in the IDE other than the first.
- [x] A variable of type `Exception` prints as `(<Class>) <toString>` once
      caught, and as `(Exception) Not initialized` when never set
      (recording: `level0/exception_printing`).
- [ ] How an array prints: its identity hash, which a recording cannot
      settle.
- [ ] `Sin`, `Cos`, `Tan`, `Power` and `Logarithm` call `Math` methods that
      HotSpot replaces with CPU intrinsics, whose last bit may depend on the
      JVM and CPU; FerroBASIC uses the platform's maths library. On the
      recording machine (Intel, OpenJDK 19) they match: `level0/math_builtins`
      is recorded; other machines may differ. (`ASin`, `ACos`,
      `ATan`, `ATan2` are settled: fdlibm, bit for bit.)
- [x] `Grid(i, j) = v` evaluates `i`, `j`, then `v`, and a bad row index
      fails before `j` is evaluated, as Java's `a[i][j] = v` does
      (recording: `level0/array_row_order`).
- [x] An array given to a `List` parameter through an `Object` raises
      `ClassCastException`, whatever its rank; only an array declared as one
      is wrapped (recordings: `level0/list_from_1d_array_object`,
      `list_from_2d_array_object`).
- [x] The type of `IIf`'s result, and so how it converts when assigned or
      printed: the chosen value keeps its own type, so `Log(IIf(True, 3,
      4.5))` prints `3` (recording: `level0/iif_branches`).
- [x] Every `Case` value is evaluated, in order, before any is compared, as
      when they are passed to `BA.switchObjectToInt` (recording:
      `level0/case_values_evaluated`), also when `Case Else` runs
      (recording: `level0/case_values_evaluated_else`).
- [x] JDK-generated exception messages seen through `LastException.Message`:
      null dereferences, casts, indices, number parsing, reflection and the
      other exception kinds raised by the interpreter. Run 25 must confirm
      which JDK details B4J exposes after wrapping and selecting the innermost
      cause. The recording JDK is OpenJDK 19; the exact text also depends on
      the bytecode and class names B4J generates. `Message` is Java
      `toString()`, not `getMessage()` ([research](research/level0-semantics.md#try--catch-and-lastexception-source-docs)),
      so even a bare exception has a nonempty `Message` (its class name).
      Five pending probes log predicates, never the whole text:
  - `level0/exception_message_null_pointer`: `GetType(Null)` dereferences
    null. A JEP 358 message prints `kind=true`, `detail=true`, `because=true`;
    a bare NPE prints `kind=true`, `detail=false`, `because=false`, as
    FerroBASIC does meanwhile. Another detail prints `detail=true` but
    `because=false`. [JEP 358](https://openjdk.org/jeps/358) describes the
    failed operation and the null expression; OpenJDK 19's
    [message builder](https://github.com/openjdk/jdk19u/blob/jdk-19.0.2%2B7/src/hotspot/share/interpreter/bytecodeUtils.cpp#L1172-L1179)
    supplies `because`, and its
    [default setting](https://github.com/openjdk/jdk19u/blob/jdk-19.0.2%2B7/src/hotspot/share/runtime/globals.hpp#L642-L644)
    enables helpful messages. This applies to VM-generated NPEs, not every
    explicitly constructed NPE.
  - `level0/exception_message_class_cast`: the recorded failing conversion
    of a 2D array held in Object to List (`list_from_2d_array_object`).
    The JDK's [checkcast message](https://github.com/openjdk/jdk19u/blob/jdk-19.0.2%2B7/src/hotspot/share/runtime/sharedRuntime.cpp#L2127-L2166)
    prints `kind=true`, `cast=true`, `loader=true`; FerroBASIC's shorter
    text prints `kind=true`, `cast=true`, `loader=false`. A bare CCE prints
    `kind=true`, `cast=false`, `loader=false`.
  - `level0/exception_message_illegal_argument`: `SortType` with two record
    types, one reflection error only (`list_sort_type_errors`, A/B).
    JDK 19's [Field.get detail](https://github.com/openjdk/jdk19u/blob/jdk-19.0.2%2B7/src/java.base/share/classes/jdk/internal/reflect/MethodHandleFieldAccessorImpl.java#L68-L86)
    names the field and generated classes: `kind=true`, `detail=true`,
    `field=true`. FerroBASIC leaves this cause bare: `kind=true`,
    `detail=false`, `field=false`. Another detail gives `detail=true`,
    `field=false`. A retained RuntimeException wrapper gives `kind=false`;
    the direct probes also check the kind prefix. Every probe prints
    `no exception` if its operation succeeds (the null probe also logs
    the returned type).
  - `level0/exception_message_index`: an array index, a `List.Get`, a
    `CharAt` and a `SubString2` past the end. JDK 19's [VM array
    message](https://github.com/openjdk/jdk19u/blob/jdk-19.0.2%2B7/src/hotspot/share/interpreter/interpreterRuntime.cpp),
    [ArrayList.get](https://github.com/openjdk/jdk19u/blob/jdk-19.0.2%2B7/src/java.base/share/classes/java/util/ArrayList.java)
    through `Objects.checkIndex`, and [String's
    checkIndex](https://github.com/openjdk/jdk19u/blob/jdk-19.0.2%2B7/src/java.base/share/classes/java/lang/String.java)
    give the array "Index 5 out of bounds for length 3", `List.Get`
    "Index 5 out of bounds for length 1", and `CharAt` "Index 15 out of
    bounds for length 12". Each gives `kind=true`, `index=true`, and
    `length=true`. The `List.Get` wording is already recorded for an empty
    list (`exception_printing`). JDK 19's
    [checkBoundsBeginEnd](https://github.com/openjdk/jdk19u/blob/jdk-19.0.2%2B7/src/java.base/share/classes/java/lang/String.java)
    gives `SubString2` "begin 3, end 99, length 12", which sets `kind=true`,
    `begin=true`, `end=true`, and `length=true`. FerroBASIC prints the
    same texts meanwhile. A bare exception of the expected kind gives
    `kind=true` and sets every detail predicate for that case to false.
  - `level0/exception_message_number_format`: an empty String to a Long and
    a Double, an overflowing Long, and text with a space, converted through
    `ObjectToLongNumber`/`ObjectToNumber`. JDK 19's
    [Long.parseLong](https://github.com/openjdk/jdk19u/blob/jdk-19.0.2%2B7/src/java.base/share/classes/java/lang/Long.java)
    and [forInputString](https://github.com/openjdk/jdk19u/blob/jdk-19.0.2%2B7/src/java.base/share/classes/java/lang/NumberFormatException.java)
    give `kind=true` and `input=true` when "For input string:" is followed
    by the exact quoted value (`""` or `"9223372036854775808"`).
    [Double.parseDouble](https://github.com/openjdk/jdk19u/blob/jdk-19.0.2%2B7/src/java.base/share/classes/java/lang/Double.java)
    gives `kind=true` and `input=true` for the diagnostic quoting `"1 2"`.
    For an empty String it gives `kind=true`, `input=false` and
    `empty=true` ("empty String"). A bare NumberFormatException gives
    `empty=false`. FerroBASIC prints the
    same meanwhile. The texts "null", "a", "[1, 2]", "true" and
    "java.lang.Object@<hash>" are already recorded or researched, so the
    probe asks only the unrecorded cases.

  Recording run 25 answers the five probes. `exception_message_number_format`
  prints what FerroBASIC prints and passes. The other four differ from
  FerroBASIC: the JDK's text for the class cast (`loader=true`), the null
  dereference (`detail=true`, `because=true`) and reflection's
  IllegalArgumentException (`detail=true`, `field=true`), and, unlike JDK
  19's `checkBoundsBeginEnd`, a `SubString2` text with none of `begin 3,`,
  `, end 99,` or `, length 12` (the array, `List.Get` and `CharAt` texts
  match).

  FerroBASIC now gives a class cast the JDK's text, with where each class
  is loaded, and `exception_message_class_cast` passes. The other three
  are deviation [D9](deviations.md): FerroBASIC gives a null dereference
  and reflection's IllegalArgumentException no detail text, and
  `SubString2` JDK 19's `checkBoundsBeginEnd` text, which B4J's is not.
- [ ] What B4J's `SubString2` and `SubString` texts past the end are.
      Pending probe `level0/exception_message_substring` logs each whole
      message (`message=…`, `one message=…`): perhaps the JDK's
      `Preconditions` text ("Range [3, 99) out of bounds for length 12"),
      the older "String index out of range", or none. If B4J's text is one
      FerroBASIC can give, D9 shrinks to the null-dereference and
      reflection texts. The array, `List.Get` and `CharAt` lines of
      `exception_message_index` match the recording, and
      `crates/interp/tests/exception_messages.rs` keeps them checked,
      which the deviation test is not.
- [x] Which fields `SortType` finds on the first item's class (jCore calls
      `getClass().getDeclaredField(name)`, then `setAccessible(true)`): a
      record has `IsInitialized` too, and sorts by it; a field a JDK class
      declares privately (`Integer.value`) raises
      `InaccessibleObjectException` on OpenJDK 19 (recording:
      `level0/list_sort_type_class_fields`, kept in its `.meta.toml`; test
      `level0/list_sort_type_initialized`). FerroBASIC gives plain values no
      fields: deviation D7.
- [x] `GetType` returns B4J's Java class names (e.g. a Map's wrapper class),
      even though they contain the product's package name: kept for
      compatibility, since it is program output, not a FerroBASIC message.
- [x] A List used as a Map key compares by its contents, as an `ArrayList`
      does (recording: `level0/list_as_map_key`). FerroBASIC follows Java's
      `HashMap` for a List changed after it was put, or one that holds
      itself, as B4J does (recordings: `level0/list_key_changed`,
      `level0/list_key_self`).
- [x] A Map used as a Map key, alone or inside a List key, compares by
      identity: two Maps with the same contents are two keys (recording:
      `level0/map_as_map_key`).

Type-checking questions investigated in `crates/hir`; checked items have
evidence, while unchecked parts remain open:

- [x] Calling a member on an `Object` (`o.Size`) is a compile error: B4J
      says "Unknown type: Object" (recording: `level0/member_on_object`).
- [x] `Return <value>` in a Sub declared without `As` builds (recording:
      `level0/return_value_untyped_sub`).
- [x] The call of such a Sub has a value, a `String`, as B4J declares such
      Subs (it generates `return "";` at their end): `Log(NoType)` prints
      `5`, `GetType` gives `java.lang.String`, `+ 1` gives `6`, and one that
      returns nothing gives `""` (recordings:
      `level0/untyped_sub_return_value_used`, `level0/untyped_sub_return_type`).
- [x] A parameter without `As` is a `String` (recording:
      `level0/parameter_without_as`).
- [x] A `Char` `=` an `Int` converts the `Int` to a `Char`, the first
      character of its text: B4J generates `_c==BA.ObjectToChar(65)`, and
      jCore's `ObjectToChar` takes `"65".charAt(0)`, `'6'`, so `"A" = 65` is
      `False` (recording and generated code: `level0/char_number_compare`).
- [x] A `Char` `=` a `Long`, `Short`, `Byte` or `Double` converts it as an
      `Int`: `"6" = 65` is `True` with each, and `"1" = 0.00001` is `True`,
      the first character of `1.0E-5` (recordings: `level0/char_eq_long`,
      `level0/char_eq_double`).
- [x] A `Char` `=` a `Float` takes the first character of the Float's
      Java text, `Float.toString` (`"1" = 0.00001` is `True`, from
      `1.0E-5`), not of B4J's text of it widened to a Double (recording:
      `level0/char_eq_float`).
- [x] The number on the left is refused ("Cannot cast type:
      {Type=Char,…} to: number", recording: `level0/number_eq_char`), as
      FerroBASIC refuses it.
- [x] A `Char` with `<` is refused ("Cannot cast type: {Type=Char,…} to:
      number"), next to a String or another Char (recordings:
      `level0/char_string_compare`, `level0/char_less_char`).
- [x] `<` between a String and a Boolean is refused, as between two
      Booleans (recordings: `level0/string_less_boolean`,
      `level0/boolean_less`).
- [x] `<` between a String and an `Object` parses both as numbers:
      `"10" < o` with `o = "5"` is `False` (recording:
      `level0/string_less_object`).
- [x] With `=` and `<>` the left operand decides: number vs String
      compares numerically (`10 = "10.0"` is `True`), String vs number as
      Strings (`"10.0" = 10` is `False`); with `<` and `>` both compare
      numbers (recordings: `level0/mixed_compare_number_left`,
      `level0/mixed_compare_string_left`).
- [x] `<` / `>` on Booleans is a compile error: "Cannot cast type:
      {Type=Boolean,…} to: number." (recording: `level0/boolean_less`). On
      objects it is still open.
- [x] `Null` compared with a Boolean or a Char, with `<`, or written on
      the left of a number (`Null = n`) builds, and fails when it runs
      (recording run 24): `level0/boolean_eq_null` with a
      `RuntimeException` (`BA.ObjectToBoolean` parses `"null"`: "Cannot
      parse: null as boolean"); `level0/null_eq_boolean`,
      `level0/char_eq_null`, `level0/null_eq_char` and
      `level0/null_eq_number` with a `NullPointerException`;
      `level0/number_less_null`, `level0/null_less_number`,
      `level0/string_less_null` and `level0/null_less_string` with a
      `NumberFormatException`. FerroBASIC does the same; its
      `NullPointerException`s have no message, as all of its own do. An
      `Int` `=` `Null` builds and raises `NumberFormatException` when it
      runs, as `BA.ObjectToNumber` parses `"null"` (recording:
      `level0/null_number_compare`), and so do a `Double` and a `Long`
      (recordings: `level0/double_eq_null`, `level0/long_eq_null`), and a
      `Float`, a `Short` and a `Byte` (recording:
      `level0/number_types_eq_null`).
- [ ] The neighbours of those shapes that no recording shows: `<>` with
      `Null` next to a Boolean or a Char, `Null` on the left of another
      number type, and `>`, `<=`, `>=` with `Null`, or `<` next to another
      number type. FerroBASIC refuses them: "`Null` compared with Int with
      `>`: whether this builds is not known yet".
- [x] A real literal may start with its decimal point (`.08`), also with
      an exponent (`.5e2`) (recordings: `level0/real_leading_point`,
      `level0/real_leading_point_exponent`; `MteBuildLib.b4j` in the
      real-world corpus writes `Array (320000,.08, .05, .03)`). After an
      operand or a dot, a `.` stays a member access's (`a.5` is an error).
- [x] Its type is `Double`, as `0.08`'s (recording:
      `level0/real_leading_point_type`).
- [x] A hex literal up to `0xFFFFFFFF` is an `Int` (so `0xFF000000` is
      -16777216, as the forum shows); a decimal literal that does not fit an
      `Int` is a `Long` (recordings: `level0/hex_literal`,
      `level0/decimal_literal_over_int`).
- [x] A `For` with an undeclared counter inside `Process_Globals` runs,
      and the counter is a module variable: `AppStart` reads it, and the
      undeclared counters of the same name in other Subs share it
      (recordings: `level0/process_globals_for`,
      `level0/process_globals_counter_visible`,
      `level0/process_globals_counter_shared`).
- [x] `For Each v As T` inside `Process_Globals` declares a module
      variable too, which other Subs see and share; with a `Dim` of the same
      type first, it is that variable (recordings:
      `level0/process_globals_for_each`, `level0/process_globals_for_each_visible`,
      `level0/process_globals_for_each_shared`,
      `level0/process_globals_for_each_declared`).
- [x] Declarations of one name in `Process_Globals` must agree on its type:
      a counter (`Int`) then `For Each n As String` is refused (recording:
      `level0/process_globals_counter_and_for_each`).
- [x] With the same type, declarations of one name there are one
      variable, in any order (recordings:
      `level0/process_globals_counter_and_for_each_int`,
      `level0/process_globals_for_each_then_counter`,
      `level0/process_globals_for_each_twice`).
- [x] A loop variable of `Process_Globals` may have a Sub's name, and a
      statement calling the Sub still works (recording:
      `level0/process_globals_loop_named_like_sub`).
- [x] In another Sub, reading that name calls the Sub (recording:
      `level0/process_globals_loop_named_like_sub_read`). A `Dim` there
      cannot have a Sub's name (recording:
      `level0/module_variable_named_like_sub`).
- [x] Reading that name inside `Process_Globals` calls the Sub too, and
      assigning it in another Sub is a syntax error (recordings:
      `level0/process_globals_loop_named_like_sub_read_inside`,
      `level0/process_globals_loop_named_like_sub_assign`).
- [x] Looping over that name in another Sub is accepted, `Bump(args)`
      calls the Sub, and assigning it inside its own loop is an error too
      (recordings: `level0/process_globals_loop_named_like_sub_loop_elsewhere`,
      `level0/process_globals_loop_named_like_sub_args`,
      `level0/process_globals_loop_named_like_sub_assign_inside`).
- [x] A `For` may loop over that name again, after a `For` or a
      `For Each v As Int`, in a Sub or in `Process_Globals`, and in
      another Sub over a loop variable of `Process_Globals` (recordings:
      `level0/process_globals_loop_named_like_sub_loop_again`,
      `level0/process_globals_for_each_named_like_sub_loop_elsewhere`,
      `level0/local_counter_named_like_sub_loop_again`,
      `level0/local_counter_after_for_each_named_like_sub`,
      `level0/process_globals_counter_after_for_each_named_like_sub`), and
      only over a number ("Loop iterator should be a numeric variable",
      recording:
      `level0/process_globals_string_loop_named_like_sub_counter_elsewhere`).
- [x] Another `For Each` without `As` over that name is refused ("Current
      declaration does not match previous one"): in a Sub after a loop over
      its own `For Each` variable or `For` counter, or inside a `For` over
      it;
      in another Sub over a counter or `For Each` variable of
      `Process_Globals`; and in `Process_Globals` after its own counter or
      typed `For Each` (recordings:
      `level0/local_for_each_named_like_sub_loop_again`,
      `level0/local_for_each_after_counter_named_like_sub`,
      `level0/local_for_each_named_like_sub_nested`,
      `level0/process_globals_loop_named_like_sub_for_each_elsewhere`,
      `level0/process_globals_for_each_named_like_sub_for_each_elsewhere`,
      `level0/process_globals_loop_named_like_sub_for_each_again`,
      `level0/process_globals_for_each_named_like_sub_for_each_again`).
- [x] So is one as the first loop over that name, which only a later
      `For Each v As T` declares, in a Sub or in `Process_Globals`, and one
      nested in a loop of `Process_Globals` over it (recordings:
      `level0/local_for_each_named_like_sub_before_typed`,
      `level0/process_globals_for_each_named_like_sub_before_typed`,
      `level0/process_globals_for_each_named_like_sub_nested`).
- [x] Another `For Each v As T` over that name is accepted after typed
      `For Each` loops or an `Int` counter over it, one after the other, in
      a Sub or in `Process_Globals`, and inside a typed `For Each` of a Sub
      over it, and reading it still calls the Sub (recordings:
      `level0/local_typed_for_each_named_like_sub_loop_again`,
      `level0/local_typed_for_each_after_counter_named_like_sub`,
      `level0/local_typed_for_each_after_module_counter_named_like_sub`,
      `level0/local_typed_for_each_named_like_sub_nested`,
      `level0/process_globals_counter_named_like_sub_typed_for_each_again`,
      `level0/process_globals_for_each_named_like_sub_typed_for_each_again`).
      After a `For` of a Sub over a counter of `Process_Globals`, the
      recording shows the program builds and the name calls the Sub; which
      of the two variables that `For` counts it cannot show, as every read
      of the name calls the Sub (FerroBASIC: the Sub's own, which the
      `For Each` declares).
- [x] Every other `For` and `For Each v As T` over that name builds, as the
      variable's own rules allow, and the name still calls the Sub
      (recording run 14): a `For` inside a loop over it, in a Sub or in
      `Process_Globals`; three loops, one after the other or nested; a
      `For Each v As Double` again, also from another Sub over a loop
      variable of `Process_Globals`; loops after another one in another
      Sub; a `For` after a `For Each v As Double`, which counts in
      `Double` steps; and nested loops share the variable (recordings:
      `level0/local_counter_in_loop_named_like_sub`,
      `level0/process_globals_counter_in_loop_named_like_sub`,
      `level0/local_counter_named_like_sub_loop_three_times`,
      `level0/process_globals_loop_named_like_sub_loop_three_times`,
      `level0/local_typed_for_each_counter_typed_named_like_sub`,
      `level0/local_typed_for_each_named_like_sub_nested_three_deep`,
      `level0/local_typed_for_each_double_loop_again_named_like_sub`,
      `level0/process_globals_typed_for_each_double_loop_again_named_like_sub`,
      `level0/local_typed_for_each_double_over_module_variable_named_like_sub`,
      `level0/process_globals_loop_named_like_sub_loop_elsewhere_again`,
      `level0/local_typed_for_each_over_module_variable_loop_again_named_like_sub`,
      `level0/local_counter_after_double_for_each_named_like_sub`,
      `level0/local_typed_for_each_in_counter_named_like_sub`,
      `level0/process_globals_typed_for_each_named_like_sub_nested`). A
      `For` first declares it an `Int`, so a `For Each` of another type
      after it is refused (recording:
      `level0/local_typed_for_each_other_type_after_counter_named_like_sub`).
      FerroBASIC now follows that rule instead of a table of recorded
      combinations.
- [x] A `For Each v As String` over that name again builds, as with `Int`
      and `Double` (recording:
      `level0/local_typed_for_each_string_loop_again_named_like_sub`).
- [x] After a `For` over an ordinary name that nothing declared before, a
      `For Each v As T` or a `Dim` of another type than `Int` is refused
      ("Current declaration does not match previous one"), as the counter
      declares the name an `Int` first, and so is any typed `For v As T`
      ("Regular variable followed by '=' expected") (recordings:
      `level0/for_each_other_type_after_counter`,
      `level0/dim_other_type_after_counter`,
      `level0/typed_counter_other_type_after_counter`).
- [x] A `For Each v As T` in another Sub over a loop variable of
      `Process_Globals` is a `For Each` over a module variable of type
      `T`, accepted as recorded below.
- [x] A `For Each v As T` of a Sub whose name is a Sub's and a module
      variable's of the same type is accepted, and reading it calls the
      Sub (recording:
      `level0/local_for_each_named_like_sub_over_module_variable`).
- [x] With another type than the module variable's, it is refused as for
      any other name ("Current declaration does not match previous one",
      recording: `level0/local_for_each_named_like_sub_other_type`).
- [x] The name is the Sub whatever the loop variable's type: `Bump.Length`
      on a `String` loop variable, with `Sub Bump As Int`, is refused
      ("Object expected", recording:
      `level0/local_for_each_named_like_sub_member`).
- [x] A typed `For v As T` of a Sub cannot have a Sub's name ("Regular
      variable followed by '=' expected", recording:
      `level0/local_typed_counter_named_like_sub`).
- [ ] A `Dim` of `Class_Globals` with a Sub's name: refused as in
      `Process_Globals`? FerroBASIC refuses it. Classes arrive at Level 1,
      so it needs a class module in the corpus to record.
- [x] A loop variable of `Process_Globals` named like a `Type` builds
      (recording: `level0/process_globals_loop_named_like_type`); the
      `Type` stays usable, and the name reads as the variable (recording:
      `level0/process_globals_loop_named_like_type_used`).
- [ ] Named `Bit` or `Until`, B4J's compiler
      fails (recordings: `level0/process_globals_loop_named_like_bit`,
      `level0/process_globals_loop_named_like_keyword`); other keywords and
      built-in names are open.
- [x] A `For Each v As T` of another type than `Int` in `Process_Globals`,
      over a Sub's name, as the only loop over it, builds, and reading the
      name calls the Sub (recording:
      `level0/process_globals_typed_for_each_double_named_like_sub`).
- [x] A `For Each` without `As` over a local declared before it, of the
      items' type or of another one, is refused ("Current declaration does
      not match previous one", recordings: `level0/for_each_untyped_local`,
      `level0/for_each_untyped_other_type`). `ferro-compare` found that
      FerroBASIC accepted it.
- [x] A `For Each` without `As` declares its variable an `Object`: over an
      `Int` module variable, from a Sub or in `Process_Globals`, over a
      `String` parameter, and before a `Dim n As Int` of the same name, it
      is refused ("Current declaration does not match previous one",
      "Previous: Object" for the later `Dim`; recordings:
      `level0/for_each_untyped_module_variable`,
      `level0/process_globals_for_each_untyped`,
      `level0/for_each_untyped_parameter`,
      `level0/for_each_untyped_declared_after`).
- [x] Over a local `Object` declared before it, and over a name never
      declared, which it declares, it builds (recordings:
      `level0/for_each_untyped_object`, `level0/for_each_untyped_undeclared`).
      `JSONWebToken.bas`, a class of the real-world corpus, loops
      `For Each Key In Claims.Keys` with `Key` declared nowhere.
- [x] Over any `Object` from a Sub it builds: a module variable, declared
      by a `Dim` or by a loop of `Process_Globals`, a parameter, and an
      `Object` that a typed loop declared first (recordings:
      `level0/for_each_untyped_module_object`,
      `level0/for_each_untyped_pg_loop_object`,
      `level0/for_each_untyped_param_object`,
      `level0/for_each_untyped_after_typed_object`). After an assignment of
      the name, which declares a `String`, it is refused ("Current
      declaration does not match previous one", recording:
      `level0/for_each_untyped_assigned_before`), and after a read of it
      ("Undeclared variable 'u' is used before it was assigned any
      value.", recording: `level0/for_each_untyped_read_before`).
- [x] Inside `Process_Globals`, over a variable `Object` declared there,
      by a `Dim` before or after the loop or by a typed loop, B4J builds it
      (recording run 18: `level0/process_globals_for_each_untyped_object`;
      run 19: `level0/process_globals_for_each_untyped_before_dim_object`,
      `level0/process_globals_for_each_untyped_after_typed_object`), and so
      does FerroBASIC.
- [x] Inside `Process_Globals`, before the typed loop that declares the
      name, B4J builds it, and over a name nothing declares it declares a
      module variable `Object`, which every Sub sees (recording run 20:
      `level0/process_globals_for_each_untyped_before_typed_object`,
      `level0/process_globals_for_each_untyped_undeclared`), as FerroBASIC
      does.
- [x] A `For Each` over a collection statically typed `Object` is refused
      at build time: generated Java cannot convert Object to IterableList
      (recording run 21: `level0/for_each_over_non_collection_object`).
      FerroBASIC now refuses it during type checking instead of raising an
      internal error at runtime.
- [x] Inside `Process_Globals`, an untyped `For Each` over a `Type`'s name
      declares a module variable Object and leaves the last item there
      (recording run 21:
      `level0/process_globals_for_each_untyped_named_like_type`, prints 6).
- [x] Inside `Process_Globals`, over a name nothing else declares that is
      read or assigned before the untyped loop there. After an assignment
      B4J refuses it at the loop ("Current declaration does not match
      previous one.", recording run 24:
      `level0/process_globals_for_each_untyped_assign_before`), as in a Sub
      (`level0/for_each_untyped_assigned_before`); FerroBASIC refuses it at
      the assignment. After a read it builds: the loop declares a module
      `Object` that the earlier read sees as `Null` (`before=[null]`,
      `seen=5`, `seen=6`, `after=6`, recording run 24:
      `level0/process_globals_for_each_untyped_read_before`), as FerroBASIC
      does.
- [x] The same read before the loop when the name is a `Type`'s builds
      too: the read sees the variable the loop declares, as `Null`
      (`before=[null]`, `6`, recording run 25:
      `level0/process_globals_for_each_untyped_named_like_type_read_before`),
      as FerroBASIC does.
- [x] An untyped `For Each` in `Process_Globals` over `Long` does not
      build, unlike one over a `Type`'s name: "long is not a valid
      identifier." (recording run 25, negative test
      `level0/process_globals_for_each_untyped_named_like_builtin_type`).
      Nor does a read of `Long` before such a loop, refused at the read with
      the same words (negative test
      `level0/process_globals_for_each_untyped_named_like_builtin_type_read_before`).
      FerroBASIC refuses both; until 0.1.2 it built the first and printed
      `6`. It gives B4J's words for `Long` where B4J does: at the loop, or
      at the first read before it.
- [ ] The same loop over the other built-in types' names (`Int`, `Map`
      and the others) is not recorded. Perhaps B4J refuses `Long` because
      `long` is a Java keyword: `int` is one too, `string` and `map` are
      not. Pending probes
      `level0/process_globals_for_each_untyped_named_like_builtin_type_int`,
      `level0/process_globals_for_each_untyped_named_like_builtin_type_string`
      and `level0/process_globals_for_each_untyped_named_like_builtin_type_map`
      print `6` if the loop declares the variable; a build refusal prints
      nothing. FerroBASIC refuses them as not known yet, at the loop, after
      a read of the name too.
- [x] An assignment of an integer in `Process_Globals` to a name nothing
      else declares declares a module `String` there, as in a Sub:
      `after=9`, `type=java.lang.String` (recording run 25:
      `level0/process_globals_undeclared_assign`), as FerroBASIC does.
- [ ] The same assignment of another value (a String, a fraction, an
      expression), or after a read of the name there, or after a loop over
      it, or to a built-in name (`Long`, `Bit`, `IIf`, `Array`, …); and
      whether an integer assigned after a first assignment of another
      value declares the name. FerroBASIC refuses them as not known yet, and
      only the first assignment of a name may declare it. Pending probe
      `level0/process_globals_undeclared_read_before_assign` asks the read
      first: a build refusal prints nothing, and if it builds the read
      gives `before=[]` (the String) or `before=[null]`, then `after=9`
      and `type=java.lang.String`. The same read in a Sub is
      [#180](https://github.com/FeliceMente/ferrobasic/issues/180).
- [x] In `Process_Globals`, a module variable read or assigned before its
      `Dim … As Object` there builds, one variable, and the read gives
      `Null` (recording run 19:
      `level0/process_globals_read_before_dim_object`,
      `level0/process_globals_assign_before_dim_object`), as FerroBASIC
      does.
- [x] Followed by a `For Each … As Object`, or by a `Dim … As Object` with
      a value, over the same name, B4J builds it, one variable: `5`, `6`,
      `7` (recording run 18: `level0/for_each_untyped_then_typed_object`,
      `level0/for_each_untyped_then_object_valued`), as FerroBASIC does.
- [x] With a `Dim` of the name as an `Object` after the loop, B4J builds it
      and the `Dim` gives the variable a new `Object`: `5`, `6`,
      `java.lang.Object` (recording run 17:
      `level0/for_each_untyped_object_declared_after`), as FerroBASIC does.
- [x] `Dim o As Object` with no value gives the variable a new `Object`:
      `o = Null` is `False` and `GetType(o)` is `java.lang.Object` (B4J's
      output for `level0/object_dim_default` in recording run 17, then a
      deviation test; recording run 18). FerroBASIC gives one too (it was
      deviation D8).
- [x] So do a module variable `Object` with no value, a `Dim` in a Sub that
      resets a module variable `Object`, and a `Type` field `Object` when
      `Initialize` runs (recording run 18: `level0/object_dim_global_default`,
      `level0/local_dim_resets_module_object`,
      `level0/record_object_field_default`), as FerroBASIC does. New Objects
      compare by identity, also as Map keys and in `IndexOf` (recording run
      18: `level0/object_plain_identity`).
- [x] A new `Object` converted to a number: `BA.ObjectToNumber` parses its
      text, a `NumberFormatException` (source, then recording run 18:
      `level0/object_plain_to_number`), as FerroBASIC does.
- [x] Any other non-number in an `Object` converted to a number (an
      initialised List, `Null`, a Char, a Boolean): `BA.ObjectToNumber`
      parses `String.valueOf(o)`, so a `NumberFormatException` (`"null"`
      for `Null`), and a Char `"7"` is 7 (source; that the compiler calls
      it for `Dim i As Int = o` is confirmed by recording run 21:
      `level0/object_list_to_int`, `level0/object_null_to_int`,
      `level0/object_char_to_int`, `level0/object_boolean_to_double`).
      FerroBASIC raised `ClassCastException`
      and `NullPointerException` before.
- [x] A non-`Boolean` in an `Object` converted to a `Boolean` uses
      `BA.ObjectToBoolean`: the number 1 raises RuntimeException
      ("Cannot parse: 1 as boolean"). `ObjectToChar` uses `o.toString()`:
      the number 65 gives "6" (recording run 21:
      `level0/object_number_to_boolean`, `level0/object_number_to_char`).
      FerroBASIC now follows these helpers instead of a class cast.
- [x] A String in an `Object` converted to a `Long` uses
      `BA.ObjectToLongNumber` / `Long.parseLong`: "1.5" raises
      NumberFormatException, while conversion to Int gives 1 (recording
      run 21: `level0/object_string_to_long`). FerroBASIC follows both.
- [ ] How a new `Object` prints: `java.lang.Object@<hash>`, the identity
      hash, which changes on every run, as an array's does; FerroBASIC
      prints a hash too, which no recording can compare.
- [x] A local `Dim` cannot have a Sub's name (recording:
      `level0/local_dim_named_like_sub`).
- [x] A loop variable of a Sub may have a Sub's name, and reading it calls
      the Sub (recordings: `level0/local_counter_named_like_sub`,
      `level0/local_for_each_named_like_sub`).
- [x] A local with a module variable's name and another type is refused
      (recording: `level0/process_globals_counter_hidden`).
- [x] With the same type, the local `Dim` means the module variable
      (recording: `level0/local_dim_like_module_variable`).
- [x] That `Dim` resets the module variable (recording:
      `level0/local_dim_resets_module_variable`).
- [x] A `For Each v As T` in a Sub, with a module variable's name and
      type, means the module variable too (recording:
      `level0/local_for_each_like_module_variable`).
- [x] A parameter cannot have a module variable's name: "Parameter name
      cannot hide global variable name" (recording:
      `level0/parameter_like_module_variable`).
- [x] A comment may follow a line continuation, with or without a space
      before the `'` (recordings: `level0/continuation_comment`,
      `level0/continuation_comment_tight`).
- [x] `Const` ([#33](https://github.com/FeliceMente/ferrobasic/issues/33);
      sources in [research](research/level0-semantics.md#constants-docs-forum-recorded)),
      recorded with B4J 10.70, one test per question:
  - [x] the booklet's example, `Private Const Size As Int = 10` and
        `Public Const ItemNumber As Int = 100` (`level0/const_forms`);
  - [x] other types: `Long` (`level0/const_long`), `Double`
        (`level0/const_double`), `String` (`level0/const_string`),
        `Boolean` (`level0/const_boolean`); with no `As` it is a `String`
        (`level0/const_no_as`), as a `Dim` with no `As` is
        (`level0/dim_without_as`);
  - [x] forms from real projects: lower-case `const`
        (`level0/const_lower_case`), the value before `As`
        (`level0/const_value_before_as`);
  - [x] `Dim Const` in `Process_Globals` (`level0/const_dim_module`), with
        several names (`level0/const_dim_several`), and inside a Sub
        (`level0/const_dim_in_sub`);
  - [x] assigning one is refused: "Cannot modify Const variable."
        (`level0/const_assign`);
  - [x] one with no value is refused: "Const variable must be set in the
        declaration line." (`level0/const_no_value`);
  - [x] any expression as the value: arithmetic on literals
        (`level0/const_literal_arithmetic`), a concatenation
        (`level0/const_concatenation`), another constant
        (`level0/const_from_const`), a call (`level0/const_from_call`), a
        member of a literal (`level0/const_from_member`);
  - [x] a variable initialised from a constant declared after it reads it
        before it is set, `0`: constants are not inlined
        (`level0/const_used_before`);
  - [x] a constant as a `Select Case` label (`level0/const_select_case`);
  - [x] a `For` over an `Int` constant, and a `For Each v As Int` in a
        Sub over a module one, are refused: "Cannot modify Const
        variable." (`level0/const_for_counter`,
        `level0/const_for_each_variable`); so is assigning a field of a
        constant record (`level0/const_record_field`);
  - [x] a `Dim` in a Sub with a module `Int` constant's name, with a
        value, is refused: "Cannot redeclare a const variable."
        (`level0/const_local_dim`);
  - [x] a `Const` array with bounds and no value is refused as a `Const`
        without a value is (`level0/const_array_bounds`);
  - [x] in `Process_Globals`, a `Dim` of an `Int` constant's name after it,
        and a `Const` of a variable's name after its `Dim`, both with a
        literal value, build: each sets its value in turn (`level0/const_dim_after`
        prints 3, `level0/const_after_dim` prints 10);
  - [x] constants of type `List` (`level0/const_list`), `Map`
        (`level0/const_map`) and an array (`level0/const_array`); a `List`
        or `Map` constant's contents may change (`level0/const_list_mutate`,
        `level0/const_map_mutate`), an array constant's items may not:
        "Cannot modify Const variable." (`level0/const_array_mutate`).
- [ ] What `Const` leaves open. FerroBASIC refuses each until it is
      recorded:
  - [x] a variable declared both by a `Const` and by a `Dim` in
        `Process_Globals` may then be assigned in a Sub with the `Dim`
        last (recording: `level0/const_dim_after_assign`), not with the
        `Const` last ("Cannot modify Const variable.", recording:
        `level0/const_after_dim_assign`);
  - [x] after a `Const`, a `Dim` with no value builds and resets it to 0,
        and so does one of a `String`, one inside an `If`, and one with a
        value reading the constant (recordings:
        `level0/const_dim_after_no_value`, `level0/const_dim_after_string`,
        `level0/const_dim_after_in_if`, `level0/const_dim_after_from_const`);
  - [x] the same pair assigned after a `Dim` with no value, or of a
        `String`, a `String` `Dim` inside an `If`, a `Dim` with no value
        inside an `If`, and one inside an `If` that does not run, which
        keeps the constant's value (recordings:
        `level0/const_dim_after_no_value_assign`,
        `level0/const_dim_after_string_assign`,
        `level0/const_dim_after_in_if_string`,
        `level0/const_dim_after_in_if_no_value`,
        `level0/const_dim_after_in_if_not_taken`);
  - [ ] a loop over the pair or an item of it, assigning it in
        `Process_Globals`, and other types;
  - [x] a `Dim` with no value in a Sub with a module constant's name is
        refused: "Cannot redeclare a const variable." (recording:
        `level0/const_local_dim_no_value`);
  - [x] a `For Each` without `As` over a constant is refused ("Current
        declaration does not match previous one", recording:
        [`level0/const_for_each_untyped`](../tests/conformance/level0/const_for_each_untyped.meta.toml)).
  - [x] two `Const`s of an `Int` build, the second setting its value
        (recording: [`level0/const_twice`](../tests/conformance/level0/const_twice.expected)).
  - [ ] whether those two constants may then be assigned; any other loop over a constant
        (in `Process_Globals`, over a local constant, of another type than
        `Int`) or declaration again of its name (a third one).
- [ ] An inline Java block (`#If Java` … `#End If`): whether B4X accepts a
      comment after `#If Java` or `#End If`, and whether an `#If` inside the
      block nests. FerroBASIC accepts the comments and ends the block at the
      first `#End If`; it only reports the block (Java interop is Level 3),
      so the answer matters once that level runs it.
- [ ] How deep B4J (javac) lets expressions and blocks nest before failing
      (B4J 10.70 builds 1100 levels: recorded);
      FerroBASIC stops at 1000 levels (`docs/deviations.md`). Fixture:
      `level0/deep_nesting`.
- [x] `EqualsIgnoreCase`, `SortCaseInsensitive` and `SortTypeCaseInsensitive`
      recognize supplementary case pairs such as Deseret U+10400/U+10428.
      A lone surrogate compares as its own value
      (recording run 22, `level0/case_insensitive_supplementary`).
      [Research](research/level0-semantics.md#built-in-members-source-docs-recorded).
- [x] B4J's `ToLowerCase` chooses final sigma as JDK 19 does: within
      the word boundaries of Java's legacy word `BreakIterator`, with
      Java's own test for cased characters. `A1Σ` becomes `a1ς`
      (recording run 23, `level0/lowercase_final_sigma_context`:
      `962, 962, 963, 963, 963`).
      [Research](research/level0-semantics.md#built-in-members-source-docs-recorded).
      [OpenJDK 19 source](https://github.com/openjdk/jdk19u/blob/jdk-19.0.2%2B7/src/java.base/share/classes/java/lang/ConditionalSpecialCasing.java#L193-L221)

## Level 1

Language questions of [spec/level1.md](spec/level1.md#questions-for-probes).
Recording run 25 ([report](research/recording-run-25.md)) settles all but
one. FerroBASIC builds the module programs of Q1 to Q8 (task F of
[#146](https://github.com/FeliceMente/ferrobasic/issues/146)), and refuses
what came up as open with them (Q36 to Q48, below). It builds none of the
others yet: the harnesses count a
recorded test of several modules
([layout](compatibility-testing.md#test-file-layout)), or a recorded
single-file test it refuses
([later level](compatibility-testing.md#recorded-tests-of-a-later-level)),
as pending until task F of
[#146](https://github.com/FeliceMente/ferrobasic/issues/146) implements it.
B4J's refusals are negative tests, which FerroBASIC refuses too; while it
refuses one only as a later level, it is pending as well
([refusals](compatibility-testing.md#refusals)).

- [x] **Q1 — Order of `Process_Globals`.** Recording run 25,
  `level1/process_globals_order`: Main's `Process_Globals` runs first, then
  Module2's, then `AppStart`: `main globals`, `module2 globals`, `appstart`,
  `module2 hello`.

- [x] **Q1 — Unused code module.** Recording run 25,
  `level1/process_globals_unused`: a code module starts before `AppStart` even
  when nothing uses it: `module2 globals`, `appstart`.
- [x] **Q2 — Module2 reads Main during startup.** Recording run 25,
  `level1/module_globals_read_main`: Module2's `Process_Globals` sees Main's
  initializer, before `AppStart`: `5`, `appstart`, `module2 used`.
- [x] **Q2 — Main reads Module2 during startup.** Recording run 25,
  `level1/main_globals_read_module`: Main's `Process_Globals`, which runs
  first, sees Module2's variable at its default: `0`.
- [x] **Q3 — Code module without Process_Globals.** Recording run 25,
  `level1/module_missing_process_globals`: refused, "Sub process_globals is
  missing." (a negative test).
- [x] **Q4 — Unqualified call to another module.** Recording run 25,
  `level1/module_unprefixed_call`: refused, "Undeclared variable 'f' is used
  before it was assigned any value." (a negative test).
- [x] **Q5 — Read another module's private variable.** Recording run 25,
  `level1/module_private_field`: refused, "Unknown member: p" (a negative
  test).
- [x] **Q5 — Call another module's private Sub.** Recording run 25,
  `level1/module_private_sub`: refused, "Unknown member: g" (a negative test).
- [x] **Q5 — Read another module's Dim variable.** Recording run 25,
  `level1/module_dim_public`: a `Dim` of `Process_Globals` declares a public
  variable: `8`.
- [x] **Q6 — Same Sub name in Main and Module2.** Recording run 25,
  `level1/module_same_sub_name`: each module has its own `F`: `main f`,
  `module2 f`.
- [x] **Q6 — Case of the module and Sub name.** Recording run 25,
  `level1/module_name_case`: `module2.f` reaches `Module2.F`: `module2 f`.
- [x] **Q7 — Local named like a module.** Recording run 25,
  `level1/module_name_local`: refused, "Current declaration does not match
  previous one." (a negative test).
- [x] **Q7 — Parameter named like a module.** Recording run 25,
  `level1/module_name_parameter`: the parameter wins: `8`.
- [x] **Q7 — Sub named like a module.** Recording run 25,
  `level1/module_name_sub`: the module wins over the Sub, and a module's name
  as a value is Null: `null` (as `level1/module_component_log`).
- [x] **Q8 — Cross-module type spelled Pt.** Recording run 25,
  `level1/module_type_unqualified`: the bare name builds:
  `[IsInitialized=true, X=7]`, `b4j.example.module2$_pt`.
- [x] **Q8 — Cross-module type spelled Module2.Pt.** Recording run 25,
  `level1/module_type_qualified`: refused, "Unknown type: module2" (a negative
  test).
- [ ] **Q36 — Order of `Process_Globals` with two other modules or
  more.** The recordings cover Main and one module, and the recorder
  names a test's modules in name order (`Module<n>` lines sorted by name),
  so they cannot tell name order from `Module<n>` order. FerroBASIC runs
  them in `Module<n>` order meanwhile, and does not call that order
  recorded. A probe needs the recorder to write `Module<n>` lines in
  another order than the modules' names.
- [ ] **Q37 — Assign another module's variable.** Probe
  `level1/module_public_write` prints `9` if `Module2.X = 9` sets it.
  FerroBASIC refuses the assignment as not known yet.
- [ ] **Q38 — Read another module's `Const`.** Probe
  `level1/module_const_read` prints `3` if `Module2.C` reads it.
  FerroBASIC refuses it as not known yet.
- [ ] **Q39 — Read a variable another module declares by a loop.** Probe
  `level1/module_loop_global_read` prints `3` if `Module2.I` reads the
  counter of Module2's `For I`. FerroBASIC refuses it, and a variable
  only an assignment declares, as not known yet.
- [ ] **Q40 — A module's own name as a prefix.** Probe
  `level1/module_own_prefix` prints `main f` if `Main.F` calls Main's own
  `F`. FerroBASIC refuses it as not known yet.
- [ ] **Q41 — A module's name as an `Object`.** Probe
  `level1/module_value_object` prints `true` if `Module2` is `Null` there
  too, `false` if it is an object. FerroBASIC accepts the name as a value
  only as `Log`'s argument (recorded: `null`), and refuses it elsewhere as
  not known yet.
- [ ] **Q42 — Two modules declare a Type of one name.** Probe
  `level1/module_type_twice` prints Main's class or Module2's. FerroBASIC
  refuses the second declaration as not known yet.
- [ ] **Q43 — A module variable or a Type named like a module.** Probes
  `level1/module_name_global` (`4` if the variable wins, `null` if the
  module does) and `level1/module_name_type`. FerroBASIC refuses both
  declarations as not known yet.
- [ ] **Q44 — Calls only the program's start makes.** Probes
  `level1/module_process_globals_call` (`module2 globals` twice if Main can
  call `Module2.Process_Globals`) and `level1/module_appstart_call`
  (`appstart` twice if Module2 can call `Main.AppStart`). FerroBASIC
  refuses both calls as not known yet.
- [ ] **Q45 — A parameter named like a module, before a dot.** Probe
  `level1/module_name_parameter_member` prints `2` if `Module2.Length` is
  the `String` parameter's length, `5` if it is Module2's variable.
  FerroBASIC refuses it as not known yet; the bare parameter wins
  (recorded: `level1/module_name_parameter`).
- [ ] **Q46 — A loop variable named like a module.** Probe
  `level1/module_name_loop` prints `1` and `2` if `For Module2 = 1 To 2`
  builds, as a `Dim` of the name does not (recorded:
  `level1/module_name_local`). FerroBASIC refuses it, and a local only an
  assignment declares, as not known yet.
- [ ] **Q47 — A module's name as a statement or with arguments.** Probes
  `level1/module_name_statement` (`sub` if the statement `Module2` calls
  the Sub of that name) and `level1/module_name_arguments` (`6` if
  `Module2(3)` does). FerroBASIC refuses both as not known yet.
- [ ] **Q48 — A variable declared `Private`, then `Public`.** Probe
  `level1/module_mixed_visibility` prints `2` if Main reads `Module2.V`.
  FerroBASIC refuses the read as not known yet.
- [x] **Q9 — Class without Initialize.** Recording run 25,
  `level1/class_missing_initialize`: builds, and the field of an instance
  never initialized reads its default: `declared`, `0`.
- [ ] **Q9 — Initialize called on a class without one.** Whether
  `p.Initialize` builds when the class declares no `Initialize`, and
  whether it runs `Class_Globals`. Pending probe
  `level1/class_missing_initialize_call` prints `after=5` if the call runs
  `Class_Globals` (`Public N As Int = 5`), `after=0` if it builds without
  running it; a build refusal prints nothing. FerroBASIC does not build
  classes yet.
- [x] **Q9 — Class without Class_Globals.** Recording run 25,
  `level1/class_missing_class_globals`: refused, "Sub class_globals is
  missing." (a negative test).
- [x] **Q9 — Process_Globals in a class.** Recording run 25,
  `level1/class_process_globals`: builds, and the class's `Process_Globals`
  does not run: `appstart`, `initialize`.
- [x] **Q10 — Class_Globals Dim named like a Sub.** Recording run 25,
  `level1/class_globals_sub_name`: refused, "Variable name cannot be the same
  as a sub name (value)." (a negative test).
- [x] **Q10 — Log from Class_Globals.** Recording run 25,
  `level1/class_globals_statement`: the statement runs, before `Initialize`'s
  body: `cg`, `initialize`.
- [x] **Q10 — For with a Dim counter in Class_Globals.** Recording run 25,
  `level1/class_globals_for`: the loop runs before `Initialize`'s body: `6`.
- [x] **Q11 — Read and write a property.** Recording run 25,
  `level1/class_property_read_write`: the assignment calls `setText` and the
  read `getText`: `a`.
- [x] **Q11 — Assign to a getter-only property.** Recording run 25,
  `level1/class_property_readonly_write`: refused, "Property: _text is
  readonly." (a negative test).
- [x] **Q11 — Property with an uppercase Get prefix.** Recording run 25,
  `level1/class_property_uppercase_get`: refused, "Unknown member: text": only
  the lower-case `get`/`set` prefixes make a property (a negative test).
- [x] **Q11 — Property named like a field.** Recording run 25,
  `level1/class_property_field_collision`: the field wins over the getter:
  `field`.
- [x] **Q12 — IsInitialized before Initialize.** Recording run 25,
  `level1/class_before_initialize_flag`: `false`.
- [x] **Q12 — Read a field before Initialize.** Recording run 25,
  `level1/class_before_initialize_field`: a String field reads empty, not its
  declared value: a blank line.
- [x] **Q12 — Call a Sub before Initialize.** Recording run 25,
  `level1/class_before_initialize_sub`: the Sub runs: `hello`.
- [x] **Q13 — Initialize the same instance twice.** Recording run 25,
  `level1/class_initialize_twice`: `Class_Globals` runs again: `1`.
- [x] **Q14 — Me as a value in Main.** Recording run 25, `level1/me_in_main`:
  `Me` is the module's Java class: `class b4j.example.main`.
- [x] **Q14 — Me as a value in Module2.** Recording run 25,
  `level1/me_in_code_module`: `Me` is the module's Java class: `class
  b4j.example.module2`.
- [x] **Q14 — Me as a CallSub target in Module2.** Recording run 25,
  `level1/me_callsub_code_module`: the call dispatches to Module2: `module2
  f`.
- [x] **Q15 — Log an instance.** Recording run 25,
  `level1/class_log_instance`: before `Initialize`, `[zebra=0, apple=,
  middle=false`, a line break, `, hidden=0, main=null]`; after it the same
  with `7`, `x`, `true` and `9`. Fields print lower-cased, in declaration
  order, private ones included, followed by `main`.
- [x] **Q15 — Convert an instance to a String.** Recording run 25,
  `level1/class_string_instance`: the same text as `Log`
  (`level1/class_log_instance`), before and after `Initialize`.
- [x] **Q15 — GetType of an instance.** Recording run 25,
  `level1/class_get_type`: `b4j.example.person`, before and after
  `Initialize`.
- [x] **Q16 — Equality of two aliases.** Recording run 25,
  `level1/class_equal_alias`: `true`.
- [x] **Q16 — Equality of distinct instances.** Recording run 25,
  `level1/class_equal_distinct`: `false`: `=` compares identity.
- [x] **Q16 — Compare an uninitialised instance with Null.** Recording run 25,
  `level1/class_equal_null`: an uninitialised instance is not Null: `false`.
- [ ] **Q16 — Compare Me with an alias of the instance.**
  Probe `level1/class_me_identity`: B4J 10.70 refused `Log(Me = Other)` with
  "Missing parameter." in recording run 25, which does not answer the
  question, so the test stays pending. Probe
  `level1/class_me_identity_object`, for the next run, holds `Me` in an
  Object first: `true` if Me compares equal to the instance, or `false` if
  it does not; a build refusal gives the diagnostic. The harnesses count
  both folders as pending.
- [x] **Q16 — Read a class field through Me.** Recording run 25,
  `level1/class_me_field`: refused, "Unknown type: Object": `Me` is an Object
  (a negative test).
- [x] **Q17 — Call a method on another module's instance.** Recording run 25,
  `level1/module_instance_call`: both qualified calls build: `hello`.
- [x] **Q17 — Read a field of another module's instance.** Recording run 25,
  `level1/module_instance_field`: `Module2.P` reaches the field: `7`.
- [x] **Q18 — Timer event initialized inside a class.** Recording run 25,
  `level1/class_timer_target`: the event goes to the instance: `person tick`.

- [x] **Q19 — Timer without a Tick Sub.** Recording run 25,
  `level1/timer_missing_tick`: builds, and ends at the first tick on an
  uncaught `java.lang.RuntimeException` ("Sub timer1_tick was not found."),
  with no stdout.
- [x] **Q20 — Timer Tick Sub with an extra argument.** Recording run 25,
  `level1/timer_bad_tick_signature`: builds, and ends at the first tick on an
  uncaught `java.lang.RuntimeException` ("Sub timer1_tick signature does not
  match expected signature."), with no stdout.
- [x] **Q21 — Callback with an #Event declaration.** Recording run 25,
  `level1/event_declared_callback`: CallSub2 reaches the receiver: `done: 7`,
  `after`.
- [x] **Q21 — Callback without an #Event declaration.** Recording run 25,
  `level1/event_undeclared_callback`: CallSub2 reaches the receiver without
  `#Event` too: `done: 7`, `after`.
- [x] **Q21 — #Event declaration without a handler.** Recording run 25,
  `level1/event_declaration_no_handler`: builds: `initialized`.
- [x] **Q22 — Sender in a Timer Tick.** Recording run 25,
  `level1/sender_timer_tick`: `Sender` is Timer1: `true`.
- [x] **Q22 — Sender after a nested CallSub.** Recording run 25,
  `level1/sender_after_callsub`: `nested`, then `true`: `Sender` is Null after
  the nested CallSub.
- [x] **Q22 — Sender in a Sub directly called from a Tick.** Recording run 25,
  `level1/sender_in_direct_sub`: a Sub called directly from the Tick sees
  Timer1: `true`.
- [x] **Q22 — Sender in AppStart.** Recording run 25,
  `level1/sender_in_appstart`: `Sender` is Null: `true`.
- [x] **Q23 — Sender after Sleep in a Tick.** Recording run 25,
  `level1/sender_after_sleep`: `Sender` is Null after `Sleep`: `true`.
- [x] **Q24 — StopMessageLoop between two posts.** Recording run 25,
  `level1/message_loop_stop_between_posts`: the stop is queued between the
  posts: `A`, `after`.
- [x] **Q24 — StopMessageLoop before any post.** Recording run 25,
  `level1/message_loop_stop_before_posts`: the stop is queued first: `after`.
- [x] **Q25 — An unhandled event error with Application_Error.** Recording run
  25, `level1/event_error_with_handler`: the handler runs and the loop goes
  on: `handled`, `next`.
- [x] **Q25 — An unhandled event error without Application_Error.** Recording
  run 25, `level1/event_error_without_handler`: the program ends on an
  uncaught `java.lang.RuntimeException` wrapping the `ArithmeticException`,
  with no stdout (`next` never prints).
- [x] **Q26 — Resumable Sub declared As Int.** Recording run 25,
  `level1/resumable_as_int`: refused, "Resumable subs return type must be
  ResumableSub (or none)." (a negative test).
- [x] **Q26 — Wait For a resumable Sub that returns before pausing.**
  Recording run 25, `level1/resumable_immediate_complete`: the waiter receives
  the queued completion: `3`.
- [x] **Q26 — Completed before and after the completion post.** Recording run
  25, `level1/resumable_completed_flag`: `Completed` changes when the loop
  processes the return: `false`, `true`.
- [x] **Q26 — Second Wait For on a completed resumable Sub.** Recording run
  25, `level1/resumable_second_wait`: `first: 3`, then `true`, `finished`: the
  second wait raises the already-completed error.
- [x] **Q27 — Error after a pause with Try around StartMessageLoop.**
  Recording run 25, `level1/resumable_error_after_pause`: AppStart catches the
  resumed error: `caught`, `after`.
- [x] **Q28 — Try block that suspends at Sleep.** Recording run 25,
  `level1/resumable_try_sleep`: the `Try` survives the pause: `caught`.
- [x] **Q29 — String argument delivered to Wait For.** Recording run 25,
  `level1/wait_for_string_argument`: no conversion: `caught` with the
  class-cast predicate `true` (the others `false`), then `after`.
- [x] **Q29 — Double argument delivered to Wait For.** Recording run 25,
  `level1/wait_for_double_argument`: no conversion: `caught` with the
  class-cast predicate `true` (the others `false`), then `after`.
- [x] **Q29 — Event name case and Wait For precedence.** Recording run 25,
  `level1/wait_for_event_case`: the differently cased call resumes the wait,
  which takes precedence over the regular Sub: `wait: 5`, `after`.
- [x] **Q30 — Use a module name in CallSub.** Recording run 25,
  `level1/module_component_callsub`: dispatch succeeds: `module2 f`, `7`.
- [x] **Q30 — Use a module name in SubExists.** Recording run 25,
  `level1/module_component_subexists`: the module's Subs are searched: `true`,
  `false`.
- [x] **Q30 — Use a module name in CallSubDelayed.** Recording run 25,
  `level1/module_component_delayed`: the queued call dispatches: `module2 f`,
  `finish`.
- [x] **Q30 — Print a module name as a value.** Recording run 25,
  `level1/module_component_log`: `null`.
- [x] **Q31 — Call a missing Sub on an initialized instance.** Recording run
  25, `level1/callsub_missing_initialized`: raises the missing-Sub error:
  `caught`, `true`.
- [x] **Q31 — Call a missing Sub on an uninitialized instance.** Recording run
  25, `level1/callsub_missing_uninitialized`: returns Null: `true`.
- [x] **Q31 — Call a private Sub on an initialized instance.** Recording run
  25, `level1/callsub_private_instance`: reaches the private Sub: `private`,
  `false`.
- [x] **Q31 — Call a missing Sub on a code module.** Recording run 25,
  `level1/callsub_missing_module`: returns Null: `true`.
- [x] **Q32 — Error from CallSub nested in AppStart.** Recording run 25,
  `level1/callsub_error_appstart`: AppStart catches it: `caught`, `after`.
- [x] **Q32 — Error from CallSub nested in a delayed event.** Recording run
  25, `level1/callsub_error_in_event`: the delayed Sub catches it: `caught`,
  `after`.
- [x] **Q33 — CallSubDelayed on an uninitialized instance.** Recording run 25,
  `level1/callsub_delayed_uninitialized`: a null-pointer error: `caught`,
  `true`.
- [x] **Q34 — Mixed Wait For filters with A registering first.** Recording run
  25, `level1/wait_for_unfiltered_first`: `A registered`, then `B caught` with
  the null-pointer predicate `true`, then `A: 1`, `finished`: B's filtered
  `Wait For (x)`, registered after A's unfiltered one, raises a
  NullPointerException, and A gets the class's event.
- [x] **Q34 — Mixed Wait For filters with B registering first.** Recording run
  25, `level1/wait_for_filtered_first`: `B registered`, `A registered`, `B:
  1`, `A: 2`, `finished`: each wait gets its own event.
- [x] **Q35 — SubExists with a plain Object.** Recording run 25,
  `level1/subexists_plain_object`: raises a class-cast error: `caught`,
  `true`, `false`.
- [x] **Q35 — CallSub with a plain Object.** Recording run 25,
  `level1/callsub_plain_object`: raises a class-cast error: `caught`, `true`,
  `false`.
- [x] **Q35 — SubExists with an initialized List.** Recording run 25,
  `level1/subexists_list`: raises a class-cast error: `caught`, `true`,
  `false`.
- [x] **Q35 — CallSub with an initialized List.** Recording run 25,
  `level1/callsub_list`: raises a class-cast error: `caught`, `true`, `false`.
- [x] **Q35 — SubExists with a String naming no module.** Recording run 25,
  `level1/subexists_unknown_module`: raises a class-not-found error: `caught`,
  `false`, `true`.
- [x] **Q35 — CallSub with a String naming no module.** Recording run 25,
  `level1/callsub_unknown_module`: raises a class-not-found error: `caught`,
  `false`, `true`.
- [x] **Q35 — SubExists with an Object holding an initialized instance.**
  Recording run 25, `level1/subexists_boxed_instance`: finds Person's `F`:
  `true`.
- [x] **Q35 — CallSub with an Object holding an initialized instance.**
  Recording run 25, `level1/callsub_boxed_instance`: dispatches to the
  instance: `instance f`, `false`.

## Level 1 library

Sources, signatures and candidate output for each question are in
[research/level1-library.md](research/level1-library.md). L1L1 to L1L10
have single-module probes, all recorded in run 25, and FerroBASIC passes
all 14 since task F implemented their members.
The probes of L1L9 and L1L10 keep to the
[test contract](compatibility-testing.md#machine-dependent-values) of owner decision
[OD5](roadmap.md#m2-owner-decisions): UTC as the default zone, the clock
only by relation, and only the two environment names the recorder
controls.
Existing diagnostics are retained, including undeclared names for the new
initialization keywords, rather than changed as part of research.

- [x] **L1L1 — BytesToString remainder sentinel.** Does nonzero StartOffset
  with Length=-1 use the whole array length (bounds exception) or remaining
  bytes? `level1/bytes_length_rest`: `bounds=true` versus `text=BC`;
  `bounds=false` identifies another exception. FerroBASIC refuses the call
  as a Level 1 conversion.
  Recording run 25: `bounds=true`: the length is the whole array's, so a
  nonzero offset raises the bounds exception. Implemented (task F).
- [ ] The text of that bounds exception: FerroBASIC gives OpenJDK 19's
  `checkFromIndexSize` message, "Range [1, 1 + 3) out of bounds for length
  3"; probe `level1/bytes_bounds_message` records it, for `CharsToString`
  too.
- [x] **L1L2 — Invalid byte decoding on OpenJDK 19.** The named-charset
  String constructor leaves malformed input unspecified.
  `level1/bytes_invalid_sequences`: replacement gives `utf8=65533,40` and
  `ascii=65533`; dropping gives `utf8=40` and `ascii=`; exceptions print
  `utf8=error` / `ascii=error`, other policies their UTF-16 units.
  FerroBASIC refuses BytesToString as a Level 1 conversion.
  Recording run 25: `utf8=65533,40` and `ascii=65533`: malformed input becomes
  U+FFFD. Implemented (task F), as OpenJDK 19's `String` replaces.
- [ ] The other malformed UTF-8 shapes and the charset names, which
  OpenJDK 19's source settles but no recording shows yet: probes
  `level1/bytes_utf8_replacement` (an encoded surrogate, overlong forms, a
  sequence cut short, beyond U+10FFFF, `F5`, two lead bytes) and
  `level1/bytes_charset_names` (aliases in any case, an unknown name, a
  legal name no JDK charset has, and an empty name). FerroBASIC follows that source meanwhile.
- [x] **L1L3 — Array arguments to initialization keywords.** Does the
  compiler pass a typed null array and an allocated empty array unchanged?
  `level1/initialized_array`: `null=false,true; empty=true,false` if so;
  `null=true,false` if all typed arrays count as initialized, the
  corresponding `=error` if conversion raises, or no stdout for compiler
  refusal. The settled empty default of a declaration is not reopened.
  FerroBASIC refuses Initialized and NotInitialized as Level 1 keywords.
  Recording run 25: `null=false,true; empty=true,false`: both arrays pass
  unchanged. Implemented (task F).
- [x] **L1L4 — Wrapper arguments, direct and boxed.** Does an unset List
  preserve its initialization state through both call paths?
  `level1/initialized_wrapped_object`: `direct=false,true` and
  `boxed=false,true` if preserved; `true,false` if lost, or the
  corresponding `=error` if unwrapping raises. A compiler refusal has
  no stdout. FerroBASIC refuses both keyword names.
  Recording run 25: `direct=false,true` and `boxed=error`: the direct call
  keeps the List's state, and the List boxed in an Object raises.
  Implemented (task F): the keywords take a wrapper unconverted, and an
  uninitialised wrapper converted to `Object` raises, as
  `AbsObjectWrapper.getObject` does (FerroBASIC gave `Null` before).
- [ ] Where that raise happens, and how an uninitialised wrapper compares
  with `Null`. `level0/uninitialized_list_to_object`: `assign=true`,
  `add=true`, `map=true`, `sb=true` if the conversion itself raises (what
  FerroBASIC does), `assign=null` and so on if it gives `Null`.
  `level0/uninitialized_list_compare_null`: `list=true`, `map=true`,
  `sb=true`, `ready=false` if the comparison sees `Null` (what FerroBASIC
  does, unchanged); `false` if it compares the wrapper itself; `list=error`
  if it unwraps it with `getObject`.
- [x] **L1L5 — Generated record initialization field.** Do the keywords
  inspect a Type record passed as Object, before/after Initialize?
  `level1/initialized_record`: `unset=false,true; ready=true,false` for
  field reflection, `unset=true,false; ready=true,false` for null-only
  testing; the corresponding `=error` for runtime failure, or no stdout
  for compiler refusal. FerroBASIC refuses both keyword names.
  Recording run 25: `unset=false,true; ready=true,false`: the keywords read
  the record's initialization field. Implemented (task F).
- [x] **L1L6 — Invalid literal regex validation stage.**
  `level1/regex_invalid_literal`: runtime PatternSyntaxException prints
  `pattern=true`; compile-time refusal has no stdout; unvalidated calls
  print a Boolean then `accepted`; another exception prints `pattern=false`.
  Runtime source cannot establish compiler validation.
  Recording run 25: `pattern=true`: the pattern is checked at run time, with a
  PatternSyntaxException. FerroBASIC does the same.
- [x] **L1L7 — Invalid literal date/time pattern validation stage.**
  `level1/datetime_invalid_patterns`: runtime setter validation prints
  `date=true; time=true`; compiler refusal has no stdout; accepted setters
  print `date=accepted` / `time=accepted`, other exceptions the corresponding
  `=false`. No clock or time zone is used. FerroBASIC refuses DateTime as
  a Level 1 object.
  Recording run 25: `date=true; time=true`: the setters check the patterns at
  run time. Implemented (task F), with the JDK's messages.
- [x] **L1L8 — Smart date/time Object operand binding.**
  `level1/smart_datetime_object`: numeric text in Object gives
  `d=true; t=true; dt=true` if the runtime helper performs coercion;
  a runtime error prints `error`, differing semantics the corresponding
  `false`, compiler refusal no stdout. Literal-only patterns make output
  independent of locale and zone. FerroBASIC refuses DateTime and all
  three formatters at Level 0.
  Recording run 25: `d=true; t=true; dt=true`: the runtime helper converts the
  Object's numeric text. Implemented (task F): the formatters take any
  value, read as a `Long`.
- [x] **L1L9 — DateTime and the machine's clock and zone.** OD5 settles
  the [test contract](compatibility-testing.md#machine-dependent-values): the
  recorder forces `-Duser.timezone=UTC`, a test never prints a value
  derived from `Now`, and DST, other zones and the two-digit-year window
  are tested only through explicit APIs with fixed inputs. Probes:
  - `level1/datetime_default_zone`: does the forced zone reach DateTime?
    `offset=0`, `july=0`, `hour=0`, `01/01/1970 00:00:00` if so; another
    zone prints its own offsets and local time.
  - `level1/datetime_now_relations`: `after=true` (Now is later than
    2026-01-01T00:00:00Z), `ordered=true` (two consecutive readings do not
    decrease), `quick=true` (under an hour elapsed), `total=5000050000`;
    a `false` is the answer to look at. `Now` reads the wall clock, so a
    clock step between two readings (backward, or forward by more than the
    bound) can print `false` on a correct runtime. The owner accepts that
    rare case: the recording is imported as an ordinary test, and a lone
    `false` on an otherwise green run is re-run before it is treated as a
    failure.
  - `level1/datetime_timeparse_today`: is TimeParse's date part the start
    of today, in UTC, for both `00:00:00` and `12:34:56`? Each is checked
    against the UTC day starts of the readings before and after the calls
    (either, if they span midnight). `midnight=true`, `afternoon=true`,
    `noon=true` if so; an epoch-only parser prints `false` for the first
    two, a day start in another zone `false` for all three.

  FerroBASIC refuses DateTime as a Level 1 object.
  Recording run 25: the forced zone reaches DateTime (`offset=0`, `july=0`,
  `hour=0`, `01/01/1970 00:00:00`); `after=true`, `ordered=true`,
  `quick=true`, `total=5000050000`, so no re-run is needed; and TimeParse's
  date part is the start of today in UTC (`midnight=true`, `afternoon=true`,
  `noon=true`). Implemented (task F): the three tests pass, and a zone
  other than UTC, GMT or a fixed offset stops the members that need it
  with `ferro.NotSupportedError` until `SetTimeZone` sets a fixed one.
- [ ] DST gaps and overlaps of a real zone (L1L9): still open with no
  probe, as they need a per-test zone that the contract does not provide.
- [x] **L1L10 — The process environment and system properties.** OD5
  settles the [test contract](compatibility-testing.md#machine-dependent-values): the
  recorder sets `FERRO_TEST_ENV=b4x` and removes `FERRO_TEST_UNSET`, and
  tests read only those names and the properties the recorder fixes or the
  test sets itself. Probes:
  - `level1/environment_test_variables`: `set=b4x`, `unset=fallback`,
    `empty=` if the default replaces a missing variable; another `unset`
    value means it was not removed or the default is not used.
  - `level1/environment_name_case`: on the recording machine (Windows), do
    names match case-insensitively? `lower=true` and `mixed=true` if so,
    `false` if not. FerroBASIC runs on Linux and macOS too, where Java's
    names are case-sensitive: whatever the recording says, matching it
    everywhere or documenting a deviation is a decision for task F of
    [#146](https://github.com/FeliceMente/ferrobasic/issues/146).
  - `level1/system_property_fixed`: `zone=UTC`, `language=en`,
    `country=US`, the properties the recorder fixes for the reference run.
    Language and country are the formatting locale's (`user.language.format`,
    `user.country.format`), falling back to the base properties, as the
    recorder reads them to decide on the run in the machine's locale; that
    run, when there is one, prints the machine's.

  Ordinary property set/read and IsDevTool rules are source-backed;
  FerroBASIC refuses these members as Level 1 process environment.
  Recording run 25: `set=b4x`, `unset=fallback`, `empty=`: the default
  replaces a missing variable. On Windows names match whatever their case
  (`lower=true`, `mixed=true`): the owner chose to emulate that on every host
  when task F implements `GetEnvironmentVariable`, so that the test passes
  everywhere. `zone=UTC`, `language=en`, `country=US` in the reference run;
  the run in the machine's locale prints `it` and `IT`, as intended for the
  locale's properties ([report](research/recording-run-25.md)).
  Implemented (task F): the three tests pass, names match whatever their
  case on every host, and the harnesses run each test in the reference
  settings ([compatibility-testing.md](compatibility-testing.md#machine-dependent-values));
  a zone other than UTC or a fixed offset is refused at run time, and the
  machine's own locale is deviation [D10](deviations.md).
- [ ] **L1L11 — B4J's Regex on the recording machine's JDK.** jCore's
  `Regex` hands patterns to `java.util.regex`, and FerroBASIC's own engine
  (`crates/interp/src/java_regex/`) reproduces its behaviour, checked
  against a JDK, so the rules come from Java.
  Only `regex_invalid_literal` is recorded, though; these probes check the
  rules a program meets most on the recording machine's JVM, each line a
  labelled result whose JDK 19 value the probe's comment gives:
  - `level1/regex_word_classes`: `\w`, `\d`, `\s` are ASCII, `\s` includes
    VT, `\p{L}`, `&&` intersections, and `\b` beside a non-ASCII letter.
  - `level1/regex_dot_line_terminators`: `.` refuses LF, CR, U+0085,
    U+2028 and U+2029; DOTALL (32, `(?s)`) and UNIX_LINES (`(?d)`).
  - `level1/regex_dollar_final_newline`: `$`, `\Z` and `\z` before one or
    two final line terminators, with and without MULTILINE.
  - `level1/regex_case_insensitive`: ASCII folding alone, UNICODE_CASE
    (64, `(?u)`), ranges, `\p{Lu}`, back references, `(?-i)`.
  - `level1/regex_groups_backrefs`: a group that did not take part
    (`null`, start -1), a repeated group's last iteration, an empty group,
    `GroupCount` without `Find`, back references, `$n` and `${name}`.
  - `level1/regex_split_trailing`: `Split`'s trailing, leading and middle
    empty fields, an empty text, and an empty pattern.
  - `level1/regex_possessive`: possessive quantifiers, atomic groups and a
    lazy quantifier.
  - `level1/regex_deep_backtracking`: how deep a backtracking repetition
    goes before `StackOverflowError`; FerroBASIC's fixed limit is
    deviation [D11](deviations.md).

  FerroBASIC runs them with JDK 19's rules meanwhile. A recording that
  differs reopens the rule it shows.
- [ ] What a `Matcher` converts to (`Log(m)`, an `Object` holding one, a
  Matcher read from an `Object`) is not researched: jCore's
  `AbsObjectWrapper.toString` prints `(Matcher) ` and the JDK Matcher's
  text, but whether B4J's compiler passes the wrapper or the Matcher is
  not known. FerroBASIC refuses these conversions in `ferro check`, and
  printing a `Type` that holds a Matcher stops the program with
  `ferro.NotSupportedError`; no probe yet.
- [ ] **L1L12 — B4J's DateTime on the recording machine's JDK.** jCore's
  `DateTime` hands its patterns to `SimpleDateFormat` and its arithmetic
  to a US `GregorianCalendar`, and FerroBASIC's own engine
  (`crates/interp/src/java_date/`) reproduces them, checked against a
  JDK, so the rules come from Java. These probes check, on the recording
  machine's JVM, what a program meets most, each line a labelled result
  whose JDK 19 value the probe's comment gives:
  - `level1/datetime_device_defaults`: `DeviceDefaultDateFormat` and
    `DeviceDefaultTimeFormat` in `en-US`: JDK 19's `MMM d, y` and
    `h:mm:ss a`; JDK 20's CLDR 42 puts a narrow no-break space (8239)
    before `a`, which the probe prints as its code.
  - `level1/datetime_format_letters`: every pattern letter in UTC and in
    zones `SetTimeZone` makes, the week year, zone names and offsets.
  - `level1/datetime_parse_strict`: strict parsing: a prefix, blanks, the
    width of adjacent numbers, invalid dates, a two-digit year and a week
    date.
  - `level1/datetime_add_calendar`: `Add` at a month's end, across the
    Julian to Gregorian change of 1582 and within 1582, where a day past
    the month's end overflows, and its fields.

  FerroBASIC runs them with JDK 19's rules meanwhile. A recording that
  differs reopens the rule it shows. The formats of a locale other than
  `en-US`, and zone names other than UTC's and GMT's in parsing, are not
  implemented: FerroBASIC refuses them at run time, as their tables are
  not known.

## Porting

- [ ] Collect a corpus of real projects per product and document the project-file format from it.
      Lead: the official [Booklets.zip](https://www.b4x.com/android/files/Booklets.zip) holds 34
      small `.b4j` projects (plus `.b4a`/`.b4i`); its licence is unknown, so use it locally only.
- [ ] List which AnywhereSoftware repositories cover which core libraries, and which are missing.
- [ ] Decide whether B4XPages-on-native is the first non-JVM porting target.
- [ ] Legal check on reverse-engineering the project and layout formats.

## Compatibility testing

- [ ] Check that the B4X licence allows automated use of its compilers for testing; never redistribute B4X binaries.
- [x] B4J command-line building: `B4JBuilder.exe -Task=Build
      -BaseFolder=<folder> -Project=<test>.b4j`, used by the
      [recorder](../tools/recorder/README.md) and evidenced by
      [run 21](research/recording-run-21.md). `--no-base-folder` handles
      builders that do not accept `-BaseFolder`.
- [ ] Confirm the command-line builders for B4A and B4R and their options.
- [ ] Decide which deviations are acceptable by design.

## Project

- [x] Choose the licence: MIT (`LICENSE`).
- [x] Ship the licence notices of FerroBASIC's dependencies with released
      binaries: `THIRD-PARTY-NOTICES.txt`, generated with `cargo-about`
      (`tools/licenses/`), compiled into `ferro` and printed by
      `ferro licenses`.
- [x] Evaluate whether `libsui`'s macOS dependencies can be trimmed through
      features: 0.16.4 has no feature switches. The
      [macOS embedding evaluation](research/macos-embedding.md) distinguishes
      unused PE/image/ELF support from the SHA-256 signer and measures
      binary/notices savings.
- [x] Decide whether to pin or replace `libsui`: pinned. The owner chose
      the [evaluation](research/macos-embedding.md)'s option 3: `libsui` is
      kept, required exactly as `=0.16.4` (`crates/cli/Cargo.toml`), and
      #132's header padding and overlap check stay. Replacing it is to be
      revisited only if `libsui` upstream gains features, or if reducing
      dependencies becomes a goal.
- [ ] Evaluate Cranelift for the REPL JIT and debug builds.
- [ ] Evaluate `zig cc` / `cargo-zigbuild` as the cross-linker.
