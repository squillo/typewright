//! `TagName`: a tag's name, as `createElement` and `querySelector` take it.
//!
//! One generated unit struct per tag name the generated tag maps declare but `script` (`crate::rust::dom::tags::DivTag`
//! is `"div"`), named by the checked ledger `dom-gen/keys.toml` with the suffix `Tag`, so no tag key shares a name with
//! a crate type (`Var`, `Slot`, `Text`) or a prelude one (`Option`). One key serves every map that declares its name
//! (`ATag` is `"a"` in the HTML, SVG and MathML maps). Sealed through `KeySeal`. Compiled with `dom-core`. `script` has
//! no key: a script element a script made has not run, and a text node put in it runs once it is connected, so no typed
//! member makes or finds one.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) TagKey, on the owner's rulings "`TagIn<M>` + first-wins TagKey", "Checked ledger" and "Required-parameter shapes"): NEW.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-2, on the owner's ruling "One reductive landing first"): comment only. `script` has no key, so `Script` leaves the crate types a key's name could have shared.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A tag name.
pub trait TagName: crate::rust::key_seal::KeySeal {
  /// The tag name as the DOM takes it.
  const NAME: &'static str;
}
