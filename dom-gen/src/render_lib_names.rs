//! `render_lib_names`: the text of the lib-name order ledger.
//!
//! A fixed comment, then one name per line, so the freshness test can compare the ledger as it compares the
//! generated Rust.
//!
//! Revision History
//! - 2026-11-21T01:08:15Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The ledger file for `order`.
pub fn render_lib_names(order: &[std::string::String]) -> std::string::String {
  let mut text = std::string::String::from(
    "# The order of the generated `LibClass` and `LibType` variants (TW-7 step (b), the owner's ruling \"Two tables\").\n\
     # Append-only: dom-gen appends a name lib.dom.d.ts newly declares, and refuses one it no longer declares.\n",
  );
  for name in order {
    text.push_str(name);
    text.push('\n');
  }
  text
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_ledger_is_its_comment_then_one_name_per_line() {
    // Test: `A, B` renders as the two comment lines, then `A` and `B`, each ending in a newline, and reads back as
    // the same order.
    // Justification: the ledger is checked in and compared byte for byte; it must read back as what was written.
    let order = std::vec![
      std::string::String::from("A"),
      std::string::String::from("B")
    ];
    let text = super::render_lib_names(&order);
    std::assert!(text.starts_with("# The order of the generated"), "{text}");
    std::assert!(text.ends_with("\nA\nB\n"), "{text}");
    std::assert_eq!(text.lines().filter(|line| line.starts_with('#')).count(), 2);
    std::assert_eq!(
      crate::lib_name_order::lib_name_order(&text, &order),
      std::result::Result::Ok(order)
    );
  }
}
