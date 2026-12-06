//! `Pattern`: what one place of a destructuring declaration binds (`destructuring::Destructuring`): a name, or an
//! object or array pattern holding more places.
//!
//! An object pattern reads properties by name (`pattern_property::PatternProperty`) and an array pattern reads
//! values in iteration order (`pattern_element::PatternElement`); each place may carry a default, bound when the
//! value read is `undefined`. A rest is a name only: an object rest takes a new object of the properties not
//! named, an array rest a new array of the values left. The checks a whole pattern needs (no repeated name, no
//! trailing hole, not a bare name) are `Destructuring::new`'s, so a `Pattern` alone is never printed.
//!
//! Revision History
//! - 2026-11-18T13:30:00Z @AI(typewright-v1 TW-11 L8, destructuring): NEW.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `Pattern` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-11-28T22:21:01Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): use checked names for bound leaves and rest names.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One place of a destructuring declaration.
#[derive(Debug, Clone, PartialEq)]
pub enum Pattern<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// A name, bound to the value read at this place.
  Name(crate::domain::js_literal::name::Name),
  /// `{ a, b: c, d = 1, ...rest }`.
  Object {
    /// The properties read, in order.
    properties: std::vec::Vec<crate::domain::ts_module::pattern_property::PatternProperty<V>>,
    /// `...rest`: a new object of the properties not named; `None` prints no rest.
    rest: std::option::Option<crate::domain::js_literal::name::Name>,
  },
  /// `[a, , b = 1, ...rest]`.
  Array {
    /// The elements, in order; `None` is a hole, which skips one value.
    elements: std::vec::Vec<
      std::option::Option<crate::domain::ts_module::pattern_element::PatternElement<V>>,
    >,
    /// `...rest`: a new array of the values left; `None` prints no rest.
    rest: std::option::Option<crate::domain::js_literal::name::Name>,
  },
}
