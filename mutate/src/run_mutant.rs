//! `run_mutant`: applies one mutant, runs the judge, restores the file, and says what happened.
//!
//! In order, each step a claim the next relies on:
//! 1. the file is read and the fragment checked (`check_fragment`): a missing file, a fragment that is not there
//!    often enough, or one whose occurrence is a comment or in the test module is `NotApplied`, and no judge runs.
//!    (The shipped `mutate.sh` caught only the second; a comment or test occurrence was caught only by the
//!    separate pre-flight. Refusing all three here means no path can run a mutant that tests nothing.)
//! 2. the edit goes through `AppliedEdit`, journalled first;
//! 3. the judge runs (`staged_judge`: the gate's first stage when it has one, then the full judge unless that stage
//!    named a failing test); its result is KEPT as a `Result` and the file is restored BEFORE that result is looked
//!    at, so an error from either stage can never leave a mutation behind;
//! 4. the restore is verified (`AppliedEdit::restore`), and a failure there is an error, not a verdict;
//! 5. only then is the run classified and the verdict decided: by `decide_refusal` when the row's note declares a
//!    refusal (`Refusal`), which reads the build log, and by `decide_verdict` otherwise.
//!
//! Revision History
//! - 2026-10-26T08:45:00Z @AI(typewright-v1 P14 phase 2): NEW.
//! - 2026-10-28T09:40:00Z @AI(typewright-v1 P14 phase 4): a row's `file` must be a plain path below the repository (`list_file_path`); an absolute path or a `..` is `NotApplied` and nothing is read or edited (plan section 8: a list cannot make the tool edit `~/.ssh`).
//! - 2026-11-28T01:24:59Z @AI(typewright-v1 SPD-3, on the owner's ruling "Two-stage judge"): the judge runs through `staged_judge`.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T13:17:54Z @AI(typewright-v1 REFUSED verdict, on the owner's ruling "REFUSED verdict (Recommended)"): a row whose note declares a refusal is decided by `decide_refusal` over the judge's log; every other row as before.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): applies the mutation through the file port; its tests run on `MemoryFiles`.

/// Runs `row` in `context` and returns its verdict.
pub fn run_mutant(
  files: &dyn crate::files_port::FilesPort,
  context: &crate::mutant_context::MutantContext<'_>,
  row: &crate::mutant_row::MutantRow,
) -> std::result::Result<crate::verdict::Verdict, crate::mutate_error::MutateError> {
  let not_applied = |reason: std::string::String| {
    std::result::Result::Ok(crate::verdict::Verdict::NotApplied { reason })
  };
  let std::option::Option::Some(path) =
    crate::list_file_path::list_file_path(context.repository, &row.file)
  else {
    return not_applied(std::format!(
      "{} is not a plain path below the repository (absolute, `..` or empty)",
      row.file
    ));
  };
  let bytes = match files.read(&path) {
    std::result::Result::Ok(bytes) => bytes,
    std::result::Result::Err(error) => {
      return not_applied(std::format!("cannot read {}: {error}", row.file));
    }
  };
  let text = match std::string::String::from_utf8(bytes) {
    std::result::Result::Ok(text) => text,
    std::result::Result::Err(_) => return not_applied(std::format!("{} is not UTF-8", row.file)),
  };
  match crate::fragment_check::check_fragment(&text, &row.old, row.occurrence) {
    crate::fragment_check::FragmentCheck::Stale { found } => {
      return not_applied(std::format!(
        "`{}` occurs {found} time(s) in {}, wanted occurrence {}",
        row.old,
        row.file,
        row.occurrence
      ));
    }
    crate::fragment_check::FragmentCheck::NoOp { position } => {
      return not_applied(std::format!(
        "occurrence {} of `{}` in {} is in {position:?}, so editing it changes nothing a test runs",
        row.occurrence,
        row.old,
        row.file
      ));
    }
    crate::fragment_check::FragmentCheck::Sound => {}
  }
  let std::option::Option::Some(mutated) =
    crate::replace_nth::replace_nth(&text, &row.old, &row.new, row.occurrence)
  else {
    return not_applied(std::format!(
      "occurrence {} of `{}` could not be replaced",
      row.occurrence,
      row.old
    ));
  };
  let edit = crate::applied_edit::AppliedEdit::apply(files, context.journal, &path, &mutated)?;
  let run = crate::staged_judge::staged_judge(context.first, context.flags, |arguments| {
    crate::run_command::run_command(
      "cargo",
      arguments,
      context.directory,
      context.environment,
      context.timeout,
    )
  });
  edit.restore()?;
  let run = run?;
  let judged = crate::classify_judge::classify_judge(run.exit_code, run.timed_out, &run.output);
  match row.note.as_deref().and_then(crate::refusal::Refusal::parse) {
    std::option::Option::Some(refusal) => std::result::Result::Ok(
      crate::decide_refusal::decide_refusal(judged, &refusal, &run.output),
    ),
    std::option::Option::None => std::result::Result::Ok(crate::decide_verdict::decide_verdict(
      judged,
      row.note.as_deref(),
    )),
  }
}

#[cfg(test)]
mod tests {
  fn row(file: &str) -> crate::mutant_row::MutantRow {
    crate::mutant_row::MutantRow {
      label: "X01".to_string(),
      file: file.to_string(),
      old: "a".to_string(),
      new: "b".to_string(),
      occurrence: 1,
      note: std::option::Option::None,
    }
  }

  #[test]
  fn a_file_outside_the_repository_is_not_applied_and_nothing_is_touched() {
    // Test: with a real file OUTSIDE the repository directory holding the fragment, rows naming it by an absolute
    // path and by `../` both give `NotApplied` ("not a plain path"), the file keeps its bytes, and no journal
    // directory is created.
    // Justification: this is the guard against a mutant list editing a file anywhere the user can write. The
    // outside file really contains `a`, so only the path check can be what stops the edit; reaching the judge would
    // also need cargo, which the directory below does not have a manifest for.
    let files = crate::memory_files::MemoryFiles::new();
    let port: &dyn crate::files_port::FilesPort = &files;
    let base = std::path::Path::new("/base");
    let repository = base.join("repository");
    let journal = base.join("journal");
    files.put_dir(&repository);
    let outside = base.join("outside.rs");
    files.put_file(&outside, "let a = 1;\n");
    let context = crate::mutant_context::MutantContext {
      repository: &repository,
      directory: &repository,
      flags: &[],
      environment: &[],
      timeout: std::time::Duration::from_secs(5),
      journal: &journal,
      first: &[],
    };
    for file in [outside.display().to_string(), "../outside.rs".to_string()] {
      match super::run_mutant(port, &context, &row(&file)) {
        std::result::Result::Ok(crate::verdict::Verdict::NotApplied { reason }) => {
          std::assert!(reason.contains("not a plain path"), "{reason}");
        }
        other => std::panic!("expected NotApplied for {file}, got {other:?}"),
      }
    }
    std::assert_eq!(port.read_text(&outside).unwrap_or_default(), "let a = 1;\n");
    std::assert!(port.kind(&journal).is_err());
  }
}
