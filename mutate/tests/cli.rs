//! The `typewright-mutate` BINARY, run as a program: exit codes, what goes to which stream, and the commands that
//! need no long run (`list`, `preflight`, `pending`, `recover`, `prune`, `compare`) plus the refusals of `run`.
//!
//! `preflight` is run on THIS repository's own lists, so it is also the Rust twin of the bash pre-flight: the same
//! 17 lists must pass both. A real `run` is exercised end to end by `runner_fixture` and `runner_lanes` (library
//! calls on real cargo runs) and on the M1 against the bash tool (plan step 4b); doing it here would mutate the
//! repository this test is running in.
//!
//! Revision History
//! - 2026-10-28T16:10:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-11-06T19:44:36Z @AI(typewright-v1 P14 phase 5, lane L5): ADDED `receipt_scratch` and the tests `CLI1` to `CLI6` (a bare `receipt` is exit 2 and never a `prune`; `receipt verify` with no file names the default file at the repository root; exit 6 while a journal entry is pending; both verbs refuse a repository without the orchestrator and create nothing; `--receipt` overrides the default path; the golden two-gate receipt is checked against all eighteen gates). Nothing above them changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-14T07:56:45Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "New 20th gate (Recommended)"): with the `backstop` gate the table holds 20 gates: the preflight test's comment counts the 19 this tool runs, and the receipt-verify test (and its scratch directory) is renamed for the whole table; the counts had stood at 17 and eighteen since before `dom-gen`. No assertion changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): runs the binary in the tracked `tests/fixtures/cli`, in place and one test at a time, under a guard that puts back what a test wrote, even when it fails; no directory is made in the build's temp dir.
//! - 2026-12-31T16:12:11Z @AI(typewright-v1 0.2.0 no scratch trees, the gate on 4f66d45): the run-refusal and preflight tests take the fixture lock before the binary measures this repository: it hashes `mutate/tests`, which the other tests write in place, and read a ledger file as it was removed (`cannot read .../cli/stale/ledger/v1/e8`).

extern crate hexser as _;
extern crate sha2 as _;
extern crate thiserror as _;

#[path = "support/fixture_guard.rs"]
mod fixture_guard;

type Failure = std::boxed::Box<dyn std::error::Error>;

const BINARY: &str = env!("CARGO_BIN_EXE_typewright-mutate");

/// Runs the binary with `arguments`; returns (exit code, standard output, standard error).
fn run(arguments: &[&str]) -> Result<(i32, String, String), Failure> {
  let output = std::process::Command::new(BINARY)
    .args(arguments)
    .output()?;
  Ok((
    output.status.code().unwrap_or(-1),
    String::from_utf8(output.stdout)?,
    String::from_utf8(output.stderr)?,
  ))
}

fn repository() -> Result<String, Failure> {
  std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .parent()
    .map(|path| path.display().to_string())
    .ok_or_else(|| Failure::from("mutate/ has no parent"))
}

/// One test at a time on `tests/fixtures/cli`, which the tests run the binary in, in place.
static FIXTURE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Holds `tests/fixtures/cli` for one test.
fn lock() -> std::sync::MutexGuard<'static, ()> {
  FIXTURE
    .lock()
    .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The tracked directory `tests/fixtures/cli/<name>`, under a guard over the whole of `tests/fixtures/cli` that puts
/// back what the test and the binary wrote.
fn fixture(name: &str) -> (fixture_guard::FixtureGuard, std::path::PathBuf) {
  let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cli");
  (fixture_guard::FixtureGuard::new(&root), root.join(name))
}

#[test]
fn list_prints_the_gate_table_and_a_usage_error_is_exit_2_on_standard_error() -> Result<(), Failure>
{
  // Test: `list` exits 0 with exactly `render_gate_list(GATES)` on standard output; no arguments, an unknown
  // command and an unknown flag each exit 2 with the problem on standard ERROR and nothing on standard output.
  // Justification: scripts read the streams separately; a usage error on stdout would be parsed as data.
  let (code, out, _) = run(&["list"])?;
  std::assert_eq!(code, 0);
  std::assert_eq!(
    out,
    typewright_mutate::render_gate_list::render_gate_list(&typewright_mutate::gates::GATES)
  );
  for arguments in [&[][..], &["frobnicate"][..], &["list", "--yes"][..]] {
    let (code, out, err) = run(arguments)?;
    std::assert_eq!(code, 2, "{arguments:?}: {err}");
    std::assert!(out.is_empty(), "{arguments:?}: {out}");
    std::assert!(!err.is_empty(), "{arguments:?}");
  }
  Ok(())
}

