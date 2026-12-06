//! `tag_lookup`: the order in which lib.dom.d.ts tries the tag maps, read from its keyed lookups.
//!
//! A lookup is a member declared once per tag map, each overload keyed by its first parameter
//! (`querySelector<K extends keyof HTMLElementTagNameMap>(selectors: K)`, then SVG's, then MathML's). TypeScript takes
//! the first overload whose map has the key, so this order decides which element a lookup finds. Every lookup must
//! give the same order (`closest`, `getElementsByTagName`, `matches`, `querySelector` and `querySelectorAll` do), or
//! there would be no one `TagKey` impl per tag; two that differ are refused. A deprecated overload does not count, so
//! `HTMLElementDeprecatedTagNameMap` is in no lookup, and a member keyed by a later parameter (`createElementNS`) is
//! no lookup. The maps in this order are the tag maps dom-gen generates.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) TagKey, on the owner's rulings "`TagIn<M>` + first-wins TagKey", "Checked ledger" and "Required-parameter shapes"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The tag maps of `dom` in the order its lookups try them (none when it has no lookup), given the file's `lines`,
/// or `Keys` naming two lookups that differ.
pub fn tag_lookup(
  dom: &crate::declarations::Declarations,
  lines: &[&str],
) -> std::result::Result<std::vec::Vec<std::string::String>, crate::dom_gen_error::DomGenError> {
  let keyed =
    |signature: &crate::signature::Signature| -> std::option::Option<std::string::String> {
      let first = signature.type_parameters.first()?;
      let std::option::Option::Some(crate::lib_type::LibType::Keyof(map)) =
        first.constraint.as_ref()
      else {
        return std::option::Option::None;
      };
      let crate::lib_type::LibType::Reference { name, arguments } = map.as_ref() else {
        return std::option::Option::None;
      };
      let key = crate::lib_type::LibType::Reference {
        name: first.name.clone(),
        arguments: std::vec::Vec::new(),
      };
      let tag_map = dom
        .interfaces
        .get(name)
        .is_some_and(|interface| interface.class == crate::interface_class::InterfaceClass::TagMap);
      (arguments.is_empty()
        && tag_map
        && signature
          .parameters
          .first()
          .is_some_and(|parameter| parameter.ty == key))
      .then(|| name.clone())
    };
  let mut found: std::option::Option<(std::string::String, std::vec::Vec<std::string::String>)> =
    std::option::Option::None;
  for interface in dom.interfaces.values() {
    let mut by_name: std::collections::BTreeMap<&str, std::vec::Vec<std::string::String>> =
      std::collections::BTreeMap::new();
    for member in &interface.members {
      if let (
        crate::member_key::MemberKey::Name(name),
        crate::member_kind::MemberKind::Method { signature, .. },
      ) = (&member.key, &member.kind)
        && !crate::is_deprecated::is_deprecated(lines, member.line)
        && let std::option::Option::Some(map) = keyed(signature)
      {
        by_name.entry(name.as_str()).or_default().push(map);
      }
    }
    for (name, maps) in by_name {
      if maps.len() < 2 {
        continue;
      }
      let site = std::format!("{}.{name}", interface.name);
      if let std::option::Option::Some((first, order)) = &found {
        if *order != maps {
          return std::result::Result::Err(crate::dom_gen_error::DomGenError::Keys {
            reason: std::format!(
              "`{first}` tries the tag maps {} but `{site}` tries {}",
              order.join(", "),
              maps.join(", ")
            ),
          });
        }
      } else {
        found = std::option::Option::Some((site, maps));
      }
    }
  }
  std::result::Result::Ok(found.map(|(_, order)| order).unwrap_or_default())
}

#[cfg(test)]
mod tests {
  const SOURCE: &str = "interface ATagNameMap { \"a\": A; }\ninterface BTagNameMap { \"a\": B; }\ninterface OldTagNameMap { \"x\": X; }\ninterface AEventMap { \"e\": E; }\ninterface P {\n    find<K extends keyof ATagNameMap>(selectors: K): ATagNameMap[K] | null;\n    find<K extends keyof BTagNameMap>(selectors: K): BTagNameMap[K] | null;\n    /** @deprecated */\n    find<K extends keyof OldTagNameMap>(selectors: K): OldTagNameMap[K] | null;\n    make<K extends keyof ATagNameMap>(tag: K): ATagNameMap[K];\n    ns<K extends keyof BTagNameMap>(namespace: \"b\", name: K): BTagNameMap[K];\n    ns<K extends keyof ATagNameMap>(namespace: \"a\", name: K): ATagNameMap[K];\n    on<K extends keyof AEventMap>(type: K): void;\n    on<K extends keyof AEventMap>(type: K, again: K): void;\n}\n";

  #[test]
  fn the_order_is_the_lookups_and_a_deprecated_overload_or_a_later_key_is_no_lookup() {
    // Test: `P.find` tries `ATagNameMap` then `BTagNameMap` (its deprecated third overload does not count); `make`
    // has one overload, `ns` is keyed by its second parameter, and `on` by an event map, so none of them is a lookup.
    // A file with no lookup has no order.
    // Justification: the order decides which element `querySelector('a')` finds; a deprecated map in it would
    // generate the deprecated tags, and `createElementNS`'s SVG-then-MathML order would be refused as a disagreement.
    let dom = match crate::parse_declarations::parse_declarations(SOURCE) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let lines: std::vec::Vec<&str> = SOURCE.lines().collect();
    std::assert_eq!(
      super::tag_lookup(&dom, &lines),
      std::result::Result::Ok(std::vec![
        std::string::String::from("ATagNameMap"),
        std::string::String::from("BTagNameMap")
      ])
    );
    let none = match crate::parse_declarations::parse_declarations("interface Q { x: string; }\n") {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    std::assert_eq!(
      super::tag_lookup(&none, &[]),
      std::result::Result::Ok(std::vec::Vec::new())
    );
  }

  #[test]
  fn two_lookups_in_different_orders_are_refused() {
    // Test: beside `P.find`, `Q.look` tries `BTagNameMap` first, and the lookup is `Keys`, naming both.
    // Justification: one `TagKey` impl per tag cannot answer two lookups that disagree on which map wins.
    let source = std::format!(
      "{SOURCE}interface Q {{\n    look<K extends keyof BTagNameMap>(s: K): BTagNameMap[K];\n    look<K extends keyof ATagNameMap>(s: K): ATagNameMap[K];\n}}\n"
    );
    let dom = match crate::parse_declarations::parse_declarations(&source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let lines: std::vec::Vec<&str> = source.lines().collect();
    std::assert_eq!(
      super::tag_lookup(&dom, &lines),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Keys {
        reason: std::string::String::from(
          "`P.find` tries the tag maps ATagNameMap, BTagNameMap but `Q.look` tries BTagNameMap, ATagNameMap"
        ),
      })
    );
  }
}
