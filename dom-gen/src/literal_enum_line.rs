//! `literal_enum_line`: the literal enums revision line of a generated file that names a literal type.
//!
//! A generated file is altered by the literal enums mechanism when its text names a literal type's path (a member,
//! read or setter that takes or gives one, or an area module that declares a literal type's module), or the path of
//! a dictionary the literal types made buildable or moved to another area. So the line is derived from the text and
//! those paths, as `dictionary_line` is. A dictionary that names none of them but holds a literal type through a
//! dictionary it nests is altered too, since its marker now `widens` (the owner's ruling "Annotate the const"), and gets
//! a line that says so. A dictionary the literal types made buildable is NEW with them instead, and the prelude's
//! fixed header carries the line itself.
//!
//! Revision History
//! - 2026-11-23T14:07:39Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's rulings "Enum is the marker" and "N prefix, Empty"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The revision line for a generated file whose text is `text`: the literal enums line when it names one of the
/// `literals`, the paths of the literal types and of the dictionaries they made buildable or moved; else the widening
/// line when its marker `widens`; else nothing.
pub fn literal_enum_line(
  text: &str,
  literals: &[std::string::String],
  widens: bool,
) -> &'static str {
  if literals.iter().any(|path| text.contains(path.as_str())) {
    "//! - 2026-11-23T14:07:39Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's rulings \"Enum is the marker\" and \"N prefix, Empty\"): it names literal types, or dictionaries they made buildable or moved (members that take or give one, or their modules), generated.\n"
  } else if widens {
    "//! - 2026-11-23T14:07:39Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's ruling \"Annotate the const\"): its marker says it widens, since it holds a literal type through a dictionary it nests, generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_a_text_that_names_a_literal_type_gets_the_line() {
    // Test: a text naming the `ScrollBehavior` path gets the line; one naming only another path, and the empty text,
    // get nothing; with no literal types, nothing does. A text naming none, of a marker that widens, gets the
    // widening line; one naming a literal type gets the naming line even when it widens.
    // Justification: a file the literal enums mechanism did not change must keep its revision history as it was,
    // and one it changed must say how, with one line.
    let paths = [std::string::String::from(
      "crate::rust::dom::core::scroll_behavior::ScrollBehavior",
    )];
    std::assert!(
      super::literal_enum_line(
        "V: Assignable<crate::rust::dom::core::scroll_behavior::ScrollBehavior>",
        &paths,
        false
      )
      .contains("TW-7 (c) literal enums")
    );
    std::assert_eq!(
      super::literal_enum_line("crate::rust::dom::core::node::Node", &paths, false),
      ""
    );
    std::assert_eq!(super::literal_enum_line("", &paths, false), "");
    std::assert_eq!(
      super::literal_enum_line(
        "crate::rust::dom::core::scroll_behavior::ScrollBehavior",
        &[],
        false
      ),
      ""
    );
    std::assert!(
      super::literal_enum_line("crate::rust::dom::core::node::Node", &paths, true)
        .contains("its marker says it widens")
    );
    std::assert!(
      super::literal_enum_line(
        "V: Assignable<crate::rust::dom::core::scroll_behavior::ScrollBehavior>",
        &paths,
        true
      )
      .contains("it names literal types")
    );
  }
}
