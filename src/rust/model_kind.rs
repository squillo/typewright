//! `ModelKind`: one of the five content models an element marker's `ContentModel` names (the owner's ruling "Typed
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
//! - 2026-12-01T19:45:05Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed content model (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One of the five content models of an element.
pub trait ModelKind: crate::rust::kind_seal::KindSeal + 'static {}
