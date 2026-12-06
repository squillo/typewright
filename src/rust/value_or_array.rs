//! A value of `T | T[]`. A mutable array keeps its exact element type.
//!
//! Revision History
//! - 2026-11-28T22:15:57Z @AI(typewright-v1 TW-7 unions, on the owner's ruling "All of §2, arrays first (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The DOM accepts either one non-null value or a mutable array of that type.
#[derive(Debug)]
pub struct ValueOrArray<T>(std::marker::PhantomData<fn() -> T>);

impl<T: crate::rust::non_null::NonNull> crate::rust::seal::Seal for ValueOrArray<T> {}

impl<T: crate::rust::non_null::NonNull> crate::rust::ty::Ty for ValueOrArray<T> {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    let value = T::ts_type()?;
    std::option::Option::Some(crate::domain::ts_module::types::TsType::union(
      value.clone(),
      crate::domain::ts_module::types::TsType::array(value),
    ))
  }

  fn widens() -> bool {
    T::widens()
  }
}

impl<T: crate::rust::non_null::NonNull> crate::rust::non_null::NonNull for ValueOrArray<T> {}

// Union injections give no guidance for a failed DOM inheritance bound.
#[diagnostic::do_not_recommend]
impl<T: crate::rust::non_null::NonNull> crate::rust::extends::Extends<ValueOrArray<T>> for T {}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::non_null::NonNull> crate::rust::extends::Extends<ValueOrArray<T>>
  for crate::rust::ts_array::TsArray<T>
{
}

#[diagnostic::do_not_recommend]
impl<L: crate::rust::literal_enum::LiteralEnum>
  crate::rust::extends::Extends<ValueOrArray<crate::rust::ts_string::TsString>> for L
{
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_union_spells_both_arms_and_preserves_element_widening() {
    // Test: the number union spells both arms, an unspelled element has no annotation, and a literal marker widens.
    // Justification: an inferred binding and an explicit annotation must both describe the values the DOM accepts.
    type Numbers = super::ValueOrArray<crate::rust::ts_number::TsNumber>;
    type Modes = super::ValueOrArray<crate::rust::dom::core::request_mode::RequestMode>;
    type Targets = super::ValueOrArray<crate::rust::event_target::EventTarget>;
    std::assert_eq!(
      <Numbers as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::union(
        crate::domain::ts_module::types::TsType::Number,
        crate::domain::ts_module::types::TsType::array(
          crate::domain::ts_module::types::TsType::Number
        ),
      ))
    );
    std::assert_eq!(
      <Targets as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::None
    );
    std::assert!(!<Numbers as crate::rust::ty::Ty>::widens());
    std::assert!(<Modes as crate::rust::ty::Ty>::widens());
  }
}