#[test]
fn run_refuses_a_mistyped_gate_and_the_bash_only_gate_before_doing_anything() -> Result<(), Failure>
{
  // Test: `run --only nosuchgate` exits 2 and says `is not a gate` listing the real ones (the false green of the
  // shipped tool, fixed); `run --only mutate` exits 2 and says the bash tool runs it; neither prints a gate line.
  // Justification: both are decided before the lock, the journal, the pre-flight or any cargo.
  // The binary measures this repository, whose `mutate/tests` the other tests write in place, so it runs under
  // their lock.
  let _held = lock();
  let root = repository()?;
  let (code, out, err) = run(&["run", "--repository", &root, "--only", "nosuchgate"])?;
  std::assert_eq!(code, 2, "{err}");
  std::assert!(
    err.contains("is not a gate") && err.contains("digest"),
    "{err}"
  );
  std::assert!(!out.contains("MUTATION GATE"), "{out}");
  let (code, _, err) = run(&["run", "--repository", &root, "--only", "mutate"])?;
  std::assert_eq!(code, 2, "{err}");
  std::assert!(err.contains("bash tool"), "{err}");
  Ok(())
}

#[test]
fn preflight_passes_on_this_repositorys_own_lists_and_fails_on_a_stale_one() -> Result<(), Failure>
{
  // Test: `preflight` on this repository (all 19 gates the tool runs) exits 0 and says pre-flight OK; on the tracked
  // repository `tests/fixtures/cli/stale`, whose one list has a fragment that is not in its file it exits 2, with a `STALE` line on standard error.
  // Justification: this is the Rust pre-flight judged against the live lists, the same population the bash one reads.
  // The lock is taken first: the binary measures this repository, whose `mutate/tests` the other tests write in place.
  let _held = lock();
  let (code, out, err) = run(&["preflight", "--repository", &repository()?])?;
  std::assert_eq!(code, 0, "{out}{err}");
  std::assert!(out.contains("pre-flight OK"), "{out}");
  let (_restored, dir) = fixture("stale");
  let (code, _, err) = run(&[
    "preflight",
    "--repository",
    &dir.display().to_string(),
    "--only",
    "digest",
  ])?;
  std::assert_eq!(code, 2, "{err}");
  std::assert!(err.contains("STALE mutants-digest.tsv M1"), "{err}");
  Ok(())
}

#[test]
fn pending_is_exit_6_while_a_journal_entry_exists_and_recover_puts_the_file_back()
-> Result<(), Failure> {
  // Test: on the tracked repository `tests/fixtures/cli/journal`, `pending` exits 0 when there is no journal; with a file left mutated and its
  // entry in `.gate/journal` it exits 6 naming the file; `recover` exits 0 and restores it; `pending` is 0 again.
  // Justification: this is the refusal `verify.sh` will make (plan step 4b-3), through the real binary.
  let _held = lock();
  let (_restored, dir) = fixture("journal");
  let repo = dir.display().to_string();
  let (code, out, _) = run(&["pending", "--repository", &repo])?;
  std::assert_eq!(
    (code, out.contains("no journal entry is pending")),
    (0, true),
    "{out}"
  );
  let canonical = std::fs::canonicalize(&dir)?;
  let file = canonical.join("victim.rs");
  typewright_mutate::journal_write::journal_write(
    &typewright_mutate::disk_files::DiskFiles,
    &canonical.join(".gate/journal"),
    &file,
    b"the original",
  )?;
  std::fs::write(&file, "MUTATED")?;
  let (code, out, _) = run(&["pending", "--repository", &repo])?;
  std::assert_eq!(code, 6, "{out}");
  std::assert!(out.contains("victim.rs"), "{out}");
  let (code, out, _) = run(&["recover", "--repository", &repo])?;
  std::assert_eq!(code, 0, "{out}");
  std::assert_eq!(std::fs::read_to_string(&file)?, "the original");
  std::assert_eq!(run(&["pending", "--repository", &repo])?.0, 0);
  Ok(())
}

