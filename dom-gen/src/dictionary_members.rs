//! `dictionary_members`: the members a dictionary value has, its ancestors' and its own, in declaration order.
//!
//! A dictionary has the members of every dictionary it extends. They come root first, in the order `ancestors`
//! walks back from the farthest, and then its own. A key declared again by a nearer dictionary keeps its first
//! place and takes the nearer type and optionality, as TypeScript's `extends` does. Only named properties count;
//! lib.dom's dictionaries have nothing else.
//!
//! Revision History
//! - 2026-11-23T00:39:17Z @AI(typewright-v1 TW-7 (c) dictionaries, on the owner's rulings "Plan's builder", "Read trait", "Extends edges" and "Skip unmapped"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The members of the dictionary `name` in `dom`: each key with its type and whether it is optional.
pub fn dictionary_members(
  dom: &crate::declarations::Declarations,
  name: &str,
) -> std::vec::Vec<(std::string::String, crate::lib_type::LibType, bool)> {
  let mut chain = crate::ancestors::ancestors(dom, name);
  chain.reverse();
  chain.push(std::string::String::from(name));
  let mut members: std::vec::Vec<(std::string::String, crate::lib_type::LibType, bool)> =
    std::vec::Vec::new();
  for interface in chain.iter().filter_map(|link| dom.interfaces.get(link)) {
    for member in &interface.members {
      let (
        crate::member_key::MemberKey::Name(key),
        crate::member_kind::MemberKind::WritableProperty { ty, optional },
      ) = (&member.key, &member.kind)
      else {
        continue;
      };
      match members.iter_mut().find(|(known, _, _)| known == key) {
        std::option::Option::Some(known) => *known = (key.clone(), ty.clone(), *optional),
        std::option::Option::None => members.push((key.clone(), ty.clone(), *optional)),
      }
    }
  }
  members
}

#[cfg(test)]
mod tests {
  #[test]
  fn ancestors_come_first_and_a_key_declared_again_keeps_its_place_and_takes_the_nearer_type() {
    // Test: `C extends B`, `B extends A`: C's members are A's `a`, then B's `b` and its redeclared `a` (kept first,
    // now required and a `string`), then C's `c`; a readonly property, a method and a dictionary's own name not
    // declared give nothing.
    // Justification: the builder's `new` takes the required members in this order and the object literal prints in
    // it, so an ancestor's member placed after its heir's, or an override that kept the farther type, would print
    // or type a value TypeScript reads otherwise.
    let source = "interface A { a?: number; }\ninterface B extends A { b: boolean; a: string; }\ninterface C extends B { c?: string; readonly r: string; m(): void; }\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let keyword = |keyword| crate::lib_type::LibType::Keyword(keyword);
    let s = std::string::String::from;
    std::assert_eq!(
      super::dictionary_members(&dom, "C"),
      [
        (s("a"), keyword(crate::keyword::Keyword::String), false),
        (s("b"), keyword(crate::keyword::Keyword::Boolean), false),
        (s("c"), keyword(crate::keyword::Keyword::String), true),
      ]
    );
    std::assert!(super::dictionary_members(&dom, "Missing").is_empty());
  }
}
