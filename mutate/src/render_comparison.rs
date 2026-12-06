//! `render_comparison`: a `Comparison` as the lines `typewright-mutate compare` prints.
//!
//! One `DIFFERS` line per disagreement naming both classes (`(absent)` for a mutant one output lacks), then a count
//! line: `== compared N mutant(s): M agree, K differ`.
//!
//! Revision History
//! - 2026-10-28T10:10:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The lines for `comparison`.
pub fn render_comparison(
  comparison: &crate::comparison::Comparison,
) -> std::vec::Vec<std::string::String> {
  let class = |class: std::option::Option<&'static str>| class.unwrap_or("(absent)");
  comparison
    .differences
    .iter()
    .map(|difference| {
      std::format!(
        "DIFFERS  {}: first {} / second {}",
        difference.label,
        class(difference.first),
        class(difference.second)
      )
    })
    .chain(std::iter::once(std::format!(
      "== compared {} mutant(s): {} agree, {} differ",
      comparison.compared,
      comparison.compared - comparison.differences.len(),
      comparison.differences.len()
    )))
    .collect()
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_difference_names_both_sides_and_the_count_line_adds_up() {
    // Test: two differences (one with an absent side) among 5 compared give two DIFFERS lines and `3 agree, 2 differ`.
    // Justification: the output is what a person reads to decide whether bash and the runner agree.
    let comparison = crate::comparison::Comparison {
      compared: 5,
      differences: std::vec![
        crate::difference::Difference {
          label: "W03".to_string(),
          first: std::option::Option::Some("KILLED"),
          second: std::option::Option::Some("CRASHED")
        },
        crate::difference::Difference {
          label: "W07".to_string(),
          first: std::option::Option::None,
          second: std::option::Option::Some("EXPECTED")
        },
      ],
    };
    std::assert_eq!(
      super::render_comparison(&comparison),
      [
        "DIFFERS  W03: first KILLED / second CRASHED",
        "DIFFERS  W07: first (absent) / second EXPECTED",
        "== compared 5 mutant(s): 3 agree, 2 differ",
      ]
    );
  }

  #[test]
  fn full_agreement_is_just_the_count_line() {
    // Test: 39 compared with none differing gives only `== compared 39 mutant(s): 39 agree, 0 differ`.
    // Justification: the line the 4b check looks for.
    let comparison = crate::comparison::Comparison {
      compared: 39,
      differences: std::vec::Vec::new(),
    };
    std::assert_eq!(
      super::render_comparison(&comparison),
      ["== compared 39 mutant(s): 39 agree, 0 differ"]
    );
  }
}
