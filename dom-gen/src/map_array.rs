//! `map_array`: an array of a lib type as its array marker, or nothing yet.
//!
//! `T[]` is `TsArray<E>` and `ReadonlyArray<T>` is `TsReadonlyArray<E>`, `E` the exact marker `map_type` gives `T`
//! (the owner's rulings "Make it NonNull", "New `TsReadonlyArray<T>`" and "Exact element only"), with `T`'s areas; an array
//! is never null unless written `| null`. An element that maps nullable waits (the owner's ruling "Refuse for now"):
//! `index` needs a non-null element.
//!
//! Revision History
//! - 2026-11-26T14:56:15Z @AI(typewright-v1 TW-7 arrays, on the owner's rulings "Make it NonNull", "New `TsReadonlyArray<T>`", "Exact element only" and "Refuse for now"): NEW.
//! - 2026-11-27T23:05:48Z @AI(typewright-v1, the arrays ruling name in rustdoc): docs only: `TsReadonlyArray<T>` is in backticks wherever a doc comment names it, as in the ruling name "New `TsReadonlyArray<T>`", since rustdoc reads a bare `<T>` as an unclosed HTML tag and step 5 of verify.sh denies that warning; no other word changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The array marker `crate::rust::{marker}<E>` of `element`, given `places` (as `map_type` takes them), when the
/// element maps to `E` and is not nullable.
pub fn map_array(
  dom: &crate::declarations::Declarations,
  places: &std::collections::BTreeMap<
    std::string::String,
    (
      std::string::String,
      std::option::Option<std::string::String>,
    ),
  >,
  marker: &str,
  element: &crate::lib_type::LibType,
) -> std::option::Option<crate::mapped_type::MappedType> {
  crate::map_type::map_type(dom, places, element)
    .filter(|element| !element.nullable)
    .map(|element| crate::mapped_type::MappedType {
      rust: std::format!("crate::rust::{marker}<{}>", element.rust),
      areas: element.areas,
      nullable: false,
    })
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_array_of_a_mapped_element_is_its_marker_of_that_element_and_never_nullable() {
    // Test: an array of `Node | null`, nullable, maps to nothing; one of `Node` maps to the given marker of `Node`,
    // with `Node`'s area and not nullable, under either marker; one of an unknown name maps to nothing.
    // Justification: an array is exactly as typed as its element (the owner's ruling "Exact element only"), and one whose
    // element may be null waits (the owner's ruling "Refuse for now"), since its `index` could never be read.
    let dom = match crate::parse_declarations::parse_declarations(
      "interface Probe { a: Node | null; b: Node; c: Missing; }\n",
    ) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let places = std::collections::BTreeMap::from([(
      std::string::String::from("Node"),
      (
        std::string::String::from("crate::rust::dom::core::node::Node"),
        std::option::Option::Some(std::string::String::from("core")),
      ),
    )]);
    let element = |index: usize| match &dom.interfaces["Probe"].members[index].kind {
      crate::member_kind::MemberKind::WritableProperty { ty, .. } => ty.clone(),
      other => std::panic!("{other:?}"),
    };
    std::assert_eq!(
      super::map_array(&dom, &places, "ts_array::TsArray", &element(0)),
      std::option::Option::None
    );
    for marker in ["ts_array::TsArray", "ts_readonly_array::TsReadonlyArray"] {
      std::assert_eq!(
        super::map_array(&dom, &places, marker, &element(1)),
        std::option::Option::Some(crate::mapped_type::MappedType {
          rust: std::format!("crate::rust::{marker}<crate::rust::dom::core::node::Node>"),
          areas: std::collections::BTreeSet::from([std::string::String::from("core")]),
          nullable: false,
        })
      );
    }
    std::assert_eq!(
      super::map_array(&dom, &places, "ts_array::TsArray", &element(2)),
      std::option::Option::None
    );
  }
}
