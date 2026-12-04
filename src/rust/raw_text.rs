//! `RawText`: the content model of an element whose text is not text: `script` and `style`, in HTML and SVG (their text
//! runs or is CSS), `iframe` and `pre` (an `xmp` is an `HTMLPreElement`), whose children the parser reads as raw text
//! and the serializer writes unescaped (Scott's ruling "Typed content model (Recommended)").
//!
//! No writer puts anything in one, ever: text there is code, or becomes markup when the page's HTML is serialized
//! and parsed again.
//!
//! Revision History
//! - 2026-12-03T20:38:38Z @AI(PRD-875-EXT tour gap G3, on Scott's ruling "Typed content model (Recommended)"): NEW.

/// An element whose text is code or raw text.
pub enum RawText {}

impl crate::rust::kind_seal::KindSeal for RawText {}

impl crate::rust::model_kind::ModelKind for RawText {}
