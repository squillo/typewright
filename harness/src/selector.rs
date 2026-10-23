//! `Selector`: a parsed selector in the implemented grammar, and its parser.
//!
//! Grammar (exact; everything else is a `SelectorError::Unsupported`):
//!
//! ```text
//! selector  := compound ( WHITESPACE+ compound )*          the descendant combinator, only
//! compound  := ( tag | '*' )? attribute*                   at least one part
//! tag       := [A-Za-z][A-Za-z0-9-]*                       compared lowercased
//! attribute := '[' name ( '=' value )? ']'
//! value     := '"' text '"' | "'" text "'" | bare          a bare value is [A-Za-z0-9_-]+
//! ```
//!
//! No class, id, child or sibling combinator, pseudo-class, `,` list, case flag or substring operator.
//! The parser is pure (no engine): the matcher is in `selector_matches`.
//!
//! Revision History
//! - 2026-10-23T15:32:06Z @AI(PRD-875-EXT P1): NEW.

/// One test on an attribute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeTest {
  /// The attribute name, lowercased.
  pub name: std::string::String,
  /// The required value, or `None` for "the attribute is present".
  pub value: std::option::Option<std::string::String>,
}

/// One compound selector: an optional tag and every attribute test, all of which must hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compound {
  /// The tag name, lowercased; `None` for `*` or no tag.
  pub tag: std::option::Option<std::string::String>,
  /// The attribute tests.
  pub attributes: std::vec::Vec<AttributeTest>,
}

/// A parsed selector: compounds joined by the descendant combinator, outermost first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selector {
  /// At least one compound; the LAST is the one the matched node itself must satisfy.
  pub compounds: std::vec::Vec<Compound>,
}

fn unsupported(selector: &str, at: usize, what: &str) -> crate::selector_error::SelectorError {
  crate::selector_error::SelectorError::Unsupported {
    selector: std::string::String::from(selector),
    at,
    what: std::string::String::from(what),
  }
}

/// Parses `text`.
pub fn parse(text: &str) -> std::result::Result<Selector, crate::selector_error::SelectorError> {
  let bytes = text.as_bytes();
  let mut compounds = std::vec::Vec::new();
  let mut at = 0;
  loop {
    while at < bytes.len() && bytes[at].is_ascii_whitespace() {
      at += 1;
    }
    if at >= bytes.len() {
      break;
    }
    let (compound, next) = parse_compound(text, at)?;
    compounds.push(compound);
    at = next;
    if at < bytes.len() && !bytes[at].is_ascii_whitespace() {
      return std::result::Result::Err(unsupported(
        text,
        at,
        "a character after a compound selector",
      ));
    }
  }
  if compounds.is_empty() {
    return std::result::Result::Err(crate::selector_error::SelectorError::Empty);
  }
  std::result::Result::Ok(Selector { compounds })
}

/// One compound starting at `start`; returns it and the offset after it.
fn parse_compound(
  text: &str,
  start: usize,
) -> std::result::Result<(Compound, usize), crate::selector_error::SelectorError> {
  let bytes = text.as_bytes();
  let mut at = start;
  let mut tag = std::option::Option::None;
  if bytes[at] == b'*' {
    at += 1;
  } else if bytes[at].is_ascii_alphabetic() {
    let begin = at;
    while at < bytes.len() && (bytes[at].is_ascii_alphanumeric() || bytes[at] == b'-') {
      at += 1;
    }
    tag = std::option::Option::Some(text[begin..at].to_ascii_lowercase());
  }
  let mut attributes = std::vec::Vec::new();
  while at < bytes.len() && bytes[at] == b'[' {
    let (test, next) = parse_attribute(text, at)?;
    attributes.push(test);
    at = next;
  }
  if at == start {
    return std::result::Result::Err(unsupported(
      text,
      at,
      "an unsupported construct (class, id, combinator or pseudo-class)",
    ));
  }
  std::result::Result::Ok((Compound { tag, attributes }, at))
}

/// One `[name]` or `[name=value]` starting at `start` (the `[`).
fn parse_attribute(
  text: &str,
  start: usize,
) -> std::result::Result<(AttributeTest, usize), crate::selector_error::SelectorError> {
  let bytes = text.as_bytes();
  let mut at = start + 1;
  let name_begin = at;
  while at < bytes.len()
    && (bytes[at].is_ascii_alphanumeric() || matches!(bytes[at], b'-' | b'_' | b':' | b'.'))
  {
    at += 1;
  }
  if at == name_begin
    || !(bytes[name_begin].is_ascii_alphabetic() || matches!(bytes[name_begin], b'_' | b':'))
  {
    return std::result::Result::Err(unsupported(
      text,
      name_begin,
      "an attribute name was expected",
    ));
  }
  let name = text[name_begin..at].to_ascii_lowercase();
  let mut value = std::option::Option::None;
  if at < bytes.len() && bytes[at] == b'=' {
    at += 1;
    let (parsed, next) = parse_value(text, at)?;
    value = std::option::Option::Some(parsed);
    at = next;
  } else if at < bytes.len() && bytes[at] != b']' {
    return std::result::Result::Err(unsupported(
      text,
      at,
      "only [name] and [name=value] are implemented (no ~= |= ^= $= *= or flag)",
    ));
  }
  if at >= bytes.len() || bytes[at] != b']' {
    return std::result::Result::Err(unsupported(text, at, "a closing ] was expected"));
  }
  std::result::Result::Ok((AttributeTest { name, value }, at + 1))
}

