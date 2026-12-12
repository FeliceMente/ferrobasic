# Compatibility testing

Compatibility is measured, not claimed: the same programs run on the original
B4X toolchain and on FerroBASIC, and every difference in observable behaviour
is either a bug or a documented deviation. It starts in M0 and becomes the gate
of every milestone.

```mermaid
flowchart LR
    P["Test programs<br/>hand-written, corpus, generated"] --> R["Original B4X<br/>recorded outputs"]
    P --> O["FerroBASIC<br/>interpreter and every backend"]
    R --> N["Normalizer"]
    O --> N
    N --> D["Differ<br/>output, exit code, errors, files"]
    D -->|all results| REP["Report<br/>per feature, level, target"]
    D -->|mismatch| MIN["Minimizer<br/>smallest program that still differs"]
    MIN -->|becomes a regression test| P
```

## The oracle

- Levels 0–2: the original B4J compiles each console program from the command
  line and runs it on the JVM. B4A follows on an Android emulator (comparing
  logcat), B4R on real boards (comparing serial output).
- What counts as behaviour: `Log` output, exit status, uncaught exceptions
  (type, not message text), files written.
- Negative tests: an invalid program must be rejected by both toolchains; error
  messages are not compared.

## Record and replay

- B4X is proprietary and its IDE runs on Windows, so it does not run in CI. A
  recording machine runs each test once on the reference with
  `tools/recorder` ([its README](../tools/recorder/README.md)), which writes
  `*.expected` and the `*.meta.toml`'s `[recording]` table: B4X version,
  platform, Java, locales, time zone, date. The recorder writes into a separate folder,
  applied to the repository in a pull request.
- The reference locale is `en-US`, forced for every locale category. Each
  test also runs in the recording machine's own locale; when that output
  differs, it is kept as `<name>.<locale>.expected` (for example
  `it-IT`), which the harnesses ignore for now: it is evidence of
  locale-dependent behaviour.
