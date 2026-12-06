//! `area_dependencies`: the areas each area's feature turns on, from `extends` alone.
//!
//! Every area but the core depends on the core. An area also depends on the area of each marker that one of its
//! markers extends, so a marker can always implement `Extends` for its ancestors. A cycle among the areas would
//! make two features each the other's prerequisite, so it is refused, naming the areas still waiting.
//!
//! Revision History
//! - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Each area of `table` mapped to the areas it depends on, given the placement `placed` of the markers of `dom`.
pub fn area_dependencies(
  dom: &crate::declarations::Declarations,
  table: &crate::area_table::AreaTable,
  placed: &std::collections::BTreeMap<std::string::String, std::string::String>,
) -> std::result::Result<
  std::collections::BTreeMap<std::string::String, std::collections::BTreeSet<std::string::String>>,
  crate::dom_gen_error::DomGenError,
> {
  let mut dependencies: std::collections::BTreeMap<
    std::string::String,
    std::collections::BTreeSet<std::string::String>,
  > = table
    .area
    .iter()
    .enumerate()
    .map(|(index, area)| {
      let core = table.area[..index].first().map(|core| core.name.clone());
      (area.name.clone(), core.into_iter().collect())
    })
    .collect();
  for (name, area) in placed {
    for ancestor in crate::ancestors::ancestors(dom, name) {
      if let std::option::Option::Some(other) = placed.get(&ancestor)
        && other != area
        && let std::option::Option::Some(set) = dependencies.get_mut(area)
      {
        set.insert(other.clone());
      }
    }
  }
  let mut done = std::collections::BTreeSet::new();
  loop {
    let ready: std::vec::Vec<&std::string::String> = dependencies
      .iter()
      .filter(|(area, needs)| !done.contains(*area) && needs.iter().all(|need| done.contains(need)))
      .map(|(area, _)| area)
      .collect();
    if ready.is_empty() {
      break;
    }
    done.extend(ready.into_iter().cloned());
  }
  if done.len() < dependencies.len() {
    let waiting: std::vec::Vec<&str> = dependencies
      .keys()
      .filter(|area| !done.contains(*area))
      .map(std::string::String::as_str)
      .collect();
    return std::result::Result::Err(crate::dom_gen_error::DomGenError::Areas {
      reason: std::format!(
        "the areas {} depend on each other through `extends`",
        waiting.join(", ")
      ),
    });
  }
  std::result::Result::Ok(dependencies)
}

#[cfg(test)]
mod tests {
  fn dom() -> crate::declarations::Declarations {
    match crate::parse_declarations::parse_declarations(
      "declare var d: D;\ninterface Base { a: string; }\ninterface Mid extends Base { a: string; }\ninterface Top extends Mid, Other { a: string; }\ninterface Other { a: string; }\ninterface Leaf extends Other { a: string; }\n",
    ) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  fn table() -> crate::area_table::AreaTable {
    match crate::read_area_table::read_area_table(
      "[[area]]\nname = \"core\"\n\n[[area]]\nname = \"a\"\n\n[[area]]\nname = \"b\"\n\n[[area]]\nname = \"c\"\n",
    ) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  fn placed<const N: usize>(
    pairs: [(&str, &str); N],
  ) -> std::collections::BTreeMap<std::string::String, std::string::String> {
    pairs
      .into_iter()
      .map(|(name, area)| {
        (
          std::string::String::from(name),
          std::string::String::from(area),
        )
      })
      .collect()
  }

  fn set<const N: usize>(areas: [&str; N]) -> std::collections::BTreeSet<std::string::String> {
    areas.into_iter().map(std::string::String::from).collect()
  }

  #[test]
  fn an_area_depends_on_the_core_and_on_the_area_of_every_ancestor() {
    // Test: with `Base` in core, `Mid` in `a`, `Top` in `b`, and `Other` and `Leaf` (which extends it) in `c`, core
    // depends on nothing, `a` on core, `b` on core, `a` (through `Mid` and, transitively, nothing more) and `c`, and
    // `c` on core alone: an ancestor in the marker's own area is no dependency.
    // Justification: a feature that does not turn on the area of an ancestor leaves an `Extends` impl naming a type
    // that is not compiled; an area listed as its own dependency would read as a cycle.
    std::assert_eq!(
      super::area_dependencies(
        &dom(),
        &table(),
        &placed([
          ("Base", "core"),
          ("Mid", "a"),
          ("Top", "b"),
          ("Other", "c"),
          ("Leaf", "c")
        ])
      ),
      std::result::Result::Ok(
        [
          ("a", set(["core"])),
          ("b", set(["a", "c", "core"])),
          ("c", set(["core"])),
          ("core", set([])),
        ]
        .into_iter()
        .map(|(area, needs)| (std::string::String::from(area), needs))
        .collect()
      )
    );
  }

  #[test]
  fn areas_that_depend_on_each_other_are_refused() {
    // Test: `Base` in `a` under `Mid` in core makes core depend on `a` while `a` depends on core, so every area is
    // waiting and the refusal names them all.
    // Justification: cargo would accept the two features, but neither could be turned on alone, and the core
    // would no longer be the area every other one builds on.
    std::assert_eq!(
      super::area_dependencies(
        &dom(),
        &table(),
        &placed([("Base", "a"), ("Mid", "core"), ("Top", "b"), ("Other", "c")])
      ),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Areas {
        reason: std::string::String::from(
          "the areas a, b, c, core depend on each other through `extends`"
        ),
      })
    );
  }
}