#[test]
fn prune_is_a_dry_run_until_told_otherwise_and_compare_exits_by_agreement() -> Result<(), Failure> {
  // Test: `prune` with a damaged record in the ledger lists it as `would remove` and leaves it (exit 0); with
  // `--yes` it removes it. `compare` exits 0 for agreeing outputs, 1 for a difference, 2 for a missing file.
  // Justification: the destructive command must default to safe, and `compare` is the plan's equality check.
  let _held = lock();
  let (_restored, dir) = fixture("prune");
  let ledger = dir.join("ledger");
  let key = typewright_mutate::key::Key::of(b"damaged");
  let path = typewright_mutate::ledger_path::ledger_path(&ledger, &key);
  std::fs::create_dir_all(path.parent().ok_or_else(|| Failure::from("no parent"))?)?;
  std::fs::write(&path, "garbage")?;
  let repo = dir.display().to_string();
  let ledger_arg = ledger.display().to_string();
  let (code, out, _) = run(&["prune", "--repository", &repo, "--ledger", &ledger_arg])?;
  std::assert_eq!(code, 0, "{out}");
  std::assert!(
    out.contains("would remove") && out.contains("dry run"),
    "{out}"
  );
  std::assert!(path.exists());
  let (code, out, _) = run(&[
    "prune",
    "--repository",
    &repo,
    "--ledger",
    &ledger_arg,
    "--yes",
  ])?;
  std::assert_eq!(code, 0, "{out}");
  std::assert!(!path.exists());
  // The three outputs are tracked: two that agree (one served from the ledger) and one that differs.
  let (one, two, three) = (dir.join("a.out"), dir.join("b.out"), dir.join("c.out"));
  let paths = |first: &std::path::Path, second: &std::path::Path| {
    (first.display().to_string(), second.display().to_string())
  };
  let (a, b) = paths(&one, &two);
  std::assert_eq!(run(&["compare", &a, &b])?.0, 0);
  let (a, c) = paths(&one, &three);
  std::assert_eq!(run(&["compare", &a, &c])?.0, 1);
  std::assert_eq!(run(&["compare", &a, "/nonexistent/typewright/x.out"])?.0, 2);
  Ok(())
}

#[test]
fn run_needs_the_orchestrator_in_the_repository_and_prune_uses_its_age_setting()
-> Result<(), Failure> {
  // Test: `run` on a repository that has no `mutate/` (the pre-flight's tracked `stale` one) exits 2 and says what is missing (a run keys its
  // verdicts by the orchestrator's identity); `prune` on a ledger holding one VALID record five days old lists
  // nothing at the default 30 days and lists it with `--older-than 3`.
  // Justification: the first is the difference between the commands that need the identity and those that do not;
  // the second is the proof that the age flag reaches the plan, not just the parser.
  let _held = lock();
  let (_restored, dir) = fixture("stale");
  let repo = dir.display().to_string();
  let (code, _, err) = run(&["run", "--repository", &repo])?;
  std::assert_eq!(code, 2, "{err}");
  std::assert!(err.contains("Cargo.toml"), "{err}");
  let ledger = dir.join("ledger");
  let record = typewright_mutate::ledger_record::LedgerRecord {
    key: typewright_mutate::key::Key::of(b"five days old"),
    base: typewright_mutate::key::Key::of(b"b"),
    label: "X".to_string(),
    tests: vec!["t".to_string()],
    unix_seconds: typewright_mutate::unix_now::unix_now() - 5 * 86_400,
  };
  typewright_mutate::ledger_put::ledger_put(
    &typewright_mutate::disk_files::DiskFiles,
    &ledger,
    &record,
  )?;
  let ledger_arg = ledger.display().to_string();
  let (code, out, _) = run(&["prune", "--repository", &repo, "--ledger", &ledger_arg])?;
  std::assert_eq!(code, 0, "{out}");
  std::assert!(out.contains("0 of 1"), "{out}");
  let (code, out, _) = run(&[
    "prune",
    "--repository",
    &repo,
    "--ledger",
    &ledger_arg,
    "--older-than",
    "3",
  ])?;
  std::assert_eq!(code, 0, "{out}");
  std::assert!(
    out.contains("would remove") && out.contains("1 of 1"),
    "{out}"
  );
  Ok(())
}

