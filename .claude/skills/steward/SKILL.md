---
name: steward
description: How to drive a FerroBASIC pull request to a mergeable state - checks before a push, review threads, Linux CI on dev pull requests, release CI, the recording workflow, and the release sequence. Read it before acting on CI or review events on a pull request of this repository, and before preparing a release.
---

# Stewarding a FerroBASIC pull request

`AGENTS.md` holds the project's rules: the sources of truth, what a change
must come with, the branch flow. This skill does not repeat them; it says
how to drive a pull request through review and CI under them. Where the two
seem to disagree, `AGENTS.md` wins.

## Which checks stand in for CI

- A pull request into `dev` gets the `check-all (Linux)` CI job
  (`docs/compatibility-testing.md`, "CI"), which must be green before merge.
  Still run `scripts/check-all.sh` locally before every push, and push only
  when every step passed. CI is a second line of checking; Windows and macOS
  runtime tests run only on release PRs or on demand. `--quick` (no static
  Linux build) is enough for a push that changes only comments or docs,
  with no Rust, workflow or build change; name the skipped step in the pull
  request. A red step is fixed before the push, never left for a reviewer.
- A fresh environment (a new container, say) has only its host's target.
  Before its first full `check-all.sh`, install the others:

  ```sh
  rustup target add x86_64-unknown-linux-gnu x86_64-pc-windows-gnu aarch64-apple-darwin x86_64-apple-darwin x86_64-unknown-linux-musl
  ```

  Without a clippy target the script stops; without the musl target it
  skips the static Linux binary on Linux x86_64. Such a run stands in only
  for a `--quick` run, and the pull request says so.
- A change to what `ferro check` accepts or refuses, or a refactor of
  `crates/hir`, also runs `cargo run --release -p ferro-compare` against
  `origin/dev`. Read every group it reports, not only the counts:
  - **newly accepted**: each shape must be settled by a recording (name the
    test). An accepted shape that no recording settles is a bug: refuse it
    with a "not known yet" diagnostic and add a pending probe, or ask.
  - **fewer errors**: expected alongside newly accepted shapes, in programs
    with another error too; check they are the same shapes.
  - **newly refused** or **more errors**: a regression unless the pull
    request says why.
  - **other messages**: check that the new wording is still true of every
    program listed.
  - A refactor must show nothing in any group.
- `cargo run -p ferro-difftest` (and `-- --target standalone` after a
  `cargo build -p ferro-cli`) gives the counts the pull request quotes:
  pass, fail, deviation, pending.

## Review threads

- Findings from a review that are not inline comments (from a local review
  tool, a chat, another agent) go on the pull request as one comment, so the
  record stays on GitHub with the code it is about.
- Reply on every thread before the push that addresses it: what the commit
  (not pushed yet, by its short hash) changes, or why it does not change
  anything. Then push, then resolve the threads you answered.
- A finding marked optional or a nit rides the next push that changes the
  same files; if no push comes, reply once saying it stays as it is and
  why, and resolve it.
- A finding outside the pull request's scope (pre-existing on `dev`) gets a
  pending probe or a note in the pull request, not a fix that widens it.
- After the push, update the pull request description: the counts, the
  `ferro-compare` result, and a "Review" section naming the fix commits.
- Comments posted by the agent end with the attribution footer the session
  sets.

## Recording runs

- The recorder runs on the owner's Windows machine. Give the steps: the
  `dev` ZIP (`https://github.com/FeliceMente/ferrobasic/archive/refs/heads/dev.zip`),
  `ferro-recorder.exe --repo C:\ferrobasic-dev --out C:\recordingsNN
  --toolchain-version <the B4J version AGENTS.md names>` (a `--dry-run`
  first gives the test count),
  then the zipped output folder.
- Unpack an uploaded recording into its own empty folder in the scratchpad,
  check its `report.md` (test count, failures, disagreements) and that it
  is the run asked for, then copy its `tests/` over the repository and
  delete what `remove.txt` lists. Compare `deviation-outputs/` with the
  previous run's.
