//! `area_closure`: an area and every area its feature turns on, directly or through another.
//!
//! The features a generated item may assume without a gate of its own: a key impl is gated only on the areas its
//! type needs beyond its map's closure. `member_files` computes the same set in place for the members.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `area` and every area it depends on through `dependencies` (each area's direct dependencies).
pub fn area_closure(
  dependencies: &std::collections::BTreeMap<
    std::string::String,
    std::collections::BTreeSet<std::string::String>,
  >,
  area: &str,
) -> std::collections::BTreeSet<std::string::String> {
  let mut found = std::collections::BTreeSet::from([std::string::String::from(area)]);
  let mut queue = std::vec![std::string::String::from(area)];
  while let std::option::Option::Some(next) = queue.pop() {
    for need in dependencies.get(&next).into_iter().flatten() {
      if found.insert(need.clone()) {
        queue.push(need.clone());
      }
    }
  }
  found
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_areas_closure_is_itself_and_everything_it_turns_on() {
    // Test: with `svg` on `html` alone, and `html` on `core`, `svg`'s closure is all three (`core` through `html`),
    // `core`'s is itself, and an area the map lacks is itself.
    // Justification: an impl gated on an area its map's feature already turns on is noise in every file, and one not
    // gated on an area it needs does not compile with its map's feature alone.
    let s = std::string::String::from;
    let dependencies = [
      (s("core"), std::collections::BTreeSet::new()),
      (s("html"), [s("core")].into_iter().collect()),
      (s("svg"), [s("html")].into_iter().collect()),
    ]
    .into_iter()
    .collect();
    std::assert_eq!(
      super::area_closure(&dependencies, "svg"),
      [s("core"), s("html"), s("svg")].into_iter().collect()
    );
    std::assert_eq!(
      super::area_closure(&dependencies, "core"),
      [s("core")].into_iter().collect()
    );
    std::assert_eq!(
      super::area_closure(&dependencies, "other"),
      [s("other")].into_iter().collect()
    );
  }
}
