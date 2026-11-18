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
//! - 2026-11-18T13:30:00Z @AI(PRD-875-EXT TW-11 L8, destructuring): NEW.

/// One place of a destructuring declaration.
#[derive(Debug, Clone, PartialEq)]
pub enum Pattern {
  /// A name, bound to the value read at this place.
  Name(crate::domain::js_literal::js_ident::JsIdent),
  /// `{ a, b: c, d = 1, ...rest }`.
  Object {
    /// The properties read, in order.
    properties: std::vec::Vec<crate::domain::ts_module::pattern_property::PatternProperty>,
    /// `...rest`: a new object of the properties not named; `None` prints no rest.
    rest: std::option::Option<crate::domain::js_literal::js_ident::JsIdent>,
  },
  /// `[a, , b = 1, ...rest]`.
  Array {
    /// The elements, in order; `None` is a hole, which skips one value.
    elements:
      std::vec::Vec<std::option::Option<crate::domain::ts_module::pattern_element::PatternElement>>,
    /// `...rest`: a new array of the values left; `None` prints no rest.
    rest: std::option::Option<crate::domain::js_literal::js_ident::JsIdent>,
  },
}
