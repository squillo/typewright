//! `compare_outputs`: do two gate outputs agree, mutant by mutant?
//!
//! This is the plan's phase 4 check ("equal to the bash result mutant by mutant"), as code. A gate's output is one
//! line per mutant starting with its verdict class (`KILLED`, `SURVIVED`, `EXPECTED`, `INVALID`, `NOT APPLIED`,
//! `CRASHED`, `REFUSED`) and its label. The comparison is by CLASS: the failing tests' names and order are not compared (a
//! kill by a different test is still a kill, and `render_row` prints them for people). A mutant that one output has
//! and the other lacks differs, and so does a KILLED the other calls CRASHED: that disagreement is the soundness
//! hole phase 1 closed, and it is a finding, not noise.
//!
//! Revision History
//! - 2026-10-28T10:10:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T13:18:38Z @AI(typewright-v1 REFUSED verdict, on the owner's ruling "REFUSED verdict (Recommended)"): `REFUSED` is a verdict class; a new test, appended last.

/// The verdict classes a row line can start with.
const CLASSES: [&str; 7] = [
  "KILLED",
  "SURVIVED",
  "EXPECTED",
  "INVALID",
  "NOT APPLIED",
  "CRASHED",
  "REFUSED",
];

/// The label and class of a row line, or `None` if the line is not one.
fn row_class(line: &str) -> std::option::Option<(&str, &'static str)> {
  CLASSES.iter().find_map(|class| {
    line
      .strip_prefix(class)
      .filter(|rest| rest.starts_with(' '))
      .and_then(|rest| {
        rest
          .trim_start()
          .split(|c: char| c.is_whitespace() || c == ':')
          .next()
      })
      .filter(|label| !label.is_empty())
      .map(|label| (label, *class))
  })
}

/// The row lines of `text`, as (label, class), in order.
fn rows(text: &str) -> std::vec::Vec<(&str, &'static str)> {
  text.lines().filter_map(row_class).collect()
}

