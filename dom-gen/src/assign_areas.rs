//! `assign_areas`: the area of every marker name, by the rules of `dom-gen/areas.toml` (TW-7 plan §1).
//!
//! The rules run in order, and the first that places a name decides:
//! 1. `names`: the name is listed under the area;
//! 2. `prefixes`: the first area, in table order, with a prefix the name starts with;
//! 3. `roots`: the first area with a root among the name's proper ancestors;
//! 4. a supertype or mixin goes with its subtypes when they all agree, and to the first area (the core) otherwise;
//!    a hand marker counts as the core's. This repeats until it places nothing more, so a mixin of a mixin waits
//!    for the mixin;
//! 5. a name still unplaced is refused.
//!
//! The table cannot go stale: a listed name that is not a marker name, a name listed twice, and a prefix or root
//! that places nothing are refused.
//!
//! Revision History
//! - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Each of `markers` mapped to its area's name; `hand` holds the lib names of the hand markers.
pub fn assign_areas(
  dom: &crate::declarations::Declarations,
  table: &crate::area_table::AreaTable,
  markers: &[std::string::String],
  hand: &std::collections::BTreeSet<std::string::String>,
) -> std::result::Result<
  std::collections::BTreeMap<std::string::String, std::string::String>,
  crate::dom_gen_error::DomGenError,
> {
  let refused = |reason: std::string::String| crate::dom_gen_error::DomGenError::Areas { reason };
  let core = table
    .area
    .first()
    .map(|area| area.name.clone())
    .ok_or_else(|| {
      refused(std::string::String::from(
        "the table has no area, so no core",
      ))
    })?;
  let mut placed: std::collections::BTreeMap<std::string::String, std::string::String> =
    std::collections::BTreeMap::new();
  for area in &table.area {
    for name in &area.names {
      if !markers.contains(name) {
        return std::result::Result::Err(refused(std::format!(
          "`{name}`, listed under `{}`, is not a generated marker name",
          area.name
        )));
      }
      if placed.insert(name.clone(), area.name.clone()).is_some() {
        return std::result::Result::Err(refused(std::format!("`{name}` is listed twice")));
      }
    }
  }
  let ancestors: std::collections::BTreeMap<&str, std::vec::Vec<std::string::String>> = markers
    .iter()
    .chain(hand)
    .map(|name| (name.as_str(), crate::ancestors::ancestors(dom, name)))
    .collect();
  place_by_words(
    table,
    markers,
    &mut placed,
    "prefix",
    |area| &area.prefixes,
    |name, prefix| name.starts_with(prefix),
  )?;
  place_by_words(
    table,
    markers,
    &mut placed,
    "root",
    |area| &area.roots,
    |name, root| ancestors[name].iter().any(|ancestor| ancestor == root),
  )?;
  loop {
    let found: std::vec::Vec<(std::string::String, std::string::String)> = markers
      .iter()
      .filter(|name| !placed.contains_key(*name))
      .filter_map(|name| {
        let areas: std::option::Option<std::collections::BTreeSet<&std::string::String>> = markers
          .iter()
          .chain(hand)
          .filter(|other| ancestors[other.as_str()].contains(name))
          .map(|other| {
            if hand.contains(other) {
              std::option::Option::Some(&core)
            } else {
              placed.get(other)
            }
          })
          .collect();
        match areas {
          std::option::Option::Some(areas) if areas.len() == 1 => {
            areas.first().map(|area| (name.clone(), (*area).clone()))
          }
          std::option::Option::Some(areas) if !areas.is_empty() => {
            std::option::Option::Some((name.clone(), core.clone()))
          }
          _ => std::option::Option::None,
        }
      })
      .collect();
    if found.is_empty() {
      break;
    }
    placed.extend(found);
  }
  let unplaced: std::vec::Vec<&str> = markers
    .iter()
    .filter(|name| !placed.contains_key(*name))
    .map(std::string::String::as_str)
    .collect();
  if !unplaced.is_empty() {
    return std::result::Result::Err(refused(std::format!(
      "no rule places {}: list each under an area",
      unplaced.join(", ")
    )));
  }
  std::result::Result::Ok(placed)
}

/// Places each unplaced marker in the first area, in table order, with one of `words(area)` that `matches` it;
/// a word that places nothing is refused as stale, naming `rule`.
fn place_by_words(
  table: &crate::area_table::AreaTable,
  markers: &[std::string::String],
  placed: &mut std::collections::BTreeMap<std::string::String, std::string::String>,
  rule: &str,
  words: fn(&crate::area_rule::AreaRule) -> &std::vec::Vec<std::string::String>,
  matches: impl Fn(&str, &str) -> bool,
) -> std::result::Result<(), crate::dom_gen_error::DomGenError> {
  let mut used = std::collections::BTreeSet::new();
  for name in markers {
    if placed.contains_key(name) {
      continue;
    }
    let found = table.area.iter().enumerate().find_map(|(index, area)| {
      words(area)
        .iter()
        .find(|word| matches(name, word))
        .map(|word| (index, area, word))
    });
    if let std::option::Option::Some((index, area, word)) = found {
      used.insert((index, word.as_str()));
      placed.insert(name.clone(), area.name.clone());
    }
  }
  for (index, area) in table.area.iter().enumerate() {
    if let std::option::Option::Some(word) = words(area)
      .iter()
      .find(|word| !used.contains(&(index, word.as_str())))
    {
      return std::result::Result::Err(crate::dom_gen_error::DomGenError::Areas {
        reason: std::format!("the {rule} `{word}` of `{}` places no marker", area.name),
      });
    }
  }
  std::result::Result::Ok(())
}

