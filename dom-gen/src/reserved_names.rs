//! `RESERVED_NAMES`: the type and trait names of the Rust prelude, which no generated key may take.
//!
//! rustc prints a type by its bare name in a diagnostic only while that name is unique in the crate graph. A key
//! named `Copy` or `Drop` (the events `copy` and `drop`) would make the prelude's traits print with their full paths,
//! and only with `dom-core` on, so a pinned stderr would depend on a feature (plan §6). `key_names` gives such a key
//! the suffix `Key`. The lib names and the hand markers are the rest of the names already taken.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The prelude's type and trait names, in order.
pub const RESERVED_NAMES: &[&str] = &[
  "AsMut",
  "AsRef",
  "Box",
  "Clone",
  "Copy",
  "Debug",
  "Default",
  "DoubleEndedIterator",
  "Drop",
  "Eq",
  "Err",
  "ExactSizeIterator",
  "Extend",
  "Fn",
  "FnMut",
  "FnOnce",
  "From",
  "FromIterator",
  "Hash",
  "Into",
  "IntoIterator",
  "Iterator",
  "None",
  "Ok",
  "Option",
  "Ord",
  "PartialEq",
  "PartialOrd",
  "Result",
  "Send",
  "Sized",
  "Some",
  "String",
  "Sync",
  "ToOwned",
  "ToString",
  "TryFrom",
  "TryInto",
  "Unpin",
  "Vec",
];
