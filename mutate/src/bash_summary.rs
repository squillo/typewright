//! `bash_summary`: reads what the bash mutation tool printed and turns it into evidence, or refuses it.
//!
//! The `mutate` gate judges this tool's own code, so the orchestrator never runs it (the design book ch15 §78): the
//! bash tool (`scripts/mutate.sh`) does, and `receipt write` is handed its output file. That file is an input
//! anything may have written, so the parser accepts exactly the shape the bash tool prints and nothing looser:
//! ONE line `== N mutants: K KILLED, S SURVIVED, E EXPECTED, I INVALID, A NOT APPLIED, F stale note(s)` whose seven
//! numbers are plain decimal (no sign, no space, no leading zero); a total equal to the list's row count (a list
//! edited after the run is refused); counts that add up to the total; no kill that names no failing test (the bash
//! tool counts a crash or a signal as KILLED and says so only in that line's text, so such a run cannot certify
//! anything); and a last non-empty line `MUTATION GATE OK`. A survivor, an invalid mutant or a mutant that was not
//! applied is not an unusable output but a gate that did not hold: `BashNotClean`, reported before the final line is
//! read, so a real failed run says what failed. Stale notes (a mutant with a note that was killed anyway) do not make
//! a gate unclean.
//!
//! Revision History
//! - 2026-11-06T19:46:19Z @AI(typewright-v1 P14 phase 5): NEW (lane L4).
//! - 2026-11-06T20:50:09Z @AI(typewright-v1 P14 phase 5, lane L11-U): test that the quoted summary line is cut at sixty characters, not bytes, and escaped.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// What every line of the summary starts with.
const SUMMARY_PREFIX: &str = "== ";

/// The text after the first number of the summary line; it also identifies the line.
const FIRST_MARKER: &str = " mutants: ";

/// The text after each of the six later numbers of the summary line, in order (the last ends the line).
const LATER_MARKERS: [&str; 6] = [
  " KILLED, ",
  " SURVIVED, ",
  " EXPECTED, ",
  " INVALID, ",
  " NOT APPLIED, ",
  " stale note(s)",
];

/// The line the bash tool prints last when its gate held.
const OK_LINE: &str = "MUTATION GATE OK";

/// What the bash tool prints for a kill that names no failing test (`scripts/mutate.sh`).
const CRASH_MARK: &str = "(no failing test named";

/// The refusal for an output that cannot be used.
fn refused(reason: std::string::String) -> crate::receipt_problem::ReceiptProblem {
  crate::receipt_problem::ReceiptProblem::BashSummary { reason }
}

/// `text` cut to 60 characters and printed with control characters escaped.
fn shown(text: &str) -> std::string::String {
  let cut: std::string::String = text.chars().take(60).collect();
  std::format!("{cut:?}")
}

/// `text` as a count, if it is plain decimal in its canonical spelling (so `007` and `+5` are not).
fn plain_count(text: &str) -> std::option::Option<usize> {
  crate::ascii_number::ascii_number(text)
    .filter(|number| number.to_string() == text)
    .and_then(|number| usize::try_from(number).ok())
}

/// The one line of `output` that is the summary line, or why there is not exactly one.
fn summary_line(output: &str) -> std::result::Result<&str, crate::receipt_problem::ReceiptProblem> {
  let mut lines = output
    .split('\n')
    .filter(|line| line.starts_with(SUMMARY_PREFIX) && line.contains(FIRST_MARKER.trim_end()));
  match (lines.next(), lines.next()) {
    (std::option::Option::Some(line), std::option::Option::None) => std::result::Result::Ok(line),
    (std::option::Option::None, _) => std::result::Result::Err(refused(std::string::String::from(
      "the output has no `== N mutants:` summary line: the bash run did not finish, or this is not its output",
    ))),
    (std::option::Option::Some(_), std::option::Option::Some(_)) => {
      std::result::Result::Err(refused(std::string::String::from(
        "the output has more than one `== N mutants:` summary line: it is not one gate's output",
      )))
    }
  }
}

