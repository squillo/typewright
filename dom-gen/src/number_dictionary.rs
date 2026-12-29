//! Named dictionary arms of number unions in the vendored declarations.
//!
//! Revision History
//! - 2026-12-28T17:35:44Z @AI(typewright-v1 0.2.0 overlay animate, on the owner's ruling "Generated, with duration (Recommended)"): NEW.

/// The dictionary names a union of a number and the dictionary maps to `ValueOrNumber` for, each generated with the
/// evidence that the dictionary is one: `KeyframeAnimationOptions`, the options `Animatable.animate` takes beside a
/// duration in milliseconds.
pub(crate) fn number_dictionary(name: &str) -> bool {
  name == "KeyframeAnimationOptions"
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_the_options_of_animate_are_a_number_dictionary() {
    // Test: `KeyframeAnimationOptions` is listed; `KeyframeEffectOptions`, which a `KeyframeEffect` takes beside a
    // number, is not.
    // Justification: a listed dictionary's union with a number maps, so its member is generated; one listed by
    // mistake would generate a member nobody ruled.
    std::assert!(super::number_dictionary("KeyframeAnimationOptions"));
    std::assert!(!super::number_dictionary("KeyframeEffectOptions"));
  }
}
