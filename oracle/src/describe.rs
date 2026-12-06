//! `describe`: oxc's diagnostics as plain text, one per line.
//!
//! Generic over the diagnostic collection so this file names no oxc type: `&Diagnostics` iterates its
//! `OxcDiagnostic`s, and `Debug` is the formatting oxc's own examples use for them.
//!
//! Revision History
//! - 2026-10-23T08:30:00Z @AI(typewright-v1 TW-5): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The diagnostics as text, one per line.
pub fn describe<'a, I, D>(diagnostics: I) -> std::string::String
where
  I: std::iter::IntoIterator<Item = &'a D>,
  D: std::fmt::Debug + 'a,
{
  diagnostics
    .into_iter()
    .map(|diagnostic| std::format!("{diagnostic:?}"))
    .collect::<std::vec::Vec<std::string::String>>()
    .join("\n")
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_diagnostic_is_one_line_in_order() {
    // Test: three items print as three lines, in input order; none prints as the empty string.
    // Justification: a refusal's text must keep every diagnostic oxc reported, in the order reported.
    let three = ["first", "second", "third"];
    std::assert_eq!(super::describe(&three), "\"first\"\n\"second\"\n\"third\"");
    let none: [&str; 0] = [];
    std::assert_eq!(super::describe(&none), "");
  }
}