/// The seven numbers of `line`, if it is exactly the summary line.
fn counts(line: &str) -> std::option::Option<[usize; 7]> {
  let mut rest = line.strip_prefix(SUMMARY_PREFIX)?;
  let mut numbers = std::vec::Vec::new();
  for marker in std::iter::once(FIRST_MARKER).chain(LATER_MARKERS) {
    let (text, after) = rest.split_once(marker)?;
    numbers.push(plain_count(text)?);
    rest = after;
  }
  if !rest.is_empty() {
    return std::option::Option::None;
  }
  <[usize; 7] as std::convert::TryFrom<std::vec::Vec<usize>>>::try_from(numbers).ok()
}

/// The evidence `line` states, if it is exactly the summary line.
fn evidence_of(line: &str) -> std::option::Option<crate::bash_evidence::BashEvidence> {
  let [
    total,
    killed,
    survived,
    expected,
    invalid,
    not_applied,
    stale_notes,
  ] = counts(line)?;
  std::option::Option::Some(crate::bash_evidence::BashEvidence {
    total,
    killed,
    survived,
    expected,
    invalid,
    not_applied,
    stale_notes,
  })
}

/// The five outcomes added together (every mutant has exactly one), or `None` if the sum overflows.
fn outcomes(evidence: &crate::bash_evidence::BashEvidence) -> std::option::Option<usize> {
  evidence
    .killed
    .checked_add(evidence.survived)?
    .checked_add(evidence.expected)?
    .checked_add(evidence.invalid)?
    .checked_add(evidence.not_applied)
}

/// Whether the last non-empty line of `output` is the bash tool's OK line.
fn ends_clean(output: &str) -> bool {
  output.split('\n').rev().find(|line| !line.is_empty()) == std::option::Option::Some(OK_LINE)
}

/// The evidence in the bash tool's `output` for a list of `rows` rows, or the reason it cannot be used.
pub fn bash_summary(
  output: &str,
  rows: usize,
) -> std::result::Result<crate::bash_evidence::BashEvidence, crate::receipt_problem::ReceiptProblem>
{
  let line = summary_line(output)?;
  let evidence = evidence_of(line).ok_or_else(|| {
    refused(std::format!(
      "the summary line {} is not exactly `== N mutants: K KILLED, S SURVIVED, E EXPECTED, I INVALID, A NOT APPLIED, F stale note(s)` with plain decimal counts",
      shown(line)
    ))
  })?;
  if evidence.total != rows {
    return std::result::Result::Err(refused(std::format!(
      "the bash run judged {} mutant(s) but the list has {rows} row(s): the list changed after the run, or this is another list's output",
      evidence.total
    )));
  }
  if outcomes(&evidence) != std::option::Option::Some(evidence.total) {
    return std::result::Result::Err(refused(std::format!(
      "the counts of the summary line do not add up to its total of {}: it is not the bash tool's",
      evidence.total
    )));
  }
  if evidence.survived > 0 || evidence.invalid > 0 || evidence.not_applied > 0 {
    return std::result::Result::Err(crate::receipt_problem::ReceiptProblem::BashNotClean {
      survived: evidence.survived,
      invalid: evidence.invalid,
      not_applied: evidence.not_applied,
    });
  }
  if output.contains(CRASH_MARK) {
    return std::result::Result::Err(refused(std::format!(
      "the output holds {CRASH_MARK:?}: the bash tool counts a crash or a signal as a kill, so this run cannot certify the gate"
    )));
  }
  if !ends_clean(output) {
    return std::result::Result::Err(refused(std::format!(
      "the output does not end with `{OK_LINE}`: the bash run did not finish clean"
    )));
  }
  std::result::Result::Ok(evidence)
}

#[cfg(test)]
mod tests {
  /// The summary line with these seven numbers: total, killed, survived, expected, invalid, not applied, stale notes.
  fn summary_of(numbers: [&str; 7]) -> std::string::String {
    std::format!(
      "== {} mutants: {} KILLED, {} SURVIVED, {} EXPECTED, {} INVALID, {} NOT APPLIED, {} stale note(s)",
      numbers[0],
      numbers[1],
      numbers[2],
      numbers[3],
      numbers[4],
      numbers[5],
      numbers[6]
    )
  }

  /// Two mutants, both killed, nothing else.
  const CLEAN: [&str; 7] = ["2", "2", "0", "0", "0", "0", "0"];

