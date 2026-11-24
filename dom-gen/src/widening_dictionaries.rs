//! `widening_dictionaries`: the buildable dictionaries that hold a literal type, whose markers say `Ty::widens`.
//!
//! An object literal of a dictionary with a member of a literal type, held in an unannotated `const`, is inferred
//! with that member widened to `string`, so `Block::constant` annotates it (Scott's ruling "Annotate the const"). A
//! dictionary holds a literal type when its member code names a literal type's path, or the path of a dictionary
//! that holds one. The set grows from the dictionaries that name a literal type until no more join.
//!
//! Revision History
//! - 2026-11-23T17:45:01Z @AI(PRD-875-EXT TW-7 (c) literal enums, on Scott's rulings "Enum is the marker" and "Annotate the const"): NEW.

/// The dictionaries of `dictionaries` whose member code in `items` names one of the literal type paths `literals`,
/// or the path in `paths` of another such dictionary.
pub fn widening_dictionaries(
  dictionaries: &std::collections::BTreeSet<std::string::String>,
  items: &std::collections::BTreeMap<std::string::String, std::string::String>,
  literals: &[std::string::String],
  paths: &std::collections::BTreeMap<std::string::String, std::string::String>,
) -> std::collections::BTreeSet<std::string::String> {
  let mut widening = std::collections::BTreeSet::new();
  loop {
    let named: std::vec::Vec<&std::string::String> = literals
      .iter()
      .chain(widening.iter().filter_map(|name| paths.get(name)))
      .collect();
    let more: std::vec::Vec<std::string::String> = dictionaries
      .iter()
      .filter(|name| !widening.contains(*name))
      .filter(|name| {
        items
          .get(*name)
          .is_some_and(|code| named.iter().any(|path| code.contains(path.as_str())))
      })
      .cloned()
      .collect();
    if more.is_empty() {
      return widening;
    }
    widening.extend(more);
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_dictionary_widens_when_it_names_a_literal_type_or_a_widening_dictionary() {
    // Test: `Init` names the literal path, `Outer` names only `Init`'s path, `Deep` only `Outer`'s, and `Plain`
    // neither, so `Init`, `Outer` and `Deep` widen and `Plain` does not; `Stray` names the literal but is not a
    // buildable dictionary, so it is not in the set.
    // Justification: an object literal holding a literal type widens, so the `const` that holds it must be annotated;
    // one dictionary nested in another carries the widening with it, at any depth, and a dictionary with no literal
    // type must not be annotated (Scott's ruling "Annotate the const": no other `const` changes).
    let s = std::string::String::from;
    let dictionaries =
      std::collections::BTreeSet::from([s("Init"), s("Outer"), s("Deep"), s("Plain")]);
    let items = std::collections::BTreeMap::from([
      (
        s("Init"),
        s("V: Assignable<crate::rust::dom::core::mode::Mode>"),
      ),
      (
        s("Outer"),
        s("V: Assignable<crate::rust::dom::core::init::Init>"),
      ),
      (
        s("Deep"),
        s("V: Assignable<crate::rust::dom::core::outer::Outer>"),
      ),
      (
        s("Plain"),
        s("V: Assignable<crate::rust::ts_string::TsString>"),
      ),
      (
        s("Stray"),
        s("V: Assignable<crate::rust::dom::core::mode::Mode>"),
      ),
    ]);
    let paths = std::collections::BTreeMap::from([
      (s("Init"), s("crate::rust::dom::core::init::Init")),
      (s("Outer"), s("crate::rust::dom::core::outer::Outer")),
      (s("Deep"), s("crate::rust::dom::core::deep::Deep")),
      (s("Plain"), s("crate::rust::dom::core::plain::Plain")),
    ]);
    std::assert_eq!(
      super::widening_dictionaries(
        &dictionaries,
        &items,
        &[s("crate::rust::dom::core::mode::Mode")],
        &paths
      ),
      std::collections::BTreeSet::from([s("Deep"), s("Init"), s("Outer")])
    );
  }
}
