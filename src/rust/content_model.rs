//! `ContentModel`: an element marker whose every run-time instance is an element of one content model, and that
//! model (the owner's ruling "Typed content model (Recommended)").
//!
//! A value of an element marker may hold, at run time, an element of that interface or of any interface below it.
//! So dom-gen implements this trait only for a concrete element marker: an element interface with a global class
//! that no other class extends, so every value of it is an element of that interface. Its `Model` comes from
//! dom-gen's pinned table of the HTML and SVG specifications' content models (`dom-gen/src/content_models.rs`),
//! which lib.dom.d.ts does not carry; an interface shared by several tags takes the strictest of them. `Element`,
//! `HTMLElement`, `SVGElement`, `HTMLMediaElement` and every other supertype have no model: a value of one may be a
//! `<script>` at run time.
//!
//! What may be written into an element is decided by its model: `set_text_content` is offered only where `Model` is
//! `TextContent`, and `Block::content_range` makes a typed `Range` only over such an element's contents.
//!
//! Sealed: its supertrait `Extends<Element>` is sealed through `Ty`, so a downstream crate cannot make a type that
//! implements it, and the orphan rule keeps it from implementing it for a marker of this crate. Compiled with
//! `dom-core`, which every `dom-*` area turns on, because only dom-gen's impls implement it.
//!
//! Revision History
//! - 2026-12-01T19:47:53Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed content model (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A concrete element marker and its content model.
pub trait ContentModel: crate::rust::extends::Extends<crate::rust::element::Element> {
  /// What the element's children may be.
  type Model: crate::rust::model_kind::ModelKind;
}

#[cfg(test)]
mod tests {
  /// The name of `E`'s content model.
  #[cfg(feature = "dom-all")]
  fn model_of<E: super::ContentModel>() -> &'static str {
    std::any::type_name::<<E as super::ContentModel>::Model>()
  }

  #[test]
  #[cfg(feature = "dom-all")]
  fn each_kind_of_element_has_the_model_of_its_tags() {
    // Test: a paragraph and an SVG `text` are `TextContent`; a script and an SVG style are `RawText`; a table is
    // `ChildrenOnly`; an image, `HTMLTableColElement` (`col` and `colgroup`) and `MathMLElement` are `NoContent`; the
    // hand video is `Transparent`.
    // Justification: the writers are bound on the model, so each marker must carry the model the specification gives
    // its tags, the strictest when an interface has several; a looser one would open a writer where it is unsafe.
    std::assert_eq!(
      model_of::<crate::rust::dom::html::html_paragraph_element::HtmlParagraphElement>(),
      "typewright::rust::text_content::TextContent"
    );
    std::assert_eq!(
      model_of::<crate::rust::dom::svg::svg_text_element::SvgTextElement>(),
      "typewright::rust::text_content::TextContent"
    );
    std::assert_eq!(
      model_of::<crate::rust::dom::html::html_script_element::HtmlScriptElement>(),
      "typewright::rust::raw_text::RawText"
    );
    std::assert_eq!(
      model_of::<crate::rust::dom::svg::svg_style_element::SvgStyleElement>(),
      "typewright::rust::raw_text::RawText"
    );
    std::assert_eq!(
      model_of::<crate::rust::dom::html::html_table_element::HtmlTableElement>(),
      "typewright::rust::children_only::ChildrenOnly"
    );
    std::assert_eq!(
      model_of::<crate::rust::dom::html::html_image_element::HtmlImageElement>(),
      "typewright::rust::no_content::NoContent"
    );
    std::assert_eq!(
      model_of::<crate::rust::dom::html::html_table_col_element::HtmlTableColElement>(),
      "typewright::rust::no_content::NoContent"
    );
    std::assert_eq!(
      model_of::<crate::rust::dom::mathml::math_ml_element::MathMlElement>(),
      "typewright::rust::no_content::NoContent"
    );
    std::assert_eq!(
      model_of::<crate::rust::html_video_element::HtmlVideoElement>(),
      "typewright::rust::transparent::Transparent"
    );
  }
}
