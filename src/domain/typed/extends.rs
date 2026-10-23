//! `Extends<P>`: `Self` is `P` or a subtype of it, so a `Self` may be used where a `P` is wanted.
//!
//! Reflexive for every non-null type (the blanket impl below); a marker adds its proper ancestors in
//! its own file (an `HTMLVideoElement` extends an `HTMLElement`, which extends an `Element`). The
//! relation is what makes `element.contains(video)` and `pictureInPictureElement === video` type-check
//! in Rust exactly where they type-check in TypeScript, and nowhere else. Sealed through `Ty`.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW.

/// `Self` is `P`, or a subtype of `P`.
pub trait Extends<P: crate::domain::typed::ty::Ty>: crate::domain::typed::ty::Ty {}

impl<T: crate::domain::typed::non_null::NonNull> Extends<T> for T {}
