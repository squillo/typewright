//! `ModelKind`: one of the five content models an element marker's `ContentModel` names (Scott's ruling "Typed
//! content model (Recommended)").
//!
//! The HTML and SVG specifications give each element a content model: what its children may be. lib.dom.d.ts does
//! not carry it, so dom-gen holds a pinned table of it (`dom-gen/src/content_models.rs`) and gives each concrete
//! element marker its model. The five kinds are `TextContent`, `NoContent`, `ChildrenOnly`, `RawText` and
//! `Transparent`; what may be written into an element is decided by its kind, so the writers take a bound on it.
//!
//! Sealed: its supertrait `KindSeal` is nameable only in this crate, so no other crate adds a sixth kind. Compiled
//! with `dom-core`, because only the generated markers have a model.
//!
//! Revision History
//! - 2026-12-01T19:45:05Z @AI(PRD-875-EXT tour gap G3, on Scott's ruling "Typed content model (Recommended)"): NEW.

/// One of the five content models of an element.
pub trait ModelKind: crate::rust::kind_seal::KindSeal + 'static {}
