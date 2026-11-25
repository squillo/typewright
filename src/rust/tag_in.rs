//! `TagIn<M>`: the tag name `Self` is a key of the tag map `M`, and makes `Element`.
//!
//! One impl per (map, tag) pair, generated in the map's file and gated on the element's area beyond the map's own.
//! A member keyed by one map takes it: `document.createElement(DivTag)` is an `HTMLDivElement`, and `CircleTag`, which
//! the HTML map lacks, is refused at compile time. Sealed through `TagName`. Compiled with `dom-core`.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(PRD-875-EXT TW-7 (c) TagKey, on Scott's rulings "`TagIn<M>` + first-wins TagKey", "Checked ledger" and "Required-parameter shapes"): NEW.

/// The tag name `Self` is a key of `M` and makes `Element`.
pub trait TagIn<M: crate::rust::tag_map::TagMap>: crate::rust::tag_name::TagName {
  /// The element the tag makes.
  type Element: crate::rust::non_null::NonNull;
}