#[cfg(test)]
mod tests {
  /// The fixture's declarations: `X*` and `Y*` by prefix, `R` below the root `Root`, a chain of mixins, and two
  /// mixins whose subtypes disagree.
  const SOURCE: &str = "declare var d: D;\ninterface XOne extends BChild, SharedY { a: string; }\ninterface YOne extends SharedY, Mixed { a: string; }\ninterface Root { a: string; }\ninterface Rx extends Root { a: string; }\ninterface BChild extends AParent { a: string; }\ninterface AParent { a: string; }\ninterface SharedY { a: string; }\ninterface Mixed { a: string; }\ninterface Hand extends Mixed { a: string; }\ninterface Seeded { a: string; }\ninterface XListed { a: string; }\n";

  fn dom() -> crate::declarations::Declarations {
    match crate::parse_declarations::parse_declarations(SOURCE) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  fn table(text: &str) -> crate::area_table::AreaTable {
    match crate::read_area_table::read_area_table(text) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  fn markers() -> std::vec::Vec<std::string::String> {
    [
      "AParent", "BChild", "Mixed", "Root", "Rx", "Seeded", "SharedY", "XListed", "XOne", "YOne",
    ]
    .map(std::string::String::from)
    .to_vec()
  }

  fn hand() -> std::collections::BTreeSet<std::string::String> {
    std::iter::once(std::string::String::from("Hand")).collect()
  }

  const TABLE: &str = "[[area]]\nname = \"core\"\nnames = [\"Seeded\", \"Root\"]\n\n[[area]]\nname = \"x\"\nprefixes = [\"X\"]\n\n[[area]]\nname = \"y\"\nprefixes = [\"Y\"]\nroots = [\"Root\"]\nnames = [\"XListed\"]\n";

  #[test]
  fn each_rule_places_in_order_and_a_mixin_follows_its_subtypes() {
    // Test: `Seeded` and `Root` are listed in core, and `XListed` in `y` although `x`'s prefix matches it; `XOne`
    // and `YOne` go by prefix; `Rx` goes to `y` by the root `Root`; `BChild`, extended only by `XOne`, goes to `x`,
    // and `AParent`, above it, follows on the next pass; `SharedY` (under `XOne` and `YOne`) and `Mixed` (under
    // `YOne` and the hand marker `Hand`) go to core.
    // Justification: these are the plan's rules 1 to 4 in order; a rule out of order would put a listed name back
    // under its prefix, and a mixin that does not fall to core when its subtypes disagree would make one area's
    // feature depend on another's for a type both only extend.
    std::assert_eq!(
      super::assign_areas(&dom(), &table(TABLE), &markers(), &hand()),
      std::result::Result::Ok(
        [
          ("AParent", "x"),
          ("BChild", "x"),
          ("Mixed", "core"),
          ("Root", "core"),
          ("Rx", "y"),
          ("Seeded", "core"),
          ("SharedY", "core"),
          ("XListed", "y"),
          ("XOne", "x"),
          ("YOne", "y"),
        ]
        .into_iter()
        .map(|(name, area)| (
          std::string::String::from(name),
          std::string::String::from(area)
        ))
        .collect()
      )
    );
  }

  #[test]
  fn a_stale_or_repeated_entry_and_an_unplaced_name_are_refused() {
    // Test: a listed name that is not a marker, a name listed twice, a prefix and a root that place nothing, a
    // prefix shadowed by an earlier area's, a name no rule places, and a table with no area are each `Areas`,
    // naming the entry.
    // Justification: a stale entry is a rule that no longer does what it reads as doing; an unplaced marker would
    // have no module to be generated into.
    let refusals = [
      (
        TABLE.replace("\"Seeded\", \"Root\"", "\"Seeded\", \"Root\", \"Gone\""),
        "`Gone`, listed under `core`, is not a generated marker name",
      ),
      (
        TABLE.replace("names = [\"XListed\"]", "names = [\"XListed\", \"Seeded\"]"),
        "`Seeded` is listed twice",
      ),
      (
        TABLE.replace("prefixes = [\"X\"]", "prefixes = [\"X\", \"Q\"]"),
        "the prefix `Q` of `x` places no marker",
      ),
      (
        TABLE.replace("roots = [\"Root\"]", "roots = [\"Root\", \"Mixed\"]"),
        "the root `Mixed` of `y` places no marker",
      ),
      (
        TABLE.replace("prefixes = [\"Y\"]", "prefixes = [\"Y\", \"XO\"]"),
        "the prefix `XO` of `y` places no marker",
      ),
      (
        TABLE.replace("roots = [\"Root\"]\n", ""),
        "no rule places Rx: list each under an area",
      ),
    ];
    for (text, reason) in refusals {
      std::assert_eq!(
        super::assign_areas(&dom(), &table(&text), &markers(), &hand()),
        std::result::Result::Err(crate::dom_gen_error::DomGenError::Areas {
          reason: std::string::String::from(reason)
        }),
        "{text}"
      );
    }
    std::assert_eq!(
      super::assign_areas(
        &dom(),
        &crate::area_table::AreaTable {
          area: std::vec::Vec::new()
        },
        &markers(),
        &hand()
      ),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Areas {
        reason: std::string::String::from("the table has no area, so no core")
      })
    );
  }
}
