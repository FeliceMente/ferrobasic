# Language specification — Level 0

Level 0 covers single-module console programs, like a B4J non-UI app: enough
for algorithms, tests and the REPL, with no UI, no classes and no events.

- Grammar: [level0.ebnf](level0.ebnf).
- Built-in keywords and library members: [level0-builtins.md](level0-builtins.md).
- How programs are run and built: [cli.md](cli.md).
- Where each rule comes from: [../research/level0-semantics.md](../research/level0-semantics.md).

The source of truth remains the conformance corpus recorded from the original
toolchain. Rules marked *(open)* are not settled. Implement them as stated, keep
them in one place so a recording can change them, and do not add tests that
depend on them, except pending ones.

## Language levels

| Level | Contents | Milestone |
| --- | --- | --- |
| 0 | Code module, `Sub`, `Dim`/`Private`/`Public`, primitive types, `String`, arrays, `Type`, `If`, `Select`, `For`, `For Each`, `Do`, `Try`/`Catch`, `List`, `Map`, `Log`, smart strings | M0–M1 |
| 1 | Classes (`Class_Globals`, `Initialize`, `Me`), multiple modules, `IsInitialized`, name-bound events | M2 |
| 2 | `Sleep`, `Wait For`, resumable subs, `CallSubDelayed` | M2 |
| 3 | Platform libraries, Java and native interop | M3+ |
| 4 | UI and layouts | M6 |

## Sample program

Level 0 must run this program (`tests/conformance/level0/prices_map.bas`):

```vb
Sub Process_Globals
    Private Prices As Map
End Sub

Sub AppStart (Args() As String)
    Prices.Initialize
    Prices.Put("coffee", 1.2)
    Prices.Put("croissant", 1.5)
    Dim Total As Double = 0
    For Each K As String In Prices.Keys
        Total = Total + Prices.Get(K)
    Next
    If Total > 2 Then Log("Big breakfast")
    Log($"Total: ${Total}"$)
End Sub
```

## Program structure

- A program is one code module: the members of the main module of a B4J
  non-UI project.
