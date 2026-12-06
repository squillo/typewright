//! The three HTML script-data hazards and the one scanner that finds them.
//!
//! Inside an inline `<script>` element the HTML tokenizer, not the JavaScript parser, decides where
//! the script ends: `</script` closes it, and `<!--` followed by `<script` enters the double-escaped
//! state where a later `</script>` no longer does (WHATWG HTML, script data states). The tokenizer
//! matches `script` ASCII case-insensitively, so this scanner does too, and only ASCII: a non-ASCII
//! look-alike is not a hazard to HTML and is not one here. The string encoder, the comment encoder and the
//! regular-expression printer all ask THIS scanner, so the three never disagree about what a hazard is.
//!
//! Revision History
//! - 2026-10-15T01:40:00Z @AI(typewright-v1 W0-A): NEW. `literal`, `all`, `starting_at`, `first_in`, `Display`.
//! - 2026-10-23T13:35:21Z @AI(typewright-v1 TW-1): the package and every path in this file renamed the predecessor generator -> typewright (name only; no behaviour change).
//! - 2026-11-15T07:10:00Z @AI(typewright-v1 plan phase 9): the doc names the comment ENCODER (there is no comment validator); no code changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One HTML script-data hazard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScriptDataHazard {
  /// `<!--`: enters the script-data escaped state.
  CommentOpen,
  /// `<script`, any ASCII case: inside the escaped state, enters the double-escaped state.
  ScriptOpen,
  /// `</script`, any ASCII case: ends the script element.
  ScriptClose,
}

impl ScriptDataHazard {
  /// The hazard's text, lowercase, as markup spells it.
  pub const fn literal(self) -> &'static str {
    match self {
      ScriptDataHazard::CommentOpen => "<!--",
      ScriptDataHazard::ScriptOpen => "<script",
      ScriptDataHazard::ScriptClose => "</script",
    }
  }

  /// Every hazard, in declaration order.
  pub const fn all() -> [ScriptDataHazard; 3] {
    [
      ScriptDataHazard::CommentOpen,
      ScriptDataHazard::ScriptOpen,
      ScriptDataHazard::ScriptClose,
    ]
  }

  /// The hazard `rest` starts with, if any (ASCII case-insensitive).
  ///
  /// ```
  /// let found = typewright::domain::js_literal::script_data_hazard::ScriptDataHazard::starting_at("</SCRIPT >");
  /// std::assert_eq!(
  ///   found,
  ///   std::option::Option::Some(typewright::domain::js_literal::script_data_hazard::ScriptDataHazard::ScriptClose)
  /// );
  /// ```
  pub fn starting_at(rest: &str) -> std::option::Option<ScriptDataHazard> {
    ScriptDataHazard::all()
      .into_iter()
      .find(|hazard| ScriptDataHazard::is_prefix_of(ScriptDataHazard::literal(*hazard), rest))
  }

  /// The first hazard in `text` and the byte offset of its `<`, if any.
  pub fn first_in(text: &str) -> std::option::Option<(usize, ScriptDataHazard)> {
    text
      .char_indices()
      .filter(|(_, ch)| *ch == '<')
      .find_map(|(index, _)| match text.get(index..) {
        std::option::Option::Some(rest) => {
          ScriptDataHazard::starting_at(rest).map(|hazard| (index, hazard))
        }
        std::option::Option::None => std::option::Option::None,
      })
  }

  /// Whether `text` starts with `literal`, comparing ASCII letters case-insensitively.
  fn is_prefix_of(literal: &str, text: &str) -> bool {
    match text.as_bytes().get(..literal.len()) {
      std::option::Option::Some(head) => head.eq_ignore_ascii_case(literal.as_bytes()),
      std::option::Option::None => false,
    }
  }
}

impl std::fmt::Display for ScriptDataHazard {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter.write_str(ScriptDataHazard::literal(*self))
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_hazard_is_found_in_any_ascii_case() {
    // Test: the scanner matches every hazard, mixed case included, at the start of the text.
    // Justification: the HTML tokenizer is ASCII case-insensitive for `script`, so the scanner must be.
    let comment = super::ScriptDataHazard::CommentOpen;
    let open = super::ScriptDataHazard::ScriptOpen;
    let close = super::ScriptDataHazard::ScriptClose;
    std::assert_eq!(
      super::ScriptDataHazard::starting_at("<!--x"),
      std::option::Option::Some(comment)
    );
    std::assert_eq!(
      super::ScriptDataHazard::starting_at("<ScRiPt>"),
      std::option::Option::Some(open)
    );
    std::assert_eq!(
      super::ScriptDataHazard::starting_at("</SCRIPT "),
      std::option::Option::Some(close)
    );
    std::assert_eq!(
      super::ScriptDataHazard::starting_at("<script"),
      std::option::Option::Some(open)
    );
  }

  #[test]
  fn near_misses_are_not_hazards() {
    // Test: a closing tag of another element, a short prefix and a non-ASCII look-alike are not hazards.
    // Justification: the narrow rule is what lets literals such as '</span>' print byte for byte (D5).
    std::assert_eq!(
      super::ScriptDataHazard::starting_at("</span>"),
      std::option::Option::None
    );
    std::assert_eq!(
      super::ScriptDataHazard::starting_at("<!-"),
      std::option::Option::None
    );
    std::assert_eq!(
      super::ScriptDataHazard::starting_at("</scrip"),
      std::option::Option::None
    );
    std::assert_eq!(
      super::ScriptDataHazard::starting_at("</\u{17f}cript"),
      std::option::Option::None
    );
    std::assert_eq!(
      super::ScriptDataHazard::starting_at(""),
      std::option::Option::None
    );
  }

  #[test]
  fn first_in_reports_the_offset_of_the_first_hazard() {
    // Test: the first hazard wins and its offset is the byte index of its `<`.
    // Justification: a caller that reports a position needs the right one; a wrong offset misdirects the fix.
    std::assert_eq!(
      super::ScriptDataHazard::first_in("<a <b </script> <!--"),
      std::option::Option::Some((6, super::ScriptDataHazard::ScriptClose))
    );
    std::assert_eq!(
      super::ScriptDataHazard::first_in("\u{e9}<!--"),
      std::option::Option::Some((2, super::ScriptDataHazard::CommentOpen))
    );
    std::assert_eq!(
      super::ScriptDataHazard::first_in("<a <b"),
      std::option::Option::None
    );
  }

  #[test]
  fn display_spells_the_markup_text() {
    // Test: Display writes the hazard's literal text.
    // Justification: refusal messages quote it; a reviewer must recognise the markup.
    for hazard in super::ScriptDataHazard::all() {
      std::assert_eq!(hazard.to_string(), super::ScriptDataHazard::literal(hazard));
    }
  }
}
