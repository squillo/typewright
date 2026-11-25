//! `TagName`: a tag's name, as `createElement` and `querySelector` take it.
//!
//! One generated unit struct per tag name the generated tag maps declare (`crate::rust::dom::tags::DivTag` is
//! `"div"`), named by the checked ledger `dom-gen/keys.toml` with the suffix `Tag`, so no tag key shares a name with
//! a crate type (`Var`, `Script`, `Slot`, `Text`) or a prelude one (`Option`). One key serves every map that declares
//! its name (`ATag` is `"a"` in the HTML, SVG and MathML maps). Sealed through `KeySeal`. Compiled with `dom-core`.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(PRD-875-EXT TW-7 (c) TagKey, on Scott's rulings "`TagIn<M>` + first-wins TagKey", "Checked ledger" and "Required-parameter shapes"): NEW.

/// A tag name.
pub trait TagName: crate::rust::key_seal::KeySeal {
  /// The tag name as the DOM takes it.
  const NAME: &'static str;
}
