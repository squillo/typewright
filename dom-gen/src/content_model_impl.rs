//! `content_model_impl`: a concrete element marker's `ContentModel` impl, naming its content model (the owner's ruling
//! "Typed content model (Recommended)").
//!
//! The impl has one item, `type Model`; the crate's writers are bound on it. It needs no gate: the trait and the
//! five models are compiled with `dom-core`, which every area turns on, and the marker's own file is gated on its area.
//!
//! Revision History
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed content model (Recommended)"): NEW; it replaces the text
//!   door's earlier `plain_text_impl`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The `ContentModel` impl of the marker at `path`, whose model is `model`.
pub fn content_model_impl(
  path: &str,
  model: crate::element_model::ElementModel,
) -> std::string::String {
  std::format!(
    "\nimpl crate::rust::content_model::ContentModel for {path} {{\n  type Model = {};\n}}\n",
    model.path()
  )
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_impl_names_the_trait_the_marker_and_its_model() {
    // Test: the impl for `m::Div` with `TextContent` implements the crate's `ContentModel` for it, with `Model` the
    // crate's `TextContent`, on lines of its own.
    // Justification: a marker's writers are exactly what its impl's model opens; an impl for another path, of another
    // trait or naming another model would open a writer where the table did not, or shut one it opened.
    std::assert_eq!(
      super::content_model_impl("m::Div", crate::element_model::ElementModel::TextContent),
      "\nimpl crate::rust::content_model::ContentModel for m::Div {\n  type Model = crate::rust::text_content::TextContent;\n}\n"
    );
  }
}
