# Language support

What a B4X-compatible program can use in FerroBASIC today, and what it cannot
use yet. This page is an index: the rules themselves are in
[spec/level0.md](spec/level0.md) and
[spec/level0-builtins.md](spec/level0-builtins.md), and each area links to its
conformance tests in [`tests/conformance/level0/`](../tests/conformance/level0/).

FerroBASIC currently implements **Level 0**: one console code module, run by
the interpreter (`ferro run`) or bundled into a standalone executable
(`ferro bundle`), or explored in the stateful `ferro repl` (which supplies
the session structure instead of requiring AppStart/Process_Globals).
What a level contains, and the milestone that brings it, is
in [spec/level0.md](spec/level0.md#language-levels) and
[roadmap.md](roadmap.md).

| Status | Meaning |
| --- | --- |
| ✅ | supported |
| 🟡 | partly supported: the row says what is missing |
| ❌ | not supported yet: the row says which level adds it, when one is planned |
| ⚠️ | supported, with a known difference from B4J ([deviations.md](deviations.md)) |

Using something marked ❌ is a compile error that names the construct and the
level that adds it, except where the row says otherwise. Behaviour that is not
yet settled by a recording from B4J is marked *(open)* in the specs and listed
in [open-questions.md](open-questions.md).

The "not yet" rows come from the
[B4J Core library reference](https://www.b4x.com/b4j/help/core.html), the
*B4X Language* booklet and the Apache-2.0 B4J runtime source (`jCore`); see
[research/level0-semantics.md](research/level0-semantics.md#sources).

## Projects and modules

| Feature | Status | Notes |
| --- | --- | --- |
| A single code module (`.bas`) | ✅ | the main module of a B4J non-UI app; [cli.md](spec/cli.md#inputs) |
| A B4J console project (`.b4j`), or the folder holding it | 🟡 | only a console app with the `jcore` library and no files; each line that stands in the way is an error ([project-files.md](spec/project-files.md)). Its modules are read (`Module<n>`, local or `|relative|`), each in its own file in diagnostics; one that cannot be found, and a class module, are errors. `ferro bundle` writes its program, every module embedded, into the project's folder ([cli.md](spec/cli.md#commands)). |
| `Sub Process_Globals`, `Sub AppStart (Args() As String)` | ✅ | both required for file programs, as in B4J; REPL submissions omit them; [level0.md](spec/level0.md#program-structure); tests `process_globals_for`, `exit_code`, `missing_process_globals` |
| Several modules, calling another module's Subs | ❌ | Level 1. A project's code modules are read and parsed, then the program is refused: "programs with several modules arrive at Level 1 (not implemented yet)". Startup, access and name resolution are recorded (run 25), not implemented yet. Tests include `level1/process_globals_order`, `level1/process_globals_unused` and `level1/module_unprefixed_call`. [Module probes](spec/level1.md#modules-1). |
| Class modules (`Class_Globals`, `Initialize`, `Me`) | ❌ | Level 1. Class structure, initialization, properties and identity are recorded (run 25), not implemented yet; `Me = Other` is *(open)*: probe `level1/class_me_identity_object`. Tests include `level1/class_missing_class_globals` (negative), `level1/class_initialize_twice` and `level1/class_equal_alias`. [Class probes](spec/level1.md#classes-1). |
| UI apps (`AppType=JavaFX`, `Form`, layouts), B4XPages | ❌ | Level 4 |
| B4A, B4i and B4R projects | ❌ | later milestones ([roadmap.md](roadmap.md)) |
| Libraries other than the core one, `.b4xlib` | ❌ | Level 3 (library descriptors, M3) |

## Types

| Feature | Status | Notes |
| --- | --- | --- |
| `Boolean`, `Byte`, `Short`, `Int`, `Long`, `Float`, `Double`, `Char` | ✅ | [level0.md](spec/level0.md#types); tests `chars_and_ints`, `number_parsing` |
| `String`, `Object`, `Null` | ✅ | an `Object` that holds no number converts to a number as its text does, so `Null`, a List or a Boolean raise `NumberFormatException` and a Char `"7"` is 7, as `BA.ObjectToNumber` does (recording run 21: `object_list_to_int`, `object_null_to_int`, `object_char_to_int`, `object_boolean_to_double`); Object holding "1.5" raises NumberFormatException for Long but gives 1 for Int (`object_string_to_long`); Object holding 1 raises a Boolean parsing RuntimeException (`object_number_to_boolean`); Object holding 65 converts to Char "6" (`object_number_to_char`) |
| Arrays of any rank: `Dim a(10) As Int`, `Dim m(3, 4) As Double` | ⚠️ | memory use differs (D2); tests `array_row_order`, `deep_equals` |
| `Type` records, also with array fields | ⚠️ | a record nested in Lists about 49 levels deep, or holding itself, prints differently (D6); tests `record_printing`, `self_printing_record` |
| `List`, `Map`, `StringBuilder`, `Exception` | ✅ | see "Built-in objects" below |
| Library type `Matcher` | 🟡 | see "Built-in objects" below |
| Library types: `Timer`, `ResumableSub`, `JavaObject`, `B4XView`… | ❌ | Level 1 (`Timer`), Level 2 (`ResumableSub`) and Level 3 (libraries) |

## Declarations

| Feature | Status | Notes |
| --- | --- | --- |
| `Dim`, `Private`, `Public`, several names in one statement, initialisers | ✅ | [level0.md](spec/level0.md#declarations-and-scope); test `dim_scope`; a local `Dim` or `For Each` named like a module variable is that variable with the same type, and the `Dim` resets it (tests `local_dim_like_module_variable`, `local_dim_resets_module_variable`, `local_for_each_like_module_variable`), an error with another type (test `process_globals_counter_hidden`); a parameter cannot take its name (test `parameter_like_module_variable`); a `Dim` cannot take a Sub's name (tests `module_variable_named_like_sub`, `local_dim_named_like_sub`); a loop variable of a Sub may take a Sub's name, its uses meaning the Sub whatever its type, a `For` may loop over it again, and a `For Each v As T` may also have the name of a module variable of type `T` (tests `local_counter_named_like_sub`, `local_for_each_named_like_sub`, `local_counter_named_like_sub_loop_again`, `local_counter_after_for_each_named_like_sub`, `local_for_each_named_like_sub_over_module_variable`, `local_for_each_named_like_sub_member`), but not a typed `For v As T` (test `local_typed_counter_named_like_sub`), another `For Each` without `As` over a `For Each` one, nor a module variable of another type with that name (tests `local_for_each_named_like_sub_loop_again`, `local_for_each_named_like_sub_other_type`); another `For Each v As T` is accepted after typed `For Each` loops or an `Int` counter over it, one after the other, and inside a typed `For Each` over it (tests `local_typed_for_each_named_like_sub_loop_again`, `local_typed_for_each_after_counter_named_like_sub`, `local_typed_for_each_after_module_counter_named_like_sub`, `local_typed_for_each_named_like_sub_nested`), one without `As` is refused after another loop over it or inside a `For` over it (tests `local_for_each_after_counter_named_like_sub`, `local_for_each_named_like_sub_nested`); so is one without `As` as the first loop over it, and one with `As` of another type after a counter (tests `local_for_each_named_like_sub_before_typed`, `local_typed_for_each_other_type_after_counter_named_like_sub`); every other `For` and `For Each v As T` over it is accepted, nested or three deep, of any type its variable has (tests `local_counter_in_loop_named_like_sub`, `local_counter_named_like_sub_loop_three_times`, `local_counter_after_double_for_each_named_like_sub`, `local_typed_for_each_in_counter_named_like_sub`, `local_typed_for_each_double_loop_again_named_like_sub`, `local_typed_for_each_named_like_sub_nested_three_deep` and others); a `For Each v As String` again builds (test `local_typed_for_each_string_loop_again_named_like_sub`); `Dim o As Object` with no value gives a new `Object`, as in B4J, local or module variable, also when a Sub's `Dim` resets one, and so does an `Object` field of a `Type` when `Initialize` runs (tests `object_dim_default`, `object_dim_global_default`, `local_dim_resets_module_object`, `record_object_field_default`, `object_plain_identity`, `object_plain_to_number`) |
| `Dim` with no `As` | ✅ | a `String` (test `dim_without_as`) |
| Assigning a name nothing declared | ✅ | declares it, as a `String` (tests `undeclared_variable`, `undeclared_variable_type`). Reading a name nothing declares or assigns is refused, as in B4J and with its words (recording run 24: `undeclared_read_log`, `undeclared_read_initializer`, `undeclared_read_return`, `process_globals_undeclared_read`, negative). In `Process_Globals` an assignment of an integer declares a module `String`, as in B4J (recording run 25: `process_globals_undeclared_assign`); only the first assignment of a name may declare it; one of another value, after a read of the name there or a loop over it, to a built-in name (`Long`, `Bit`, `IIf`, `Array`, …), or after a first one that declares nothing, is *(open)*, so refused (probe `process_globals_undeclared_read_before_assign`). |
| Keywords as names | 🟡 | `In` and `Each` can name locals, module variables, parameters, Subs and typed or untyped `For Each` variables (tests `contextual_in`, `keyword_name_each`, `keyword_name_in_*`, `keyword_name_each_*`). B4J accepts `For In = …` and reports an undeclared variable when the body of the untyped `For Each = …` probe reads `Each` (tests `keyword_name_in_for`, `keyword_name_each_for`). `Step`, `To`, `Type` and `Until` are refused in the recorded local-variable tests (`keyword_name_step`, `_to`, `_type`, `_until`). B4J also refuses `Each` as a predeclared or typed counter (run 23: `keyword_name_each_for_predeclared`, `keyword_name_each_for_typed`, negative); FerroBASIC refuses all three `Each` counters with syntax errors, not B4J's messages. `Case`, `Continue`, `Else`, `End`, `Exit`, `Next`, `Private`, `Public`, `Return` and `Select` are refused as local variables, as in B4J (recording run 24: `keyword_name_case` and the others, negative); FerroBASIC refuses `End`, `Next`, `Select`, `Private` and `Public` at the `Dim`, and the other five at the read, where B4J does, with its own syntax errors. A `Dim` alone of `Private` or `Public`, never read, is refused too (recording run 25: `keyword_name_private_dim_only`, `keyword_name_public_dim_only`, negative). A `Dim … As` of `Case`, `Continue`, `Else`, `Exit` or `Return` alone, with a value, in a Sub builds, as in B4J (recording run 25: `keyword_name_case_dim_only` and the others), and a read of it is refused, as in B4J, with FerroBASIC's syntax errors. Other keywords, shapes and positions, those five in a `Dim` of several variables, a `Dim Const`, a `Dim` without a value or as module variables included, are *(open)* (probes `keyword_name_case_dim_const`, `_dim_multi_first`, `_dim_multi_second`, `_dim_no_value`). |
| `Const` (`Private Const Size As Int = 10`) | ✅ | [level0.md](spec/level0.md#declarations-and-scope); every form, type and value, in `Process_Globals` or a Sub (tests `const_forms`, `const_lower_case`, `const_value_before_as`, `const_dim_module`, `const_dim_several`, `const_dim_in_sub`, `const_long`, `const_double`, `const_string`, `const_boolean`, `const_no_as`, `const_list`, `const_map`, `const_array`, `const_literal_arithmetic`, `const_concatenation`, `const_from_const`, `const_from_call`, `const_from_member`, `const_used_before`, `const_select_case`, `const_list_mutate`, `const_map_mutate`); assigning one, an item of an array constant or a field of a record constant, a `For` over an `Int` one, a `For Each v As Int` or a `Dim` with a value in a Sub over a module `Int` one, and one without a value, with bounds or not, are errors (tests `const_assign`, `const_array_mutate`, `const_record_field`, `const_for_counter`, `const_for_each_variable`, `const_local_dim`, `const_no_value`, `const_array_bounds`); in `Process_Globals`, two declarations of a name build, each setting its value in turn: an `Int` `Const` and `Dim` with literal values in either order, a `Const` then a `Dim` of an `Int` or a `String` with a value or not, inside an `If` too, and two `Int` `Const`s (tests `const_dim_after`, `const_after_dim`, `const_dim_after_no_value`, `const_dim_after_string`, `const_dim_after_in_if`, `const_dim_after_from_const`, `const_twice`); a Sub may assign it when the `Dim` comes last, not when the `Const` does (tests `const_dim_after_assign`, `const_after_dim_assign`); a `Dim` without a value in a Sub over a module constant, and a `For Each` without `As` over one, are errors too (tests `const_local_dim_no_value`, `const_for_each_untyped`); refused *(open)*: any other loop over a constant or declaration again of its name |
| Implicit `Int` counter of `For i = …` | ✅ | test `for_implicit_continue`; in `Process_Globals` a module variable that other Subs share (tests `process_globals_for`, `process_globals_counter_visible`, `process_globals_counter_shared`); a `For Each v As T` variable there is one too (tests `process_globals_for_each`, `process_globals_for_each_visible`, `process_globals_for_each_shared`, `process_globals_for_each_declared`); declarations there are one variable with the same type, an error with another (tests `process_globals_counter_and_for_each`, `process_globals_counter_and_for_each_int`, `process_globals_for_each_then_counter`, `process_globals_for_each_twice`); a Sub's name may be one: every use in an expression calls the Sub, assigning it is an error, a `For` may loop over it again, after a `For` or a `For Each v As Int`, and once from another Sub, over a number (tests `process_globals_loop_named_like_sub`, `process_globals_loop_named_like_sub_read`, `process_globals_loop_named_like_sub_read_inside`, `process_globals_loop_named_like_sub_args`, `process_globals_loop_named_like_sub_assign`, `process_globals_loop_named_like_sub_assign_inside`, `process_globals_loop_named_like_sub_loop_elsewhere`, `process_globals_loop_named_like_sub_loop_again`, `process_globals_for_each_named_like_sub_loop_elsewhere`, `process_globals_counter_after_for_each_named_like_sub`, `process_globals_string_loop_named_like_sub_counter_elsewhere`), another `For Each v As T` may loop over it again in `Process_Globals` (tests `process_globals_counter_named_like_sub_typed_for_each_again`, `process_globals_for_each_named_like_sub_typed_for_each_again`), another `For Each` without `As` may not, in another Sub or after a loop in `Process_Globals` (tests `process_globals_loop_named_like_sub_for_each_elsewhere`, `process_globals_for_each_named_like_sub_for_each_elsewhere`, `process_globals_loop_named_like_sub_for_each_again`, `process_globals_for_each_named_like_sub_for_each_again`); one without `As` as the first loop over it there, or nested in a loop over it there, is an error too (tests `process_globals_for_each_named_like_sub_before_typed`, `process_globals_for_each_named_like_sub_nested`); every other `For` and `For Each v As T` there is accepted, nested or three deep, and from another Sub after a loop there (tests `process_globals_counter_in_loop_named_like_sub`, `process_globals_loop_named_like_sub_loop_three_times`, `process_globals_typed_for_each_named_like_sub_nested`, `process_globals_typed_for_each_double_loop_again_named_like_sub`, `process_globals_loop_named_like_sub_loop_elsewhere_again`) |
| `For Each x In …` with no `As` | 🟡 | it declares `x` an `Object`, so over a variable of another type it is an error, as in B4J: a local declared before or after it, a parameter, a module variable, in `Process_Globals` too (tests `for_each_untyped_local`, `for_each_untyped_other_type`, `for_each_untyped_declared_after`, `for_each_untyped_parameter`, `for_each_untyped_module_variable`, `process_globals_for_each_untyped`); over a local `Object` declared before it (by a `Dim` or a typed loop), over a parameter `Object` or a module variable `Object`, from a Sub, or with `x` undeclared, it builds (tests `for_each_untyped_object`, `for_each_untyped_after_typed_object`, `for_each_untyped_param_object`, `for_each_untyped_module_object`, `for_each_untyped_pg_loop_object`, `for_each_untyped_undeclared`); after an assignment or a read of `x`, an error, as in B4J (tests `for_each_untyped_assigned_before`, `for_each_untyped_read_before`); with a later `Dim` of `x` as an `Object`, with or without a value, or a later `For Each x As Object`, it builds, one variable (tests `for_each_untyped_object_declared_after`, `for_each_untyped_then_object_valued`, `for_each_untyped_then_typed_object`); inside `Process_Globals` over a variable `Object` declared there, by a `Dim` or a typed loop, before or after it, it builds (tests `process_globals_for_each_untyped_object`, `process_globals_for_each_untyped_before_dim_object`, `process_globals_for_each_untyped_after_typed_object`, `process_globals_for_each_untyped_before_typed_object`); over a name nothing declares there, it declares a module variable `Object` (test `process_globals_for_each_untyped_undeclared`), and the same holds over a Type's name (recording run 21: `process_globals_for_each_untyped_named_like_type`); over a name assigned before the loop there, an error, as in B4J (recording run 24: `process_globals_for_each_untyped_assign_before`, negative); over a name read before the loop there, it builds and the read sees `Null`, as in B4J (recording run 24: `process_globals_for_each_untyped_read_before`); with a Type's name read before the loop, it builds and the read sees `Null`, as in B4J (recording run 25: `process_globals_for_each_untyped_named_like_type_read_before`); over `Long`, with or without a read of `Long` before, an error, as in B4J (recording run 25: `process_globals_for_each_untyped_named_like_builtin_type`, `process_globals_for_each_untyped_named_like_builtin_type_read_before`, negative); over another built-in type's name, *(open)*, so an error. |

## Operators and expressions

| Feature | Status | Notes |
| --- | --- | --- |
| `+ - * /`, `Mod`, unary `-` | ✅ | `/` always gives `Double`; [level0.md](spec/level0.md#operators); test `division_and_mod` |
| `&` string concatenation | ✅ | an arithmetic operator or a negation next to it needs parentheses, as in B4J; tests `concat_*` |
| `= <> < > <= >=` | ✅ | `=` and `<>` let the left operand decide between numbers and Strings; `<`, `>`, `<=`, `>=` compare numbers, parsing Strings; Booleans and Chars cannot be ordered; an `Int` `=` `Null` raises `NumberFormatException`; comparisons do not chain (tests `mixed_compare_number_left`, `mixed_compare_string_left`, `string_compare_less`, `boolean_less`, `char_string_compare`, `null_number_compare`, `chained_comparison_less`, `chained_comparison_equal`); a Char `=` an `Int` compares the Int's first character (test `char_number_compare`); a number `=` a Char, two Chars ordered and a String ordered with a Boolean are errors, as in B4J (tests `number_eq_char`, `char_less_char`, `string_less_boolean`); a Char `=` a `Long`, `Short`, `Byte` or `Double` compares its first character too, `<` parses an `Object` next to a String, and every number type `=` `Null` raises `NumberFormatException` (tests `char_eq_long`, `char_eq_double`, `string_less_object`, `double_eq_null`, `long_eq_null`, `number_types_eq_null`); a Char `=` a `Float` compares the first character of `Float.toString` (test `char_eq_float`). Null equality with a Boolean or Char in both directions, Null on the left of an Int, and ordering with Null in both directions next to an Int or String build and raise `RuntimeException`, `NullPointerException` or `NumberFormatException` when they run, as in B4J (recording run 24: `boolean_eq_null`, `null_eq_boolean`, `char_eq_null`, `null_eq_char`, `null_eq_number`, `number_less_null`, `null_less_number`, `string_less_null`, `null_less_string`). Their neighbours (`<>`, `>`, `<=`, `>=`, other number types) are refused *(open)*. |
| `And`, `Or` (short-circuit), `Not(x)` | ✅ | comparisons bind tighter than `And` and `Or`, and `And` binds tighter than `Or` (tests `precedence_and_less`, `precedence_or_equal`, `precedence_logical_equal`, `precedence_and_or`) |
| Inline cast `x.As(T)` | ✅ | [level0-builtins.md](spec/level0-builtins.md#keywords-and-constants) |
| `IIf(condition, a, b)` | ✅ | test `iif_branches` |
| `Is` (`If v Is Button`) | ❌ | not assigned to a level yet; a precise diagnostic |
| Number literals: decimal, `0x` hexadecimal, exponent (`1e3`) | ✅ | test `number_parsing` |
| Real literal with a leading point (`.08`, `.5e2`) | ✅ | a `Double`, as `0.08` is: tests `real_leading_point`, `real_leading_point_exponent`, `real_leading_point_type` |
| Line continuation ` _`, `:` between statements | ✅ | a comment may follow ` _`, with or without a space before it (tests `continuation_comment`, `continuation_comment_tight`); test `colon_separator` |

## Statements

| Feature | Status | Notes |
| --- | --- | --- |
| `If … Then … Else If … Else … End If`, single-line `If` | ✅ | [level0.md](spec/level0.md#statements); test `control_flow` |
| `Select … Case … Case Else … End Select`, `Select True` | ✅ | `Select Case x` too (test `select_case_synonym`); every `Case` value is evaluated before matching; tests `select_range`, `exit_in_select`, `case_values_evaluated` |
| `For … To … Step … Next`, `For Each … In … Next` | ✅ | over arrays, `List`, `Map.Keys`, `Map.Values`; a statically typed Object collection is a compile error, as in B4J (recording run 21: `for_each_over_non_collection_object`); `For` evaluates its step, limit and start in that order, once (tests `for_evaluation_order`, `for_limit_evaluated_once`). Mutating a Map during iteration: see the Map row. |
| `Do While … Loop`, `Do Until … Loop` | ✅ | `Loop While`/`Loop Until` are syntax errors, as in B4X; test `do_loop_while` |
| `Exit`, `Continue`, `Return` | ✅ | `Exit` also leaves a `Select` |
| `Try … Catch … End Try`, `LastException` | ✅ | a `Catch` sees the innermost cause; JDK messages are recorded (run 25): the number-parsing and class-cast texts match (tests `exception_message_number_format`, `exception_message_class_cast`), and the null-dereference, reflection and `SubString2` texts differ, deviation D9 (`exception_message_null_pointer`, `exception_message_illegal_argument`, `exception_message_index`; probe `exception_message_substring`); tests `uncaught_error`, `list_sort_type_errors` |
| Statements nested more than 1000 deep | ⚠️ | a compile error (D1); test `deep_nesting` |
| `Sleep`, `Wait For`, resumable subs | ❌ | Level 2. Completion, parameter binding and errors across a pause are recorded (run 25), not implemented yet. Tests include `level1/resumable_immediate_complete`, `level1/wait_for_string_argument` and `level1/resumable_try_sleep`. [Resumable-sub probes](spec/level1.md#resumable-subs). |
| Events (`Sub Name_Event`), `Sender` | ❌ | Level 1. Event signatures, dispatch and Sender's scope are recorded (run 25), not implemented yet. Tests include `level1/timer_bad_tick_signature`, `level1/event_declared_callback` and `level1/sender_in_direct_sub`. [Event probes](spec/level1.md#events-1). |

## Subs

| Feature | Status | Notes |
| --- | --- | --- |
| `Sub`, `Private Sub`, `Public Sub`, parameters, `As` return types | ✅ | arrays as parameters and results too; a Sub without `As` returns a `String`, as B4J declares it: `Return <value>` builds, and its call has that value (tests `return_value_untyped_sub`, `untyped_sub_return_value_used`, `untyped_sub_return_type`) |
| Recursion | ✅ | |
| Calls with or without parentheses for no arguments | ✅ | |
| `CallSub`, `CallSub2`, `CallSub3`, `CallSubDelayed`, `CallSubDelayed2`, `CallSubDelayed3`, `SubExists` | ❌ | Level 2. Component resolution, missing Subs and exception propagation are recorded (run 25), not implemented yet. Tests include `level1/module_component_callsub`, `level1/callsub_missing_initialized` and `level1/callsub_error_appstart`. [Dynamic call probes](spec/level1.md#callsub-and-subexists). |

## Strings

| Feature | Status | Notes |
| --- | --- | --- |
| Literals `"…"`, also over several lines; `QUOTE`, `CRLF`, `TAB` | ✅ | no escape sequences, as in B4X; [level0.md](spec/level0.md#strings) |
| Smart strings `$"…${x}…"$` | ✅ | test `smart_string_format`. There is no escape for a literal `${` or `"$`, as in B4J: a `\` or `$` before `${` is an ordinary character, doubled braces and anything before `"$` are refused, and concatenation inside a placeholder writes the delimiters (recording run 24: `smart_literal_open_backslash`, `smart_literal_open_dollars`, `smart_literal_open_concat`, `smart_literal_close_concat`; `smart_literal_open_double`, `smart_literal_close_double`, `smart_literal_close_backslash`, `smart_literal_close_dollars`, negative). |
| Formatters `$1.2{x}` (number) and `$xml{x}` | ✅ | |
| Formatters `$date{}`, `$time{}`, `$datetime{}` | ❌ | Level 1 (they need `DateTime`); [library research](research/level1-library.md#smart-string-datetime-formatters). Object operands recorded (run 25): `level1/smart_datetime_object`. |
| `NumberFormat`, `NumberFormat2` | ⚠️ | some doubles above 2^63 and subnormals differ in their 16th–17th digits (D3); tests `number_format_d3`, `java_exact_numbers` |
| Number to string conversion (`Log(2.7)`, `"" & x`) | ✅ | tests `number_to_string`, `java_exact_numbers` |
| `SmartStringFormatter` called directly | ❌ | not assigned to a level yet; today it is an undeclared name |

## Built-in objects

| Object | Status | Members |
| --- | --- | --- |
| `String` | 🟡 | all 18: `CharAt`, `CompareTo`, `Contains`, `EndsWith`, `EqualsIgnoreCase`, `GetBytes`, `IndexOf`, `IndexOf2`, `LastIndexOf`, `LastIndexOf2`, `Length`, `Replace`, `StartsWith`, `SubString`, `SubString2`, `ToLowerCase`, `ToUpperCase`, `Trim`. `GetBytes` only for `"UTF8"`/`"UTF-8"`. Tests `string_members` and `case_insensitive_supplementary` (supplementary case pairs and lone surrogates). `ToLowerCase` chooses final sigma by Java's word boundaries (test `lowercase_final_sigma_context`). |
| `StringBuilder` | ✅ | all 7: `Initialize`, `Append`, `Insert`, `Remove`, `Length`, `ToString`, `IsInitialized`. Test `string_builder`. |
| `List` | ⚠️ | all 18: `Initialize`, `Initialize2`, `IsInitialized`, `Add`, `AddAll`, `AddAllAt`, `InsertAt`, `Get`, `Set`, `RemoveAt`, `Clear`, `Size`, `IndexOf`, `SubList`, `Sort`, `SortCaseInsensitive`, `SortType`, `SortTypeCaseInsensitive`. `SortType` on a list with several different problems can name another cause (D4), a sort that raises leaves the list as it was, not partly sorted (D5), and a list of plain values sorted by a field their JDK class declares raises `NoSuchFieldException`, where B4J sorts by a public one or raises `InaccessibleObjectException` for a private one (D7). Tests `list_members`, `list_add_all_empty`, `list_from_2d_array`, `list_stale_sublist`, `list_sort_type_errors`, `list_sort_type_class_fields`, `list_sort_type_initialized`, `sort_type_order_d4`, `sort_partial_d5`, `case_insensitive_supplementary` (both case-insensitive sorts). |
| `Map` | ✅ | all 13: `Initialize`, `IsInitialized`, `Put`, `Get`, `GetDefault`, `Remove`, `ContainsKey`, `Clear`, `Size`, `Keys`, `Values`, `GetKeyAt`, `GetValueAt`. Tests `map_members`, `map_order`, `map_get_key_at`. A List key compares by its contents (test `list_as_map_key`); a Map key by identity (test `map_as_map_key`). Setting an existing key during For Each completes and `Values` shows the new value, as in B4J (recording run 24: `map_keys_set_in_for_each`, `map_values_set_in_for_each`). Adding or removing a key during For Each raises `ConcurrentModificationException` at the next item, as in B4J (recording run 24: `map_keys_add_in_for_each`, `map_keys_remove_in_for_each`, `map_values_add_in_for_each`, `map_values_remove_in_for_each`). A key added at the last item and `Clear` follow the same rule (recording run 25: `map_keys_add_at_last_in_for_each`, `map_keys_clear_in_for_each`). |
| Arrays | ✅ | `Length` |
| `Type` records | ✅ | `Initialize`, `IsInitialized`, fields |
| `Exception` (`LastException`) | ✅ | `Message`, `IsInitialized`; the innermost cause of what was caught (test `list_sort_type_errors`); JDK message details are recorded (run 25): see the `Try` row |
| `Bit` | 🟡 | 11 of the 13 in the reference: `And`, `Or`, `Xor`, `Not`, `ShiftLeft`, `ShiftRight`, `UnsignedShiftRight`, `ToHexString`, `ToBinaryString`, `ToOctalString`, `ParseInt`. Missing: `ArrayCopy`, `InputStreamToBytes`, and the `Long` variants the runtime also has (`AndLong`, `ParseLong`, `ToHexStringLong`…). Test `bit_functions`. |
| `DateTime` | ❌ | Level 1; [library research](research/level1-library.md#datetime-parsing-and-formatting). Literal pattern validation recorded (run 25): `level1/datetime_invalid_patterns`. Default zone, `Now` and `TimeParse`'s "today" recorded (run 25), under the [test contract](compatibility-testing.md#machine-dependent-values): `level1/datetime_default_zone`, `level1/datetime_now_relations`, `level1/datetime_timeparse_today`. |
| `Regex` | 🟡 | all 10: `IsMatch`, `IsMatch2`, `Replace`, `Replace2`, `Split`, `Split2`, `Matcher`, `Matcher2`, `CASE_INSENSITIVE`, `MULTILINE`. Java's regular expressions, on FerroBASIC's own engine reproducing JDK 19's `java.util.regex` (`crates/interp/src/java_regex/`): syntax, flags, matching order, captures, replacement templates (`$n`, `${name}`, `\`), `Split`'s empty fields and every `PatternSyntaxException` message. Not supported yet, refused when the pattern compiles (`ferro.NotSupportedError`): the `UNICODE_CHARACTER_CLASS` (256, `(?U)`) and `CANON_EQ` (128, `(?c)`) flags, Unicode scripts, blocks and binary properties (`\p{IsLatin}`, `\p{InGreek}`, `\p{IsAlphabetic}`), the `\p{java…}` properties that need more than the general category, `\N{name}`, `\X` and `\b{g}`. Backtracking nested deeper than Java's stack allows raises `StackOverflowError` at a fixed depth (D11). Invalid literal patterns fail at run time (recording run 25: `level1/regex_invalid_literal`). JDK 19's rules on the recording machine *(open, L1L11)*: `level1/regex_word_classes`, `level1/regex_dot_line_terminators`, `level1/regex_dollar_final_newline`, `level1/regex_case_insensitive`, `level1/regex_groups_backrefs`, `level1/regex_split_trailing`, `level1/regex_possessive`. |
| `Matcher` | 🟡 | all 7: `Find`, `Group`, `GroupCount`, `Match`, `GetStart`, `GetEnd`, `IsInitialized`. A group that did not take part is `Null` with start and end -1; reading a group before a match raises `IllegalStateException`, and an uninitialised Matcher `Object should first be initialized (Matcher).` Converting a Matcher to or from another type (`Object`, `String`, `Log(m)`) is refused: what B4J does is not known yet. Tests `level1/regex_groups_backrefs` *(open)*, `crates/interp/tests/regex.rs`. |
| `Timer` | ❌ | Level 1 (needs events). A missing or mismatched handler builds and ends the program at the first tick (recording run 25: `level1/timer_missing_tick`, `level1/timer_bad_tick_signature`). |
| `File`, streams, `TextReader`/`TextWriter` | ❌ | Level 3 |

## Keywords and functions

| Group | Status | Members |
| --- | --- | --- |
| Constants | ✅ | `True`, `False`, `Null`, `CRLF`, `TAB`, `QUOTE`, `cPI`, `cE` |
| Output | 🟡 | `Log`, `LogError`, `LogDebug` (prints nothing, as in a release build; test `log_debug`). Missing: `LogColor` (not assigned to a level yet). |
| Maths | ✅ | `Abs`, `Sqrt`, `Power`, `Floor`, `Ceil`, `Round`, `Round2`, `Logarithm`, `Max`, `Min`, `Sin`, `Cos`, `Tan`, `ASin`, `ACos`, `ATan`, `ATan2`, and the degree variants `SinD`, `CosD`, `TanD`, `ASinD`, `ACosD`, `ATanD`, `ATan2D`. Test `math_builtins`. |
| Numbers and characters | ✅ | `NumberFormat`, `NumberFormat2`, `IsNumber`, `Asc`, `Chr`. Test `chars_and_ints`. |
| Random numbers | ✅ | `Rnd`, `RndSeed`; a seeded sequence matches B4J. Test `random_seeded`. |
| Collections | ✅ | `Array`, `CreateMap` |
| Types | ⚠️ | `GetType` gives B4J's names for primitives, boxes, `String`, `List`, `Map` and records (test `record_get_type`); other values differ *(open)* |
| Program | 🟡 | `ExitApplication`, `ExitApplication2`. Missing: `StartMessageLoop`, `StopMessageLoop` (see [OD2](roadmap.md#m2-owner-decisions)). Stop ordering is recorded (run 25): tests `level1/message_loop_stop_between_posts` and `level1/message_loop_stop_before_posts`. Test `exit_code`. |
| Errors | 🟡 | `LastException`. Missing: `ThrowException` (not assigned to a level yet). |
| Conversions | ❌ | `BytesToString`, `CharsToString`: Level 1; [library research](research/level1-library.md#bytestostring-and-charstostring). Sentinel length and invalid decoding recorded (run 25): `level1/bytes_length_rest`, `level1/bytes_invalid_sequences`. |
| Process environment | ✅ | `GetEnvironmentVariable(Key, Default)`, `GetSystemProperty(Key, Default)`, `SetSystemProperty(Key, Value)`, `IsDevTool(ToolName)` ([library research](research/level1-library.md#environment-system-properties-and-product-identity)). Names match whatever their case, as on Windows, on every host (owner decision, run 25). Recorded: `level1/environment_test_variables`, `level1/environment_name_case`, `level1/system_property_fixed`; probes `level1/system_property_set`, `level1/is_dev_tool`. The default time zone is `TZ` when it has a fixed offset, with the ID Java gives it (`UTC`, `Etc/GMT+3`, `GMT+3`; `UTC-3` is `GMT+03:00`), else the system's when it has one (`docs/spec/cli.md`, "The machine a program sees"). Any other zone, a named one (`Europe/Rome`) or one FerroBASIC cannot read (Windows without `TZ`), is refused: what depends on it, `user.timezone` included for an unreadable one, stops at run time with `ferro.NotSupportedError`, as its DST is not known yet ([L1L9](open-questions.md#level-1-library)). The locale comes from `LC_ALL`/`LC_MESSAGES`/`LANG` (deviation D10). A property the JVM defines from its runtime or the machine (`java.version`, `os.name`, `user.home`, …) that the program has not set stops it at run time (`ferro.NotSupportedError`); any other unset name gives the default. The trailing arguments cannot be left out yet: optional parameters are not supported. |
| Initialization keywords | ❌ | `Initialized`, `NotInitialized`: Level 1; [library research](research/level1-library.md#initialized-and-notinitialized). Argument binding recorded (run 25): `level1/initialized_array`, `level1/initialized_wrapped_object`, `level1/initialized_record`. |
| Dynamic calls and events | ❌ | `CallSub*`, `CallSubDelayed*`, `SubExists` (Level 2), `Sender`, `Me` (Level 1) |
| Resumable subs | ❌ | `Sleep`, `Wait For`: Level 2 |
| UI | ❌ | `Density`, `DipToCurrent`: Level 4 |

## Directives and attributes

| Feature | Status | Notes |
| --- | --- | --- |
| `#Region` / `#End Region` | ✅ | ignored, as in B4X |
| Project attributes (`#CommandLineArgs:`, `#MergeLibraries:`…) | ✅ | parsed and kept; Level 0 ignores them, except as listed in [cli.md](spec/cli.md) |
| Conditional compilation `#If` / `#Else` / `#End If` | ❌ | not assigned to a level yet; a precise diagnostic |
| Inline Java (`#If Java`) | ❌ | Level 3 |

## Running programs

| Feature | Status | Notes |
| --- | --- | --- |
| Interpreter: `ferro run` | ✅ | [cli.md](spec/cli.md) |
| Standalone executable for the current machine: `ferro bundle` | ✅ | Linux, Windows, macOS; programs run at interpreter speed |
| Uncaught runtime errors | 🟡 | the program stops with exit code 1 and the error type; B4J's exact output and exit code are *(open)* |
| JVM backend: real B4J projects unchanged | ❌ | M3 |
| Native and WebAssembly backends, microcontrollers | ❌ | M4, M5 |
| REPL: `ferro repl` | ✅ | persistent statements, expressions, Subs and Types; terminal line editing and bounded in-memory multiline history; [tutorial](tutorial.md#9-the-interactive-repl); [deferred improvements](spec/cli.md#deferred-repl-improvements) |
| Language server | ✅ | `ferro lsp`: Level 0 diagnostics for open buffers; [setup and project limitations](language-server.md); other editor features are deferred |
| Formatter | ❌ | planned, not scheduled; `ferro fmt` is reserved |

## Keeping this page current

A pull request that adds or changes a feature updates its row here.
`crates/hir/tests/language_support.rs` checks that every built-in the compiler
knows, and every construct it reports as belonging to a later level, is named
on this page.
