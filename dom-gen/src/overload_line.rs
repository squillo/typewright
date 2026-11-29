//! The generated revision for files offering finite overloads.
//!
//! Revision History
//! - 2026-11-29T20:12:31Z @AI(PRD-875-EXT TW-7 overloads, on Scott's ruling "Supplied JS arguments (Recommended)"): NEW.

/// Only a file that documents an overload or first re-exports its trait earns this line.
pub fn overload_line(text: &str, introduced_trait: bool) -> &'static str {
  if introduced_trait || text.contains(" Supplied-width overload.") {
    "//! - 2026-11-29T20:12:31Z @AI(PRD-875-EXT TW-7 overloads, on Scott's ruling \"Supplied JS arguments (Recommended)\"): finite overloads by supplied width, generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_overload_items_and_their_first_trait_export_earn_history() {
    // Test: check the ordinary marker document, its prelude export, and an unrelated file.
    // Justification: an overload must retain its own revision without changing older owners' histories.
    let history = super::overload_line("/// A call. Supplied-width overload.", false);
    assert!(history.contains("TW-7 overloads"));
    assert_eq!(super::overload_line("", true), history);
    assert_eq!(super::overload_line("/// A singleton.", false), "");
  }
}
