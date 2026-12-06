//! `NoContent`: the content model of an element that holds nothing: a void element (`area`, `base`, `br`, `col`,
//! `embed`, `frame`, `hr`, `img`, `input`, `link`, `meta`, `param`, `source`, `track`), `template` (whose own children
//! are nothing; what it holds is its content fragment), and an interface one of whose tags is one:
//! `HTMLTableColElement` (`col` and `colgroup`), `HTMLUnknownElement` (`bgsound` and `keygen`, which the parser treats
//! as void) and `MathMLElement` (every MathML tag, `mspace`, `none` and `mprescripts` among them). An interface shared
//! by several tags takes the strictest of them (the owner's ruling "Typed content model (Recommended)").
//!
//! No writer puts anything in one: a text or node written there is no content the specification allows, and the
//! serializer drops a void element's children.
//!
//! Revision History
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed content model (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// An element that holds nothing.
pub enum NoContent {}

impl crate::rust::kind_seal::KindSeal for NoContent {}

impl crate::rust::model_kind::ModelKind for NoContent {}
