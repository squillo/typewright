//! `keyed_dictionary`: the interface whose properties key a listed dictionary's index signature.
//!
//! dom-gen gives a dictionary's named members setters and drops an index signature, since its keys are any string. A
//! `Keyframe`'s index signature, `[property: string]: string | number | null | undefined`, is keyed by CSS
//! properties: its keys are listed as the properties of `CSSStyleProperties`, each set to a string (the owner's
//! ruling "Generated, with duration (Recommended)"). lib's `CSSStyleDeclaration` extends `CSSStyleProperties` and
//! declares none of its own. The keys are closed: a key no CSS property spells does not compile.
//!
//! Revision History
//! - 2026-12-28T17:35:44Z @AI(typewright-v1 0.2.0 overlay animate, on the owner's ruling "Generated, with duration (Recommended)"): NEW.

/// The interface whose properties key the index signature of the dictionary `name`, if one is listed.
pub fn keyed_dictionary(name: &str) -> std::option::Option<&'static str> {
  (name == "Keyframe").then_some("CSSStyleProperties")
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_keyframe_is_keyed_by_the_css_properties_and_nothing_else_is_keyed() {
    // Test: `Keyframe` is keyed by `CSSStyleProperties`; `PropertyIndexedKeyframes` and `KeyframeAnimationOptions`
    // are not keyed.
    // Justification: a keyed dictionary gains a setter per key; keying another would generate setters nobody ruled.
    std::assert_eq!(
      super::keyed_dictionary("Keyframe"),
      std::option::Option::Some("CSSStyleProperties")
    );
    std::assert_eq!(
      super::keyed_dictionary("PropertyIndexedKeyframes"),
      std::option::Option::None
    );
    std::assert_eq!(
      super::keyed_dictionary("KeyframeAnimationOptions"),
      std::option::Option::None
    );
  }
}
