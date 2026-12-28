//! `single_constructor_line`: the revision line of a generated file that offers a single-signature constructor.
//!
//! A class whose constructor object declares one construct signature is generated as an overloaded one is, from the
//! owner's rulings "Generate single ctors (Recommended)" and "Parameterized only (Recommended)". Its constructor is
//! documented as a single-signature constructor (`render_constructors`), so the line is derived from the text, as
//! `constructor_line` is, and no other file's history changes. An overloaded constructor keeps `constructor_line`.
//!
//! Revision History
//! - 2026-12-28T14:59:17Z @AI(typewright-v1 0.2.0 overlay constructors, on the owner's rulings "Generate single ctors (Recommended)" and "Parameterized only (Recommended)"): NEW.

/// The single-signature constructors' revision line when `text` documents one, and nothing otherwise.
pub fn single_constructor_line(text: &str) -> &'static str {
  if text.contains(" Single-signature constructor.") {
    "//! - 2026-12-28T14:59:17Z @AI(typewright-v1 0.2.0 overlay constructors, on the owner's rulings \"Generate single ctors (Recommended)\" and \"Parameterized only (Recommended)\"): its checked constructor arguments by supplied width, from its one construct signature, for `Block::construct`, generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_a_file_that_offers_a_single_signature_constructor_earns_the_line() {
    // Test: a single-signature constructor's doc earns the line; an overloaded constructor's doc and an empty text
    // do not.
    // Justification: a file the single constructors did not change must keep its revision history, and an
    // overloaded constructor's file already carries its own line from the earlier mechanism.
    std::assert!(
      super::single_constructor_line(
        "/// `new MutationObserver(callback)` (lib.dom.d.ts line 1). Single-signature constructor."
      )
      .contains("0.2.0 overlay constructors")
    );
    std::assert_eq!(
      super::single_constructor_line(
        "/// `new OfflineAudioContext(options)` (lib.dom.d.ts line 1). Supplied-width constructor."
      ),
      ""
    );
    std::assert_eq!(super::single_constructor_line(""), "");
  }
}