- The default time zone is UTC and the environment is fixed in both runs:
  see [Machine-dependent values](#machine-dependent-values).
- Deviation tests are run too, but get no `.expected` file (FerroBASIC knowingly
  differs from it): their output is compared by hand with the reference output
  in their `.meta.toml`.
- CI compares FerroBASIC's outputs with the recordings only. A new B4X release
  triggers a re-recording, and changes between versions are reported.

### Machine-dependent values

Some library members answer differently on different machines: the
clock (`DateTime.Now`), the default time zone (with it DST, `TimeParse`'s
"today" and `DateTime.TimeZoneOffset`), `GetEnvironmentVariable`, and the
initial system properties. A recording made on the owner's Windows
machine must still be the expected output when FerroBASIC runs the test on
Linux, macOS or Windows, so tests keep to this contract (owner decision
[OD5](roadmap.md#m2-owner-decisions)):

- **Time zone.** The recorder runs every test with
  `-Duser.timezone=UTC`, beside the locale flags, and removes
  `_JAVA_OPTIONS` from the program's environment, since the JVM would
  apply it after those flags. Tests may rely on the default zone being
  UTC, which has no DST.
- **The clock** is never printed. A test logs only relations that hold on
  any machine at any time: `DateTime.Now` greater than a fixed past tick,
  two consecutive readings non-decreasing, an elapsed time under a
  generous bound. It never logs a value derived from `Now`. `TimeParse`
  without a date ("today") is tested the same way, by relation. `Now`
  reads the wall clock, so a clock step during a run can still flip a
  relation. The owner accepts that rare case: such tests are recorded
  like any other, and a lone `false` from one of them is re-run before it
  counts as a failure.
- **DST, other zones and the two-digit-year window** are tested only
  through explicit APIs with fixed inputs (`DateTime.SetTimeZone` with a
  fixed offset, explicit dates), never through the machine. The DST
  behaviour of a real zone stays open
  ([L1L9](open-questions.md#level-1-library)): it needs a per-test zone,
  which the contract does not provide.
- **The environment.** The recorder sets `FERRO_TEST_ENV=b4x` and removes
  `FERRO_TEST_UNSET` from the program's environment; the rest is
  inherited. Tests read only those two names (and their case variants,
  to probe how names match).
- **System properties.** A test reads only properties it set itself, or
  ones the recorder fixes (`user.timezone` and the locale properties);
  never `java.version`, `os.name`, paths or the like.

FerroBASIC's harnesses run every test in the same settings (M2 task F of
[#146](https://github.com/FeliceMente/ferrobasic/issues/146), since the
environment members): UTC as the default time zone, `en-US`, and
`FERRO_TEST_ENV=b4x` set and `FERRO_TEST_UNSET` removed, whatever the
host's own. The interpreter takes the machine it runs on as a value
(`Host`, `crates/interp/src/host.rs`):

- `ferro run`, the REPL and standalone binaries read the real machine
  (`Host::from_process`): the zone from `TZ`, else the system's; the
  locale from `LC_ALL`, `LC_MESSAGES` or `LANG`; the environment as it is.
  A user's program sees what B4J would see, apart from deviation
  [D10](deviations.md).
- `ferro-difftest`'s interpreter target runs in process, so it passes
  the reference settings instead (`Host::reference`).
- `ferro-difftest --target standalone` and the `crates/cli` tests that
  run the corpus (`bundle.rs`) start each program with them in its
  environment (`ferro_cli::use_reference_settings`: `TZ=UTC`,
  `LC_ALL=en_US.UTF-8`, `FERRO_TEST_ENV=b4x`, and `FERRO_TEST_UNSET`
  removed, in any case of its name). This is plain `std::env` and
  `std::process`, the same on Linux, macOS and Windows; since `TZ` is
  set, no test depends on the host's own zone.

## Test file layout

```text
tests/conformance/level0/
  <name>.bas          program body (code module, B4J console)
  <name>.meta.toml    status, level, features, and recording metadata
  <name>.expected     recorded output (written only by tools/recorder)
  <name>.provisional  hand-derived output, used only while there is no .expected
```

A test of several modules is a folder, holding real module files (owner
decision [OD1](roadmap.md#m2-owner-decisions), layout A):

```text
tests/conformance/level1/<name>/
  Main.bas          the main module, like a single-file test (header optional)
  Counter.bas       another module, exactly as B4J writes it: a header with
                    Type=Class or Type=StaticCode, Version=10, …,
                    @EndOfDesignText@, then the code
  Main.meta.toml    the test's metadata
  Main.expected     written only by tools/recorder
  Main.provisional  hand-derived output, under the rules below
```

- A folder holding `Main.bas` is one test, named after the folder's path
  (`level1/<name>`); it is not searched further. Every other `.bas` in it
  is a module of the test, named after its file stem, of the kind its own
  header's `Type=` says. Single-module tests stay flat `.bas` files.
- The metadata and outputs sit beside `Main.bas`, with its stem, so every
  tool finds them as for a flat test (`path.with_extension(…)`).
- `crates/corpus` refuses, as an error: a subfolder inside a test's folder;
  a folder with no module besides `Main.bas`; a module with no header, no
  `Type=`, or a `Type` other than `StaticCode` or `Class`; two modules
  whose names differ only in case; and a `main.bas` in another case.
- No `.b4j` is committed: the recorder writes the project file, with a
  `Module<n>` line per module ([tools/recorder](../tools/recorder/README.md#tests-of-several-modules)).
  Shared modules (`Module1=|relative|…`) are not used in conformance tests.
- Two tests with one name (a flat `level1/x.bas` and a folder
  `level1/x/`) are an error too, naming both paths.
- Every harness checks and runs such a test as the project the recorder
  builds from it (`ferro_corpus::project_file`): `Main.bas`'s code after a
  console project's header, with a `Module<n>` line per module, in name
  order. `ferro-difftest`'s interpreter target reads it in memory; its
  standalone target and the bundle harness write the project and its
  modules into a folder (`Program::write_project`) and bundle it with
  `ferro bundle`, as a user would. A refusal is judged by the one rule of
  [Refusals](#refusals), like a single-file test's, except that a test of
  several modules needs no `ferro_rejects` to wait for a construct of a
  later level: its modules alone may need one. Its status and recording
  are independent of that, and its recording is imported as for any test
  (`recorded`, with `Main.expected`).

`status` in `.meta.toml` is one of `pending-recording`, `recorded`,
`deviation` (see `docs/deviations.md`) or `negative` (must be rejected).
A test whose program must stop on an uncaught error names its kind in
`uncaught_error` (for example `"java.lang.RuntimeException"`), and exits
with code 1. A test whose program ends with `ExitApplication2(n)` gives the
code as `exit_code = n` (0 to 255; not with `uncaught_error`, and not for a
program FerroBASIC rejects). Otherwise the program must exit with code 0.
For a `deviation` test, they give FerroBASIC's documented ending: B4X's is
described in the comments, with its output.

Two more keys describe what FerroBASIC does, for the tests it handles
differently from B4X:

- `deviation = "D1"`: required for a `deviation` test, and only there; the
  entry in `docs/deviations.md`.
- `ferro_rejects = true`: FerroBASIC refuses to compile the program on
  purpose, either by a documented deviation or until a recording shows what
  B4X does (for a `pending-recording` test of an open question). Such a test
  has no `.provisional` output. A `recorded` test of Level 1 or higher keeps
  it, with its `.expected` output, until its construct is implemented
  ([recorded tests of a later level](#recorded-tests-of-a-later-level)).

Every crate's harness reads the corpus through `crates/corpus` (all
subdirectories of `tests/conformance`; a missing `.meta.toml`, an unknown
`status` or an empty corpus is an error). The front-end harness checks that
every program FerroBASIC accepts parses and type-checks cleanly, that every
one it rejects (`negative`, or `ferro_rejects`) gets an error, and that no
refusal is a wrong one by the rule of [Refusals](#refusals). The later
stages only run the accepted ones.

### Refusals

What FerroBASIC refusing a test means is one rule, `Program::refusal` in
`crates/corpus`, which every harness applies to the refusal's first
diagnostic. A diagnostic *names a later level* when it says "(Level N)" or
"arrive at Level N", N from 1 up, as for a keyword, object or library type
the checker knows to be of a later level, or a class module;
"unknown type `X`", which any
unresolved type name gets, does not. Then:

- A `negative` test refused with a diagnostic that names a later level is
  **pending**, "refused only as Level N: not checked yet (negative)": the
  original refused it for an error in the program, and whether FerroBASIC
  finds that error is not known until it builds the construct. Refused with
  any other diagnostic, it **passes**.
- A `recorded` test FerroBASIC refuses on purpose (`ferro_rejects`, see
  [below](#recorded-tests-of-a-later-level)), or a `recorded` test of
  several modules, is **pending** while the diagnostic names a later level,
  and **fails** with any other: the original built it.
- Any other test FerroBASIC must build (not `negative`, no
  `ferro_rejects`) **fails** when refused, unless it is a test of several
  modules refused with a diagnostic that names a later level.
- A `pending-recording` test that already has a recording **fails** ("set
  its status to recorded").
- A test of several modules that must build, refused with a diagnostic
  that names a later level, is **pending**, "Level N: not supported yet",
  whatever its status (a `deviation` one too): it never ran.
- Otherwise a `deviation` test refused on purpose is a **deviation**, and a
  pending one is **pending**, "rejected until recorded".

Git must not convert the line endings of these files: `.gitattributes`
marks `tests/conformance/**` as binary-exact (`-text`).

### Recorded tests of a later level

The counterpart of the folder rule above, for single-file tests: a test of
Level 1 or higher that FerroBASIC refuses (`ferro_rejects = true`) can be
built by the original toolchain before FerroBASIC implements its construct
(track F of [#146](https://github.com/FeliceMente/ferrobasic/issues/146)).
Its recording is imported as the recorder writes it: `status = "recorded"`,
with `ferro_rejects` kept, its `.expected` file and, when the recorded
program ends on an error, its `exit_code` or `uncaught_error`.
`crates/corpus` accepts that combination only at `level` 1 or higher; at
Level 0 it stays an error, and so does `ferro_rejects` on a `negative`
test at every level. Its `.expected` file must be readable UTF-8 text when
the corpus loads, since nothing compares it yet. `ferro-difftest`, on both targets:

- FerroBASIC refuses it with a diagnostic that names a later level
  ([Refusals](#refusals)): **pending**, "Level N: not supported yet
  (recorded)", N being the test's level.
- FerroBASIC refuses it with any other diagnostic: **fail**, with the
  diagnostic. The original built the program, so a firm refusal is a bug.
- FerroBASIC builds it: **fail**, "builds: remove ferro_rejects so its
  recording is compared".

The rule is temporary: when a construct is implemented, its tests build,
fail, and lose their `ferro_rejects`, one at a time, and from then on their
recording is compared. The other harnesses treat such a test as refused, as
for any `ferro_rejects` test: the front end checks that it gets an error,
and nothing runs or bundles it.

### Provisional outputs

Until a test is recorded, it may carry a `<name>.provisional`
file: its expected stdout, derived by hand from the sources in
[research/level0-semantics.md](research/level0-semantics.md). Rules:

- Only for behaviour the research marks as settled by `source`, `generated`,
  `docs` or `forum`; the basis and the links go in a `[provisional]` table of the
  `.meta.toml`. Behaviour marked *open* gets no provisional output: the test
  stays pending with no expectation.
- A `.provisional` file never overrides an `.expected` one. When the recorder
  writes `<name>.expected`, it drops the `[provisional]` table and lists
  `<name>.provisional` for deletion; a disagreement between the two is
  reported, and the research and specs are fixed to match the recording.
- The report counts passes against provisional outputs separately from passes
  against recordings. Only the latter count for a milestone gate from M2 on.
- Values computed by running Java code from the open-source runtime (for
  example number formatting) are `source` basis; record the JDK version used.

### Current recording status

[Run 25](research/recording-run-25.md) (2026-12-06) recorded 223 tests:
the 97 negative and 6 deviation tests, and 120 probes (18 Level 0, 93
Level 1, 9 Level 2). Both conformance targets report **510 tests, 385
passing, 9 documented deviations, 0 failures, 116 pending and 0 passes
against provisional output**. Passes include negative tests rejected as
expected. By level:

| Level | pass | fail | deviation | pending |
| --- | ---: | ---: | ---: | ---: |
| 0 | 354 | 0 | 9 | 11 |
| 1 | 31 | 0 | 0 | 96 |
| 2 | 0 | 0 | 0 | 9 |

Of the 120 probes, 17 were refused: 16 are negative tests, and
`level1/class_me_identity` stays pending, with new probe
`level1/class_me_identity_object` for the next run. Every recorded
Level 0 test is imported, with the change that makes FerroBASIC pass it
or the deviation that documents it. Ten more probes wait for the next run: `level1/class_missing_initialize_call`,
`level0/process_globals_undeclared_read_before_assign`,
`level0/exception_message_substring`, three over the names of
built-in types (`level0/process_globals_for_each_untyped_named_like_builtin_type_int`,
`_string` and `_map`) and four over the `Dim` shapes of a local named
`Case` (`level0/keyword_name_case_dim_const`, `_dim_multi_first`,
`_dim_multi_second` and `_dim_no_value`). Seven more record the
source-backed rules of members task F implements:
`level1/system_property_set`, `level1/is_dev_tool`,
`level0/uninitialized_list_to_object`,
`level0/uninitialized_list_compare_null`, `level1/bytes_utf8_replacement`,
`level1/bytes_charset_names` and `level1/bytes_bounds_message`. Eight
more, the Regex probes of L1L11 in
[open-questions.md](open-questions.md#level-1-library), check JDK 19's
rules on B4J, and four, the DateTime probes of L1L12, JDK 19's date
formats and calendar. Fifteen more, the module probes of Q37 to Q48 in
[spec/level1.md](spec/level1.md#modules-after-run-25), ask what FerroBASIC refuses
as not known yet across modules, such as `level1/module_public_write`.
The module table of task F passes the 17 module tests of run 25
(11 recorded, 6 negative). The 64 recorded Level 1 and 2 tests still
waiting are pending until FerroBASIC implements them (the
[folder rule](#test-file-layout) and
[recorded tests of a later level](#recorded-tests-of-a-later-level)), and
so are the 6 negative Level 1 and 2 tests it refuses only with a
diagnostic that names a later level ([Refusals](#refusals)): the class
tests of several modules, and `level1/resumable_as_int`.
[Run 24](research/recording-run-24.md) (2026-11-21) recorded the 39
Level 0 probes before them. No `.provisional` files remain. The conformance gate is
satisfied, and the first M1 [Language Server diagnostics](language-server.md)
are implemented
([roadmap](roadmap.md#m1-task-breakdown-second-part-complete)).

`status` is the test classification, not a recording timestamp. Negative and
deviation tests keep their classification after recording. `[recording]`
records provenance: `product`, `version`, `platform`, `java`, `locale`,
`timezone` (always `UTC`, forced like the locale; older recordings
lack it), `machine_locale`, optional `machine_locale_output` (`same` or `differs`) and
`date`. For a test B4J refused to build, it also has `rejected = true`,
followed by B4J's error and the line it names as comments when the builder
output has them. This is distinct from top-level `ferro_rejects`, which
describes FerroBASIC acceptance. A negative test keeps its status. A pending
probe B4J refuses keeps `status = "pending-recording"` (and its
`[provisional]` table), and `report.md` lists it as "refused by the original
toolchain: decide whether it is negative": a refusal can also mean the probe
is wrong, so a person classifies it, as for
[`for_each_over_non_collection_object`](../tests/conformance/level0/for_each_over_non_collection_object.meta.toml).
Until then it loads and counts as pending, like any other pending test. A
build that fails without an error in a form the recorder reads is reported
as "build failed", with the builder output and no metadata.
`date` is the recorder machine's UTC date when the run that last wrote the
table started. A run builds every test that is not `recorded` (and others
only with `--rerecord` or `--only`), so a recorded test keeps the date of
the run that recorded its `.expected`. A negative test, and a pending probe
B4J refuses, is built again by every run, and each refusal rewrites its
`date`: it moves forward with each run. Its hand-written comment, such as
"refused it on 2026-11-02", keeps the first refusal, so the two dates
answer different questions. A deviation test is built again too, but the
recorder only saves its output in `deviation-outputs/` and never writes its
`.meta.toml`.

## Where test programs come from

1. Hand-written conformance tests, at least one per language feature.
2. A real-world corpus of open source B4X projects, first measured as parse
   rate and type-check rate. The projects are referenced, not copied:
   `tests/corpus/corpus.toml` gives each one's URL, commit, licence and the
   SHA-256 of each file, and `ferro-corpus-fetch` downloads them into
   `target/corpus` ([tests/corpus/README.md](../tests/corpus/README.md)).
   The tests that need them are `#[ignore]`d, so `cargo test --workspace`
   needs no corpus download; run them with `--ignored` after fetching. Cargo
   may still need network access to obtain Rust dependencies on a fresh machine.
3. Generated programs (`crates/progen`, planned): a generator driven by the EBNF and the
   type rules produces well-typed, terminating Level 0 programs with bounded
   loops. Each mismatch is shrunk by delta debugging and kept as a regression test.

## Normalization

- Line endings, temporary paths and timestamps are normalized (Level 0 output
  has only line endings to normalize).
- Number-to-string formatting is visible behaviour, so it must match B4X, not
  be normalized away.
- `Map` iteration order must match B4X too: insertion order, confirmed by
  [`map_order`](../tests/conformance/level0/map_order.expected).

## The report

A compatibility matrix by feature, language level and target, with four states:
pass, fail, documented deviation, pending. Accepted deviations live in
`docs/deviations.md`.

The headline number, per target, is the share of corpus projects that build
without changes and behave identically to the original.

`ferro-difftest` prints it for the conformance corpus:

```sh
cargo run -p ferro-difftest                     # target interp
cargo build -p ferro-cli
cargo run -p ferro-difftest -- --target standalone
cargo run -p ferro-difftest -- --verbose --by-feature --filter sort
```

- `interp` runs each program the way `ferro run` does, in process: the module
  header checked, then parsed, type-checked and interpreted on `ferro`'s
  stack, with the exit code's low 8 bits. `standalone` builds it with
  `ferro bundle` (the `ferro` next to `ferro-difftest`, or `--ferro <path>`)
  in a folder of its own under the system's temporary folder (or under
  `--work`), removed after, and runs the binary, reading the uncaught error's
  kind from its stderr.
- Tests run several at a time, each for at most 60 seconds (`--timeout`): a
  program still running then fails, so a loop that never ends cannot hang
  the report.
- A test passes when its normalized stdout, uncaught error kind and exit code
  are the recorded ones; a `negative` test passes when it is rejected. Passes
  against a `.provisional` output are counted apart; a `recorded` test with
  no `.expected` fails. A test refused that must build fails with the first
  diagnostic.
- A `deviation` test is reported as one when it runs, or when it is rejected
  with `ferro_rejects`. Its reference output is described in its `.meta.toml`
  in prose, so it is not compared yet; its `uncaught_error` and `exit_code`
  are FerroBASIC's documented ones, and are checked. So are a pending
  test's.
- A `pending-recording` test is pending; it fails if FerroBASIC accepts what
  it marks `ferro_rejects`, or rejects what it does not.
- A `recorded` test of Level 1 or higher with `ferro_rejects` is pending
  while FerroBASIC refuses it for a later level, and fails otherwise
  ([recorded tests of a later level](#recorded-tests-of-a-later-level)).
- The report lists the failures with the first differing line, then counts
  each state by level, and by feature with `--by-feature`. The exit code is 0
  when nothing fails, 1 otherwise, 2 on a usage error.

The two targets also run as tests: `crates/difftest` on the interpreter, and
`crates/cli/tests/difftest.rs` as standalone binaries.

## Comparing two builds

A change to how programs are checked can accept or refuse more than it
means to. `ferro-compare` shows what it changes: it runs `ferro check` from
two builds on generated programs, and lists the programs whose result
changed. It compares FerroBASIC with itself, not with B4J: whether a change
is right is for the recordings to say, and a program newly accepted that no
recording settles is a bug.

```sh
cargo run -p ferro-compare                       # against origin/dev
cargo run -p ferro-compare -- --old 4e7f547 --family const --examples 5
cargo run -p ferro-compare -- --list             # the families
```

- The new `ferro` is built from the checkout `ferro-compare` belongs to, as
  it is, into the target folder `ferro-compare` runs from, so a stale build
  is never compared; `--new-ferro <path>` takes a build instead, and is
  needed when `ferro-compare` runs from elsewhere (`cargo install`). Git
  and cargo run in that checkout, wherever `ferro-compare` is run from.
- The old `ferro` is built from a git ref (`--old`, by default `origin/dev`,
  fetched first) in a worktree of its own, removed after; its target folder
  is kept under `target/compare`, so later builds are quick. When the
  checkout does not contain that ref, a warning says so: what changed there
  since would show as the checkout's own changes. `--old-ferro <path>` takes
  a build instead.
- One run at a time uses a work folder (`--work`, by default
  `target/compare`): a second one is refused while the first holds its
  `lock` file, which names the run's process; a lock left by a run that was
  stopped (Ctrl-C) is taken over.
- Each family covers one area with every combination of a few building
  blocks: `const` (declarations of one name in `Process_Globals`, then each
  use of it, in several layouts), `sub-named-loops` (one to three loops
  over a variable named like a Sub), `comparisons` (each operator
  between operands of each type, and two comparisons in a row) and
  `declarations` (one to three statements that declare, assign, read or
  loop over one name, in source order, as a plain local, next to a
  parameter or a module variable, or in `Process_Globals`). The
  programs are written under
  `target/compare/programs`, to read or re-run one by hand.
- The programs run several at a time (`--jobs`, by default one per
  processor), each for at most 30 seconds (`--timeout`): about 94,000
  programs take about three minutes with both builds on four processors.
- The report counts the programs that crash (or time out) in the new build
  only, in both, or in the old one only, are newly accepted, newly refused,
  have more or fewer errors, or the same number of other ones, then shows
  the smallest of each (`--examples`) with both builds' errors. The exit
  code is 1 when the new build alone crashes on a program, 0 otherwise, 2 on
  a usage error or a failed build.

Unlike the planned generator of "Where test programs come from"
(`crates/progen`), which makes well-typed programs to compare their output
across targets, these families are mostly programs a build should refuse,
to compare what it checks.

## Local checks

`cargo test --workspace` runs non-ignored unit, integration and doc tests:
syntax/project/HIR/MIR/interpreter checks, interpreter and standalone
conformance, CLI behavior, REPL sessions/tutorial transcripts, corpus metadata
and recorder tests. It does not run format or Clippy, the explicit
`ferro-difftest` reports, `ferro-recorder --dry-run`, the ignored downloaded
project tests, or the static Linux build. It exercises the host OS;
cross-target Clippy checks compilation but does not execute foreign binaries.
On Linux, CLI REPL tests also run `scripts/test-repl-terminal.py` using Python 3's
standard-library PTYs. They exercise real editing, multiline recall, control
commands, prompt/output routing, redirected streams, fallback, EOF, Ctrl+C and
terminal restoration. Python 3 is required for this Linux test. Windows and
macOS compilation does not establish terminal runtime behavior on those OSes.

Before every push into a `dev` PR, run:

```sh
scripts/check-all.sh
```

For docs/comments-only changes, use this alternative to skip the static Linux
release build:

```sh
scripts/check-all.sh --quick
```

The script needs rustup, rustfmt, Clippy and the Rust standard libraries for
`x86_64-unknown-linux-gnu`, `x86_64-pc-windows-gnu`,
`aarch64-apple-darwin` and `x86_64-apple-darwin` (install missing ones with
`rustup target add <target>`). Corpus fetching also needs `curl`; the static
check needs the musl target and `file`. A fresh environment has only its
host's target; one command installs the rest, the musl target included
(a target already installed is left as it is):

```sh
rustup target add x86_64-unknown-linux-gnu x86_64-pc-windows-gnu aarch64-apple-darwin x86_64-apple-darwin x86_64-unknown-linux-musl
```

A missing clippy target stops the script. A missing musl target does not: on
Linux x86_64 the script then skips the static Linux binary, so the run counts
only as a `--quick` run. It stops at the first failed step.
`--offline` skips the corpus download and, if not already fetched, its tests;
it does not force Cargo offline. Report every skip from the final summary.
The [steward skill](../.claude/skills/steward/SKILL.md) permits `--quick` for
docs/comments-only pushes. Checker changes also need `ferro-compare`.

## CI

`.github/workflows/ci.yml` runs on GitHub Actions. Every pull request into
`dev`, including docs-only changes, gets one `check-all (Linux)` job on
`ubuntu-latest`. It installs all five targets listed under "Local checks"
and runs `scripts/check-all.sh` without flags or skips: format, cross-target
Clippy, workspace tests, interpreter and standalone conformance, the recorder's
dry run, the downloaded real-world corpus and the static Linux binary.
CI never uses `--quick`, not even for docs-only PRs: `--quick` is only the
local shortcut `AGENTS.md` allows for them, and CI then still covers the
static Linux binary that a local `--quick` run skips.
The `check-all (Linux)` job must be green before merge. The Cargo registry
and `target/` are cached with a key made of `Cargo.lock`, the resolved Rust
toolchain, the check scripts, the CI workflow and the commit. A successful
run saves a cache when its commit-specific key has no exact match; a re-run
of the same commit can find one and save nothing, and a failed or cancelled
run saves nothing. On an exact miss, the job restores the newest cache with
the same prefix, if there is one. Cache reuse is limited to later runs of the
same PR; there is no shared cache warmed by pushes to `dev`. Only this CI
workflow uses the cache, never `release.yml`. A new push cancels the PR's
previous CI run.

Pull requests into `main` (releases) and on demand ("Run workflow") get the
full checks:

- `fmt` and `clippy` on Linux;
- `clippy` and `cargo test --workspace` (every conformance test, in the
  interpreter and as a standalone binary) on Linux and Windows (x64 and
  ARM64), macOS arm64 and macOS Intel;
- the real-world corpus on Linux: fetched, then its `--ignored` tests;
- a static Linux build (`x86_64-unknown-linux-musl`), checked by bundling a
  program and running it.

Run `scripts/check-all.sh` locally before every push, as described under
"Local checks"; CI is a second line of checking. Windows and macOS runtime
tests still run only on release PRs or on demand. Run the workflow by hand
before a release, and after a change to platform-specific code (`ferro bundle`,
files, the command line). A release is merged only with the workflow green.

`.github/workflows/release.yml` ("Release binaries") runs when a release is
published and builds that tag on the six native runners. Before packaging,
each runner passes `cargo test --workspace` and an explicit standalone
conformance run with both debug `ferro` and the release binary. Linux uses
static musl builds and also bundles and runs `prices_map`; macOS verifies
the ad hoc signature. Only `ferro`, `LICENSE` and `THIRD-PARTY-NOTICES.txt`
go in each archive. After all six builds pass, the workflow validates the
archive contents, generates `SHA256SUMS` and uploads all seven release assets.
Only the upload job has `contents: write`.

For an existing published release, choose "Run workflow" from `dev`, enter
the tag (for example `v0.1.1`), and disable `dry_run`. The workflow can backfill
recent tags such as `v0.1.1` that predate it. Tags must provide `ferro-difftest`
with `--ferro` and the version/platform output checked above; `v0.0.1`–`v0.0.3`
lack these prerequisites. Leave `dry_run` enabled
to save archives and checksums as workflow artifacts instead. PRs into `dev`
that change the release workflow automatically exercise it in dry mode on
the branch source; these runs never change releases. Link a green dry run
in the PR. `windows-11-arm` is a public-preview runner: a failure still fails
the run and prevents release uploads, and unreliability is reported to the
owner before deciding whether to drop that platform.

## Open points

Tracked in [open-questions.md](open-questions.md#compatibility-testing).
