//! A value of `T | T[]`. A mutable array keeps its exact element type.
//!
//! Revision History
//! - 2026-11-28T22:15:57Z @AI(typewright-v1 TW-7 unions, on the owner's ruling "All of §2, arrays first (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `spelling`, `T | T[]` of the value's spelling with the declarations it names, and `LOCAL`, the value's, appended last; the spelling test's unspelled probe, `EventTarget`, is spelled now, so its assertion pins the union of `EventTarget` in place of `None`.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `ts_type` removed: it is made from `spelling`, as every marker's is.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: it is one when its part is, with its part's reach, as the audit walks its part.

/// The DOM accepts either one non-null value or a mutable array of that type.
#[derive(Debug)]
pub struct ValueOrArray<T>(std::marker::PhantomData<fn() -> T>);

impl<T: crate::rust::non_null::NonNull> crate::rust::seal::Seal for ValueOrArray<T> {}

impl<T: crate::rust::non_null::NonNull> crate::rust::ty::Ty for ValueOrArray<T> {
  fn widens() -> bool {
    T::widens()
  }

  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(T::spelling()?.map(|value| {
      crate::domain::ts_module::types::TsType::union(
        value.clone(),
        crate::domain::ts_module::types::TsType::array(value),
      )
    }))
  }

  const LOCAL: bool = T::LOCAL;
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

#[diagnostic::do_not_recommend]
impl<T: crate::rust::non_null::NonNull + crate::rust::ambient::Ambient>
  crate::rust::ambient::Ambient for ValueOrArray<T>
{
  type Reach = <T as crate::rust::ambient::Ambient>::Reach;
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_union_spells_both_arms_and_preserves_element_widening() {
    // Test: the number union spells both arms, so does the `EventTarget` union, and a literal marker widens.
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
      std::option::Option::Some(crate::domain::ts_module::types::TsType::union(
        crate::domain::ts_module::types::TsType::Dom(
          crate::domain::ts_module::dom_interface::DomInterface::Lib(
            crate::domain::ts_module::lib_class::LibClass::EventTarget,
          ),
        ),
        crate::domain::ts_module::types::TsType::array(
          crate::domain::ts_module::types::TsType::Dom(
            crate::domain::ts_module::dom_interface::DomInterface::Lib(
              crate::domain::ts_module::lib_class::LibClass::EventTarget,
            ),
          )
        ),
      ))
    );
    std::assert!(!<Numbers as crate::rust::ty::Ty>::widens());
    std::assert!(<Modes as crate::rust::ty::Ty>::widens());
  }
}
