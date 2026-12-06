//! `AdjacentPosition`: where `insertAdjacentHTML` puts its markup relative to the element, one closed set.
//!
//! The DOM defines exactly four positions and refuses any other string with a `SyntaxError`, matched ASCII
//! case-insensitively. The set has one home here because three parties need the same four words: the typed
//! sink node that prints the call, the host that validates it, and the recorded effect that must say which
//! one was used (a write at `beforebegin` and one at `afterbegin` are different effects). A new position is
//! a LAST-POSITION variant (the design book ch15 §172), though the standard is unlikely to add one.
//!
//! Revision History
//! - 2026-10-24T19:10:00Z @AI(typewright-v1 P1): NEW. Four positions; `ALL`, `js_name`, `from_js_name`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Where `insertAdjacentHTML` inserts, relative to the element it is called on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AdjacentPosition {
  /// Before the element itself.
  BeforeBegin,
  /// Just inside the element, before its first child.
  AfterBegin,
  /// Just inside the element, after its last child.
  BeforeEnd,
  /// After the element itself.
  AfterEnd,
}

impl AdjacentPosition {
  /// Every position, in declaration order.
  pub const ALL: [AdjacentPosition; 4] = [
    AdjacentPosition::BeforeBegin,
    AdjacentPosition::AfterBegin,
    AdjacentPosition::BeforeEnd,
    AdjacentPosition::AfterEnd,
  ];

  /// The position's script spelling (lower case, as the standard writes it).
  ///
  /// ```
  /// std::assert_eq!(
  ///   typewright::domain::vectors::host::adjacent_position::AdjacentPosition::AfterBegin.js_name(),
  ///   "afterbegin"
  /// );
  /// ```
  pub const fn js_name(self) -> &'static str {
    match self {
      AdjacentPosition::BeforeBegin => "beforebegin",
      AdjacentPosition::AfterBegin => "afterbegin",
      AdjacentPosition::BeforeEnd => "beforeend",
      AdjacentPosition::AfterEnd => "afterend",
    }
  }

  /// The position `name` spells, ASCII case-insensitively, or `None` for anything else.
  ///
  /// ```
  /// let found = typewright::domain::vectors::host::adjacent_position::AdjacentPosition::from_js_name(
  ///   "BeforeEnd",
  /// );
  /// std::assert_eq!(
  ///   found,
  ///   std::option::Option::Some(
  ///     typewright::domain::vectors::host::adjacent_position::AdjacentPosition::BeforeEnd
  ///   )
  /// );
  /// ```
  pub fn from_js_name(name: &str) -> std::option::Option<AdjacentPosition> {
    AdjacentPosition::ALL
      .into_iter()
      .find(|position| position.js_name().eq_ignore_ascii_case(name))
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_position_round_trips_through_its_spelling_and_no_two_share_one() {
    // Test: every position is found again by its own spelling, and the four spellings are distinct.
    // Justification: the host validates by this name and a recorded effect asserts on it; two positions
    // with one spelling would make an effect ambiguous.
    for position in super::AdjacentPosition::ALL {
      std::assert_eq!(
        super::AdjacentPosition::from_js_name(position.js_name()),
        std::option::Option::Some(position)
      );
    }
    let mut names: std::vec::Vec<&str> = super::AdjacentPosition::ALL
      .iter()
      .map(|position| position.js_name())
      .collect();
    names.sort_unstable();
    names.dedup();
    std::assert_eq!(names.len(), 4);
  }

  #[test]
  fn the_match_ignores_ascii_case_and_nothing_else() {
    // Test: `AFTEREND` and `AfterEnd` are accepted; a prefix, a padded string, the empty string and a
    // near-miss are not.
    // Justification: the standard matches the four words ASCII case-insensitively and refuses the rest
    // with a SyntaxError; trimming or prefix-matching would accept a call a browser rejects.
    std::assert_eq!(
      super::AdjacentPosition::from_js_name("AFTEREND"),
      std::option::Option::Some(super::AdjacentPosition::AfterEnd)
    );
    std::assert_eq!(
      super::AdjacentPosition::from_js_name("AfterEnd"),
      std::option::Option::Some(super::AdjacentPosition::AfterEnd)
    );
    for refused in [
      "",
      "after",
      " afterend",
      "afterend ",
      "afterbeginn",
      "before",
    ] {
      std::assert_eq!(
        super::AdjacentPosition::from_js_name(refused),
        std::option::Option::None,
        "{refused:?}"
      );
    }
  }
}
