//! `TagMap`: one of lib.dom.d.ts's tag maps (`HTMLElementTagNameMap`), as a type that only keys `TagIn`.
//!
//! dom-gen generates the three tag maps a keyed lookup names (HTML, SVG and MathML, in the order lib.dom.d.ts
//! tries them); `HTMLElementDeprecatedTagNameMap`, which only deprecated overloads name, is not generated. A map is
//! not a `Ty`. Sealed through `KeySeal`. Compiled with `dom-core`.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(PRD-875-EXT TW-7 (c) TagKey, on Scott's rulings "`TagIn<M>` + first-wins TagKey", "Checked ledger" and "Required-parameter shapes"): NEW.

/// A tag map: which element each tag name makes.
pub trait TagMap: crate::rust::key_seal::KeySeal {}