- Each newly recorded test whose `.meta.toml` still has `ferro_rejects`
  needs a decision:
  - B4J built it (an `.expected` file), at Level 0: implement what it
    printed, and remove `ferro_rejects`.
  - B4J built it, at Level 1 or higher: import it as the recorder wrote it
    (`recorded`, still with `ferro_rejects`). `ferro-difftest` counts it as
    pending until task F implements its construct; then it builds, fails,
    and loses `ferro_rejects` (`docs/compatibility-testing.md`, "Recorded
    tests of a later level").
  - B4J refused it (`rejected = true` in its `[recording]` table): keep
    refusing, with B4J's message where the recording shows it, and make it
    a `negative` test (`status = "negative"`, no `ferro_rejects`), as
    `for_each_untyped_read_before` is.
- The recorder writes that `[recording]` table for a refused pending probe
  too, with B4J's error and line as comments under `rejected = true`, and
  leaves it `pending-recording`; `report.md` lists it as "refused by the
  original toolchain: decide whether it is negative". The refusal can also
  mean the probe itself is wrong, so making it `negative` (or fixing the
  probe for the next run) is the owner's call, part of the plan above.
  A pending probe that fails without an error the recorder can read
  (`tools/recorder/src/refusal.rs`) is still "build failed", with the
  builder output in the report and no metadata.

  Present the plan (what each recording says, what changes) and wait for
  the owner's go-ahead before writing code.
- Update the test's comment to give B4J's answer, close its entry in
  `docs/open-questions.md`, and update the spec, `docs/language-support.md`,
  `docs/research/level0-semantics.md` and the pending count in
  `docs/roadmap.md`.
- A refusal comment names the first refusal, as in "first refused by B4J
  10.70 in recording run 14 (2026-11-02)": every later run that B4J
  refuses rewrites `[recording] date`, so the two give different dates
  (`docs/compatibility-testing.md`). Existing comments stay as they are.

## After a pull request is merged

Delete any pending check-in for it, and leave the merged branch as it is:
never reset, force-push or reuse it; the owner deletes it when they like.
The next task starts on a new branch from `origin/dev` (from
`origin/main` for the pull request back into `dev` after a release), named
after its topic as `AGENTS.md` says (`git fetch origin dev && git switch -c
<topic-branch> origin/dev`); wait for the owner before the next step.

## Releases

The sequence is in `AGENTS.md`, "Branches and releases". In practice:

1. **Release preparation**, a pull request into `dev`: the version in
   `Cargo.toml` (and `Cargo.lock`, through `cargo build`), a new section at
   the top of `CHANGELOG.md` built from the pull requests merged since the
   last tag (`git log vX.Y.Z..origin/dev --merges`) and grouped like the
   earlier sections, and `docs/tutorial.md` re-run: every example's output
   compared with what `ferro` prints now, and the version line updated.
2. **The release**, a pull request whose head is `dev` itself, into `main`
   (not a topic branch, even one that equals `dev`). CI runs on it, on
   Linux and Windows (x64 and ARM64), macOS arm64 and macOS Intel. Every red
   job is this pull request's to fix, through a pull request into `dev` that
   the release pull request then picks up, so `main` receives only what is on `dev`;
   never skipped or re-run until green: a Windows- or macOS-only failure is usually a path,
   a line ending or a platform `cfg`, which `check-all.sh`'s cross-target
   clippy does not exercise at run time. Merge only when every job is
   green.
3. **The tag**: `vX.Y.Z` on the merge commit on `main`, and the GitHub
   release, with notes in the style of the previous release. State the download
   limits: macOS binaries are signed ad hoc but not notarized (allow the first
   launch in System Settings, or remove `com.apple.quarantine` with `xattr`);
   Windows binaries aren't code-signed, so SmartScreen may warn, and need no
   Visual C++ Redistributable (the C runtime is linked in); Linux musl
   binaries are static for x64 and ARM64, with no 32-bit ARM build.
4. **The assets**: wait for `.github/workflows/release.yml` ("Release binaries")
   to pass. Check that the published release has all six `ferro-<version>-<platform>`
   archives (Linux/macOS `.tar.gz`, Windows `.zip`) and `SHA256SUMS`, listing
   every archive. Each archive must contain only `ferro` (`ferro.exe` on Windows),
   `LICENSE` and `THIRD-PARTY-NOTICES.txt`. Every runner must pass its workspace
   and standalone conformance tests; never publish a platform whose checks fail.
   If the Windows ARM64 preview runner proves unreliable, report that to the
   owner for a decision on dropping that platform.
   To backfill an existing release, run this workflow from `dev` with its
   published `tag` (for example `v0.1.1`) and `dry_run: false`. With `dry_run: true`
   it saves the archives and checksums as workflow artifacts, without uploading
   release assets. Test workflow changes on the branch before merging and link
   the green dry run in the PR; PRs changing the release workflow run it in dry
   mode automatically.
5. **Back into `dev`**: a pull request into `dev` from a new branch cut
   from `origin/main`, which also bumps the version to the next `-dev`.

Merging, tagging and publishing are the owner's to do or to ask for.
