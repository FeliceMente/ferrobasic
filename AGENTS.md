# FerroBASIC — instructions for coding agents

These instructions apply to every AI coding agent working in this repository
(Claude Code, Codex, Cursor, Copilot, …). Keep this file current: update it at
every milestone. Do not add a CLAUDE.md, or Claude Code will stop reading this file.

## Context

- FerroBASIC aims to be a B4X-compatible compiler, interpreter, REPL and
  Language Server. Today Level 0 checking, interpretation, bundling and the
  stateful REPL and diagnostics-only language server are implemented. There is no IDE.
- The defining promise: an existing B4X project (`.b4j`, `.b4a`, `.b4i`, `.b4r`)
  builds **without changes** to code, project files or layouts.
- Pipeline: `syntax` (lossless CST) -> `hir` (names, types, target profiles)
  -> `mir` (typed IR) -> `interp` | `backend-java` | `backend-llvm`.
- Language: Rust (stable, edition 2024). Workspace in `crates/`, one crate per
  component, package names prefixed `ferro-`. The CLI binary is `ferro`.
- Current milestone: **M2**, classes and events (`docs/roadmap.md`).
  M0 and M1 are complete. M1 delivered the Level 0
  interpreter, `ferro check`, `ferro run`, standalone `ferro bundle` and `ferro repl` (see
  `docs/spec/cli.md`), plus `ferro lsp` diagnostics (see `docs/language-server.md`).
  The M1 conformance gate and tooling checklist are met.
  The REPL also supplies terminal line editing and bounded in-memory history
  with editable multiline recall; file loading and recoverable execution
  interruption remain unscheduled proposals.
  The REPL walkthrough is in `docs/tutorial.md`, section 9.
  The Level 0 corpus is recorded with B4J 10.70 on a Windows
  machine by `tools/recorder`; new pending tests go into the next recording
  run. Recording run 25 is imported: 510 conformance tests, 385 passing,
  9 deviations, 116 pending (11 Level 0, 96 Level 1, 9 Level 2) and none
  provisional. Every recorded Level 0 test is imported; the recorded
  Level 1 and 2 ones wait for their implementation (task F), and so do the
  6 negative ones FerroBASIC refuses only as a later level; 46 probes (11 Level 0, 35 Level 1) wait
  for the next run. A
  test of several modules is a folder holding `Main.bas`
  (`docs/compatibility-testing.md`, "Test file layout"); every harness
  builds it as a project, and judges a refusal by one rule ("Refusals").
  `ferro check`, `run` and `bundle` build a project's code modules, with
  the module table of `docs/spec/level1.md`, "Modules", and `ferro lsp`
  checks a buffer with its project's other modules. See
  `docs/roadmap.md`.

## Read before working

- `docs/language-support.md` — what is supported today and what is not yet.
- `docs/architecture.md` — components, IR, backends, tooling.
- `docs/porting.md` — what "builds without changes" requires, layer by layer.
- `docs/spec/level0.md` and `docs/spec/level0.ebnf` — the current language subset.
- `docs/spec/level1.md` — draft spec of Levels 1 and 2 (modules, classes,
  events, resumable subs) for M2, with each rule's source; not implemented.
- `docs/spec/level0-builtins.md` — keywords and library members at Level 0.
- `docs/language-server.md` — stdio protocol, editor setup, projects and their limits.
- `docs/spec/cli.md` — `ferro check/run/bundle/repl/lsp`, planned commands, exit codes, standalone binaries.
- `docs/spec/project-files.md` — project (`.b4j`) and module (`.bas`) file headers, and their sources.
- `docs/research/level0-semantics.md` — where each Level 0 rule comes from.
- `docs/research/level1-library.md` — Level 1 library sources and pending probes.
- `docs/compatibility-testing.md` — how compatibility is measured.
- `docs/open-questions.md` — unresolved B4X semantics. Check here before guessing.

## Sources of truth

- `tests/conformance/` holds `*.bas` programs with `*.expected` outputs recorded
  from the ORIGINAL B4X toolchain (`*.meta.toml` records the B4X version).
  Expected behaviour is what those files say, not your memory of B4X.
- Never write or edit a `*.expected` file by hand: only `tools/recorder` does.
- Until a test is recorded, a `*.provisional` file may hold hand-derived
  expected output, only for behaviour settled in
  `docs/research/level0-semantics.md`.
  Never write one for an open question, never change one to make a test pass,
  and never let it override an `*.expected` file (see
  `docs/compatibility-testing.md`).
- The interpreter is FerroBASIC's semantic reference: every backend must
  produce the same output as the interpreter and as the recording.
- Library `.xml` descriptors are the type-checking interface for libraries;
  reimplemented libraries ship identical descriptors.

## Rules

- Never require changes to B4X sources, project files or layouts. An unsupported
  construct gets a precise diagnostic (what is missing, on which target) and a
  ❌ row in `docs/language-support.md`. Behaviour that is supported but knowingly
  differs from B4X gets an entry in `docs/deviations.md`. Never build something
  that silently behaves differently.
- Every language feature lands with at least one conformance test, and
  updates its row in `docs/language-support.md`.
