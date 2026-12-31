//! `check_html_corpus`: html5ever's verdict on every constant the generator accepted as trusted HTML.
//!
//! The generator writes two hex files into the HTML sink corpus directory: `accepted.hex` (every candidate
//! its `TrustedHtml::constant` took) and `refused.hex` (every one it refused). The property checked is
//! ONE-WAY, and it is the only one claimed: nothing accepted parses, as the children of an HTML `div`, of an
//! SVG `svg` element OR of a MathML `math` element (`ParseContext::ALL`), with a `script` element outside the
//! HTML namespace. The generator cannot see the receiver (the owner's ruling D1), so the claim is checked against
//! every receiver there is. The generator's check is an over-approximation, so refused markup may well be safe;
//! the report counts how much FOR AN HTML RECEIVER (the realistic `innerHTML` target), so the over-refusal is
//! measured and not just asserted in a comment. Both files are REQUIRED and must be non-empty (fail-closed):
//! `read_hex_lines` reads each and refuses a missing or empty one, and the check takes the two decoded lists.
//!
//! Revision History
//! - 2026-10-24T22:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T21:00:00Z @AI(typewright-v1 P1): the report test uses lists of DIFFERENT lengths (2 accepted, 3 refused): mutant O53 (refused read from the accepted list) survived on the M1 because both were 2.
//! - 2026-10-25T01:30:00Z @AI(typewright-v1 P1): the owner's ruling D1: every accepted constant is parsed in EVERY
//!   context in `ParseContext::ALL`, not only as the children of a `div`; the failure names the context. The
//!   over-refusal count stays the `Html` one. No test's expectation changed; one test was added.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T04:15:12Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)" and "Read fixtures + gate (Recommended)"): `check_html_corpus` takes the decoded accepted and refused lists instead of a directory, its tests pass those lists in memory, and the missing-directory case reads through `read_hex_lines` at a directory absent from the tracked fixtures.

/// What the check looked at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HtmlCorpusReport {
  /// How many accepted constants were parsed (each found clean).
  pub accepted: usize,
  /// How many refused candidates there were.
  pub refused: usize,
  /// Of the refused ones, how many html5ever finds free of a foreign script when parsed as the children of an
  /// HTML `div` (the over-refusal for an HTML receiver; a receiver-independent count would be smaller).
  pub refused_but_safe: usize,
}

/// Checks the HTML sink corpus, the decoded lines of its `accepted.hex` and `refused.hex` (`read_hex_lines` reads
/// each), failing on the first accepted constant that is unsafe.
pub fn check_html_corpus(
  accepted: &[std::string::String],
  refused: &[std::string::String],
) -> std::result::Result<HtmlCorpusReport, crate::oracle_error::OracleError> {
  for markup in accepted {
    for context in crate::foreign_script::ParseContext::ALL {
      let found = crate::foreign_script::foreign_scripts(markup, context);
      if let std::option::Option::Some(namespace) = found.into_iter().next() {
        return std::result::Result::Err(crate::oracle_error::OracleError::HtmlSinkForeignScript {
          markup: markup.clone(),
          namespace,
          context: std::format!("{context:?}"),
        });
      }
    }
  }
  let refused_but_safe = refused
    .iter()
    .filter(|markup| {
      crate::foreign_script::foreign_scripts(markup, crate::foreign_script::ParseContext::Html)
        .is_empty()
    })
    .count();
  std::result::Result::Ok(HtmlCorpusReport {
    accepted: accepted.len(),
    refused: refused.len(),
    refused_but_safe,
  })
}

#[cfg(test)]
mod tests {
  /// `list` as the decoded lines `read_hex_lines` would hand the check.
  fn lines(list: &[&str]) -> std::vec::Vec<std::string::String> {
    list
      .iter()
      .map(|text| std::string::String::from(*text))
      .collect()
  }

  #[test]
  fn safe_accepted_constants_pass_and_the_report_counts_the_over_refusal() {
    // Test: two safe accepted constants and THREE refused ones (two genuinely unsafe, one safe) report 2
    // accepted, 3 refused and exactly 1 refused-but-safe.
    // Justification: the over-refusal count is what makes the generator's over-approximation measurable;
    // an unsafe refused one must NOT be counted as safe, or the count would hide a dependence. The two list
    // lengths are deliberately DIFFERENT (2 and 3): with equal lengths a report that read one list's length
    // for the other passed unnoticed (mutant O53 survived exactly that way on the first M1 run).
    let accepted = lines(&["<b>x</b>", "<svg><circle/></svg>"]);
    let refused = lines(&["<svg><script>", "<svg></svg><script>", "<math><script>"]);
    std::assert_eq!(
      super::check_html_corpus(&accepted, &refused).ok(),
      std::option::Option::Some(super::HtmlCorpusReport {
        accepted: 2,
        refused: 3,
        refused_but_safe: 1,
      })
    );
  }

  #[test]
  fn an_accepted_constant_with_a_foreign_script_is_a_failure_naming_it() {
    // Test: an accepted list holding `<svg><script>` fails with `HtmlSinkForeignScript`, the markup and the
    // svg namespace in the message.
    // Justification: this is the failure the whole check exists to produce, so it is exercised with a
    // deliberately bad corpus; a check that could not fail would prove nothing about the real one.
    let accepted = lines(&["<b>x</b>", "<svg><script>"]);
    let message = match super::check_html_corpus(&accepted, &lines(&["<math><script>"])) {
      std::result::Result::Err(error) => error.to_string(),
      std::result::Result::Ok(report) => std::panic!("expected a failure, got {report:?}"),
    };
    std::assert!(
      message.contains("<svg><script>") && message.contains("http://www.w3.org/2000/svg"),
      "{message}"
    );
  }

  #[test]
  fn an_accepted_bare_script_is_a_failure_naming_the_foreign_receiver_it_fails_in() {
    // Test: an accepted list holding the bare `<script>` fails, and the message names the `Svg` context, the
    // svg namespace and the markup; the same list passes when the script is only ever parsed as a `div`'s.
    // Justification: this is the exact hole the owner's ruling D1 closes (`svgElement.innerHTML = '<script>'`):
    // the markup holds no `<svg`, so a check that parsed only as a `div` could not see it. The second half
    // runs the `Html` context alone to prove the first half fails BECAUSE of the other contexts.
    let accepted = lines(&["<b>x</b>", "<script>"]);
    let message = match super::check_html_corpus(&accepted, &lines(&["<math><script>"])) {
      std::result::Result::Err(error) => error.to_string(),
      std::result::Result::Ok(report) => std::panic!("expected a failure, got {report:?}"),
    };
    std::assert!(
      message.contains("<script>")
        && message.contains("Svg")
        && message.contains("http://www.w3.org/2000/svg"),
      "{message}"
    );
    std::assert!(
      crate::foreign_script::foreign_scripts("<script>", crate::foreign_script::ParseContext::Html)
        .is_empty()
    );
  }

  #[test]
  fn a_missing_directory_is_a_refusal_not_a_pass() {
    // Test: a directory with no files is refused.
    // Justification: fail-closed: no corpus must never read as "nothing unsafe found".
    // The directory is one the tracked fixtures do not hold, read as the gate reads the real one.
    let directory =
      std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/hex/absent-directory");
    std::assert!(!directory.exists(), "{}", directory.display());
    let verdict =
      crate::hex_lines::read_hex_lines(&directory.join("accepted.hex")).and_then(|accepted| {
        let refused = crate::hex_lines::read_hex_lines(&directory.join("refused.hex"))?;
        super::check_html_corpus(&accepted, &refused)
      });
    std::assert!(verdict.is_err());
  }
}
