//! `Chained`: a type a `?.` chain can end in, and the type the chain gives.
//!
//! `chain` (on a `Var` of a `Nullable<P>` or of an `OrUndefined<P>`) reads through a value that may be missing:
//! `x?.link`, the link built on a handle of the value. When the value is missing, the whole chain gives `undefined`,
//! so its type is the link's with `| undefined`, never the link's plain type: it is tested or given a fallback before
//! use, as any `OrUndefined` is. `Out` is that type. A link that gives a value never null gives `P | undefined`; one
//! that gives a `P | undefined` already gives the same `P | undefined`, since `undefined | undefined` is `undefined`;
//! and a void call (`x?.focus()`) gives `void`. A link that gives a `P | null` has no `Out`: the chain would be
//! `P | null | undefined`, which has no marker, so that value is narrowed by a guard or given a fallback by `unwrap_or`
//! before it is read through. Sealed through `Ty`. Each impl is `do_not_recommend`, so a refusal says why the link
//! cannot end a chain, not which other types can.
//!
//! Revision History
//! - 2026-12-31T15:40:04Z @AI(typewright-v1 0.2.0 Phase D step (b), the typed optional chain, on the owner's ruling "Add it as x.chain(b, |v| ..) (Recommended)"): NEW.

/// A type a `?.` chain can end in; `Out` is the type the chain gives.
#[diagnostic::on_unimplemented(
  message = "`{Self}` cannot end a `?.` chain",
  note = "a chain ends in a value never null, a `P | undefined`, or `void`; a `P | null` would give `P | null | undefined`, which has no marker: narrow it first or `unwrap_or`"
)]
pub trait Chained: crate::rust::ty::Ty {
  /// The chain's type: the link's, with `| undefined`.
  type Out: crate::rust::ty::Ty;
}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::non_null::NonNull> Chained for T {
  type Out = crate::rust::or_undefined::OrUndefined<T>;
}

#[diagnostic::do_not_recommend]
impl<P: crate::rust::non_null::NonNull> Chained for crate::rust::or_undefined::OrUndefined<P> {
  type Out = crate::rust::or_undefined::OrUndefined<P>;
}

#[diagnostic::do_not_recommend]
impl Chained for crate::rust::ts_void::TsVoid {
  type Out = crate::rust::ts_void::TsVoid;
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_chain_is_its_links_type_with_undefined_once_and_void_stays_void() {
    // Test: a chain ending in a `string` is a `string | undefined`; one ending in a `string | undefined` is the same
    // `string | undefined`, not `string | undefined | undefined` and not a plain `string`; one ending in `void` is
    // `void`.
    // Justification: a chain is skipped whole when its value is missing, so its type must carry `undefined` exactly
    // once; a plain type would let a missing value be used as present.
    type Text = crate::rust::ts_string::TsString;
    type MaybeText = crate::rust::or_undefined::OrUndefined<Text>;
    type Void = crate::rust::ts_void::TsVoid;
    let maybe_text = <MaybeText as crate::rust::ty::Ty>::ts_type();
    std::assert_eq!(
      <<Text as super::Chained>::Out as crate::rust::ty::Ty>::ts_type(),
      maybe_text
    );
    std::assert_eq!(
      <<MaybeText as super::Chained>::Out as crate::rust::ty::Ty>::ts_type(),
      maybe_text
    );
    std::assert_eq!(
      <<Void as super::Chained>::Out as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Void)
    );
  }
}
