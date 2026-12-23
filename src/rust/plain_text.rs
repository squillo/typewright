//! `PlainText`: the types whose `String(value)` is plain data, the only ones `Block::string_of` takes.
//!
//! lib.es5.d.ts types `String(value?: any)`; the typed layer does not. `String(value)` is plain data when its text
//! depends on the value alone: a `number` (`String(1.5)` is `'1.5'`, `String(NaN)` is `'NaN'`, `String(1e21)` is
//! `'1e+21'`) or a `boolean` (`'true'`, `'false'`). Nothing else is. A nullable gives `'null'` when it is null; an
//! object or an element gives `'[object Object]'`, `'[object HTMLButtonElement]'` or whatever its own `toString`
//! returns; a function gives its source; an array joins its elements; and a string is its own text already, so the
//! call would change nothing.
//!
//! A literal type (`LiteralEnum`) is not `PlainText` either. Its marker extends `TsString`: its value is a string
//! already, so `String('cors')` is `'cors'`, the useless call a string would make, and a literal passes where a
//! string is wanted without one.
//!
//! The trait asks `Ty`, which is sealed, and only this file implements it, so the set is exactly `TsNumber` and
//! `TsBoolean`.
//!
//! Revision History
//! - 2026-12-01T18:07:13Z @AI(typewright-v1 tour gap G8, on the owner's ruling "Build all three (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): the test's function probe is `Fn0<number>`, as `AnyFunction` is gone.

/// A type whose `String(value)` is plain data: `TsNumber` and `TsBoolean`, and nothing else.
pub trait PlainText: crate::rust::ty::Ty {}

impl PlainText for crate::rust::ts_number::TsNumber {}

impl PlainText for crate::rust::ts_boolean::TsBoolean {}

#[cfg(test)]
mod tests {
  /// A type, held by nothing, that method resolution is asked about.
  struct Probe<T>(std::marker::PhantomData<T>);

  /// Whether `T` is `PlainText`: the impl on `&Probe<T>` applies only when it is, and a call falls back to the one on
  /// `&&Probe<T>` when it is not.
  trait Plain {
    fn plain(self) -> bool;
  }

  // The extra borrow is the fallback when `T` is not `PlainText`.
  impl<T> Plain for &&Probe<T> {
    fn plain(self) -> bool {
      false
    }
  }

  impl<T: super::PlainText> Plain for &Probe<T> {
    fn plain(self) -> bool {
      true
    }
  }

  #[test]
  fn a_number_and_a_boolean_are_plain_text_and_nothing_else_is() {
    // Test: `TsNumber` and `TsBoolean` are `PlainText`; a string, a nullable number, a nullable boolean, an absent
    // number, an element, an array of numbers, `unknown`, a function, `void` and, with `dom-core`, a literal type are
    // not.
    // Justification: `Block::string_of` takes a `PlainText` only, so this set is the set `String(value)` is offered on.
    // The fast printer mutation gate skips trybuild, so a widened set must fail here too: `String(null)` prints
    // `'null'`, an element prints `'[object …]'`, and a string or a literal changes nothing.
    std::assert!((&Probe::<crate::rust::ts_number::TsNumber>(std::marker::PhantomData)).plain());
    std::assert!((&Probe::<crate::rust::ts_boolean::TsBoolean>(std::marker::PhantomData)).plain());
    std::assert!(!(&Probe::<crate::rust::ts_string::TsString>(std::marker::PhantomData)).plain());
    std::assert!(
      !(&Probe::<crate::rust::nullable::Nullable<crate::rust::ts_number::TsNumber>>(
        std::marker::PhantomData
      ))
        .plain()
    );
    std::assert!(
      !(&Probe::<crate::rust::nullable::Nullable<crate::rust::ts_boolean::TsBoolean>>(
        std::marker::PhantomData
      ))
        .plain()
    );
    std::assert!(
      !(&Probe::<crate::rust::or_undefined::OrUndefined<crate::rust::ts_number::TsNumber>>(
        std::marker::PhantomData
      ))
        .plain()
    );
    std::assert!(!(&Probe::<crate::rust::element::Element>(std::marker::PhantomData)).plain());
    std::assert!(
      !(&Probe::<crate::rust::ts_array::TsArray<crate::rust::ts_number::TsNumber>>(
        std::marker::PhantomData
      ))
        .plain()
    );
    std::assert!(!(&Probe::<crate::rust::unknown::Unknown>(std::marker::PhantomData)).plain());
    std::assert!(
      !(&Probe::<crate::rust::fn0::Fn0<crate::rust::ts_number::TsNumber>>(
        std::marker::PhantomData
      ))
        .plain()
    );
    std::assert!(!(&Probe::<crate::rust::ts_void::TsVoid>(std::marker::PhantomData)).plain());
    #[cfg(feature = "dom-core")]
    std::assert!(
      !(&Probe::<crate::rust::dom::core::request_mode::RequestMode>(std::marker::PhantomData))
        .plain()
    );
  }
}
