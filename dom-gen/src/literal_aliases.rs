//! `literal_aliases`: the declaration file's string-literal types, each with its literals.
//!
//! A type alias whose type is a string literal, or a union of nothing but string literals, is a literal type
//! (`type ScrollBehavior = "auto" | "instant" | "smooth"`). Each becomes one Rust enum that is both its marker and its
//! values (the owner's ruling "Enum is the marker"). An alias with any other member (a number, a type) is not one, and
//! neither is a generic alias: every reference to it carries type arguments, which no member mapping reads.
//!
//! Revision History
//! - 2026-11-23T14:07:39Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's rulings "Enum is the marker" and "N prefix, Empty"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Each literal type of `dom`, by name, with its literals in the file's order.
pub fn literal_aliases(
  dom: &crate::declarations::Declarations,
) -> std::collections::BTreeMap<std::string::String, std::vec::Vec<std::string::String>> {
  dom
    .type_aliases
    .values()
    .filter(|alias| alias.type_parameters.is_empty())
    .filter_map(|alias| {
      let members = match &alias.ty {
        crate::lib_type::LibType::Union(members) => members.iter().collect(),
        single => std::vec![single],
      };
      members
        .iter()
        .map(|member| match member {
          crate::lib_type::LibType::Literal(crate::literal::Literal::String(text)) => {
            std::option::Option::Some(text.clone())
          }
          _ => std::option::Option::None,
        })
        .collect::<std::option::Option<std::vec::Vec<std::string::String>>>()
        .map(|literals| (alias.name.clone(), literals))
    })
    .collect()
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_alias_of_string_literals_only_is_a_literal_type() {
    // Test: `Behavior` (three literals, in order), `Lone` (one literal) and `Blank` (the empty literal) are literal
    // types; `Mixed` (a literal and `number`), `Count` (number literals), `Plain` (`string`) and `Either` (a union of
    // two literal types by name) are not, and neither is `Pick` (generic, though its type is literals only).
    // Justification: only a closed set of strings can be a Rust enum of its values, and the order is the order the
    // variants are declared in; a union that names other types, or holds anything but string literals, is a
    // different mechanism, and so is a generic alias.
    let source = "type Behavior = \"auto\" | \"instant\" | \"smooth\";\ntype Lone = \"only\";\ntype Blank = \"\" | \"full\";\ntype Mixed = \"a\" | number;\ntype Count = 1 | 2;\ntype Plain = string;\ntype Either = Behavior | Lone;\ntype Pick<T> = \"a\" | \"b\";\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let s = |texts: &[&str]| -> std::vec::Vec<std::string::String> {
      texts
        .iter()
        .map(|text| std::string::String::from(*text))
        .collect()
    };
    std::assert_eq!(
      super::literal_aliases(&dom),
      std::collections::BTreeMap::from([
        (
          std::string::String::from("Behavior"),
          s(&["auto", "instant", "smooth"])
        ),
        (std::string::String::from("Blank"), s(&["", "full"])),
        (std::string::String::from("Lone"), s(&["only"])),
      ])
    );
  }
}
