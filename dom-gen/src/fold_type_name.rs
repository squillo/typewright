//! `fold_type_name`: a DOM type name in Rust's UpperCamel case, acronym runs folded (plan §3).
//!
//! `HTMLVideoElement` is `HtmlVideoElement`; `ANGLE_instanced_arrays` is `AngleInstancedArrays`.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The Rust type name for the DOM type name `name`.
pub fn fold_type_name(name: &str) -> std::string::String {
  crate::split_words::split_words(name, false)
    .iter()
    .map(|word| {
      let mut characters = word.chars();
      characters
        .next()
        .map(|first| {
          first.to_ascii_uppercase().to_string() + &characters.as_str().to_ascii_lowercase()
        })
        .unwrap_or_default()
    })
    .collect()
}

#[cfg(test)]
mod tests {
  #[test]
  fn todays_markers_and_the_plans_examples_fold_as_the_rule_says() {
    // Test: the seven hand markers' DOM names fold to their Rust names; `HTMLVideoElement`, `WebGL2RenderingContext`
    // and `ANGLE_instanced_arrays` fold to the plan's form.
    // Justification: the agreement check finds a marker's interface through this fold, and plan §3 says today's
    // markers already follow it.
    for (dom, rust) in [
      ("Element", "Element"),
      ("HTMLElement", "HtmlElement"),
      ("HTMLVideoElement", "HtmlVideoElement"),
      ("Event", "Event"),
      ("MouseEvent", "MouseEvent"),
      ("EventTarget", "EventTarget"),
      ("Document", "Document"),
      ("WebGL2RenderingContext", "WebGl2RenderingContext"),
      ("ANGLE_instanced_arrays", "AngleInstancedArrays"),
      ("webkitURL", "WebkitUrl"),
    ] {
      std::assert_eq!(super::fold_type_name(dom), rust, "{dom}");
    }
  }
}
