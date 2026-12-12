# Level 0 built-ins

The keywords and library members a Level 0 program can use, and that the
interpreter must provide.

- Signatures follow the official
  [B4J Core reference](https://www.b4x.com/b4j/help/core.html).
- Behaviour follows the Apache-2.0 B4J runtime source (`jCore`, commit
  `e26e645a`; see [../research/level0-semantics.md](../research/level0-semantics.md#sources)).
- Names are case-insensitive.

When the M3 library-descriptor reader lands, this list must agree with the
`jCore` `.xml` descriptor. The descriptor wins.

A member not listed here gets a precise diagnostic. For example:
`` `File` is not supported at Level 0: it needs the File object (Level 3) ``.

## Keywords and constants

| Member | Behaviour |
| --- | --- |
| `Log(Message As String)` | stdout, plus `\n`; `Null` prints `null` |
| `LogError(Message As String)` | stderr, plus `\n` |
| `LogDebug(Message As String)` | prints nothing: B4J logs it only in debug mode, and release mode is the reference (recorded: `log_debug`) |
| `True`, `False`, `Null` | literals |
| `CRLF`, `TAB`, `QUOTE` | `Chr(10)`, `Chr(9)`, `Chr(34)` |
| `cPI`, `cE` | Java `Math.PI`, `Math.E` |
| `Not(Value As Boolean) As Boolean` | logical not |
| `IIf(Condition, TrueValue, FalseValue)` | evaluates only the chosen branch. The result type is `Object` unless `.As(T)` is used *(open)*. |
| `Abs`, `Sqrt`, `Power`, `Floor`, `Ceil`, `Sin`, `Cos`, `Tan`, `ASin`, `ACos`, `ATan`, `ATan2`, `SinD`, `CosD`, `TanD`, `ASinD`, `ACosD`, `ATanD`, `ATan2D`, `Logarithm(Number, Base)`, `Max`, `Min` | `Double` in and out, Java `Math` semantics; `ASin`, `ACos`, `ATan` and `ATan2` match Java bit for bit (fdlibm). The `D` variants use degrees: `ASinD(x)` is `ASin(x) / π * 180`, in that order. |
| `Round(Number As Double) As Long` | Java `Math.round`: halves round up (`Round(-2.5)` is `-2`) |
| `Round2(Number As Double, DecimalPlaces As Int) As Double` | `Math.round(x * 10^d) / 10^d` |
| `NumberFormat(Number, MinimumIntegers, MaximumFractions)` | see [level0.md](level0.md#strings) |
| `NumberFormat2(Number, MinimumIntegers, MaximumFractions, MinimumFractions, GroupingUsed)` | same, with a minimum number of fraction digits and optional grouping |
| `IsNumber(Text As String) As Boolean` | `True` if Java `Double.parseDouble` accepts the text; `Null` raises `NullPointerException` |
| `Asc(Char As Char) As Int`, `Chr(UnicodeValue As Int) As Char` | UTF-16 code unit ↔ Int |
| `Rnd(Min As Int, Max As Int) As Int`, `RndSeed(Seed As Long)` | `Min + nextInt(Max - Min)` on the `java.util.Random` algorithm (a 48-bit LCG), so a seeded sequence matches B4J exactly. Unseeded output is not compared. |
| `ExitApplication`, `ExitApplication2(ExitCode As Int)` | end the process with code 0 / `ExitCode` |
| `LastException As Exception` | the error caught by the current `Catch`. Members: `Message As String`, `IsInitialized As Boolean`. |
| `Array [As T](values…)` | a new one-dimensional array; `Object` if `T` is omitted |
| `CreateMap(k1: v1, k2: v2, …) As Map` | an initialised `Map` with the pairs in order |
| `GetType(object As Object) As String` | *(open)*: B4J returns the Java class name (`java.lang.Integer`). Level 0 returns the same names for primitives, boxes, `String`, `List`, `Map` and records (`b4j.example.main$_point`, the package taken from a project's first build); other values are a deviation. |
| `x.As(T)` | inline cast, same rules as assigning to a variable of type `T` |
| `Bit.And`, `Bit.Or`, `Bit.Xor`, `Bit.Not`, `Bit.ShiftLeft`, `Bit.ShiftRight`, `Bit.UnsignedShiftRight`, `Bit.ToHexString`, `Bit.ToBinaryString`, `Bit.ToOctalString`, `Bit.ParseInt(Value, Radix)` | Java `int` semantics; `ParseInt` accepts any Unicode decimal digit, as `Integer.parseInt` does |

Not in Level 0: `Sleep`, `CallSub*`, `CallSubDelayed*`, `Sender`, `Me`,
`StartMessageLoop`/`StopMessageLoop`, `File`, `Timer`,
`ResumableSub`,
`SubExists`,
`Density`, `DipToCurrent`.

### Level 1 library members implemented

The library members of Level 1 that FerroBASIC implements, from the
[Level 1 library research](../research/level1-library.md). The checker
accepts them in any program; the rest of Level 1 is not supported yet.

| Member | Behaviour |
| --- | --- |
| `GetEnvironmentVariable(Key As String, DefaultValue As String) As String` | `System.getenv(Key)`, `DefaultValue` only when the name is missing (an empty value is a value). Names match whatever their case, as on Windows, on every host (recorded: `level1/environment_name_case`). |
| `GetSystemProperty(Key As String, DefaultValue As String) As String` | `System.getProperty(Key, DefaultValue)`. The initial properties are `user.timezone`, `user.language`, `user.country` and the three separators, from the machine (`docs/spec/cli.md`, "The machine a program sees"); the locale's `.format` and `.display` variants are not defined, as the JVM defines them only when they differ from the base property (`SystemProps.fillI18nProps`). Another property OpenJDK 19 defines at startup (`java.version`, `os.name`, `user.home`, `file.encoding`, …, listed in `crates/interp/src/host.rs`; also, on Windows, `sun.os.patch.level` and `sun.cpu.isalist`, on macOS the proxy settings, and the module system's public `jdk.module.path`, `jdk.module.upgrade.path` and `jdk.module.main`, which the JVM defines only on some hosts or launches) that the program has not set stops it with `ferro.NotSupportedError`. Any other unset name, whatever its prefix (`user.myapp.theme`), gives `DefaultValue`. Keys and values keep every UTF-16 code unit, a lone surrogate included. An empty `Key` raises `IllegalArgumentException` ("key can't be empty"). |
| `SetSystemProperty(Key As String, Value As String)` | `System.setProperty`: sets the property for the rest of the run (and of a REPL session); not the environment. An empty `Key` raises `IllegalArgumentException`. |
| `IsDevTool(ToolName As String) As Boolean` | `True` when `ToolName`, lowercased, is `b4j` (no trimming). |
| `BytesToString(Data() As Byte, StartOffset As Int, Length As Int, CharSet As String) As String` | `new String(Data, StartOffset, Length, CharSet)`, with `Length = -1` meaning `Data.Length`, whatever the offset (recorded: `level1/bytes_length_rest`). The charset is looked up first, before the array is read unless `Length` is -1: UTF-8, US-ASCII and ISO-8859-1 under their OpenJDK 19 names and aliases, whatever their case; an illegal name, or one no OpenJDK 19 charset has, raises `UnsupportedEncodingException`; the name of another JDK charset (`windows-1252`, `UTF-16`, …: `crates/interp/src/charset_names.txt`) passes. Then a null array raises `NullPointerException`, and a range outside the array `StringIndexOutOfBoundsException` ("Range [1, 1 + 3) out of bounds for length 3"). An empty range gives `""`; bytes to decode with another JDK charset stop the program with `ferro.NotSupportedError`. Malformed input becomes U+FFFD as OpenJDK 19's `String` decodes it (recorded: `level1/bytes_invalid_sequences`): one U+FFFD for each longest prefix of a well-formed sequence, with `ED A0`–`ED BF` read as a prefix, and the surrogate they encode replaced by one U+FFFD. |
| `CharsToString(Chars() As Char, StartOffset As Int, Length As Int) As String` | `new String(Chars, StartOffset, Length)`: the UTF-16 units copied, a range outside the array raising as above. |
| `Initialized(Object As Object) As Boolean`, `NotInitialized(Object As Object) As Boolean` | jCore's `Common.NotInitialized` and its negation: `Null` is not initialized; a List, Map, StringBuilder or Exception passed directly is not converted to `Object`, and answers whether it wraps something; a `Type` record answers its `IsInitialized` field; any other value is initialized. |

B4J lets the trailing arguments of `BytesToString` and the `DefaultValue`
arguments of `GetEnvironmentVariable` and `GetSystemProperty` be left
out (`@DefaultValue`); FerroBASIC does not support optional parameters
yet, so all of them are needed.

## String

Strings are immutable; every member returns a new value.

| Member | Behaviour (Java `String`) |
| --- | --- |
| `CharAt(Index As Int) As Char` | `charAt` |
| `CompareTo(Other As String) As Int` | `compareTo` (UTF-16 order; upper case before lower case) |
| `Contains(SearchFor As String) As Boolean` | `contains` |
| `StartsWith(Prefix)`, `EndsWith(Suffix)` | |
| `EqualsIgnoreCase(Other As String) As Boolean` | recognizes simple case pairs, including supplementary characters. Lone surrogates compare as themselves (test `case_insensitive_supplementary`). |
| `IndexOf(SearchFor)`, `IndexOf2(SearchFor, Index)`, `LastIndexOf(SearchFor)`, `LastIndexOf2(SearchFor, Index)` | -1 if not found |
| `Length As Int` | number of UTF-16 code units |
| `Replace(Target, Replacement) As String` | replaces all occurrences, literally (not a regex) |
| `SubString(BeginIndex)`, `SubString2(BeginIndex, EndIndex)` | end exclusive; out of range → `StringIndexOutOfBoundsException` |
| `ToLowerCase`, `ToUpperCase` | Java's no-argument versions, which use the JVM default locale. FerroBASIC uses Unicode 14 default (root-locale) casing. Java has locale-specific mappings for Turkish, Azeri and Lithuanian (`"I"` → `ı` in Turkish). The behavior in the recording machine’s default JVM locale remains *(open)*. Final sigma follows JDK 19: `Σ` becomes `ς` when, within the word boundaries of Java's legacy word `BreakIterator`, a cased character precedes it and none follows (recording `lowercase_final_sigma_context`). |
| `Trim As String` | Java `trim`: removes code units ≤ U+0020 at both ends |

`GetBytes(Charset)` returns `Byte()` and is Level 0 only for `"UTF8"`/`"UTF-8"`.

## StringBuilder

`Initialize`, `Append(Text) As StringBuilder`, `Insert(Offset, Text) As StringBuilder`,
`Remove(StartOffset, EndOffset) As StringBuilder`, `Length As Int`,
`ToString As String`, `IsInitialized As Boolean`.

## List

Wraps a Java `ArrayList`. Every member except `Initialize`, `Initialize2` and
`IsInitialized` on an uninitialised list raises
`Object should first be initialized (List).`

| Member | Behaviour |
| --- | --- |
| `Initialize` | new empty list |
| `Initialize2(Array As List)` | shares the given list. An array argument gives a fixed-size list: `Add`/`RemoveAt` then raise `UnsupportedOperationException`. An array of rank 2 or more is a compile error, as in B4J (test `list_from_2d_array`); an array of any rank passed through an `Object` variable raises `ClassCastException`, as in B4J (recorded): only an array declared as one is wrapped. |
| `IsInitialized As Boolean` | |
| `Add(Item)`, `AddAll(List)`, `AddAllAt(Index, List)`, `InsertAt(Index, Item)` | on a fixed-size list, adding nothing is allowed (after the index check); on a `SubList` view, `AddAll` always raises `UnsupportedOperationException`; `AddAll` of nothing still invalidates the list's views |
| `Get(Index) As Object`, `Set(Index, Item)`, `RemoveAt(Index)` | out of range → `IndexOutOfBoundsException` |
| `Clear`, `Size As Int` | |
| `IndexOf(Item) As Int` | `equals` comparison, so boxed types matter |
| `SubList(BeginIndex, EndIndex) As List` | a read-only view backed by the list (`Collections.unmodifiableList(subList(...))`, class `java.util.Collections$UnmodifiableRandomAccessList`): `Set` on the parent shows through; after a structural change of the parent (`Add`, `RemoveAt`, `InsertAt`, `Clear`, `AddAll`, `Sort`…) reading through the view (`Get`, `Size`, `IndexOf`, `SubList`, printing it, `SortType`) raises `java.util.ConcurrentModificationException`; changes through the view (`Add`, `AddAll`, `InsertAt`, `RemoveAt`, `Set`, `Clear`, `Sort`, `SortCaseInsensitive`) raise `java.lang.UnsupportedOperationException`, whether or not the parent changed. `SortType` on a non-empty view first looks up the field on its first item ([research](../research/level0-semantics.md#list-source)) |
| `Sort(Ascending As Boolean)` | Java `Comparable` order, stable. Items must all have the same boxed type: all `String`s, or all numbers of one type. Mixing types, e.g. `Int` and `Double`, raises `ClassCastException`. |
| `SortCaseInsensitive(Ascending As Boolean)` | compares the items' `toString()` with `compareToIgnoreCase`, stable. Supplementary case pairs compare equal and lone surrogates keep their own values (test `case_insensitive_supplementary`). Numbers are therefore sorted as text: `2, 10` → `10, 2`, and a boxed Double `1` compares as `"1.0"`. |

`SortType(FieldName, Ascending)` and `SortTypeCaseInsensitive(FieldName, Ascending)`
apply the same two rules to the named field of `Type` records (the field name
is case-sensitive, and can be `IsInitialized`, recorded: test `list_sort_type_initialized`). As in jCore, the field is
that of the first item's type:

- an empty list is left as it is;
- a `Null` first item raises `java.lang.NullPointerException`, and a first item
  without that field `java.lang.NoSuchFieldException`; a first item that is not
  a record raises it for every name, where B4J finds the fields its JDK class
  declares, public or private (deviation D7);
- while sorting a list of two items or more, every error is wrapped in a
  `java.lang.RuntimeException`: an item of another type or not a record
  (`IllegalArgumentException`), a `Null` item or, case-sensitively, a `Null`
  field value (`NullPointerException`), and field values that do not compare
  (`ClassCastException`). Case-insensitively a `Null` field value is `"null"`.
  Errors such as `StackOverflowError` are not wrapped. A `Catch` sees the
  cause itself: `LastException` is always the innermost cause.

A sort that raises leaves the list as it was; B4J leaves it partly sorted
(deviation D5).

## Map

Wraps a Java `LinkedHashMap`: iteration is in insertion order, and replacing a
value keeps the key's position. Keys compare with `equals`: Strings are
case-sensitive, and boxes of different numeric types are different keys.

| Member | Behaviour |
| --- | --- |
| `Initialize`, `IsInitialized As Boolean` | |
| `Put(Key, Value) As Object` | returns the previous value or `Null` |
| `Get(Key) As Object` | `Null` if missing |
| `GetDefault(Key, Default) As Object` | `Default` if missing or `Null` |
| `Remove(Key) As Object`, `ContainsKey(Key) As Boolean`, `Clear`, `Size As Int` | |
| `Keys`, `Values` | for `For Each`, live views of the map: setting an existing key's value during the loop completes, and `Values` shows the new value (recording run 24: `map_keys_set_in_for_each`, `map_values_set_in_for_each`). Adding or removing a key raises `java.util.ConcurrentModificationException` at the next item (recording run 24: `map_keys_add_in_for_each`, `map_keys_remove_in_for_each`, `map_values_add_in_for_each`, `map_values_remove_in_for_each`), as Java's iterator checks the map's `modCount`. Two more cases follow the same rule: `Clear` during the loop raises it too, and an addition at the last item ends the loop, as no item follows (recording run 25: `map_keys_clear_in_for_each`, `map_keys_add_at_last_in_for_each`) |
| `GetKeyAt(Index)`, `GetValueAt(Index)` | deprecated but supported; positional, in insertion order. Past the end: `NoSuchElementException`; the cached position behind them shows through on bad indices ([research](../research/level0-semantics.md#map-source)) |

## Regex and Matcher (Level 1)

`Regex` is a predefined object; its patterns are Java's
(`java.util.regex`, JDK 19), which FerroBASIC's own engine reproduces
([research](../research/level1-library.md#matcher-members)). Patterns are
cached by text and options, as in jCore. The `2` variants take Java's
option bits: `Regex.CASE_INSENSITIVE` (2), `Regex.MULTILINE` (8), or any
other flag of `java.util.regex.Pattern` (`COMMENTS` 4, `DOTALL` 32,
`UNICODE_CASE` 64, `UNIX_LINES` 1, `LITERAL` 16); unknown bits raise
`IllegalArgumentException`.

| Member | Behaviour |
| --- | --- |
| `CASE_INSENSITIVE As Int`, `MULTILINE As Int` | 2 and 8 |
| `IsMatch(Pattern, Text) As Boolean`, `IsMatch2(Pattern, Options, Text)` | `matches`: the whole text must match |
| `Replace(Pattern, Text, Template) As String`, `Replace2(Pattern, Options, Text, Template)` | `replaceAll`; the template takes `$n`, `${name}` and `\` escapes |
| `Split(Pattern, Text) As String()`, `Split2(Pattern, Options, Text)` | `split` with limit 0: trailing empty fields are dropped |
| `Matcher(Pattern, Text) As Matcher`, `Matcher2(Pattern, Options, Text)` | a new `Matcher` over the text |

A `Null` pattern or text raises `NullPointerException`, and an invalid
pattern `PatternSyntaxException` with the JDK's message. What FerroBASIC
does not have stops the program with `ferro.NotSupportedError`: the
`UNICODE_CHARACTER_CLASS` and `CANON_EQ` options, Unicode scripts, blocks
and binary properties, `\N{…}`, `\X` and `\b{g}`. A match that
backtracks very deep raises `StackOverflowError`
([D11](../deviations.md)).

| `Matcher` member | Behaviour |
| --- | --- |
| `Find As Boolean` | the next match |
| `Match As String`, `Group(Index) As String` | the match, or a group's text; `Null` for a group that did not take part |
| `GetStart(Index) As Int`, `GetEnd(Index) As Int` | UTF-16 offsets, end exclusive; -1 for a group that did not take part |
| `GroupCount As Int` | the pattern's groups, without group 0 |
| `IsInitialized As Boolean` | `False` until a `Regex.Matcher` is assigned |

Match state before a successful `Find` raises `IllegalStateException`, a
bad group index `IndexOutOfBoundsException`, and any member but
`IsInitialized` on an uninitialised `Matcher` raises "Object should first
be initialized (Matcher).". A `Matcher` converts to no other type yet,
and printing a `Type` that holds one stops the program with
`ferro.NotSupportedError`. `Initialized` and `NotInitialized` treat an
unassigned `Matcher` as uninitialised, and a `Matcher()` array holds
Matchers.

## DateTime (Level 1)

`DateTime` is a predefined object holding, as jCore's does, a date
pattern, a time pattern and a time zone; its formats are Java's
`SimpleDateFormat` (JDK 19, non-lenient) over a US-locale
`GregorianCalendar` (Julian before 15 October 1582), which FerroBASIC's
own engine reproduces (`crates/interp/src/java_date/`,
[research](../research/level1-library.md#datetime-parsing-and-formatting)).
Ticks are milliseconds since 1970-01-01T00:00:00Z, as a `Long`.

| Member | Behaviour |
| --- | --- |
| `Now As Long` | the wall clock |
| `TicksPerSecond`, `TicksPerMinute`, `TicksPerHour`, `TicksPerDay` | 1000, 60000, 3600000, 86400000 |
| `Date(Ticks) As String`, `Time(Ticks) As String` | `ticks` formatted with the date or time pattern |
| `DateFormat As String`, `TimeFormat As String` | the patterns, first `MM/dd/yyyy` and `HH:mm:ss`; assigning one applies it (`applyPattern`): an invalid pattern raises `IllegalArgumentException` with the JDK's message, `Null` `NullPointerException` |
| `DeviceDefaultDateFormat`, `DeviceDefaultTimeFormat` | JDK 19's medium en-US patterns, `MMM d, y` and `h:mm:ss a` *(open, L1L12)* |
| `DateParse(Date) As Long`, `TimeParse(Time) As Long`, `DateTimeParse(Date, Time) As Long` | strict parsing as jCore does it: `TimeParse` reads the time in a zone with no offset and adds it to the start of today; `DateTimeParse` reads both with no offset, then moves the sum by the zone's offsets. A text that does not parse raises `ParseException` (`Unparseable date: "…"`) |
| `SetTimeZone(OffsetHours As Double)` | a fixed zone, the offset rounded to the millisecond |
| `TimeZoneOffset As Double`, `GetTimeZoneOffsetAt(Ticks) As Double` | the zone's offset in hours |
| `GetYear`, `GetMonth`, `GetDayOfMonth`, `GetDayOfYear`, `GetDayOfWeek`, `GetHour`, `GetMinute`, `GetSecond` (`Ticks`) `As Int` | the calendar's fields; months 1–12, Sunday 1 |
| `Add(Ticks, Years, Months, Days) As Long` | `Calendar.add` on the years, the months, then the days, the day of the month pinned to the month's length but in a year numbered 1582 (AD or BC), where it overflows into the next month as Java's lenient calendar does (31 January 1582 + 1 month is 3 March) |

A zone name `DateParse` reads (`z` or `Z`: `UTC`, `Greenwich Mean
Time`, not `GMT` alone or an offset) becomes the date format's own zone,
as `SimpleDateFormat` sets it, even when the parse then fails, and the
zone of the fields after it. It sets no offset: an offset read before or
after it in the same text still decides the instant. `Date` formats in
that zone until `SetTimeZone` or `DateTimeParse` sets both formats back
to the application's zone; `TimeParse` sets back only the time format's.
Text in a zone field that starts with no zone name OpenJDK 19 knows in
`en-US` (`Z`, `UT`, `bananas`) raises `ParseException`, and so does a
parse that reads nothing (an empty pattern).

The smart-string formatters `$date{v}`, `$time{v}` and `$datetime{v}`
take any value, read as a `Long` as `BA.ObjectToLongNumber` does, and
give `Date(v)`, `Time(v)`, or both joined by a space.

The zone is the machine's when it is UTC, GMT or a fixed offset
(`docs/spec/cli.md`, "The machine a program sees"); in a real zone, whose
DST FerroBASIC does not know yet (L1L9), the members that need the zone
stop the program with `ferro.NotSupportedError` until `SetTimeZone`
replaces it. The formats know only the `en-US` locale: in another,
formatting and parsing stop with `ferro.NotSupportedError` too. Parsing
the name of a zone other than UTC or GMT (`z`: `PST`, `Central European
Standard Time`; the list is `crates/interp/src/java_date/zone_names.txt`)
stops the same way, as does parsing GMT's names while the machine's zone
is a real one, whose own names they may be (Europe/London's), and so
does parsing a two-digit year within a day of the edge of its hundred
years when the zone was a real one at the first use of `DateTime`, as
Java took that edge in the zone of then.

## Printing collections

`Log(list)` and `"" & map` print the wrapper's `toString`, for example
`(ArrayList) [1, 2]` and `(MyMap) {a=1, b=2}`; an uninitialised one prints
`(List) Not initialized` / `(Map) Not initialized`. The element formatting inside
(Java's `toString` of each element, so `1.0` keeps its `.0`) and the exact
type names are *(open)*.
