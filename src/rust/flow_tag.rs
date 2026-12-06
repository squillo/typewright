//! `FlowTag`: a tag whose element lib.dom.d.ts types as a plain `HTMLElement` and whose content is flow content, so
//! a `Tagged` element of it may take text and built elements as children (the owner's ruling "Typed content model
//! (Recommended)"). A closed list, compiled with `dom-html`: `section`, `article`, `nav`, `aside`, `main`,
//! `header`, `footer`, `address`, `hgroup`, `figure`, `figcaption`, `search`, `dd` and `dt`.
//!
//! Every other `HTMLElement`-typed tag is off the list: `noscript` above all (its content is parsed as markup or
//! as text depending on whether scripting is on), `wbr` (no content), and the phrasing tags. `HTMLElement` itself
//! has no content model, since a value of it may be any of them.
//!
//! Sealed: its supertrait `TagName` is sealed through `KeySeal`.
//!
//! Revision History
//! - 2026-12-05T14:54:13Z @AI(typewright-v1 17-r3-tag, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for a found section parent): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A flow-content tag whose element is a plain `HTMLElement`.
pub trait FlowTag:
  crate::rust::tag_in::TagIn<
    crate::rust::dom::core::html_element_tag_name_map::HtmlElementTagNameMap,
    Element = crate::rust::html_element::HtmlElement,
  >
{
}