  /// A realistic output around `summary`, ending in `last`.
  fn output_with(summary: &str, last: &str) -> std::string::String {
    std::format!(
      "baseline: the unmutated tree passes its judge\nKILLED       MR01-a  by: tests::one \nEXPECTED     MR02-b  (it survives)\n\n{summary}\n== kill rate over the mutants that count (killed / (killed + survived)): 2 of 2\n{last}\n"
    )
  }

  /// A clean output with these numbers.
  fn clean_output(numbers: [&str; 7]) -> std::string::String {
    output_with(&summary_of(numbers), "MUTATION GATE OK")
  }

  /// The reason of a `BashSummary` refusal; anything else fails the test.
  fn refusal(
    result: std::result::Result<
      crate::bash_evidence::BashEvidence,
      crate::receipt_problem::ReceiptProblem,
    >,
  ) -> std::string::String {
    match result {
      std::result::Result::Err(crate::receipt_problem::ReceiptProblem::BashSummary { reason }) => {
        reason
      }
      other => std::panic!("expected BashSummary, got {other:?}"),
    }
  }

  /// The three counts of a `BashNotClean` refusal; anything else fails the test.
  fn not_clean(
    result: std::result::Result<
      crate::bash_evidence::BashEvidence,
      crate::receipt_problem::ReceiptProblem,
    >,
  ) -> (usize, usize, usize) {
    match result {
      std::result::Result::Err(crate::receipt_problem::ReceiptProblem::BashNotClean {
        survived,
        invalid,
        not_applied,
      }) => (survived, invalid, not_applied),
      other => std::panic!("expected BashNotClean, got {other:?}"),
    }
  }

  #[test]
  fn a_real_summary_with_the_final_ok_line_parses_into_its_counts() {
    // Test: the bash tool's own summary line for 563 mutants (562 killed, 1 expected) followed by `MUTATION GATE OK`
    // gives exactly those counts; a second line with a different value in every column that can be non-zero in a
    // clean run (total 10, killed 7, expected 3, stale notes 2) gives those.
    // Justification: this is the one shape `receipt write` accepts from the bash gate, and a parser that read a
    // column from its neighbour would certify the wrong thing.
    let real = "== 563 mutants: 562 KILLED, 0 SURVIVED, 1 EXPECTED, 0 INVALID, 0 NOT APPLIED, 0 stale note(s)";
    std::assert_eq!(
      super::bash_summary(&output_with(real, "MUTATION GATE OK"), 563),
      std::result::Result::Ok(crate::bash_evidence::BashEvidence {
        total: 563,
        killed: 562,
        survived: 0,
        expected: 1,
        invalid: 0,
        not_applied: 0,
        stale_notes: 0,
      })
    );
    std::assert_eq!(
      super::bash_summary(&clean_output(["10", "7", "0", "3", "0", "0", "2"]), 10),
      std::result::Result::Ok(crate::bash_evidence::BashEvidence {
        total: 10,
        killed: 7,
        survived: 0,
        expected: 3,
        invalid: 0,
        not_applied: 0,
        stale_notes: 2,
      })
    );
  }

  #[test]
  fn no_summary_line_or_two_summary_lines_are_refused() {
    // Test: an empty output, an output that is only the OK line, an output of ordinary lines, and one whose only
    // `==` line is the kill-rate line give a `BashSummary` that says there is no summary; two identical summary
    // lines, and one good summary line beside one malformed `== ... mutants:` line, say there is more than one.
    // Justification: a run that died before its summary, or two runs' output joined together, must never be read as
    // one gate's verdict.
    std::assert!(super::bash_summary(&clean_output(CLEAN), 2).is_ok());
    for text in [
      "",
      "MUTATION GATE OK\n",
      "baseline: the unmutated tree passes its judge\nKILLED       MR01-a  by: tests::one\nMUTATION GATE OK\n",
      "== kill rate over the mutants that count (killed / (killed + survived)): 2 of 2\nMUTATION GATE OK\n",
    ] {
      std::assert!(
        refusal(super::bash_summary(text, 2)).contains("no `== N mutants:` summary"),
        "{text:?}"
      );
    }
    let one = summary_of(CLEAN);
    let twice = std::format!("{one}\n{one}\nMUTATION GATE OK\n");
    std::assert!(refusal(super::bash_summary(&twice, 2)).contains("more than one"));
    let beside = std::format!("== 2 mutants: x\n{one}\nMUTATION GATE OK\n");
    std::assert!(refusal(super::bash_summary(&beside, 2)).contains("more than one"));
  }