- `Sub Process_Globals` declares module variables. The main module must have
  one, even an empty one: B4J refuses to build it otherwise ("Sub
  process_globals is missing", recorded). It runs once,
  before anything else. Statements there run too. An undeclared `For`
  counter there is a module variable, an `Int`: other Subs read it, and
  their own undeclared counters of that name are the same variable
  (recorded). A `For Each v As T` variable there is a module variable of
  type `T` the same way (recorded). Every declaration of a name there, a
  `Dim`, a counter or a `For Each`, declares the same module variable, and
  must agree on its type, in source order: B4J refuses a later one that
  does not ("Current declaration does not match previous one", recorded).
  With the same type, declarations of a name there are one variable,
  whichever kinds and in any order (recorded). A counter over a name that
  a `Dim` declared is that variable, whatever its type. A `Dim` there
  cannot have a Sub's name (B4J: "Variable name cannot be the same as a
  sub name", recorded), but a loop variable may, there or in any Sub
  (recorded): an undeclared counter or a `For Each v As T`, as a typed
  `For v As T` with a Sub's name is an error (B4J: "Regular variable
  followed by '=' expected", recorded). Every use of such a name in an
  expression, bare, with arguments or as a statement, calls the Sub,
  whatever the loop variable's type, and assigning it is an error,
  wherever it is (recorded). Otherwise the name is a loop variable like
  any other, which the first loop over it in a Sub or in `Process_Globals`
  declares: every `For`, and every `For Each v As T`, may loop over it, one
  after the other, nested, three deep, from another Sub over a loop
  variable of `Process_Globals`, and of any type its variable has; nested,
  they share it (recorded: the `*_named_like_sub*` tests). A `For` counts
  with a number as any `For` does (B4J: "Loop iterator should be a
  numeric variable", recorded), and as the variable's type: after a
  `For Each v As Double`, in `Double` steps (recorded). A `For` first
  declares it an `Int`, so a later `For Each v As T` of another type is
  an error (B4J: "Current declaration does not match previous one",
  recorded); FerroBASIC applies this to any name a `For` declares, and to
  a later `Dim` or typed `For` of another type too, as declarations are
  taken in source order, as B4J does for an ordinary name (recorded:
  `for_each_other_type_after_counter`, `dim_other_type_after_counter`,
  `typed_counter_other_type_after_counter`). A `For Each` without `As` over it is an error wherever it is,
  first or not (B4J: the same message, recorded). After a refused loop
  over it, the program has an error already, and the loops after it are
  not judged. A
  `For Each v As T` of a Sub may have the name of a Sub and of a module
  variable of type `T`, and with another type it is an error as for any
  other name (recorded). In `Class_Globals`, a `Dim` with a Sub's
  name is *(open)*. A loop variable of `Process_Globals` cannot be named
  `Bit` (B4J's compiler fails, recorded); named like a `Type` it builds
  (recorded), and like a keyword or
  built-in it is *(open)*, and so is `For i As T` there: declare `i`
  with `Dim` and loop without `As`. All of this is only for the main module:
  in `Class_Globals` a loop must use a variable declared with `Dim`,
  without `As`.
- `Sub AppStart (Args() As String)` is the entry point. It is called after
  `Process_Globals` with the command-line arguments. The program ends when
  `AppStart` returns, with exit code 0.
- A program without `Process_Globals` or `AppStart` is rejected with a
  diagnostic.
- `ExitApplication` / `ExitApplication2(code)` end the program at once.
- **Nesting limit:** statements and expressions may nest at most 1000 levels
  deep in a Sub, counting each operator of a chain such as `1 + 1 + ...` and
  each member access of `s.Trim.Trim...` as a level; smart strings may nest
  100 deep. Deeper code is a compile error, one per Sub, instead of a crash.
  B4J's own limit (javac's) is *(open)*.
- A line continuation ` _` may be followed by a comment, with or without a
  space before the `'` (` _ ' comment`, ` _' comment`, recorded).
- `#Region` / `#End Region` lines are trivia. Project attributes (`#Name: value`)
  are parsed and kept. Level 0 ignores them, except as listed in [cli.md](cli.md).
- Unsupported constructs get a diagnostic naming the construct and the level
  that adds it. Examples are `Class_Globals`, `Wait For`, `Sleep`, `#If`,
  inline Java (`#If Java`), and a library other than the core one. A
  construct no level adds yet says so: type tests (`x Is T`). Each gets one
  error, without follow-on errors.

### Keywords as names

`In` and `Each` are contextual keywords. Both can name local and module
variables, parameters, Subs, and typed or untyped `For Each` variables
(recordings `contextual_in`, `keyword_name_each`, and run 22's
`keyword_name_in_*` and `keyword_name_each_*`). A counted loop
`For In = …` builds (recording `keyword_name_in_for`). In the untyped
`For Each = …` probe, B4J reports `Each` as undeclared when the body reads
it (recording `keyword_name_each_for`). Recording run 23 shows that B4J
also refuses `For Each = …` after `Dim Each As Int`, with a syntax error at
`=` (`keyword_name_each_for_predeclared`), and `For Each As Int = …`, where
the body's read of `Each` is reported as undeclared
(`keyword_name_each_for_typed`). `Each` is never a counted-loop variable.
FerroBASIC parses `For Each` as a collection-loop header and refuses all
three with syntax errors.

B4J refuses `Step`, `To`, `Type` and `Until` as local variable names, and,
in recording run 24, `Case`, `Continue`, `Else`, `End`, `Exit`, `Next`,
`Private`, `Public`, `Return` and `Select` (`keyword_name_case` and the
others). `End` and `Next` are refused at the `Dim`, and `Dim Select` opens a
`Select` block; the other seven are refused only where the program reads
them. In recording run 25, a `Dim` alone of `Private` or `Public` is
refused too (`keyword_name_private_dim_only`, `_public_dim_only`), and one
of `Case`, `Continue`, `Else`, `Exit` or `Return` builds
(`keyword_name_case_dim_only` and the others).
FerroBASIC builds a `Dim` of one of those five alone, with `As` and a
value, in a Sub, and refuses a read of them, where B4J refuses it, though
with its own syntax errors. It refuses the other nine at the
declaration, and the five in shapes and positions no
recording covers: a `Dim` of several variables, a `Dim Const`, a `Dim`
without a value or without `As`, after a single-line `If … Then`, with
`Private` or `Public`, or in `Process_Globals`
([open questions](../open-questions.md)).

## Types

| Type | Representation | Default value | JVM | LLVM |
| --- | --- | --- | --- | --- |
| Boolean | true/false | `False` | `boolean` | `i1` (`i8` in memory) |
| Byte | signed 8-bit | 0 | `byte` | `i8` |
| Short | signed 16-bit | 0 | `short` | `i16` |
| Int | signed 32-bit | 0 | `int` | `i32` |
| Long | signed 64-bit | 0 | `long` | `i64` |
| Float | IEEE 754, 32-bit | 0 | `float` | `float` |
| Double | IEEE 754, 64-bit | 0 | `double` | `double` |
| Char | UTF-16 code unit | `Chr(0)` | `char` | `i16` |
| String | immutable UTF-16 text | `""` | `java.lang.String` | pointer to a refcounted runtime string |
| Object | any value or `Null` | `Null`; `Dim o As Object` with no value, local or module variable, and an `Object` field of a `Type` when `Initialize` runs give a new `java.lang.Object`, which prints as `java.lang.Object@<hash>`, compares by identity and converts to a number with a `NumberFormatException` (recorded: `object_dim_default`, `object_dim_global_default`, `local_dim_resets_module_object`, `record_object_field_default`, `object_plain_identity`, `object_plain_to_number`) | `Object` | pointer with a type header |
| List, Map | reference to a collection, uninitialised by default | uninitialised | wrapper | runtime object |
| arrays `T()` | fixed size, zero-based, any rank | per element | `T[]` | runtime object |
| `Type` records | reference to an object with fields | an object whose fields hold Java defaults (0, `False`, `Null` for String and objects); `Initialize` then sets B4X's defaults (`""`, fresh uninitialised List/Map) and makes `IsInitialized` True. Fields can be read and written before `Initialize`. | class | runtime object |

- Primitives (the numbers, `Boolean`, `Char`) are copied on assignment and
  when passed. Everything else, `String` included, copies the reference.
- `Object` holds a boxed value. The box remembers its type: `Int` 1 and
  `Double` 1 stored in a `Map` are different keys. Which boxed type a numeric
  literal gets is recorded: an integer literal that fits is an `Int`, a
  larger one a `Long`, a hex one up to `0xFFFFFFFF` an `Int`, and a real
  literal a `Double` (`literal_boxed_type`, `decimal_literal_over_int`,
  `hex_literal`).

## Declarations and scope

- `Const` after `Dim`, `Private` or `Public` (in any letter case) makes
  every name of the statement a constant, in `Process_Globals` or in a Sub,
  of any type, `List`, `Map` and arrays included, with any expression as
  its value (recorded). Each must be given its value there (B4J: "Const
  variable must be set in the declaration line.", recorded). Without `As`
  it is a `String` (recorded), as a `Dim` without `As` is (recorded:
  `dim_without_as`). Its value is
  computed where it is declared, in order, as a `Dim`'s: a module variable
  initialised from a constant declared after it reads `0` (recorded).
  A `Const` array with bounds must be given its value too (recorded).
  Assigning a constant, an item of a constant array or a field of a
  constant record is an error, and so are a `For` over an `Int` constant
  and a `For Each v As Int` in a Sub over a module one (B4J: "Cannot
  modify Const variable.", recorded); calls that change a `List` or `Map`
  constant's contents are not (`Set`, `Put`, recorded). A `Dim` in a Sub
  with a module `Int` constant's name, with a value, is an error (B4J:
  "Cannot redeclare a const variable.", recorded). In `Process_Globals`,
  two declarations of a name, with no other declaration of or loop over
  it there, are one variable, each setting its value in turn (recorded):
  a `Const` of an `Int` or a `String` with a literal value, then a `Dim`
  of its type, with a value or not, a statement of `Process_Globals` or of
  an `If` there, which a Sub may then assign (`const_dim_after*`); an
  `Int` `Dim`, then a `Const`, which cannot be assigned
  (`const_after_dim_assign`); and two `Const`s of an `Int` (`const_twice`),
  the last two with literal values and statements of `Process_Globals`
  itself. Assigning one of two `Const`s, assigning any of them in
  `Process_Globals`, a loop over them or an item of them is *(open)*, so a
  compile error, reported once. A
  constant may be a `Select Case` label (recorded). Any other loop over a
  constant or declaration again of its name is *(open)*, so a compile
  error. After a declaration again in `Process_Globals` refused so, the
  program has an error already: the uses of the name are refused with no
  error of their own, wherever the Subs are.
- `Dim`, `Private` and `Public` in a Sub all declare a local. In
  `Process_Globals` they declare module variables. `Private` and `Public` only
  matter with several modules (Level 1).
- A local `Dim` or `For Each v As T` with a module variable's name and
  type is that module variable, and re-executing the `Dim` resets it
  (recorded). With another type B4J refuses it ("Current declaration does
  not match previous one", recorded). An undeclared `For` counter of that
  name is the module variable; a `For i As T` of that name in a Sub is
  *(open)*, so a compile error. A local `Dim` cannot have a Sub's name
  (B4J: "Variable name cannot be the same as a sub name", recorded); a loop
  variable may, and its uses mean the Sub (recorded, see "Program
  structure").
- A parameter cannot have a module variable's name (B4J: "Parameter name
  cannot hide global variable name", recorded).
- Forms: `Dim x As Int = 5`; `Dim a = 1, b = 2 As Int`; `Private i, j, k As Int`.
  A name without `As` takes the type of the next `As` to its right in the same
  statement.
- With no `As` at all, the type is `String` (recorded: `dim_without_as`).
- Arrays: `Dim a(10) As Int`, `Dim m(3, 4) As Double`. The bounds are
  expressions, evaluated when the `Dim` runs. `Dim a() As Int` is an empty array.
- **Scope is the whole Sub.** Every local is hoisted to the top of its Sub and
  is visible from any statement in it, whatever block declares it. Each time a
  `Dim` statement executes, its variables are reset: to the initialiser if
  there is one, otherwise to the default value. For `List`, `Map`, arrays and
  `Type` records this means a fresh object.
- An untyped `For Each` in `Process_Globals` may declare an Object variable
  with a Type's name; value uses read the variable and type positions still
  resolve the Type (recording run 21: `process_globals_for_each_untyped_named_like_type`).
- A `For Each` collection must be an array of rank one, a List or an iterable
  such as `Map.Keys` / `Map.Values`. A statically typed Object is refused,
  even before runtime (recording run 21: `for_each_over_non_collection_object`).
- Locals start at their default value on every call.
- The counter of `For i = …` is implicitly declared as `Int` if it was not
  declared before. A name that nothing in the Sub or the module declares,
  and that is not a Sub, a built-in or a `Type`, is declared by an
  assignment to it, as a `String` (recorded: `undeclared_variable`,
  `undeclared_variable_type`); with a `Dim` or a loop of
  it anywhere in the Sub, the hoisted declaration is that variable. In
  `Process_Globals` an assignment of an integer declares a module `String`
  (recording run 25: `process_globals_undeclared_assign`), when it is the
  first assignment of the name there; one of another value, after a read
  of the name there or a loop over it, to a built-in name (`Long`, `Bit`,
  `IIf`, `Array`, …), or after a first one that declares nothing, is *(open)*, so an error. Reading a name nothing
  declares or assigns is a compile error, in a Sub and in `Process_Globals`
  ("undeclared variable `x` is used before it was assigned any value",
  B4J's words; recording run 24: `undeclared_read_*`,
  `process_globals_undeclared_read`).
- Two declarations of the same name in one Sub: *(open)*. Provisionally they
  are allowed if the types match, and rejected otherwise.

## Conversions

Implicit conversions become explicit `Convert(from, to)` nodes in the MIR.
The distinction between a numeric or String source and an Object source is
preserved: a direct String-to-Long conversion still parses a Double.

| From → to | Rule |
| --- | --- |
| number → wider number | Java widening. Exact for Byte/Short/Int → Int/Long/Double, Float → Double and every integer → Float/Double whose value fits the mantissa; otherwise rounded to nearest (Int 16777217 → Float 16777216, Long 9007199254740993 → Double 9007199254740992). |
| number → narrower integer | Java narrowing. Double → Int truncates toward zero (recorded: `double_to_int_assign`); out-of-range values follow Java rules (NaN → 0, saturating). Long → Int keeps the low 32 bits. |
| number → String | `NumberToString`, see below |
| Boolean → String | `true` / `false` (lower case) |
| String → number | parsed as a Java `double` literal, then narrowed. An unparsable string raises `NumberFormatException`. |
| String → Boolean | only `"true"` / `"false"` (case-sensitive), else a runtime error |
| String → Char | first character, or `Chr(0)` for an empty string |
| Object → number | A number box converts to any numeric type. Anything else converts through `String.valueOf`: `Long.parseLong` for Long, `Double.parseDouble` followed by narrowing for other numeric types. Thus "1.5" raises NumberFormatException for Long but gives 1 for Int; Null ("null"), a List, a Boolean or a new Object also raise, while a Char "7" is 7 (recording run 21). |
| Object → Boolean | Preserve a Boolean; otherwise parse `String.valueOf(o)` as exactly "true" or "false", else raise RuntimeException: `Cannot parse: <text> as boolean` (recorded: `object_number_to_boolean`). |
| Object → Char | Preserve a Char; otherwise take the first UTF-16 code unit of `o.toString()`, or Chr(0) for empty text. Null raises NullPointerException. A boxed number 65 gives "6" (recorded: `object_number_to_char`; runtime source for empty/null). |
| Object → other type | Unbox or rewrap; an incompatible value raises ClassCastException. |
| List, Map, StringBuilder, Exception → Object | the Java object the wrapper holds (`AbsObjectWrapper.getObject`): an uninitialised one raises `RuntimeException: Object should first be initialized (List).` when it is assigned or passed as an `Object` (recorded: `level1/initialized_wrapped_object`, `boxed=error`; where it raises: *(open)*, `level0/uninitialized_list_to_object`). Compared with `=` or `<>` as an Object, it is not converted: an uninitialised one equals `Null` *(open)*, `level0/uninitialized_list_compare_null`. |
| Null → String | the text `"null"`, also when assigned, passed or returned as a String: B4J compiles `s = Null` to `_s = BA.ObjectToString(Common.Null)` (generated code, recorded). A String that is null (an unset record field) stays null. |
| any other value → String | `BA.ObjectToString` (Java `String.valueOf`): B4X compiles `Log(LastException)` and `"e: " & LastException` this way (generated code) |

### Number to string

This is observable behaviour and must match exactly:

- `Byte`, `Short`, `Int`, `Long`: plain decimal, `-` for negatives.
- `Double`: the shortest decimal that reads back as the same double, in Java
  `Double.toString` format (JDK 19 and later), and then a trailing `.0` is
  removed:
  - plain notation when 1e-3 ≤ |x| < 1e7: `2.7`, `3` (not `3.0`), `0.001`;
  - otherwise `d.dddE±n` with at least one digit after the point: `1.0E7`,
    `1.0E-4`, `1.2345E10` (the `.0` before `E` stays);
  - `NaN`, `Infinity`, `-Infinity`, and `-0.0` → `-0`.
- `Float`: widened to Double first, so `1.1` as a Float prints `1.100000023841858`.

## Operators

From lowest to highest precedence.

| Level | Operators | Notes |
| --- | --- | --- |
| 1 | `Or` | short-circuit (recorded: `And` binds tighter) |
| 2 | `And` | short-circuit |
| 3 | `=` `<>` `<` `>` `<=` `>=` | bind tighter than `And` and `Or` (recordings `precedence_and_less`, `precedence_or_equal`, `precedence_logical_equal`). B4J refuses chains such as `a < b < c` and `If a = b = c Then` (recordings `chained_comparison_less`, `chained_comparison_equal`). |
| 4 | `&` | binds tighter than comparisons; an operand holding an arithmetic operator (`+ - * / Mod`) or a negation needs parentheses (a syntax error otherwise, as in B4J) |
| 5 | `+` `-` | |
| 6 | `*` `/` `Mod` | |
| 7 | unary `-` | |

- `Not(x)` is a function. Bitwise operations are the `Bit` functions; there are
  no bitwise operators.
- **Arithmetic type**: if both operands are integers, the result is the wider of
  `Int` and `Long` (`Byte` and `Short` widen to `Int`), with Java wrap-around on
  overflow. If either operand is `Float` or `Double`, the result is `Double`.
  A String operand of `+ - * Mod` is parsed as a number.
- `/` **always returns Double**, even for two integers: `55 / 10` is `5.5`.
- `Mod` is the Java remainder: its sign follows the dividend (`-1 Mod 24` is `-1`).
- Integer division by zero (`Mod`) raises `ArithmeticException`. Double
  division by zero gives `Infinity` or `NaN`.
- `&` converts both sides to String and concatenates. `"x" & 1 + 2`,
  `1 + 2 & "x"`, `"x" & 6 / 2` and `"x" & -1` are errors: write
  `"x" & (1 + 2)`.
- Comparisons:
  - `=` and `<>`: the left operand decides. A number on the left compares
    numerically, as Double, converting a String on the right; a String on
    the left compares as Strings, by value and case-sensitive (recorded:
    `mixed_compare_number_left`, `mixed_compare_string_left`);
  - `<`, `>`, `<=` and `>=` always compare numbers, as Double: a String
    operand is parsed, so `"a" < "b"` raises `NumberFormatException`
    (recorded: `string_compare_less`); a Boolean or a Char operand is an
    error (recorded: `boolean_less`, `char_string_compare`,
    `char_less_char`, `string_less_boolean`); an `Object` next to a String
    is parsed too (recorded: `string_less_object`);
  - `x = Null` / `x <> Null` test for null; with an `Int` on the left, the
    `Null` is converted as its text, `"null"`, which raises
    `NumberFormatException` (recorded: `null_number_compare`), and with
    every other number type too (recorded: `double_eq_null`,
    `long_eq_null`, `number_types_eq_null`);
  - recording run 24: `b = Null` builds and raises a `RuntimeException`
    ("Cannot parse: null as boolean"), `c = Null` a
    `NullPointerException`; `Null = b`, `Null = c` and `Null = n` (an
    `Int`) raise a `NullPointerException`; `<` with `Null` on either side
    of an `Int` or a `String` parses `"null"`: a `NumberFormatException`.
    The neighbouring shapes (`<>`, `>`, `<=`, `>=`, another number type)
    are *(open)*, so errors;
  - comparisons do not chain: `a < b < c` and `If a = b = c Then` are
    errors (recorded: `chained_comparison_less`,
    `chained_comparison_equal`), while `x = a = b` assigns one comparison;
  - a Char `=` an `Int` converts the `Int` to a Char, the first character
    of its text, so `"A" = 65` is `False` (recorded: `char_number_compare`),
    and so does a `Long`, `Short`, `Byte` or `Double` (recorded:
    `char_eq_long`, `char_eq_double`), and a `Float` through its object's
    text, `Float.toString` (recorded: `char_eq_float`); the number on the
    left is an error (recorded: `number_eq_char`).

## Statements

- **`:`** separates statements exactly like a line break. After a single-line
  `If c Then a : b`, only `a` is conditional.
- **`If`**: single line `If c Then s [Else s]`, or the block form with `Else If`
  (two words) and `Else`.
- **`Select expr`**, also written `Select Case expr` (recorded:
  `select_case_synonym`): each `Case` holds a list of expressions. The scrutinee
  is evaluated, then every `Case` value, in order, then they are compared
  in order (recorded: `case_values_evaluated`).
  - Numbers match by numeric value (as Double), also when an `Object` holds
    the number; other values match with `equals` on the boxed values, so
    String "1" does not match `Case 1`. If an `Object` scrutinee holds a
    number, a case that is not a number raises `ClassCastException` (`Null`:
    `NullPointerException`), and a `Null` scrutinee raises
    `NullPointerException`. With a Char
    scrutinee the cases are converted to Char (`Select Txt.CharAt(i)` with
    `Case "A"`, from the booklet).
  - The first matching `Case` runs, then control leaves the `Select`; there is no
    fall-through. `Case Else` runs if nothing matched.
  - There are no ranges. `Select True` with `Case cond` is the idiom for conditions.
- **`For i = a To b [Step s]`**:
  - `a`, `b` and `s` are evaluated once, before the first iteration
    (recorded: `for_limit_evaluated_once`): `s` first, then `b`, then `a`,
    which is assigned to `i` last (recorded: `for_evaluation_order`), so `s`
    or `b` reading `i` reads its value before the loop;
    `s` defaults to 1;
  - the loop runs while `i <= b` (positive step) or `i >= b` (negative step);
  - after `Next`, `i` is incremented by `s`;
  - after the loop, `i` holds the first value past `b`, or `a` when the
    loop never ran (recorded: `for_counter_after_loop`).
- **`For Each x [As T] In c`**: iterates arrays, `List`, `Map.Keys` and
  `Map.Values` in order (insertion order for a `Map`). A `List` that grows
  while it is iterated is iterated over the items it had when the loop
  began (recorded: `list_modified_in_for_each`). A `Map` that gains or
  loses a key while its `Keys` or `Values` are iterated raises
  `ConcurrentModificationException` at the next item, and setting an
  existing key's value completes (recorded: `map_keys_add_in_for_each`,
  `map_keys_set_in_for_each` and the others); an addition at the last item
  and `Clear` during the loop are *(open)* (see
  [level0-builtins.md](level0-builtins.md), `Map`). Without `As`, the
  loop declares `x` an `Object`: over a name nothing declared before it, in source order, it
  declares it (recorded: `for_each_untyped_undeclared`), and a later `Dim`
  of another type is an error (B4J: "Current declaration does not match
  previous one", recorded: `for_each_untyped_declared_after`); over a
  local `Object` declared before it, by a `Dim` or a typed loop, over a
  parameter `Object`, and over a module variable `Object`, from a Sub, it
  loops with it (recorded: `for_each_untyped_object`,
  `for_each_untyped_after_typed_object`, `for_each_untyped_param_object`,
  `for_each_untyped_module_object`, `for_each_untyped_pg_loop_object`);
  over a local, a parameter or a module variable of another type it is an
  error, in `Process_Globals` too, and so it is after an assignment of the
  name, which declares a `String`, or a read of it (recorded:
  `for_each_untyped_local`, `for_each_untyped_other_type`,
  `for_each_untyped_parameter`, `for_each_untyped_module_variable`,
  `process_globals_for_each_untyped`, `for_each_untyped_assigned_before`,
  `for_each_untyped_read_before`). With a later `Dim` of the name as an
  `Object` it builds, one variable, and a `Dim` with no value gives a new
  `Object`; so it does with a later `For Each … As Object` (recorded:
  `for_each_untyped_object_declared_after`,
  `for_each_untyped_then_object_valued`,
  `for_each_untyped_then_typed_object`). Inside `Process_Globals` it builds
  over a variable `Object` declared there, by a `Dim` before or after it or
  by a typed loop, before or after it (recorded:
  `process_globals_for_each_untyped_object`,
  `process_globals_for_each_untyped_before_dim_object`,
  `process_globals_for_each_untyped_after_typed_object`,
  `process_globals_for_each_untyped_before_typed_object`); over a name
  nothing declares there, it declares a module variable `Object` that every
  Sub sees (recorded: `process_globals_for_each_untyped_undeclared`), and
  which a read before the loop already sees, as `Null` (recording run 24:
  `process_globals_for_each_untyped_read_before`; with a `Type`'s name
  too, recording run 25:
  `process_globals_for_each_untyped_named_like_type_read_before`; with
  `Long`, refused at the read: "long is not a valid identifier.",
  recording run 25:
  `process_globals_for_each_untyped_named_like_builtin_type_read_before`).
  An assignment before the loop declares a
  `String` there, which the loop's `Object` does not match (recording run
  24: `process_globals_for_each_untyped_assign_before`, refused); over a
  `Type`'s name it builds, declaring an Object variable while leaving the
  Type usable (run 21: `process_globals_for_each_untyped_named_like_type`).
  Over `Long` it is refused, "long is not a valid identifier." (recording
  run 25: `process_globals_for_each_untyped_named_like_builtin_type`), and
  over another built-in type's name it is *(open)*, so an error (pending:
  `process_globals_for_each_untyped_named_like_builtin_type_int`,
  `_string`, `_map`). A
  built-in's name is still *(open)*, so an error (a Sub's name
  follows the rules for loops named like a Sub). In `Class_Globals` a loop uses a variable declared with `Dim`.
- **`Do While c … Loop`** / **`Do Until c … Loop`**: tests before each iteration.
  `Loop While`, `Loop Until` and a bare `Do … Loop` are syntax errors.
- **`Exit`** leaves the innermost enclosing loop, **or the innermost enclosing
  `Select`** if that is closer.
- **`Continue`** jumps to the next iteration of the innermost loop.
- **`Return [expr]`** leaves the Sub. A Sub without `As` returns a
  `String`, as B4J declares it: `Return 5` builds (recorded:
  `return_value_untyped_sub`), and the call's value prints `5` (recorded:
  `untyped_sub_return_value_used`); one that returns nothing returns `""`
  (recorded: `untyped_sub_return_type`).
  `Process_Globals` and `AppStart` return nothing. A Sub with an `As` type that falls off its
  end returns that type's default value: 0, or an empty `String` (recorded:
  `typed_sub_without_return`, `typed_string_sub_without_return`).
