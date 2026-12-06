//! `dictionary_line`: the dictionaries revision line of a generated file that names a dictionary marker.
//!
//! A generated file is altered by the dictionaries mechanism exactly when its text names a dictionary marker's path:
//! a member that takes or returns a dictionary, or an area module that declares a dictionary's module. So the line
//! is derived from the text, as `assignable_line` and `function_line` are.
//!
//! Revision History
//! - 2026-11-23T00:44:05Z @AI(typewright-v1 TW-7 (c) dictionaries, on the owner's rulings "Plan's builder", "Read trait", "Extends edges" and "Skip unmapped"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The revision line for a generated file whose text is `text`: the dictionaries line when it names one of the
/// dictionary marker paths `dictionaries`, else nothing.
pub fn dictionary_line(text: &str, dictionaries: &[std::string::String]) -> &'static str {
  if dictionaries.iter().any(|path| text.contains(path.as_str())) {
    "//! - 2026-11-23T00:44:05Z @AI(typewright-v1 TW-7 (c) dictionaries, on the owner's rulings \"Plan's builder\", \"Read trait\", \"Extends edges\" and \"Skip unmapped\"): it names dictionary markers (members that take or return one, or their modules), generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_a_text_that_names_a_dictionary_marker_gets_the_line() {
    // Test: a text naming the `EventInit` marker's path gets the line; one naming only another path, and the empty
    // text, get nothing; with no dictionaries, nothing does.
    // Justification: a file the dictionaries mechanism did not change must keep its revision history, or every
    // generated file would claim an edit it never had.
    let paths = [std::string::String::from(
      "crate::rust::dom::core::event_init::EventInit",
    )];
    std::assert!(
      super::dictionary_line(
        "V: Assignable<crate::rust::dom::core::event_init::EventInit>",
        &paths
      )
      .contains("TW-7 (c) dictionaries")
    );
    std::assert_eq!(
      super::dictionary_line("crate::rust::dom::core::node::Node", &paths),
      ""
    );
    std::assert_eq!(super::dictionary_line("", &paths), "");
    std::assert_eq!(
      super::dictionary_line("crate::rust::dom::core::event_init::EventInit", &[]),
      ""
    );
  }
}
