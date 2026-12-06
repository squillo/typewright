//! `ChildrenOnly`: the content model of an element whose children are elements only: `html`, `head`, `table`, the row
//! groups, `tr`, `ul`, `ol`, `menu`, `dir`, `dl`, `select`, `optgroup`, `picture`, `frameset`, `details` (whose first
//! child is its `summary`), and the SVG shapes, containers, gradients, filter primitives, light sources, animation
//! elements, `image`, `use`, `view`, `stop` and `mpath`, whose children are other SVG elements. (`colgroup` is one too,
//! but its interface, shared with `col`, is `NoContent`.) the owner's ruling "Typed content model (Recommended)".
//!
//! No writer puts text in one: text there is no content the specification allows, and in a table it moves out of the
//! table when the page's HTML is parsed again. Its element children are not typed yet, so no node writer
//! takes one either.
//!
//! Revision History
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed content model (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// An element whose children are elements only.
pub enum ChildrenOnly {}

impl crate::rust::kind_seal::KindSeal for ChildrenOnly {}

impl crate::rust::model_kind::ModelKind for ChildrenOnly {}
