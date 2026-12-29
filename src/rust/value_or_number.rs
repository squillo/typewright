//! A number or the value of a named dictionary.
//!
//! Revision History
//! - 2026-12-28T17:35:44Z @AI(typewright-v1 0.2.0 overlay animate, on the owner's ruling "Generated, with duration (Recommended)"): NEW. `ValueOrNumber<T>`, the union `T | number`, as `ValueOrBoolean<T>` is `T | boolean`: the options of `Animatable.animate`, a duration in milliseconds or a `KeyframeAnimationOptions`.

/// The union `T | number`. lib.dom's `animate(keyframes, options?: number | KeyframeAnimationOptions)` takes a duration
/// in milliseconds or the options, `KeyframeAnimationOptions` for `T`.
#[derive(Debug)]
pub struct ValueOrNumber<T: crate::rust::number_dictionary::NumberDictionary>(
  std::marker::PhantomData<fn() -> T>,
);

impl<T: crate::rust::number_dictionary::NumberDictionary> crate::rust::seal::Seal
  for ValueOrNumber<T>
{
}

impl<T: crate::rust::number_dictionary::NumberDictionary> crate::rust::ty::Ty for ValueOrNumber<T> {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(T::spelling()?.map(|value| {
      crate::domain::ts_module::types::TsType::union(
        value,
        crate::domain::ts_module::types::TsType::Number,
      )
    }))
  }

  fn widens() -> bool {
    T::widens()
  }
}

impl<T: crate::rust::number_dictionary::NumberDictionary> crate::rust::non_null::NonNull
  for ValueOrNumber<T>
{
}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::number_dictionary::NumberDictionary>
  crate::rust::extends::Extends<ValueOrNumber<T>> for crate::rust::ts_number::TsNumber
{
}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::number_dictionary::NumberDictionary + crate::rust::ambient::Ambient>
  crate::rust::ambient::Ambient for ValueOrNumber<T>
{
  type Reach = <T as crate::rust::ambient::Ambient>::Reach;
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_dictionary_arm_controls_widening_and_spelling_and_a_number_or_the_options_is_given() {
    // Test: `ValueOrNumber<KeyframeAnimationOptions>` widens as its options do, spells `KeyframeAnimationOptions |
    // number`, and admits a number, the options and itself.
    // Justification: `animate` takes a duration or the options, and the union can describe an inferred initializer
    // only as precisely as its dictionary arm.
    type Options = super::ValueOrNumber<
      crate::rust::dom::core::keyframe_animation_options::KeyframeAnimationOptions,
    >;
    std::assert_eq!(
      <Options as crate::rust::ty::Ty>::widens(),
      <crate::rust::dom::core::keyframe_animation_options::KeyframeAnimationOptions as crate::rust::ty::Ty>::widens()
    );
    std::assert_eq!(
      <Options as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::union(
        crate::domain::ts_module::types::TsType::Lib(
          crate::domain::ts_module::lib_type::LibType::KeyframeAnimationOptions
        ),
        crate::domain::ts_module::types::TsType::Number
      ))
    );
    fn admits<T: crate::rust::assignable::Assignable<Options>>() {}
    admits::<crate::rust::dom::core::keyframe_animation_options::KeyframeAnimationOptions>();
    admits::<crate::rust::ts_number::TsNumber>();
    admits::<Options>();
  }
}
