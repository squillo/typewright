//! `content_model_line`: the revision line of a generated file that holds a `ContentModel` impl.
//!
//! A file is altered by the typed content model exactly when it implements the trait, so the line is derived from the
//! text, as `constructor_line` is, and no other file's history changes.
//!
//! Revision History
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed content model (Recommended)"): NEW; it replaces the
//!   text door's earlier `plain_text_line`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The typed content model's revision line when `text` implements `ContentModel`, and nothing otherwise.
pub fn content_model_line(text: &str) -> &'static str {
  if text.contains("impl crate::rust::content_model::ContentModel for ") {
    "//! - 2026-12-03T20:38:38Z @AI(typewright-v1 tour gap G3, on the owner's ruling \"Typed content model (Recommended)\"): its `ContentModel` impl, naming the content model of its tags, generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_text_with_a_content_model_impl_gets_the_line_and_another_does_not() {
    // Test: a text implementing `ContentModel` gets the line; one that only names the trait in a bound, and an empty
    // one, get nothing.
    // Justification: a file's history must say when it changed and why, and only the files that changed.
    std::assert!(
      super::content_model_line(
        "impl crate::rust::content_model::ContentModel for m::Div {\n  type Model = m::T;\n}\n"
      )
      .ends_with("its `ContentModel` impl, naming the content model of its tags, generated.\n")
    );
    std::assert_eq!(
      super::content_model_line("E: crate::rust::content_model::ContentModel<Model = T>"),
      ""
    );
    std::assert_eq!(super::content_model_line(""), "");
  }
}
