//! `TagMap`: one of lib.dom.d.ts's tag maps (`HTMLElementTagNameMap`), as a type that only keys `TagIn`.
//!
//! dom-gen generates the three tag maps a keyed lookup names (HTML, SVG and MathML, in the order lib.dom.d.ts
//! tries them); `HTMLElementDeprecatedTagNameMap`, which only deprecated overloads name, is not generated. A map is
//! not a `Ty`. Sealed through `KeySeal`. Compiled with `dom-core`.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) TagKey, on the owner's rulings "`TagIn<M>` + first-wins TagKey", "Checked ledger" and "Required-parameter shapes"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A tag map: which element each tag name makes.
pub trait TagMap: crate::rust::key_seal::KeySeal {}