/// An attribute value starting at `start`: quoted or bare.
fn parse_value(
  text: &str,
  start: usize,
) -> std::result::Result<(std::string::String, usize), crate::selector_error::SelectorError> {
  let bytes = text.as_bytes();
  if start >= bytes.len() {
    return std::result::Result::Err(unsupported(text, start, "a value was expected"));
  }
  if bytes[start] == b'"' || bytes[start] == b'\'' {
    let quote = bytes[start];
    let begin = start + 1;
    let mut at = begin;
    while at < bytes.len() && bytes[at] != quote {
      if bytes[at] == b'\\' {
        return std::result::Result::Err(unsupported(
          text,
          at,
          "escapes in a quoted value are not implemented",
        ));
      }
      at += 1;
    }
    if at >= bytes.len() {
      return std::result::Result::Err(unsupported(text, start, "an unterminated quoted value"));
    }
    return std::result::Result::Ok((std::string::String::from(&text[begin..at]), at + 1));
  }
  let begin = start;
  let mut at = start;
  while at < bytes.len() && (bytes[at].is_ascii_alphanumeric() || matches!(bytes[at], b'_' | b'-'))
  {
    at += 1;
  }
  if at == begin {
    return std::result::Result::Err(unsupported(text, begin, "a value was expected"));
  }
  std::result::Result::Ok((std::string::String::from(&text[begin..at]), at))
}

#[cfg(test)]
mod tests {
  fn compound(
    tag: std::option::Option<&str>,
    attributes: &[(&str, std::option::Option<&str>)],
  ) -> super::Compound {
    super::Compound {
      tag: tag.map(std::string::String::from),
      attributes: attributes
        .iter()
        .map(|(name, value)| super::AttributeTest {
          name: std::string::String::from(*name),
          value: value.map(std::string::String::from),
        })
        .collect(),
    }
  }

  #[test]
  fn the_shipped_hero_selectors_parse() {
    // Test: an attribute-equals selector and a descendant selector parse to the exact structure.
    // Justification: these are the two shapes the shipped listeners use (`[data-n="X"]`,
    // `[data-n="X"] video`); if they did not parse, no vector for them could run.
    std::assert_eq!(
      super::parse("[data-n=\"WATCH\"]"),
      std::result::Result::Ok(super::Selector {
        compounds: std::vec![compound(None, &[("data-n", Some("WATCH"))])]
      })
    );
    std::assert_eq!(
      super::parse("[data-n=\"FILM\"] video"),
      std::result::Result::Ok(super::Selector {
        compounds: std::vec![
          compound(None, &[("data-n", Some("FILM"))]),
          compound(Some("video"), &[])
        ]
      })
    );
  }

  #[test]
  fn tags_are_lowercased_and_values_keep_their_case() {
    // Test: `VIDEO[Data-N='Ab']` parses to tag video, attribute data-n, value Ab.
    // Justification: HTML tag and attribute NAMES are case-insensitive, values are not.
    std::assert_eq!(
      super::parse("VIDEO[Data-N='Ab']"),
      std::result::Result::Ok(super::Selector {
        compounds: std::vec![compound(Some("video"), &[("data-n", Some("Ab"))])]
      })
    );
  }

  #[test]
  fn a_presence_test_a_bare_value_and_the_universal_selector_parse() {
    // Test: `*[hidden]`, `[a=b]`.
    // Justification: the rest of the implemented grammar.
    std::assert_eq!(
      super::parse("*[hidden]"),
      std::result::Result::Ok(super::Selector {
        compounds: std::vec![compound(None, &[("hidden", None)])]
      })
    );
    std::assert_eq!(
      super::parse("[a=b]"),
      std::result::Result::Ok(super::Selector {
        compounds: std::vec![compound(None, &[("a", Some("b"))])]
      })
    );
  }

  #[test]
  fn every_unimplemented_construct_is_refused_with_its_position() {
    // Test: class, id, child and sibling combinators, a comma list, a pseudo-class, a substring
    // operator, an escape, an unterminated string, a missing bracket, and the empty string are each
    // refused; none is matched loosely.
    // Justification: a selector that silently matched nothing would turn a missing feature into a
    // wrong answer. The refusal names WHERE, so a vector author can find it.
    for refused in [
      ".a",
      "#a",
      "a > b",
      "a + b",
      "a ~ b",
      "a, b",
      "a:hover",
      "[a^=b]",
      "[a=\"x\\y\"]",
      "[a=\"x",
      "[a",
      "[=b]",
      "a[b]c",
    ] {
      std::assert!(
        std::matches!(
          super::parse(refused),
          std::result::Result::Err(crate::selector_error::SelectorError::Unsupported { .. })
        ),
        "{refused:?} must be refused, got {:?}",
        super::parse(refused)
      );
    }
    std::assert_eq!(
      super::parse(""),
      std::result::Result::Err(crate::selector_error::SelectorError::Empty)
    );
    std::assert_eq!(
      super::parse("   "),
      std::result::Result::Err(crate::selector_error::SelectorError::Empty)
    );
    match super::parse("a .b") {
      std::result::Result::Err(crate::selector_error::SelectorError::Unsupported {
        at, ..
      }) => std::assert_eq!(at, 2),
      other => std::panic!("expected Unsupported at 2, got {other:?}"),
    }
  }
}
