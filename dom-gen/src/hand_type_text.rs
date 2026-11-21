//! `hand_type_text`: a hand type as Rust text.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// `hand` as `Name<Argument, ..>`.
pub fn hand_type_text(hand: &crate::hand_type::HandType) -> std::string::String {
  if hand.arguments.is_empty() {
    return hand.name.clone();
  }
  let arguments: std::vec::Vec<std::string::String> =
    hand.arguments.iter().map(hand_type_text).collect();
  std::format!("{}<{}>", hand.name, arguments.join(", "))
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_hand_type_is_written_as_rust_names_it() {
    // Test: `TsMap<Nullable<Element>, TsString>` and a bare `TsMap` are written as such.
    // Justification: a hand type the check cannot compare is reported in this form, so the report names it as the
    // source does.
    let hand = |name: &str, arguments| crate::hand_type::HandType {
      name: std::string::String::from(name),
      arguments,
    };
    let nested = hand(
      "TsMap",
      std::vec![
        hand("Nullable", std::vec![hand("Element", std::vec::Vec::new())]),
        hand("TsString", std::vec::Vec::new())
      ],
    );
    std::assert_eq!(
      super::hand_type_text(&nested),
      "TsMap<Nullable<Element>, TsString>"
    );
    std::assert_eq!(
      super::hand_type_text(&hand("TsMap", std::vec::Vec::new())),
      "TsMap"
    );
  }
}