/// The tracked repository `tests/fixtures/cli/receipt` holds the smallest orchestrator `receipt write` and `receipt verify`
/// accept: a `mutate/Cargo.toml` and a `mutate/src/lib.rs` (the identity is read from them; no cargo is run), and the
/// file `victim.rs` a test leaves mutated.
const RECEIPT: &str = "receipt";

#[test]
fn receipt_alone_exits_2_and_is_not_read_as_prune() -> Result<(), Failure> {
  // Test: `receipt` alone, `receipt bogus`, and `receipt` followed only by flags (one of them `--yes`) exit 2 with
  // the problem on standard error and NOTHING on standard output (no `would remove`, no `dry run`), and a damaged
  // ledger record that `prune --yes` would delete is still there.
  // Justification: the final `_ => Command::Prune` arm of the parser is what an unknown word used to reach; an
  // incomplete `receipt` must fail closed (the design book ch15 §126), never list or delete ledger records.
  let _held = lock();
  let (_restored, dir) = fixture(RECEIPT);
  let ledger = dir.join(".gate/ledger");
  let key = typewright_mutate::key::Key::of(b"damaged");
  let path = typewright_mutate::ledger_path::ledger_path(&ledger, &key);
  std::fs::create_dir_all(path.parent().ok_or_else(|| Failure::from("no parent"))?)?;
  std::fs::write(&path, "garbage")?;
  let repo = dir.display().to_string();
  for arguments in [
    &["receipt"][..],
    &["receipt", "bogus"][..],
    &["receipt", "--repository", &repo][..],
    &["receipt", "--yes", "--repository", &repo][..],
  ] {
    let (code, out, err) = run(arguments)?;
    std::assert_eq!(code, 2, "{arguments:?}: {out}{err}");
    std::assert!(
      !out.contains("would remove") && !out.contains("dry run") && out.is_empty(),
      "{arguments:?}: {out}"
    );
    std::assert!(
      err.contains("unknown command `receipt"),
      "{arguments:?}: {err}"
    );
    std::assert!(path.exists(), "{arguments:?} touched the ledger");
  }
  Ok(())
}

#[test]
fn receipt_verify_with_no_receipt_exits_2_and_names_the_default_file_at_the_repository_root()
-> Result<(), Failure> {
  // Test: `receipt verify` on the tracked repository (a minimal `mutate/` crate, no receipt) exits 2 and names the
  // file `mutation-receipt.txt` at that repository's root; the file is not created.
  // Justification: the default path is the contract the push script and `verify.sh` rely on; a verify that names
  // nothing, or another place, sends the reader to a file that is not the one it looked for.
  let _held = lock();
  let (_restored, dir) = fixture(RECEIPT);
  let default_file = std::fs::canonicalize(&dir)?.join("mutation-receipt.txt");
  let (code, out, err) = run(&[
    "receipt",
    "verify",
    "--repository",
    &dir.display().to_string(),
  ])?;
  let text = format!("{out}{err}");
  std::assert_eq!(code, 2, "{text}");
  std::assert!(text.contains(&default_file.display().to_string()), "{text}");
  std::assert!(!default_file.exists());
  Ok(())
}

#[test]
fn receipt_verify_exits_6_while_a_journal_entry_is_pending() -> Result<(), Failure> {
  // Test: with a file left mutated and its entry in `.gate/journal`, `receipt verify` and `receipt write` exit 6
  // naming the file (not 2 for the absent receipt) and create no receipt; after `recover`, `receipt verify` no
  // longer exits 6 (it reaches the absent receipt and exits 2).
  // Justification: a tree that may still hold a mutation cannot be measured, so the receipt must never be checked
  // or written over it (the same refusal `pending` makes, through the receipt verbs).
  let _held = lock();
  let (_restored, dir) = fixture(RECEIPT);
  let repo = dir.display().to_string();
  let canonical = std::fs::canonicalize(&dir)?;
  let file = canonical.join("victim.rs");
  typewright_mutate::journal_write::journal_write(
    &typewright_mutate::disk_files::DiskFiles,
    &canonical.join(".gate/journal"),
    &file,
    b"the original",
  )?;
  std::fs::write(&file, "MUTATED")?;
  for verb in ["verify", "write"] {
    let (code, out, err) = run(&["receipt", verb, "--repository", &repo])?;
    std::assert_eq!(code, 6, "{verb}: {out}{err}");
    std::assert!(
      format!("{out}{err}").contains("victim.rs"),
      "{verb}: {out}{err}"
    );
  }
  std::assert!(!canonical.join("mutation-receipt.txt").exists());
  let (code, out, _) = run(&["recover", "--repository", &repo])?;
  std::assert_eq!(code, 0, "{out}");
  let (code, out, err) = run(&["receipt", "verify", "--repository", &repo])?;
  std::assert_eq!(code, 2, "{out}{err}");
  Ok(())
}

