//! `read_area_table`: `dom-gen/areas.toml` read, with its area names checked.
//!
//! An area name becomes a cargo feature (`dom-ui-events`) and a module (`ui_events`), so it must be lowercase ASCII
//! words joined by single `-`, it may not be `all` (`dom-all` turns every area on), and no two areas may share one.
//! A table with no area has no core.
//!
//! Revision History
//! - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The table `text`, or `Areas` naming what is wrong with it.
pub fn read_area_table(
  text: &str,
) -> std::result::Result<crate::area_table::AreaTable, crate::dom_gen_error::DomGenError> {
  let refused = |reason: std::string::String| crate::dom_gen_error::DomGenError::Areas { reason };
  let table: crate::area_table::AreaTable =
    toml::from_str(text).map_err(|error| refused(error.to_string()))?;
  if table.area.is_empty() {
    return std::result::Result::Err(refused(std::string::String::from(
      "the table has no area, so no core",
    )));
  }
  let mut seen = std::collections::BTreeSet::new();
  for area in &table.area {
    let well_formed = area
      .name
      .split('-')
      .all(|word| !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_lowercase()));
    if !well_formed {
      return std::result::Result::Err(refused(std::format!(
        "`{}` is not lowercase words joined by `-`",
        area.name
      )));
    }
    if area.name == "all" {
      return std::result::Result::Err(refused(std::string::String::from(
        "an area may not be named `all`: `dom-all` is the feature that turns every area on",
      )));
    }
    if !seen.insert(area.name.as_str()) {
      return std::result::Result::Err(refused(std::format!(
        "the area `{}` is listed twice",
        area.name
      )));
    }
  }
  std::result::Result::Ok(table)
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_table_is_read_and_each_malformed_one_is_refused() {
    // Test: a two-area table is read with its rules, and a missing `prefixes`, `roots` or `names` is empty; an
    // unknown key, no area, an empty, upper-case, digit-bearing, doubly- or leading-hyphenated name, the name `all`,
    // and a repeated name are each `Areas`.
    // Justification: the name is spelt into a feature and a module path, so a bad one fails the build far from the
    // table; a key the reader ignored (a misspelt `prefixes`) would place nothing while looking as if it did.
    let table = "[[area]]\nname = \"core\"\nnames = [\"Node\"]\n\n[[area]]\nname = \"ui-events\"\nprefixes = [\"Wheel\"]\nroots = [\"UIEvent\"]\n";
    std::assert_eq!(
      super::read_area_table(table),
      std::result::Result::Ok(crate::area_table::AreaTable {
        area: std::vec![
          crate::area_rule::AreaRule {
            name: std::string::String::from("core"),
            prefixes: std::vec::Vec::new(),
            roots: std::vec::Vec::new(),
            names: std::vec![std::string::String::from("Node")],
          },
          crate::area_rule::AreaRule {
            name: std::string::String::from("ui-events"),
            prefixes: std::vec![std::string::String::from("Wheel")],
            roots: std::vec![std::string::String::from("UIEvent")],
            names: std::vec::Vec::new(),
          },
        ],
      })
    );
    for refused in [
      std::format!("{table}other = 1\n"),
      table.replace("prefixes", "prefix"),
      std::string::String::from("area = []\n"),
      table.replace("\"core\"", "\"\""),
      table.replace("\"core\"", "\"Core\""),
      table.replace("\"core\"", "\"core2\""),
      table.replace("\"ui-events\"", "\"ui--events\""),
      table.replace("\"ui-events\"", "\"-ui\""),
      table.replace("\"ui-events\"", "\"all\""),
      table.replace("\"ui-events\"", "\"core\""),
    ] {
      std::assert!(
        std::matches!(
          super::read_area_table(&refused),
          std::result::Result::Err(crate::dom_gen_error::DomGenError::Areas { .. })
        ),
        "{refused}"
      );
    }
  }
}
