# Recorder

`ferro-recorder` records the expected output of the conformance tests by
building and running them with the ORIGINAL toolchain. It is the only tool
allowed to write `*.expected` files (AGENTS.md).

It runs on a recording machine (Windows, with B4J and its JDK installed),
never in CI. It never changes the repository it reads: everything goes to an
output folder, which is then applied to the repository in a pull request.
It contains no B4X code, and B4X binaries are never committed or
redistributed.

## What it does, per test

1. **Selects the tests**: every test with `status = "pending-recording"`,
   `"deviation"` or `"negative"` (`--rerecord` adds the `recorded` ones;
   `--only` picks some).
2. **Wraps the test** in the smallest console project (`<test>.b4j`: an
   `AppType=StandardJava` header with `jcore`, the project attributes a new
   console project starts with, then the test's code unchanged), in
   `<out>/work/<test>/`. A test of several modules (a folder holding
   `Main.bas`, see [Test file layout](../../docs/compatibility-testing.md#test-file-layout))
   becomes `Main.b4j`, with `Main.bas`'s code, and its other modules are
   copied byte for byte beside it as `<Module>.bas`; see
   [Tests of several modules](#tests-of-several-modules).
3. **Builds it** with `B4JBuilder.exe -Task=Build -BaseFolder=<folder>
   -Project=<test>.b4j`, run in that folder. Exit code 0 is success.
4. **Runs** `Objects\<test>.jar` (or the only jar there) with the given Java,
   twice:
   - in the reference locale, `en-US`, forced for every locale category;
   - in the machine's own locale (for example `it-IT`), unless it is
     `en-US` already.

   Both runs write UTF-8 (`-Dstdout.encoding=UTF-8`), whatever the console's
   code page. Both run in the default time zone UTC
   (`-Duser.timezone=UTC`), so the second run differs from the first only
   in its locale, and in the same environment: the recorder's own, with
   `FERRO_TEST_ENV=b4x` set and `FERRO_TEST_UNSET` removed. `_JAVA_OPTIONS`
   is removed too: the JVM applies it after the command line's flags, so it
   could override the locale and the zone; the `java -XshowSettings` query
   that finds the machine's locale runs without it too, so it reports the
   locale the second run gets. The builder
   runs in the recorder's environment unchanged. Tests may rely on the zone
   and on those two names only
   ([Machine-dependent values](../../docs/compatibility-testing.md#machine-dependent-values)).
   Each run has a time limit (30 s by default).
5. **Writes the results** into `<out>` (see below), and rewrites the report
   after every test, so an interrupted run still leaves one.

What counts is what [docs/compatibility-testing.md](../../docs/compatibility-testing.md)
says: the output (Windows line ends become `\n`), the exit code, and the
*kind* of an uncaught error (the first `java.…Exception` / `…Error` line on
stderr), never its message.

## The output folder

| Path | What |
| --- | --- |
| `report.md` | the toolchain, Java, platform, locales, time zone and environment, then one row per test, then the details: every difference from what the repository expected (the `.provisional` output, an earlier recording, how the program ends), the output in the machine's locale when it differs, anything written to stderr, builder output on a failure |
| `tests/conformance/…/<test>.expected` | the recorded output, in `en-US` (for a test in a folder: `<folder>/Main.expected`, and so on for each file below) |
| `tests/conformance/…/<test>.<locale>.expected` | the output in the machine's locale, only when it differs |
| `tests/conformance/…/<test>.meta.toml` | for a successful pending probe: `status = "recorded"`, the `[recording]` table (product, version, platform, Java, locales, time zone, date), no `[provisional]` table; `exit_code` / `uncaught_error` corrected if the program ended otherwise. For a refused negative test or pending probe: the `[recording]` table with `rejected = true` (see below). Negative/deviation classifications, and a refused probe's `pending-recording`, stay unchanged |
| `remove.txt` | the `.provisional` files the recordings replace |
| `deviation-outputs/…/<test>.txt` | what a deviation test prints, to compare by hand with the reference output in its `.meta.toml` (deviation tests get no `.expected`) |
| `work/` | the generated projects, only with `--keep` |

A negative test the toolchain refuses gets `rejected = true` in its
`[recording]` table; one it builds is reported as a failure of the test.

A pending probe the toolchain refuses gets the same `[recording]` table,
`rejected = true` included, but keeps `status = "pending-recording"` and
its `[provisional]` table: the refusal can also mean the probe is wrong, so
making it `negative` is a person's decision. `report.md` lists it as
"refused by the original toolchain: decide whether it is negative", counted
among the failures, with the builder output; its `.provisional` file, if
any, is not added to `remove.txt`.

In both cases the error goes under `rejected = true` as comments, when the
builder output has one in a known form (`src/refusal.rs`): the toolchain's
`Error description:` with its `Error occurred on line:`, or the Java
compiler's `error:` after `B4J line:`. The builder counts lines from the
one after the generated project's header; the comment gives the test's own
line too when the code the builder shows is on it:

```toml
rejected = true   # the original toolchain refused to build it
# Error: javac: incompatible types: Object cannot be converted to IterableList
# On line 10 of the test (the builder's line 15): For Each v In o
```

In a test of several modules the builder names the module too:
`Error occurred on line: 3 (Counter)`, or the generated Java file, whose
stem is the module's name in lower case (`src\b4j\example\counter.java`).
For `Main`, the line is mapped as for a single-file test. For another
module, the recorder assumes that the builder counts from the line after
that module's own `@EndOfDesignText@`, and keeps the mapping only if the
code the builder shows is on that line of the module's file:

```toml
# On line 10 of Counter.bas (the builder's line 4): Log(x)
```

When the Java file names no module of the test, every file is tried and
only a single verified match is kept. Otherwise the comment says only
"On the builder's line N": the recorder never guesses.

A pending probe whose build fails without such an error (the builder did
not start, a library is missing, …) is reported as "build failed", with
its builder output, and gets no metadata.

## Running it

You need: B4J (its IDE configured once, so that the builder finds Java and
the libraries), its JDK, and a copy of this repository: a clone, or the ZIP
GitHub offers (Code → Download ZIP), unpacked.

The executable is built from this folder; it needs no Rust on the
recording machine:

```sh
cargo build --release -p ferro-recorder --target x86_64-pc-windows-gnu
# target/x86_64-pc-windows-gnu/release/ferro-recorder.exe
```

(On Linux this needs the MinGW-w64 linker, `gcc-mingw-w64-x86-64`, and
`CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc`.)

First one test, keeping its project to look at:

```bat
ferro-recorder.exe --repo C:\ferrobasic --out C:\recordings ^
  --toolchain-version 10.70 --only control_flow --keep
```

`--toolchain-version` is the version Help → About shows. The defaults
assume B4J's usual folders; change them if yours differ:

| Option | Default |
| --- | --- |
| `--toolchain <folder>` | `C:\Program Files\Anywhere Software\B4J` |
| `--builder <file>` | `B4JBuilder.exe` in the toolchain folder |
| `--java <file>` | `C:\Java\jdk-19.0.2\bin\java.exe` |

If the builder does not accept `-BaseFolder`, add `--no-base-folder` (it
still runs in the project's folder). Then everything:

```bat
ferro-recorder.exe --repo C:\ferrobasic --out C:\recordings --toolchain-version 10.70
```

`--dry-run` lists the tests it would record; `--help` lists every option.
It exits with 0 when every test was recorded (disagreements are not
failures: they are what the report is for), 1 otherwise.

## Applying a recording

Copy `tests/` from the output folder over the repository, delete the files
`remove.txt` lists, and open a pull request with `report.md` in its
description. Every disagreement it lists is then fixed where it belongs, in
the interpreter or in `docs/research`, never in the recording. A
`ferro_rejects` test that now has an `.expected` file needs a decision
before the corpus accepts it, at Level 0. At Level 1 and higher the corpus
accepts it as the recorder writes it (`status = "recorded"`, still with
`ferro_rejects`, its `.expected` and any `exit_code` or `uncaught_error`):
`ferro-difftest` counts it as pending until FerroBASIC implements its
construct, and the decision waits until then
([recorded tests of a later level](../../docs/compatibility-testing.md#recorded-tests-of-a-later-level)).
`report.md` says "decide what to do" for both.

## Licensing

B4J is free, including for commercial use ([b4x.com](https://www.b4x.com/b4j.html)).
Check that its licence permits automated use before running the recorder.
Never commit or redistribute B4X binaries.

## Tests of several modules

The project file of a folder test names each module after `Library1=jcore`
and before `NumberOfFiles`, where the IDE's sorted header puts them, in
name order:

```text
AppType=StandardJava
Build1=Default,b4j.example
Group=Default Group
Library1=jcore
Module1=Counter
Module2=Module2
NumberOfFiles=0
NumberOfLibraries=1
NumberOfModules=2
Version=10
@EndOfDesignText@
```

A single-module test still gets `NumberOfModules=0` and no `Module<n>`
line, byte for byte as before. The modules keep their own headers (the
recorder adds none), and the jar is `Objects\Main.jar`. `--dry-run` and
`--only` name a folder test by its folder (`level1/process_globals_order`).
