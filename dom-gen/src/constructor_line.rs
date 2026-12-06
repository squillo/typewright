//! `constructor_line`: the revision line of a generated file that offers a class's checked constructor arguments.
//!
//! A file is altered by the constructors exactly when its text documents one (`Supplied-width constructor.`), so
//! the line is derived from the text rather than kept by hand, as `overload_line` is, and no other file's history
//! changes.
//!
//! Revision History
//! - 2026-11-29T21:37:39Z @AI(typewright-v1 TW-7 overloads slice 2, on the owner's ruling "Checked args to Block::construct (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The revision line for a generated file holding `text`: the constructors' line when it documents one, else nothing.
pub fn constructor_line(text: &str) -> &'static str {
  if text.contains(" Supplied-width constructor.") {
    "//! - 2026-11-29T21:37:39Z @AI(typewright-v1 TW-7 overloads slice 2, on the owner's ruling \"Checked args to Block::construct (Recommended)\"): its checked constructor arguments by supplied width, for `Block::construct`, generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_a_file_that_offers_a_constructor_earns_the_line() {
    // Test: a constructor's doc earns the line; a supplied-width call's doc, a class read's and an empty text do not.
    // Justification: a file the constructors did not change must keep its revision history, or every class file
    // would claim an edit it never had.
    std::assert!(
      super::constructor_line(
        "/// `new OfflineAudioContext(options)` (lib.dom.d.ts line 1). Supplied-width constructor."
      )
      .contains("TW-7 overloads slice 2")
    );
    std::assert_eq!(
      super::constructor_line(
        "/// `self.connect(node)` (lib.dom.d.ts line 1). Supplied-width overload."
      ),
      ""
    );
    std::assert_eq!(super::constructor_line(""), "");
  }
}
