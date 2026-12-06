//! `TagKey`: the element a lookup keyed by the tag name `Self` finds, over every generated tag map.
//!
//! The plan's `TagKey { type Element; NAME }`, for the members lib.dom.d.ts overloads once per tag map
//! (`querySelector`, `closest`): TypeScript takes the first overload whose map has the name, so `querySelector('a')`
//! is an `HTMLAnchorElement | null` though the SVG and MathML maps have `"a"` too (lib.dom.d.ts's own
//! `ElementTagNameMap` writes the same precedence). dom-gen implements it once per name, in the first map that
//! declares it, so the impls cannot overlap. `NAME` is `TagName`'s. Sealed through `TagName`. Compiled with
//! `dom-core`.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) TagKey, on the owner's rulings "`TagIn<M>` + first-wins TagKey", "Checked ledger" and "Required-parameter shapes"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The element a lookup keyed by `Self` finds.
pub trait TagKey: crate::rust::tag_name::TagName {
  /// The element of the first tag map that declares the name.
  type Element: crate::rust::non_null::NonNull;
}
