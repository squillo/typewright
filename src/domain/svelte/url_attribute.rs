//! `UrlAttribute`: the closed set of attributes that carry a URL.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(PRD-875-EXT TW-11 L12): NEW.

/// A URL-bearing attribute. Its value is always a checked `UrlValue`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UrlAttribute {
  /// `href`.
  Href,
  /// `src`.
  Src,
  /// `action`.
  Action,
  /// `formaction`.
  Formaction,
}

impl UrlAttribute {
  /// The attribute's name.
  pub const fn as_str(self) -> &'static str {
    match self {
      UrlAttribute::Href => "href",
      UrlAttribute::Src => "src",
      UrlAttribute::Action => "action",
      UrlAttribute::Formaction => "formaction",
    }
  }

  /// Every URL-bearing attribute, in declaration order.
  pub const fn all() -> [UrlAttribute; 4] {
    [
      UrlAttribute::Href,
      UrlAttribute::Src,
      UrlAttribute::Action,
      UrlAttribute::Formaction,
    ]
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_four_names_are_distinct_and_spelled_as_html_spells_them() {
    // Test: the names are href, src, action and formaction, in order.
    // Justification: `AttributeName` reserves exactly these, so the two lists must be one.
    let names = super::UrlAttribute::all().map(super::UrlAttribute::as_str);
    std::assert_eq!(names, ["href", "src", "action", "formaction"]);
  }
}
