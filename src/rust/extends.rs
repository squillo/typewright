//! `Extends<P>`: `Self` is `P` or a subtype of it, so a `Self` may be used where a `P` is wanted.
//!
//! Reflexive for every non-null type (the blanket impl below); a marker adds its proper ancestors in
//! its own file (an `HTMLVideoElement` extends an `HTMLElement`, which extends an `Element`). The
//! relation is what makes `element.contains(video)` and `pictureInPictureElement === video` type-check
//! in Rust exactly where they type-check in TypeScript, and nowhere else. Sealed through `Ty`.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `Self` is `P`, or a subtype of `P`.
pub trait Extends<P: crate::rust::ty::Ty>: crate::rust::ty::Ty {}

impl<T: crate::rust::non_null::NonNull> Extends<T> for T {}
