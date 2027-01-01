//! `MaybeMissing`: a type whose value may be missing, which `chain` reads through with `?.` (typewright-v1 0.2.0
//! Phase D step (b), the typed optional chain).
//!
//! `Var::chain` is one method for every declared name, bounded by this trait in its own `where` clause, so a call on a
//! name whose value is never missing is refused with this trait's message: a method named `chain` that exists only
//! for `Nullable` and `OrUndefined` names would leave the compiler to look for `Iterator::chain` and say that the name
//! "is not an iterator". `Present` is the type of the value when it is there, the type of the handle the link is built
//! on.
//!
//! Revision History
//! - 2026-12-31T16:56:25Z @AI(typewright-v1 0.2.0 Phase D step (b), the typed optional chain, on the owner's ruling "Add it as x.chain(b, |v| ..) (Recommended)"): NEW, so that `chain` on a value never missing names the rule instead of `Iterator`.

/// A type whose value may be missing: a `P | null` or a `P | undefined`; `Present` is the `P`.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is never missing, so `chain` has nothing to read through with `?.`",
  note = "`chain` reads through a `P | null` or a `P | undefined`; read a value that is never missing with its own members, without `?.`"
)]
pub trait MaybeMissing: crate::rust::ty::Ty {
  /// The type of the value when it is there.
  type Present: crate::rust::non_null::NonNull;
}

impl<P: crate::rust::non_null::NonNull> MaybeMissing for crate::rust::nullable::Nullable<P> {
  type Present = P;
}

impl<P: crate::rust::non_null::NonNull> MaybeMissing for crate::rust::or_undefined::OrUndefined<P> {
  type Present = P;
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_value_that_may_be_missing_is_present_as_its_plain_type() {
    // Test: a `string | null` and a `string | undefined` are each present as a `string`.
    // Justification: the handle a chain's link is built on is the value when it is there, so it must have the plain
    // type: a handle that kept its `null` or `undefined` would offer none of the members the link reads.
    type Text = crate::rust::ts_string::TsString;
    let text = <Text as crate::rust::ty::Ty>::ts_type();
    std::assert_eq!(
      <<crate::rust::nullable::Nullable<Text> as super::MaybeMissing>::Present as crate::rust::ty::Ty>::ts_type(),
      text
    );
    std::assert_eq!(
      <<crate::rust::or_undefined::OrUndefined<Text> as super::MaybeMissing>::Present as crate::rust::ty::Ty>::ts_type(),
      text
    );
  }
}
