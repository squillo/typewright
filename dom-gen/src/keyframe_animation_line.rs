//! The revision line of a generated file that `Animatable.animate`'s listed narrowings reach.
//!
//! Revision History
//! - 2026-12-28T17:35:44Z @AI(typewright-v1 0.2.0 overlay animate, on the owner's rulings "Generated, with duration (Recommended)" and "Drop no-op keys, 438 (Recommended)"): NEW.

/// The line when `text` holds a typed keyframe's CSS key, a number-only duration or a `ValueOrNumber`, and nothing
/// otherwise.
pub(crate) fn keyframe_animation_line(text: &str) -> &'static str {
  if text.contains(", a CSS property keying a keyframe.")
    || text.contains(", a number of milliseconds only.")
    || text.contains("crate::rust::value_or_number::ValueOrNumber<")
  {
    "//! - 2026-12-28T17:35:44Z @AI(typewright-v1 0.2.0 overlay animate, on the owner's rulings \"Generated, with duration (Recommended)\" and \"Drop no-op keys, 438 (Recommended)\"): `Animatable.animate` from listed narrowings: a typed keyframe's CSS keys, a number-only duration and `ValueOrNumber`, generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_mark_of_the_narrowings_earns_the_line_and_nothing_else_does() {
    // Test: a CSS key's setter doc, a duration's and a `ValueOrNumber` each give the dated line; a plain setter doc
    // gives nothing.
    // Justification: a file the narrowings change records them once, and a file they did not touch is unchanged.
    for text in [
      "  /// Sets `opacity` (lib.dom.d.ts line 1), a CSS property keying a keyframe.",
      "  /// Sets `duration` (lib.dom.d.ts line 2), a number of milliseconds only.",
      "O1: crate::rust::value_or_number::ValueOrNumber<K>",
    ] {
      std::assert!(
        super::keyframe_animation_line(text).contains("0.2.0 overlay animate"),
        "{text}"
      );
    }
    std::assert_eq!(
      super::keyframe_animation_line("  /// Sets `easing` (lib.dom.d.ts line 3)."),
      ""
    );
  }
}
