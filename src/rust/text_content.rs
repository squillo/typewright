//! `TextContent`: the content model of an element whose children may be text: flow or phrasing content (`body`, `div`,
//! `p`, `span`, the headings, `li`, `td` and `th`, `button`, `label`, `form` and the rest), escapable raw text
//! (`textarea`, `title`), `option`, and the SVG `text`, `tspan`, `textPath`, `title`, `desc`, `metadata` and
//! `foreignObject` (Scott's ruling "Typed content model (Recommended)").
//!
//! The only kind whose elements take text. `set_text_content` is offered on an element marker whose `ContentModel`
//! names it, and `Block::content_range` makes a typed `Range` over the contents of one, whose `insert_node` takes a
//! text node. Its text is shown as text: the parser never reads it as markup, and the serializer escapes it.
//!
//! Revision History
//! - 2026-12-03T20:38:38Z @AI(PRD-875-EXT tour gap G3, on Scott's ruling "Typed content model (Recommended)"): NEW.

/// An element whose children may be text.
pub enum TextContent {}

impl crate::rust::kind_seal::KindSeal for TextContent {}

impl crate::rust::model_kind::ModelKind for TextContent {}
