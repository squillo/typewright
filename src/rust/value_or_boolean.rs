//! A boolean or the value of a named dictionary.
//!
//! Revision History
//! - 2026-11-29T03:00:49Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling "Structural name (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`: the union of the dictionary's spelling and `boolean`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: it is one when its part is, with its part's reach, as the audit walks its part.

/// The union `T | boolean`. The lib alias `ConstrainBoolean` uses `ConstrainBooleanParameters` for `T`.
#[derive(Debug)]
pub struct ValueOrBoolean<T: crate::rust::boolean_dictionary::BooleanDictionary>(
  std::marker::PhantomData<fn() -> T>,
);

impl<T: crate::rust::boolean_dictionary::BooleanDictionary> crate::rust::seal::Seal
  for ValueOrBoolean<T>
{
}

impl<T: crate::rust::boolean_dictionary::BooleanDictionary> crate::rust::ty::Ty
  for ValueOrBoolean<T>
{
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(T::spelling()?.map(|value| {
      crate::domain::ts_module::types::TsType::union(
        value,
        crate::domain::ts_module::types::TsType::Boolean,
      )
    }))
  }

  fn widens() -> bool {
    T::widens()
  }
}

impl<T: crate::rust::boolean_dictionary::BooleanDictionary> crate::rust::non_null::NonNull
  for ValueOrBoolean<T>
{
}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::boolean_dictionary::BooleanDictionary>
  crate::rust::extends::Extends<ValueOrBoolean<T>> for crate::rust::ts_boolean::TsBoolean
{
}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::boolean_dictionary::BooleanDictionary + crate::rust::ambient::Ambient>
  crate::rust::ambient::Ambient for ValueOrBoolean<T>
{
  type Reach = <T as crate::rust::ambient::Ambient>::Reach;
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_dictionary_arm_controls_widening_and_spelling() {
    // Test: a literal-bearing option widens, a plain option keeps its spelling, and a dictionary subtype passes.
    // Justification: the union can describe an inferred initializer only as precisely as its dictionary arm.
    type Scroll = super::ValueOrBoolean<
      crate::rust::dom::core::scroll_into_view_options::ScrollIntoViewOptions,
    >;
    type Listen =
      super::ValueOrBoolean<crate::rust::dom::core::event_listener_options::EventListenerOptions>;
    std::assert!(<Scroll as crate::rust::ty::Ty>::widens());
    std::assert!(!<Listen as crate::rust::ty::Ty>::widens());
    std::assert_eq!(
      <Listen as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::union(
        crate::domain::ts_module::types::TsType::Lib(
          crate::domain::ts_module::lib_type::LibType::EventListenerOptions
        ),
        crate::domain::ts_module::types::TsType::Boolean
      ))
    );
    fn admits<T: crate::rust::assignable::Assignable<Listen>>() {}
    admits::<crate::rust::dom::core::add_event_listener_options::AddEventListenerOptions>();
    admits::<crate::rust::ts_boolean::TsBoolean>();
    admits::<Listen>();
  }
}
