//! `run_mutant`: applies one mutant, runs the judge, restores the file, and says what happened.
//!
//! In order, each step a claim the next relies on:
//! 1. the file is read and the fragment checked (`check_fragment`): a missing file, a fragment that is not there
//!    often enough, or one whose occurrence is a comment or in the test module is `NotApplied`, and no judge runs.
//!    (The shipped `mutate.sh` caught only the second; a comment or test occurrence was caught only by the
//!    separate pre-flight. Refusing all three here means no path can run a mutant that tests nothing.)
//! 2. the edit goes through `AppliedEdit`, journalled first;
//! 3. the judge runs; its result is KEPT as a `Result` and the file is restored BEFORE that result is looked at,
//!    so an error from the judge can never leave a mutation behind;
//! 4. the restore is verified (`AppliedEdit::restore`), and a failure there is an error, not a verdict;
//! 5. only then is the run classified and the verdict decided.
//!
//! Revision History
//! - 2026-10-26T08:45:00Z @AI(PRD-875-EXT P14 phase 2): NEW.

/// Runs `row` in `context` and returns its verdict.
pub fn run_mutant(
  context: &crate::mutant_context::MutantContext<'_>,
  row: &crate::mutant_row::MutantRow,
) -> std::result::Result<crate::verdict::Verdict, crate::mutate_error::MutateError> {
  let not_applied = |reason: std::string::String| {
    std::result::Result::Ok(crate::verdict::Verdict::NotApplied { reason })
  };
  let path = context.repository.join(&row.file);
  let bytes = match std::fs::read(&path) {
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
  let edit = crate::applied_edit::AppliedEdit::apply(context.journal, &path, &mutated)?;
  let run = crate::run_command::run_command(
    "cargo",
    &crate::judge_arguments::judge_arguments(context.flags),
    context.directory,
    context.environment,
    context.timeout,
  );
  edit.restore()?;
  let run = run?;
  let judged = crate::classify_judge::classify_judge(run.exit_code, run.timed_out, &run.output);
  std::result::Result::Ok(crate::decide_verdict::decide_verdict(
    judged,
    row.note.as_deref(),
  ))
}