#[test]
fn receipt_write_and_verify_refuse_a_repository_without_the_orchestrator_and_create_no_file()
-> Result<(), Failure> {
  // Test: on the tracked repository with no `mutate/`, `receipt write` and `receipt verify` each exit 2, say on
  // standard error what is missing (`Cargo.toml`), print nothing on standard output, and leave the directory empty.
  // Justification: a receipt is keyed by the orchestrator's identity (it is in every gate's base), so a repository
  // without one cannot be written or checked; the refusal must come before any file is made.
  let _held = lock();
  // An empty directory cannot be tracked, so it is made here, below the fixture; the guard removes it.
  let (_restored, dir) = fixture("empty");
  std::fs::create_dir_all(&dir)?;
  let repo = dir.display().to_string();
  for verb in ["write", "verify"] {
    let (code, out, err) = run(&["receipt", verb, "--repository", &repo])?;
    std::assert_eq!(code, 2, "{verb}: {out}{err}");
    std::assert!(err.contains("Cargo.toml"), "{verb}: {err}");
    std::assert!(out.is_empty(), "{verb}: {out}");
  }
  std::assert_eq!(std::fs::read_dir(&dir)?.count(), 0, "a file was created");
  Ok(())
}

#[test]
fn the_receipt_flag_overrides_the_default_path_in_the_message() -> Result<(), Failure> {
  // Test: `receipt verify --receipt X` on the tracked repository with no file at X exits 2 and names X, and does
  // not name the default file at the repository root.
  // Justification: `--receipt` is how a receipt is checked where it was fetched to; if the flag were parsed and
  // dropped, verify would report on (and read) the default file while the user believed it read X.
  let _held = lock();
  let (_restored, dir) = fixture(RECEIPT);
  let custom = dir.join("custom-receipt.txt");
  let custom_arg = custom.display().to_string();
  let default_file = std::fs::canonicalize(&dir)?.join("mutation-receipt.txt");
  let (code, out, err) = run(&[
    "receipt",
    "verify",
    "--repository",
    &dir.display().to_string(),
    "--receipt",
    &custom_arg,
  ])?;
  let text = format!("{out}{err}");
  std::assert_eq!(code, 2, "{text}");
  std::assert!(text.contains(&custom_arg), "{text}");
  std::assert!(
    !text.contains(&default_file.display().to_string()),
    "{text}"
  );
  Ok(())
}

#[test]
fn receipt_verify_checks_a_receipt_against_all_twenty_gates_including_mutate() -> Result<(), Failure>
{
  // Test: the golden two-gate receipt (`digest` and `mutate`), placed at the root of the tracked repository, exits 1
  // and names `host-core` (the first gate of the table that the receipt lacks); it does not call `mutate` an
  // extra gate.
  // Justification: the receipt covers the whole table `GATES`, `mutate` included. The `--only` selection
  // (`select_gates`) drops `mutate`, so a verify built on it would call the receipt's `mutate` line an extra gate
  // (and could never accept a real receipt): this test fails exactly then.
  let _held = lock();
  let (_restored, dir) = fixture(RECEIPT);
  std::fs::write(
    dir.join("mutation-receipt.txt"),
    include_str!("logs/receipt_golden.txt"),
  )?;
  let (code, out, err) = run(&[
    "receipt",
    "verify",
    "--repository",
    &dir.display().to_string(),
  ])?;
  let text = format!("{out}{err}");
  std::assert_eq!(code, 1, "{text}");
  std::assert!(text.contains("host-core"), "{text}");
  std::assert!(!text.contains("is not in this tool's gate table"), "{text}");
  Ok(())
}