- If B4X semantics are unclear, do NOT invent them: add a test with
  `status = "pending-recording"` in its `.meta.toml` (plus `ferro_rejects = true`
  if FerroBASIC rejects it meanwhile) and an entry in `docs/open-questions.md`.
  Harnesses read the corpus through `crates/corpus`.
- A mismatch found by the program generator is minimized and kept as a regression test.
- The CST is lossless (whitespace and comments included): LSP and the formatter
  depend on it.
- Implicit conversions become explicit MIR nodes (`Convert(from, to)`).
- No target-specific code in `syntax`, `hir` or `mir`.
- Behaviour follows the project's product (B4J, B4A, B4i, B4R), never the
  backend. The interpreter implements only the B4J profile for now: keep its
  Java-specific parts gathered (exception kinds in `value.rs`, number
  formatting in `number.rs`, final sigma in `java_words.rs`), and see `docs/architecture.md`, "Target profiles".
- `crates/runtime` (planned, M4) must stay `no_std`-compatible.
- No `unsafe` outside crates that explicitly opt in and document why.
- Keep external dependencies few and justified in the PR description. After
  adding, removing or updating one, regenerate `THIRD-PARTY-NOTICES.txt` with
  `tools/licenses/generate.sh` (a test fails until you do).
- Never use the B4X name in binaries, crate names or user-facing messages;
  "B4X-compatible" in documentation is fine.
- Never commit third-party B4X libraries, B4X binaries or real-world corpus
  projects: reference a project in `tests/corpus/corpus.toml` (URL, commit,
  licence, each file's SHA-256) and fetch it (`tests/corpus/README.md`).

## Commands

```sh
scripts/check-all.sh                              # every check below a PR into dev needs
cargo run -p ferro-compare                        # what a checker change changes, vs origin/dev
cargo build --workspace
cargo test --workspace
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p ferro-cli -- run tests/conformance/level0/<file>.bas
cargo run -p ferro-cli -- bundle tests/conformance/level0/<file>.bas -o /tmp/prog
cargo run -p ferro-recorder -- --dry-run          # tests the recorder would record (it runs on Windows)
cargo run -p ferro-difftest                       # compare against recordings: the report
cargo build -p ferro-cli && cargo run -p ferro-difftest -- --target standalone
cargo run -p ferro-corpus --bin ferro-corpus-fetch    # download the real-world corpus
cargo test -p ferro-syntax --test projects -- --ignored   # tests that need it
cargo test -p ferro-project --test projects -- --ignored
```

## Before closing a task

1. `scripts/check-all.sh` passes (`--quick` is sufficient for docs/comments-only
   changes, skipping the static Linux binary; name the skip in the PR):
   format, clippy for Linux, Windows and macOS, the tests, the conformance tests in the interpreter and as
   standalone binaries, the recorder's dry run, the real-world corpus and,
   on Linux x86_64, the static Linux binary. A fresh environment first needs
   every target (`docs/compatibility-testing.md`, "Local checks"):
   `rustup target add x86_64-unknown-linux-gnu x86_64-pc-windows-gnu aarch64-apple-darwin x86_64-apple-darwin x86_64-unknown-linux-musl`.
   CI (`.github/workflows/ci.yml`) runs the Linux check on every pull request
   into `dev`, and the full Linux, Windows and macOS matrix on pull requests
   into `main` and on demand (see `docs/compatibility-testing.md`, "CI").
2. New behaviour has conformance tests; open questions and deviations are recorded.
   A change to what `ferro check` accepts or refuses is compared with
   `ferro-compare` against `origin/dev`, and the PR says what it changes;
   a program newly accepted that no recording settles is a bug.
3. Docs in `docs/` reflect any design change; `docs/tutorial.md` shows real
   `ferro` output, so re-run its examples when CLI behaviour changes.

## Commits and PRs

- Small, focused commits; message in the imperative ("Add lexer for smart strings").
- One topic per PR; describe what changed, why, and how it was tested.
- How to drive a PR through review, CI, recording runs and releases:
  `.claude/skills/steward/SKILL.md` (it adds practice, never new rules).
- How to write a pending probe when B4X semantics are unclear:
  `.claude/skills/new-probe/SKILL.md` (it adds practice, never new rules).

## Branches and releases

- Each PR gets its own new branch, named after its topic: `feat/…`,
  `fix/…`, `refactor/…`, `docs/…`, and `release/X.Y.Z` for release
  preparation. It starts from `origin/dev`, except for the PR from `main`
  back into `dev` after a release, whose branch starts from `origin/main`.
  A merged branch is never reset, force-pushed or reused. The release PR
  has no branch of its own: its head is `dev` itself.
- Features: open the PR into `dev`. Never open a feature PR into `main`.
- Release preparation (version, CHANGELOG section, the tutorial re-run) is a
  PR into `dev` too, so `dev` holds exactly what ships.
- Release: a PR from `dev` into `main`. CI runs on it (see
  `docs/compatibility-testing.md`, "CI"), and it is merged only with CI
  green. Tag the merge commit on `main` (`vX.Y.Z`) and publish the release.
- After a release: a PR from `main` back into `dev`, on a new branch from
  `origin/main`, so the two do not diverge; it also bumps the version to
  the next `-dev`.