  #[test]
  fn an_output_that_does_not_end_in_mutation_gate_ok_is_refused_including_a_failed_one() {
    // Test: a clean summary followed by `MUTATION GATE FAILED`, by nothing at all, by `MUTATION GATE OK extra`, by
    // `MUTATION GATE OK ` with a trailing space, by the lower-case words and by `MUTATION GATE OK` with a carriage
    // return is refused with a reason naming `MUTATION GATE OK`.
    // Justification: the final line is the bash tool's own verdict on its run; an output that lacks it was cut
    // short or failed, and a near-miss spelling must not pass for it.
    let summary = summary_of(CLEAN);
    for last in [
      "MUTATION GATE FAILED",
      "MUTATION GATE OK extra",
      "MUTATION GATE OK ",
      "mutation gate ok",
      "MUTATION GATE OK\r",
    ] {
      let reason = refusal(super::bash_summary(&output_with(&summary, last), 2));
      std::assert!(reason.contains("MUTATION GATE OK"), "{last:?}: {reason}");
    }
    let cut = std::format!("{summary}\n");
    std::assert!(refusal(super::bash_summary(&cut, 2)).contains("MUTATION GATE OK"));
  }

  #[test]
  fn a_survivor_an_invalid_or_a_not_applied_mutant_is_not_clean_and_each_is_counted() {
    // Test: each of survived, invalid and not applied alone (at 1 and at a larger number, so a boundary and a
    // column swap both show) gives `BashNotClean` with that count in its own field and zero in the others, whether
    // the final line is the OK line or `MUTATION GATE FAILED` (a real failed run).
    // Justification: a gate that did not hold is a different refusal from an output that cannot be read, and the
    // operator must be told which count failed, not just that something did.
    let cases = [
      (["4", "2", "1", "1", "0", "0", "0"], (1, 0, 0)),
      (["4", "2", "0", "1", "1", "0", "0"], (0, 1, 0)),
      (["4", "2", "0", "1", "0", "1", "0"], (0, 0, 1)),
      (["5", "2", "2", "1", "0", "0", "0"], (2, 0, 0)),
      (["6", "2", "0", "1", "3", "0", "0"], (0, 3, 0)),
      (["7", "2", "0", "1", "0", "4", "0"], (0, 0, 4)),
    ];
    for (numbers, expected) in cases {
      let total = numbers[0].parse::<usize>().unwrap_or(0);
      for last in ["MUTATION GATE OK", "MUTATION GATE FAILED"] {
        let output = output_with(&summary_of(numbers), last);
        std::assert_eq!(
          not_clean(super::bash_summary(&output, total)),
          expected,
          "{numbers:?} {last}"
        );
      }
    }
  }

  #[test]
  fn stale_notes_do_not_make_a_summary_unclean() {
    // Test: a summary with two stale notes (killed mutants whose note said they would survive) and everything
    // else clean is accepted and carries `stale_notes == 2`.
    // Justification: a stale note is a list that is too pessimistic, not a gate that failed; the receipt records
    // the verdict from the list (CD-3) and the runner already flags stale notes.
    let output = clean_output(["3", "3", "0", "0", "0", "0", "2"]);
    let evidence =
      super::bash_summary(&output, 3).unwrap_or_else(|problem| std::panic!("{problem}"));
    std::assert_eq!(evidence.stale_notes, 2);
    std::assert_eq!(evidence.killed, 3);
  }

