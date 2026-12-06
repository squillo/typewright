//! `render_cfg`: the `#[cfg(..)]` line that compiles an item only with every area it names.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The attribute line gating an item on the features of `areas`, or nothing when it needs none.
pub fn render_cfg(areas: &std::collections::BTreeSet<std::string::String>) -> std::string::String {
  let features: std::vec::Vec<std::string::String> = areas
    .iter()
    .map(|area| std::format!("feature = \"dom-{area}\""))
    .collect();
  match features.as_slice() {
    [] => std::string::String::new(),
    [one] => std::format!("#[cfg({one})]\n"),
    _ => std::format!("#[cfg(all({}))]\n", features.join(", ")),
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn no_one_or_many_areas_give_nothing_a_feature_or_all_of_them() {
    // Test: no area renders nothing, one renders its feature, two render `all` of theirs in order.
    // Justification: a member naming a type from an area its owner's feature does not turn on must compile only
    // when that area is on too, or the build without it fails.
    let set = |areas: &[&str]| {
      areas
        .iter()
        .map(|area| std::string::String::from(*area))
        .collect()
    };
    std::assert_eq!(super::render_cfg(&set(&[])), "");
    std::assert_eq!(
      super::render_cfg(&set(&["media"])),
      "#[cfg(feature = \"dom-media\")]\n"
    );
    std::assert_eq!(
      super::render_cfg(&set(&["webaudio", "media"])),
      "#[cfg(all(feature = \"dom-media\", feature = \"dom-webaudio\"))]\n"
    );
  }
}
