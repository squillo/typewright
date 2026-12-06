//! `keyed_member`: a member lib.dom.d.ts overloads per tag map, offered as one call that takes a tag key.
//!
//! Plan §2's overloads row: "literal-keyed overloads become key markers". The overloads counted are the undeprecated
//! ones keyed by a generated tag map (one of the `lookup` order) through their first parameter, every later parameter
//! optional (and dropped until optional arguments have their mechanism); each must return the map's element for the
//! key, `M[K]`, or `M[K] | null`, all alike. One such overload (`createElement`) takes a key of its map
//! (`TagIn<M>`); one per map of the lookup, in its order (`querySelector`, `closest`), takes any tag and returns what
//! TypeScript's first matching overload does (`TagKey`). Any other shape is none: `createElementNS` (keyed by its
//! second parameter), `matches` (`this is`), `querySelectorAll` and `getElementsByTagName` (generic returns) wait.
//! The untyped string overload beside them is not offered.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) TagKey, on the owner's rulings "`TagIn<M>` + first-wins TagKey", "Checked ledger" and "Required-parameter shapes"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The keyed member `name`, from its `declared` overloads, given the file's `lines`, the `places` (the tag maps
/// among them) and the tag maps' `lookup` order.
pub fn keyed_member(
  lines: &[&str],
  places: &std::collections::BTreeMap<
    std::string::String,
    (
      std::string::String,
      std::option::Option<std::string::String>,
    ),
  >,
  lookup: &[std::string::String],
  name: &str,
  declared: &[&crate::member::Member],
) -> std::option::Option<crate::generated_member::GeneratedMember> {
  let mut maps: std::vec::Vec<std::string::String> = std::vec::Vec::new();
  let mut shape: std::option::Option<(std::string::String, bool, u32)> = std::option::Option::None;
  for member in declared {
    let crate::member_kind::MemberKind::Method {
      signature,
      optional: false,
    } = &member.kind
    else {
      continue;
    };
    if crate::is_deprecated::is_deprecated(lines, member.line) {
      continue;
    }
    let std::option::Option::Some(first) = signature.type_parameters.first() else {
      continue;
    };
    let std::option::Option::Some(crate::lib_type::LibType::Keyof(keyed)) =
      first.constraint.as_ref()
    else {
      continue;
    };
    let crate::lib_type::LibType::Reference {
      name: map,
      arguments,
    } = keyed.as_ref()
    else {
      continue;
    };
    if !arguments.is_empty() || !lookup.contains(map) {
      continue;
    }
    let key = crate::lib_type::LibType::Reference {
      name: first.name.clone(),
      arguments: std::vec::Vec::new(),
    };
    let [parameter, rest @ ..] = signature.parameters.as_slice() else {
      return std::option::Option::None;
    };
    if parameter.ty != key
      || parameter.optional
      || parameter.rest
      || signature.this.is_some()
      || rest.iter().any(|later| !later.optional)
    {
      return std::option::Option::None;
    }
    let indexed = crate::lib_type::LibType::Indexed {
      object: std::boxed::Box::new(crate::lib_type::LibType::Reference {
        name: map.clone(),
        arguments: std::vec::Vec::new(),
      }),
      index: std::boxed::Box::new(key),
    };
    let nullable = if signature.returns == indexed {
      false
    } else if crate::normalize_type::normalize_type(&signature.returns)
      == crate::normalize_type::normalize_type(&crate::lib_type::LibType::Union(std::vec![
        indexed,
        crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Null),
      ]))
    {
      true
    } else {
      return std::option::Option::None;
    };
    if let std::option::Option::Some((_, was, _)) = &shape {
      if *was != nullable {
        return std::option::Option::None;
      }
    } else {
      shape = std::option::Option::Some((
        crate::fold_member_name::fold_member_name(&parameter.name),
        nullable,
        member.line,
      ));
    }
    maps.push(map.clone());
  }
  let (parameter, nullable, line) = shape?;
  let place = match maps.as_slice() {
    [one] => std::option::Option::Some(places.get(one)?.clone()),
    _ if maps.as_slice() == lookup => std::option::Option::None,
    _ => return std::option::Option::None,
  };
  std::option::Option::Some(crate::generated_member::GeneratedMember::Keyed {
    rust: crate::fold_member_name::fold_member_name(name),
    dom: std::string::String::from(name),
    parameter,
    areas: place
      .as_ref()
      .and_then(|(_, area)| area.clone())
      .into_iter()
      .collect(),
    map: place.map(|(path, _)| path),
    nullable,
    line,
  })
}