- **`Try … Catch … End Try`** catches every runtime error raised in the `Try`
  block, including from called Subs. `LastException` then holds the innermost
  cause. `LastException.Message` is `<kind>`, then `": "` and the message when
  there is one, e.g. `java.lang.RuntimeException: Object should first be
  initialized (List).`. It is observable output; messages produced by the JDK
  itself (null dereferences, casts, indices, parsing and reflection) are
  recorded in run 25 through predicates on `LastException.Message`: the
  number-parsing texts are the JDK's, as FerroBASIC's are
  (`exception_message_number_format`), and so is a class cast's, with
  where each class is loaded (`exception_message_class_cast`). B4J's
  null-dereference, reflection and `SubString2` texts differ from
  FerroBASIC's, a known difference (deviation D9:
  `exception_message_null_pointer`, `exception_message_illegal_argument`,
  `exception_message_index`); see [open questions](../open-questions.md).
- **Uncaught runtime errors**: the program stops. A diagnostic goes to stderr,
  with the error type and the source line, and the exit code is non-zero
  *(open: B4J's exact output and exit code)*. Only the error type and the fact
  that the program stopped are compared.

## Strings

- Literals: `"..."`, with no escape sequences; they may span lines. `QUOTE`,
  `CRLF` (a line feed, `Chr(10)`) and `TAB` are constants.
- Smart strings `$"..."$` may span lines and contain `"`. They have no
  escapes: the first `"$` ends the string, and a `\` or `$` before `${` is an
  ordinary character, with the placeholder still interpolated (`$"L\${5}R"$`
  is `L\5R`). Doubled braces (`${{5}}`) are refused. A literal `${` or `"$`
  is written by concatenation inside a placeholder: `$"L${"$" & "{"}5}R"$`
  is `L${5}R` (recording run 24, `smart_literal_*`). A placeholder is
  `$[formatter]{expr}`:
  - no formatter: the value converted as by `&`;
  - `N` or `N.M`: `NumberFormat(value, N, M)`. With no `.M`, the fraction digits
    are unlimited. If the value is not a number, the result is `NaN`;
  - `xml`: escapes `"` `'` `<` `>` `&`;
  - `date`, `time`, `datetime`: Level 1, `DateTime.Date(value)`,
    `DateTime.Time(value)`, or both joined by a space, the value read as a
    `Long` (`level0-builtins.md`, "DateTime");
  - formatter names are case-insensitive.
- `NumberFormat(x, minInt, maxFrac)`:
  - US locale, with three-digit grouping by `,`;
  - rounding is half-even, on the decimal value of the double;
  - the digits are those of the JDK's older double conversion, which differs
    from `Double.toString` on integers from 2^53 to 2^63 and on powers of two
    ([research](../research/level0-semantics.md#java-exact-numbers-source-measured));
  - for example `NumberFormat(12345.6789, 0, 2)` is `12,345.68`.
- String members are listed in [level0-builtins.md](level0-builtins.md).
  Indices are zero-based UTF-16 positions.

## Output

`Log(x)` writes `x`, converted to String, plus `\n` to stdout. `LogError` writes
to stderr. The conformance tests compare stdout byte for byte, after the
normalisation in [compatibility-testing.md](../compatibility-testing.md#normalization).

Unverified points are listed in [../open-questions.md](../open-questions.md#language).