  #[test]
  fn a_count_that_is_not_plain_ascii_digits_is_refused() {
    // Test: in each of the seven positions, `+2`, ` 2`, `2 `, `2x`, `-2`, `02`, `002`, an empty count, a count of
    // 20 zeros and a 2, a count one past the largest u64 and an Arabic-Indic two are each refused with a
    // `BashSummary`; the same line with plain `2` is accepted.
    // Justification: Rust's own number parser takes `+2`, and a leading zero is a spelling the bash tool never
    // prints; an exact grammar is the whole defence of an input anything may have written. `02` and the 20-digit
    // zero-padded count equal a valid value, so only the canonical-spelling check can refuse them.
    std::assert!(super::bash_summary(&clean_output(CLEAN), 2).is_ok());
    let bad = [
      "+2",
      " 2",
      "2 ",
      "2x",
      "-2",
      "02",
      "002",
      "",
      "00000000000000000002",
      "18446744073709551616",
      "\u{0662}",
    ];
    for (position, _) in CLEAN.iter().enumerate() {
      for text in bad {
        let mut numbers = CLEAN;
        numbers[position] = text;
        let result = super::bash_summary(&clean_output(numbers), 2);
        std::assert!(
          matches!(
            result,
            std::result::Result::Err(crate::receipt_problem::ReceiptProblem::BashSummary { .. })
          ),
          "position {position}, count {text:?}: {result:?}"
        );
      }
    }
  }

  #[test]
  fn a_kill_with_no_failing_test_named_is_refused_because_the_bash_tool_counts_a_crash_as_killed() {
    // Test: an otherwise clean output with the bash tool's own crash line (`KILLED  label  by: (no failing test
    // named: a crash or a signal; treat as suspect)`) is refused with a reason naming it; the same output without
    // that line is accepted.
    // Justification: `scripts/mutate.sh` counts a non-zero exit with no named test as a kill and prints that text,
    // and its summary has no crash count, so this line is the only place a crash shows; a receipt must not certify
    // a mutant that crashed the judge.
    let summary = summary_of(CLEAN);
    let crash = std::format!(
      "KILLED       MR03-c  by: (no failing test named: a crash or a signal; treat as suspect)\n{}\n",
      output_with(&summary, "MUTATION GATE OK")
    );
    std::assert!(refusal(super::bash_summary(&crash, 2)).contains("no failing test named"));
    std::assert!(super::bash_summary(&output_with(&summary, "MUTATION GATE OK"), 2).is_ok());
  }

  #[test]
  fn a_total_that_differs_from_the_lists_row_count_is_refused() {
    // Test: a clean summary for 3 mutants is accepted for a list of 3 rows and refused for lists of 2, 4 and 0
    // rows, with a reason about the row count.
    // Justification: the bash run is bound to the list only by this number, so a list edited after the run (a row
    // added or removed) must not be certified by the old run.
    let output = clean_output(["3", "3", "0", "0", "0", "0", "0"]);
    std::assert!(super::bash_summary(&output, 3).is_ok());
    for rows in [2, 4, 0] {
      std::assert!(
        refusal(super::bash_summary(&output, rows)).contains("row(s)"),
        "{rows}"
      );
    }
  }

  #[test]
  fn counts_that_do_not_add_up_to_the_total_are_refused() {
    // Test: killed + survived + expected + invalid + not applied one short of the total, one over it, and a sum
    // that overflows usize (killed at its largest plus expected 2) are each refused with a `BashSummary`; the sum
    // that equals the total is accepted.
    // Justification: every mutant has exactly one outcome in the bash tool, so counts that do not add up are not
    // its output; the overflow case must be a refusal, not a panic or a wrapped-around match.
    std::assert!(
      super::bash_summary(&clean_output(["5", "3", "0", "2", "0", "0", "0"]), 5).is_ok()
    );
    for numbers in [
      ["5", "2", "0", "2", "0", "0", "0"],
      ["5", "2", "0", "4", "0", "0", "0"],
      ["5", "18446744073709551615", "0", "2", "0", "0", "0"],
    ] {
      let reason = refusal(super::bash_summary(&clean_output(numbers), 5));
      std::assert!(reason.contains("add up"), "{numbers:?}: {reason}");
    }
  }