#[cfg(test)]
mod tests {
  const SOURCE: &str = "interface ATagNameMap { \"a\": A; }\ninterface BTagNameMap { \"a\": B; }\ninterface OldTagNameMap { \"x\": X; }\ninterface P {\n    find<K extends keyof ATagNameMap>(selectors: K): ATagNameMap[K] | null;\n    find<K extends keyof BTagNameMap>(selectors: K): BTagNameMap[K] | null;\n    /** @deprecated */\n    find<K extends keyof OldTagNameMap>(selectors: K): OldTagNameMap[K] | null;\n    find(selectors: string): Element | null;\n    makeIt<K extends keyof ATagNameMap>(tagName: K, options?: O): ATagNameMap[K];\n    makeIt(tagName: string, options?: O): Element;\n    ns<K extends keyof BTagNameMap>(namespace: \"b\", name: K): BTagNameMap[K];\n    is<K extends keyof ATagNameMap>(selectors: K): this is ATagNameMap[K];\n    all<K extends keyof ATagNameMap>(selectors: K): NodeListOf<ATagNameMap[K]>;\n    mixed<K extends keyof ATagNameMap>(s: K): ATagNameMap[K];\n    mixed<K extends keyof BTagNameMap>(s: K): BTagNameMap[K] | null;\n    half<K extends keyof BTagNameMap>(s: K): BTagNameMap[K];\n    half<K extends keyof ATagNameMap>(s: K): ATagNameMap[K];\n    /** @deprecated */\n    old<K extends keyof ATagNameMap>(s: K): ATagNameMap[K];\n    listen<K extends keyof AEventMap>(type: K): AEventMap[K];\n    pair<K extends keyof ATagNameMap>(s: K, more: string): ATagNameMap[K];\n}\ninterface AEventMap { \"e\": E; }\n";

  fn keyed(name: &str) -> std::option::Option<crate::generated_member::GeneratedMember> {
    let dom = match crate::parse_declarations::parse_declarations(SOURCE) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let lines: std::vec::Vec<&str> = SOURCE.lines().collect();
    let s = std::string::String::from;
    let places = [
      (
        s("ATagNameMap"),
        (s("m::ATagNameMap"), std::option::Option::Some(s("core"))),
      ),
      (
        s("BTagNameMap"),
        (s("m::BTagNameMap"), std::option::Option::Some(s("core"))),
      ),
      (
        s("AEventMap"),
        (s("m::AEventMap"), std::option::Option::Some(s("core"))),
      ),
    ]
    .into_iter()
    .collect();
    let declared: std::vec::Vec<&crate::member::Member> = dom.interfaces["P"]
      .members
      .iter()
      .filter(|member| member.key == crate::member_key::MemberKey::Name(s(name)))
      .collect();
    super::keyed_member(
      &lines,
      &places,
      &[s("ATagNameMap"), s("BTagNameMap")],
      name,
      &declared,
    )
  }

  #[test]
  fn one_keyed_overload_takes_its_maps_key_and_one_per_map_of_the_lookup_takes_any_tag() {
    // Test: `makeIt` (one keyed overload, its optional `options` dropped) is keyed by `m::ATagNameMap`, not
    // nullable, with that map's area, from line 10; `find` (one overload per map of the lookup, nullable, its
    // deprecated and string overloads aside) is keyed by no map, from line 5.
    // Justification: `createElement` makes its map's element and never null, and `querySelector` finds what the first
    // map that has the tag gives, or null; a member keyed the wrong way would type the element wrongly.
    let s = std::string::String::from;
    std::assert_eq!(
      keyed("makeIt"),
      std::option::Option::Some(crate::generated_member::GeneratedMember::Keyed {
        rust: s("make_it"),
        dom: s("makeIt"),
        parameter: s("tag_name"),
        map: std::option::Option::Some(s("m::ATagNameMap")),
        nullable: false,
        areas: [s("core")].into_iter().collect(),
        line: 10,
      })
    );
    std::assert_eq!(
      keyed("find"),
      std::option::Option::Some(crate::generated_member::GeneratedMember::Keyed {
        rust: s("find"),
        dom: s("find"),
        parameter: s("selectors"),
        map: std::option::Option::None,
        nullable: true,
        areas: std::collections::BTreeSet::new(),
        line: 5,
      })
    );
  }

  #[test]
  fn a_shape_that_waits_or_disagrees_is_no_keyed_member() {
    // Test: `ns` (keyed by its second parameter), `is` (`this is`), `all` (a generic return), `mixed` (one overload
    // nullable, one not), `half` (two maps, not in the lookup's order), `old` (deprecated), `listen` (keyed by an event
    // map, placed but no tag map) and `pair` (a required second parameter) are each none.
    // Justification: each would offer a call whose key or element differs from TypeScript's, one that is deprecated,
    // or one that drops an argument TypeScript requires; they wait for their mechanisms, or are not lookups at all.
    for name in ["ns", "is", "all", "mixed", "half", "old", "listen", "pair"] {
      std::assert_eq!(keyed(name), std::option::Option::None, "{name}");
    }
  }
}
