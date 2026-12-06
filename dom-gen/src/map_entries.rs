//! `map_entries`: every name an event or tag map declares or inherits, with its type and line, flattened.
//!
//! The plan's "1,471 flattened (map, key) impls": a map's own keys and those of every map it extends, breadth first,
//! where the nearest declaration of a name wins, as `find_member` finds it (and as `event_type` reads one).
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Each name of the map `map` (a string-literal key of it or of an ancestor), in name order, mapped to the type and
/// the 1-based line of its nearest declaration.
pub fn map_entries(
  dom: &crate::declarations::Declarations,
  map: &str,
) -> std::collections::BTreeMap<std::string::String, (crate::lib_type::LibType, u32)> {
  let mut walk = std::vec![std::string::String::from(map)];
  walk.extend(crate::ancestors::ancestors(dom, map));
  let names: std::collections::BTreeSet<std::string::String> = walk
    .iter()
    .filter_map(|owner| dom.interfaces.get(owner))
    .flat_map(|interface| interface.members.iter())
    .filter_map(|member| match &member.key {
      crate::member_key::MemberKey::Text(name) => std::option::Option::Some(name.clone()),
      _ => std::option::Option::None,
    })
    .collect();
  names
    .into_iter()
    .filter_map(|name| {
      let (_, members) = crate::find_member::find_member(dom, map, &name)?;
      let found = members.iter().find_map(|member| match &member.kind {
        crate::member_kind::MemberKind::ReadonlyProperty { ty, .. }
        | crate::member_kind::MemberKind::WritableProperty { ty, .. } => {
          std::option::Option::Some((ty.clone(), member.line))
        }
        _ => std::option::Option::None,
      })?;
      std::option::Option::Some((name, found))
    })
    .collect()
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_maps_names_are_its_own_and_its_ancestors_and_the_nearest_wins() {
    // Test: `BMap` (line 3) extends `AMap` (line 2): its entries are `x` from `BMap` (`X2`, line 3), `y` from `AMap`
    // (`Y`, line 2) and `z` from `BMap`, in name order; a name that is not a string literal is not an entry, and a
    // map the file lacks has none.
    // Justification: a key a map inherits is still a key of it (a div's `click` is declared on
    // `GlobalEventHandlersEventMap`), and a redeclared name delivers the nearer type.
    let source = "interface X1 {}\ninterface AMap { \"x\": X1; \"y\": Y; }\ninterface BMap extends AMap { \"x\": X2; \"z\": Z; plain: P; }\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let reference = |name: &str| crate::lib_type::LibType::Reference {
      name: std::string::String::from(name),
      arguments: std::vec::Vec::new(),
    };
    let entries: std::vec::Vec<(std::string::String, (crate::lib_type::LibType, u32))> =
      super::map_entries(&dom, "BMap").into_iter().collect();
    std::assert_eq!(
      entries,
      std::vec![
        (std::string::String::from("x"), (reference("X2"), 3)),
        (std::string::String::from("y"), (reference("Y"), 2)),
        (std::string::String::from("z"), (reference("Z"), 3)),
      ]
    );
    std::assert!(super::map_entries(&dom, "Missing").is_empty());
  }
}
