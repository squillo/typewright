//! `marker_names`: the lib names that get a generated marker in step (c)-1.
//!
//! Those are the interfaces classed `Other` (a class's instance type, or a mixin) whose every type parameter has a
//! default, apart from the names a hand marker already stands for. A dictionary, a callback and a map get their
//! own mechanism later, and a name that needs a type argument (`NodeListOf`) waits for the generic one.
//!
//! Revision History
//! - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The marker names of `dom`, in name order, with the lib names of `hand` (the hand markers) left out.
pub fn marker_names(
  dom: &crate::declarations::Declarations,
  hand: &std::collections::BTreeSet<std::string::String>,
) -> std::vec::Vec<std::string::String> {
  dom
    .interfaces
    .values()
    .filter(|interface| {
      interface.class == crate::interface_class::InterfaceClass::Other
        && interface
          .type_parameters
          .iter()
          .all(|parameter| parameter.default.is_some())
        && !hand.contains(&interface.name)
    })
    .map(|interface| interface.name.clone())
    .collect()
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_plain_interfaces_with_no_required_argument_and_no_hand_marker_are_marker_names() {
    // Test: of a dictionary, a callback, an event map, a generic with no default, a generic with a default, a generic
    // with one parameter of two defaulted, a class, a mixin and a hand-marked class, the marker names are the
    // defaulted generic, the class and the mixin, sorted.
    // Justification: a marker for a dictionary would be a second shape for it, one for `NodeListOf` would print
    // a type tsc refuses, and one for a hand-marked name would be a second Rust type for one DOM type.
    let source = "interface Init { a?: string; }\ndeclare var d: D;\ninterface Listener { (e: Event): void; }\ninterface WindowEventMap { \"x\": Event; }\ninterface ListOf<T> { a: T; }\ninterface Store<T = string> { a: T; }\ninterface Pair<A, B = string> { a: A; }\ninterface Text { a: string; }\ndeclare var Text: { prototype: Text; };\ninterface Mixin { b: string; }\ninterface Element { c: string; }\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let hand = std::iter::once(std::string::String::from("Element")).collect();
    std::assert_eq!(
      super::marker_names(&dom, &hand),
      ["Mixin", "Store", "Text"].map(std::string::String::from)
    );
  }
}
