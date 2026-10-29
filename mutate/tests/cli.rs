//! The `typewright-mutate` BINARY, run as a program: exit codes, what goes to which stream, and the commands that
//! need no long run (`list`, `preflight`, `pending`, `recover`, `prune`, `compare`) plus the refusals of `run`.
//!
//! `preflight` is run on THIS repository's own lists, so it is also the Rust twin of the bash pre-flight: the same
//! 17 lists must pass both. A real `run` is exercised end to end by `runner_fixture` and `runner_lanes` (library
//! calls on real cargo runs) and on the M1 against the bash tool (plan step 4b); doing it here would mutate the
//! repository this test is running in.
//!
//! Revision History
//! - 2026-10-28T16:10:00Z @AI(PRD-875-EXT P14 phase 4): NEW.

extern crate sha2 as _;
extern crate thiserror as _;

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

fn scratch(name: &str) -> Result<std::path::PathBuf, Failure> {
  let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("cli-{name}"));
  let _ = std::fs::remove_dir_all(&dir);
  std::fs::create_dir_all(&dir)?;
  Ok(dir)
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
  // Test: `preflight` on this repository (all 17 gates the tool runs) exits 0 and says pre-flight OK; on a scratch
  // repository whose one list has a fragment that is not in its file it exits 2, with a `STALE` line on standard error.
  // Justification: this is the Rust pre-flight judged against the live lists, the same population the bash one reads.
  let (code, out, err) = run(&["preflight", "--repository", &repository()?])?;
  std::assert_eq!(code, 0, "{out}{err}");
  std::assert!(out.contains("pre-flight OK"), "{out}");
  let dir = scratch("stale")?;
  std::fs::create_dir_all(dir.join("scripts"))?;
  std::fs::write(
    dir.join("scripts/mutants-digest.tsv"),
    "M1\tsrc/a.rs\tnot here\tx\t1\t-\n",
  )?;
  std::fs::create_dir_all(dir.join("src"))?;
  std::fs::write(dir.join("src/a.rs"), "fn f() {}\n")?;
  for list in [
    "host-core",
    "sink",
    "syntax",
    "printer",
    "typed",
    "harness",
    "host",
    "timers",
    "window",
    "attributes",
    "sink-host",
    "selectors",
    "nodelist",
    "tree",
    "fetch",
    "oracle",
  ] {
    let name = match list {
      "typed" => "mutants.tsv".to_string(),
      other => format!("mutants-{other}.tsv"),
    };
    std::fs::write(dir.join("scripts").join(name), "")?;
  }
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
  // Test: on a scratch repository, `pending` exits 0 when there is no journal; with a file left mutated and its
  // entry in `.gate/journal` it exits 6 naming the file; `recover` exits 0 and restores it; `pending` is 0 again.
  // Justification: this is the refusal `verify.sh` will make (plan step 4b-3), through the real binary.
  let dir = scratch("journal")?;
  let repo = dir.display().to_string();
  let (code, out, _) = run(&["pending", "--repository", &repo])?;
  std::assert_eq!(
    (code, out.contains("no journal entry is pending")),
    (0, true),
    "{out}"
  );
  let canonical = std::fs::canonicalize(&dir)?;
  let file = canonical.join("victim.rs");
  std::fs::write(&file, "the original")?;
  typewright_mutate::journal_write::journal_write(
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
  let dir = scratch("prune")?;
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
  let (one, two, three) = (dir.join("a.out"), dir.join("b.out"), dir.join("c.out"));
  std::fs::write(&one, "KILLED       X  by: a \n")?;
  std::fs::write(&two, "KILLED       X  by: b (served from ledger)\n")?;
  std::fs::write(&three, "SURVIVED     X   <- the tests did not notice\n")?;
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
  // Test: `run` on a scratch repository that has no `mutate/` exits 2 and says what is missing (a run keys its
  // verdicts by the orchestrator's identity); `prune` on a ledger holding one VALID record five days old lists
  // nothing at the default 30 days and lists it with `--older-than 3`.
  // Justification: the first is the difference between the commands that need the identity and those that do not;
  // the second is the proof that the age flag reaches the plan, not just the parser.
  let dir = scratch("needs")?;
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
  typewright_mutate::ledger_put::ledger_put(&ledger, &record)?;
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
