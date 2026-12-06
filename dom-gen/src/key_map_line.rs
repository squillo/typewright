//! `key_map_line`: the revision line of a generated area module that declares the module of an event or tag map.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The EventIn/listen revision line when `text` (an area's listing of its own modules' paths) names one of the map
/// paths `maps`, and nothing otherwise.
pub fn key_map_line(text: &str, maps: &[std::string::String]) -> &'static str {
  if maps.iter().any(|path| text.contains(path.as_str())) {
    "//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings \"Two new traits\", \"Block::listen + ListenTarget\", \"capture: bool now\", \"Checked ledger\" and \"Skip them\"): the modules of its event and tag maps, generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_listing_naming_a_map_gets_the_line_and_one_naming_none_does_not() {
    // Test: a listing that names the second of two map paths gets the line; one naming neither, and an empty list of
    // maps, get nothing.
    // Justification: an area module's history must say when it began declaring map modules, and only those that did.
    let maps = [
      std::string::String::from("crate::rust::dom::core::a_event_map::AEventMap"),
      std::string::String::from("crate::rust::dom::core::b_event_map::BEventMap"),
    ];
    std::assert!(
      super::key_map_line("crate::rust::dom::core::b_event_map::BEventMap\n", &maps)
        .ends_with("the modules of its event and tag maps, generated.\n")
    );
    std::assert_eq!(
      super::key_map_line("crate::rust::dom::core::c::C\n", &maps),
      ""
    );
    std::assert_eq!(
      super::key_map_line("crate::rust::dom::core::a_event_map::AEventMap\n", &[]),
      ""
    );
  }
}