  #[test]
  fn a_summary_line_with_trailing_text_or_the_wrong_words_is_refused() {
    // Test: the summary line with `killed` in lower case, with text after `stale note(s)`, with a trailing space,
    // with `stale notes`, with a doubled space after `mutants:`, with no space after a comma, with the last
    // column missing, with `STALE` for `NOT APPLIED`, with `mutant:` for `mutants:`, with three equals signs and
    // with a leading space is refused with a `BashSummary`.
    // Justification: the line's words are the grammar; a near-miss is another program's output or a hand edit.
    let good = summary_of(CLEAN);
    let wrong = [
      good.replace("2 KILLED", "2 killed"),
      std::format!("{good} extra"),
      std::format!("{good} "),
      good.replace("stale note(s)", "stale notes"),
      good.replace("mutants: ", "mutants:  "),
      good.replace("KILLED, ", "KILLED,"),
      good.replace(", 0 stale note(s)", ""),
      good.replace("NOT APPLIED", "STALE"),
      good.replace("mutants:", "mutant:"),
      good.replace("== ", "=== "),
      std::format!(" {good}"),
    ];
    for line in wrong {
      let result = super::bash_summary(&output_with(&line, "MUTATION GATE OK"), 2);
      std::assert!(
        matches!(
          result,
          std::result::Result::Err(crate::receipt_problem::ReceiptProblem::BashSummary { .. })
        ),
        "{line:?}: {result:?}"
      );
    }
  }

  #[test]
  fn the_ok_line_must_be_the_last_non_empty_line_not_a_line_in_the_middle() {
    // Test: the OK line followed by another line, followed by `MUTATION GATE FAILED`, is refused; the OK line
    // followed only by empty lines, or with no final line feed, is accepted.
    // Justification: an output that holds the OK line somewhere is not an output that ended well (two runs
    // appended, a failure after a success); only the last line is the verdict.
    let summary = summary_of(CLEAN);
    for tail in ["extra line after it\n", "MUTATION GATE FAILED\n"] {
      let output = std::format!("{summary}\nMUTATION GATE OK\n{tail}");
      std::assert!(
        refusal(super::bash_summary(&output, 2)).contains("MUTATION GATE OK"),
        "{tail:?}"
      );
    }
    for tail in ["\n", "\n\n\n", ""] {
      let output = std::format!("{summary}\nMUTATION GATE OK{tail}");
      std::assert!(super::bash_summary(&output, 2).is_ok(), "{tail:?}");
    }
  }

  /// The reason `bash_summary` gives for an output whose one summary line is `line`, a line it must refuse as
  /// malformed (it is never one the bash tool prints).
  fn reason_for_bad_line(line: &str) -> std::string::String {
    refusal(super::bash_summary(
      &output_with(line, "MUTATION GATE OK"),
      2,
    ))
  }

  #[test]
  fn the_summary_line_quoted_in_a_refusal_is_cut_at_sixty_characters_not_bytes() {
    // Test: a malformed summary line (`== 2 mutants: ` then a filler that is no count) of 59, 60, 61 and 200
    // characters is quoted in the refusal whole for 59 and 60 and cut to its first 60 characters for 61 and 200,
    // with the quotes of a quoted string; the same with a filler of two-byte characters (`\u{e9}`), where the cut
    // is 60 characters (not 60 bytes, which would be 30), and a line of 61 characters holding a tab is cut to 60
    // characters and its tab is shown as `\t`.
    // Justification: the refusal quotes text an arbitrary file wrote; the cut keeps one hostile line from filling the
    // operator's screen and the escape keeps it from steering the terminal. Only the exact characters of the quote
    // show where the cut is, so the boundary (59, 60, 61), the unit (characters) and the escape are each pinned.
    let prefix = "== 2 mutants: ";
    for filler in ["x", "\u{e9}"] {
      for (given, kept) in [(45, 45), (46, 46), (47, 46), (200, 46)] {
        let reason = reason_for_bad_line(&std::format!("{prefix}{}", filler.repeat(given)));
        let quoted = std::format!(
          "the summary line \"{prefix}{}\" is not exactly",
          filler.repeat(kept)
        );
        std::assert!(reason.contains(&quoted), "{filler:?} x {given}: {reason}");
      }
    }
    let reason = reason_for_bad_line(&std::format!("{prefix}\t{}", "x".repeat(46)));
    let quoted = std::format!(
      "the summary line \"{prefix}\\t{}\" is not exactly",
      "x".repeat(45)
    );
    std::assert!(reason.contains(&quoted), "{reason}");
  }
}