/// Compares the row lines of `first` and `second`.
pub fn compare_outputs(first: &str, second: &str) -> crate::comparison::Comparison {
  let first_rows = rows(first);
  let second_rows = rows(second);
  let class_in = |rows: &[(&str, &'static str)], label: &str| {
    rows
      .iter()
      .find(|(name, _)| *name == label)
      .map(|(_, class)| *class)
  };
  let labels: std::vec::Vec<&str> = first_rows
    .iter()
    .map(|(label, _)| *label)
    .chain(
      second_rows
        .iter()
        .map(|(label, _)| *label)
        .filter(|label| class_in(&first_rows, label).is_none()),
    )
    .collect();
  let differences = labels
    .iter()
    .map(|label| {
      (
        label,
        class_in(&first_rows, label),
        class_in(&second_rows, label),
      )
    })
    .filter(|(_, one, two)| one != two)
    .map(|(label, one, two)| crate::difference::Difference {
      label: label.to_string(),
      first: one,
      second: two,
    })
    .collect();
  crate::comparison::Comparison {
    compared: labels.len(),
    differences,
  }
}

#[cfg(test)]
mod tests {
  const BASH: &str = "mutation gate: scripts/mutants-window.tsv, tests run in harness/\nbaseline: the unmutated tree passes its judge\nKILLED       W01-a  by: suite::a \nINVALID      W02-b: did not compile (it tested nothing)\nKILLED       W03-c  by: suite::c suite::d \nSURVIVED     W04-d   <- the tests did not notice\nEXPECTED     W05-e  (a note)\nNOT APPLIED  W06-f: no file x\n\n== 6 mutants: 2 KILLED\nMUTATION GATE FAILED\n";

  #[test]
  fn identical_outputs_agree_and_only_row_lines_are_compared() {
    // Test: the same text twice compares 6 mutants with no differences; the banner, `baseline:`, blank, `==` and
    // `MUTATION GATE` lines are not rows.
    // Justification: the header and summary lines differ in harmless ways between tools and must not count.
    let same = super::compare_outputs(BASH, BASH);
    std::assert_eq!(same.compared, 6);
    std::assert!(same.differences.is_empty());
  }

  #[test]
  fn a_different_test_name_is_not_a_difference_but_a_different_class_is() {
    // Test: the second output names other tests for W01 and W03 (still KILLED), served-from-ledger suffixes and all:
    // no difference. It calls W03 CRASHED and W04 KILLED: both are differences, listed with both classes.
    // Justification: the check is about the verdict. A crash the old tool called a kill is exactly the finding
    // phase 1 exists to surface.
    let other = BASH
      .replace("by: suite::a ", "by: other::z (served from ledger)")
      .replace(
        "KILLED       W03-c  by: suite::c suite::d ",
        "CRASHED      W03-c: SIGABRT",
      )
      .replace(
        "SURVIVED     W04-d   <- the tests did not notice",
        "KILLED       W04-d  by: t ",
      );
    let compared = super::compare_outputs(BASH, &other);
    std::assert_eq!(compared.compared, 6);
    std::assert_eq!(
      compared.differences,
      [
        crate::difference::Difference {
          label: "W03-c".to_string(),
          first: std::option::Option::Some("KILLED"),
          second: std::option::Option::Some("CRASHED")
        },
        crate::difference::Difference {
          label: "W04-d".to_string(),
          first: std::option::Option::Some("SURVIVED"),
          second: std::option::Option::Some("KILLED")
        },
      ]
    );
  }

  #[test]
  fn a_mutant_only_one_output_has_is_a_difference_and_every_class_name_is_recognised() {
    // Test: the second output lacks W06 and has an extra W07 (an EXPECTED); both appear, W06 as present-then-absent
    // and W07 as absent-then-present, after the first output's order. Each of the six classes is recognised as a
    // row (`NOT APPLIED` with its space).
    // Justification: a run that skipped a mutant, or invented one, has not equalled the other.
    let other = BASH.replace(
      "NOT APPLIED  W06-f: no file x\n",
      "EXPECTED     W07-g  (n)\n",
    );
    let compared = super::compare_outputs(BASH, &other);
    std::assert_eq!(compared.compared, 7);
    std::assert_eq!(
      compared.differences,
      [
        crate::difference::Difference {
          label: "W06-f".to_string(),
          first: std::option::Option::Some("NOT APPLIED"),
          second: std::option::Option::None
        },
        crate::difference::Difference {
          label: "W07-g".to_string(),
          first: std::option::Option::None,
          second: std::option::Option::Some("EXPECTED")
        },
      ]
    );
    let all = "KILLED       A  by: t \nSURVIVED     B   <- x\nEXPECTED     C  (n)\nINVALID      D: did not compile\nNOT APPLIED  E: r\nCRASHED      F: r\n";
    std::assert_eq!(super::compare_outputs(all, all).compared, 6);
  }

  #[test]
  fn a_line_that_only_looks_like_a_row_is_not_one_and_a_colon_ends_a_label() {
    // Test: `INVALIDATED  Z  by: t` (a class name glued to more letters), `KILLED ` with no label and `EXPECTED` with
    // only spaces after it are not rows, so a text with those and one real row compares 1 mutant; `INVALID      L: a`
    // and `INVALID      L  b` name the same mutant (the colon ends a label as whitespace does), so they agree.
    // Justification: the check is only as good as its idea of a row; a stray line counted as one would invent a
    // mutant, and a label that kept its colon would never match the other tool's.
    let text = "INVALIDATED  Z  by: t\nKILLED \nEXPECTED      \nKILLED       Real  by: t \n";
    std::assert_eq!(super::compare_outputs(text, text).compared, 1);
    let colon = super::compare_outputs("INVALID      L: a\n", "INVALID      L  b\n");
    std::assert_eq!(colon.compared, 1);
    std::assert!(colon.differences.is_empty(), "{colon:?}");
  }

  #[test]
  fn nothing_to_compare_is_zero_mutants_and_no_difference() {
    // Test: two empty outputs, and two outputs with no row lines, compare 0 mutants with no differences.
    // Justification: the caller decides whether zero is acceptable; this function must not invent a difference.
    std::assert_eq!(super::compare_outputs("", "").compared, 0);
    std::assert!(
      super::compare_outputs("MUTATION GATE OK\n", "== 0 mutants\n")
        .differences
        .is_empty()
    );
  }
  #[test]
  fn a_refused_line_is_a_row_and_a_refusal_the_other_calls_invalid_differs() {
    // Test: `REFUSED      R1  by: the compiler, E0599 at src/a.rs` is a row of class REFUSED; against an output that
    // calls R1 INVALID it is one difference, and against one that calls it REFUSED none.
    // Justification: `compare` is how the bash tool and the orchestrator are held to the same verdicts; a REFUSED
    // line it did not read would vanish from that check.
    let refused = "REFUSED      R1  by: the compiler, E0599 at src/a.rs\n";
    let invalid = "INVALID      R1: did not compile (it tested nothing)\n";
    let differs = super::compare_outputs(refused, invalid);
    std::assert_eq!(differs.compared, 1);
    std::assert_eq!(
      differs.differences,
      std::vec![crate::difference::Difference {
        label: "R1".to_string(),
        first: std::option::Option::Some("REFUSED"),
        second: std::option::Option::Some("INVALID")
      }]
    );
    let same = super::compare_outputs(refused, refused);
    std::assert_eq!((same.compared, same.differences.len()), (1, 0));
  }
}
