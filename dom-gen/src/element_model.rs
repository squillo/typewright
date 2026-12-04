//! `ElementModel`: the content model dom-gen gives a concrete element marker, one of the crate's five `ModelKind`s
//! (Scott's ruling "Typed content model (Recommended)").
//!
//! Revision History
//! - 2026-12-01T20:02:17Z @AI(PRD-875-EXT tour gap G3, on Scott's ruling "Typed content model (Recommended)"): NEW.

/// One of the five content models, as the generated `ContentModel` impl names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElementModel {
  /// Children may be text: flow or phrasing content, escapable raw text, `option`, SVG text and descriptions.
  TextContent,
  /// Holds nothing: a void element, `template`, or an interface one of whose tags is one.
  NoContent,
  /// Children are elements only: tables, lists, `select`, `html`, `head`, SVG shapes and containers.
  ChildrenOnly,
  /// Text that is code or raw text: `script`, `style`, `iframe`, `pre` (for `xmp`).
  RawText,
  /// The parent's content model, which no type holds: `a`, `ins`, `del`, `map`, `object`, media, `canvas`, `slot`.
  Transparent,
}

impl ElementModel {
  /// The path of the crate's marker of this model.
  pub fn path(self) -> &'static str {
    match self {
      ElementModel::TextContent => "crate::rust::text_content::TextContent",
      ElementModel::NoContent => "crate::rust::no_content::NoContent",
      ElementModel::ChildrenOnly => "crate::rust::children_only::ChildrenOnly",
      ElementModel::RawText => "crate::rust::raw_text::RawText",
      ElementModel::Transparent => "crate::rust::transparent::Transparent",
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_model_names_its_own_marker_in_the_crate() {
    // Test: each of the five models gives the path of the crate's marker of the same name.
    // Justification: the generated impl names this path; a model that named another kind's marker would open a writer
    // on an element whose model refuses it.
    for (model, path) in [
      (
        super::ElementModel::TextContent,
        "crate::rust::text_content::TextContent",
      ),
      (
        super::ElementModel::NoContent,
        "crate::rust::no_content::NoContent",
      ),
      (
        super::ElementModel::ChildrenOnly,
        "crate::rust::children_only::ChildrenOnly",
      ),
      (
        super::ElementModel::RawText,
        "crate::rust::raw_text::RawText",
      ),
      (
        super::ElementModel::Transparent,
        "crate::rust::transparent::Transparent",
      ),
    ] {
      std::assert_eq!(model.path(), path);
    }
  }
}
