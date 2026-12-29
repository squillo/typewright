//! `no_op_keyframe_key`: a CSS property that does nothing as a keyframe's key.
//!
//! A typed keyframe offers no setter for a key that would compile and then silently do nothing (the owner's ruling
//! "Drop no-op keys, 438 (Recommended)"): `float`, since Web Animations reads a keyframe's float as `cssFloat` and
//! ignores a key `float`, and the `animation` and `transition` properties, which CSS defines as not animatable.
//! `offset` is not one: it is the keyframe's own member, which a CSS key never replaces.
//!
//! Revision History
//! - 2026-12-28T17:35:44Z @AI(typewright-v1 0.2.0 overlay animate, on the owner's rulings "Generated, with duration (Recommended)" and "Drop no-op keys, 438 (Recommended)"): NEW.

/// Whether the CSS property `key` does nothing as a keyframe's key.
pub fn no_op_keyframe_key(key: &str) -> bool {
  key == "float" || key.starts_with("animation") || key.starts_with("transition")
}

#[cfg(test)]
mod tests {
  #[test]
  fn float_and_the_animation_and_transition_properties_are_no_op_keys_and_others_are_not() {
    // Test: `float`, `animation`, `animationDuration`, `transition` and `transitionBehavior` are no-op keys;
    // `cssFloat`, `opacity` and `transform` are not.
    // Justification: a no-op key that compiled would animate nothing in a browser; a real key dropped could not be
    // animated at all.
    for key in [
      "float",
      "animation",
      "animationDuration",
      "transition",
      "transitionBehavior",
    ] {
      std::assert!(super::no_op_keyframe_key(key), "{key}");
    }
    for key in ["cssFloat", "opacity", "transform"] {
      std::assert!(!super::no_op_keyframe_key(key), "{key}");
    }
  }
}
