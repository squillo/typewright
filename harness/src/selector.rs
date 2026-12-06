//! `Selector`: a parsed selector in the implemented grammar, and its parser.
//!
//! Grammar (exact; everything else is a `SelectorError::Unsupported`):
//!
//! ```text
//! list      := selector ( ',' selector )*                  `parse_list`: a comma list, as querySelector takes
//! selector  := compound ( WHITESPACE+ compound )*          `parse`: the descendant combinator, only
//! compound  := ( tag | '*' )? simple*                      at least one part
//! simple    := attribute | '.' ident | '#' ident
//! tag       := [A-Za-z][A-Za-z0-9-]*                       compared lowercased
//! ident     := [A-Za-z_] [A-Za-z0-9_-]*  |  '-' [A-Za-z_-] [A-Za-z0-9_-]*     ASCII only, no escapes
//! attribute := '[' name ( '=' value )? ']'
//! value     := '"' text '"' | "'" text "'" | bare          a bare value is [A-Za-z0-9_-]+
//! ```
//!
//! `.a` requires the element's class attribute to hold the token `a` (split on ASCII whitespace, compared
//! exactly, so case matters as in a document with a doctype); `#a` is the same as `[id="a"]`. There is no child
//! or sibling combinator, pseudo-class, case flag or substring operator. A comma is a list separator for
//! `parse_list` only: the single-selector `parse` refuses it, so a caller that wants a list says so.
//! The parser is pure (no engine): the matcher is in `selector_matches`.
//!
//! Revision History
//! - 2026-10-23T15:32:06Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T20:00:00Z @AI(typewright-v1 P1): `.class` and `#id` (the owner's card: the census found `.` + a
//!   constant 6 times and `input, textarea` 4 times; `#id` was added at his word although no seam uses it),
//!   `Compound::classes` (LAST-POSITION), and `SelectorList` / `parse_list` for comma lists.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
  /// The attribute tests. `#a` is the test `[id="a"]`.
  pub attributes: std::vec::Vec<AttributeTest>,
  /// The class names (`.a.b` is `["a", "b"]`): the element's class attribute must hold every one as a token.
  pub classes: std::vec::Vec<std::string::String>,
}

/// A parsed selector: compounds joined by the descendant combinator, outermost first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selector {
  /// At least one compound; the LAST is the one the matched node itself must satisfy.
  pub compounds: std::vec::Vec<Compound>,
}

/// A comma list of selectors: a node matches if ANY of them matches it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectorList {
  /// At least one selector, in the order written.
  pub selectors: std::vec::Vec<Selector>,
}

fn unsupported(selector: &str, at: usize, what: &str) -> crate::selector_error::SelectorError {
  crate::selector_error::SelectorError::Unsupported {
    selector: std::string::String::from(selector),
    at,
    what: std::string::String::from(what),
  }
}

/// Parses `text` as ONE selector (compounds joined by the descendant combinator). A comma is refused: a list
/// is `parse_list`.
pub fn parse(text: &str) -> std::result::Result<Selector, crate::selector_error::SelectorError> {
  let (compounds, next) = parse_chain(text, 0)?;
  if compounds.is_empty() {
    return std::result::Result::Err(crate::selector_error::SelectorError::Empty);
  }
  if next < text.len() {
    return std::result::Result::Err(unsupported(
      text,
      next,
      "a comma: this is a selector list, which parse_list reads (a single selector has none)",
    ));
  }
  std::result::Result::Ok(Selector { compounds })
}

/// Parses `text` as a comma list of selectors, as `querySelector`, `closest` and `matches` take.
pub fn parse_list(
  text: &str,
) -> std::result::Result<SelectorList, crate::selector_error::SelectorError> {
  let mut selectors = std::vec::Vec::new();
  let mut at = 0;
  loop {
    let (compounds, next) = parse_chain(text, at)?;
    if compounds.is_empty() {
      if selectors.is_empty() && text.trim_ascii().is_empty() {
        return std::result::Result::Err(crate::selector_error::SelectorError::Empty);
      }
      return std::result::Result::Err(unsupported(
        text,
        next,
        "an empty selector in a list (a comma needs a selector on each side)",
      ));
    }
    selectors.push(Selector { compounds });
    if next >= text.len() {
      break;
    }
    at = next + 1;
  }
  std::result::Result::Ok(SelectorList { selectors })
}

/// The compounds starting at `start`, up to a comma or the end; returns them (possibly none) and the offset
/// of the comma or of the end.
fn parse_chain(
  text: &str,
  start: usize,
) -> std::result::Result<(std::vec::Vec<Compound>, usize), crate::selector_error::SelectorError> {
  let bytes = text.as_bytes();
  let mut compounds = std::vec::Vec::new();
  let mut at = start;
  loop {
    while at < bytes.len() && bytes[at].is_ascii_whitespace() {
      at += 1;
    }
    if at >= bytes.len() || bytes[at] == b',' {
      break;
    }
    let (compound, next) = parse_compound(text, at)?;
    compounds.push(compound);
    at = next;
    if at < bytes.len() && !bytes[at].is_ascii_whitespace() && bytes[at] != b',' {
      return std::result::Result::Err(unsupported(
        text,
        at,
        "a character after a compound selector",
      ));
    }
  }
  std::result::Result::Ok((compounds, at))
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
  let mut classes = std::vec::Vec::new();
  while at < bytes.len() {
    match bytes[at] {
      b'[' => {
        let (test, next) = parse_attribute(text, at)?;
        attributes.push(test);
        at = next;
      }
      b'.' => {
        let (name, next) = parse_ident(text, at + 1)?;
        classes.push(name);
        at = next;
      }
      b'#' => {
        let (name, next) = parse_ident(text, at + 1)?;
        attributes.push(AttributeTest {
          name: std::string::String::from("id"),
          value: std::option::Option::Some(name),
        });
        at = next;
      }
      _ => break,
    }
  }
  if at == start {
    return std::result::Result::Err(unsupported(
      text,
      at,
      "an unsupported construct (a combinator or a pseudo-class)",
    ));
  }
  std::result::Result::Ok((
    Compound {
      tag,
      attributes,
      classes,
    },
    at,
  ))
}

/// A class or id name starting at `start` (just after the `.` or `#`): ASCII letters, digits, `_` and `-`,
/// not starting with a digit or with `-` followed by a digit. Escapes and non-ASCII names are not implemented.
fn parse_ident(
  text: &str,
  start: usize,
) -> std::result::Result<(std::string::String, usize), crate::selector_error::SelectorError> {
  let bytes = text.as_bytes();
  let mut at = start;
  if at < bytes.len() && bytes[at] == b'-' {
    at += 1;
  }
  if at >= bytes.len() || !(bytes[at].is_ascii_alphabetic() || matches!(bytes[at], b'_' | b'-')) {
    return std::result::Result::Err(unsupported(text, start, "a class or id name was expected"));
  }
  while at < bytes.len() && (bytes[at].is_ascii_alphanumeric() || matches!(bytes[at], b'_' | b'-'))
  {
    at += 1;
  }
  std::result::Result::Ok((std::string::String::from(&text[start..at]), at))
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
      classes: std::vec::Vec::new(),
    }
  }

  /// `compound(tag, attributes)` with `classes` too.
  fn with_classes(mut base: super::Compound, classes: &[&str]) -> super::Compound {
    base.classes = classes
      .iter()
      .map(|name| std::string::String::from(*name))
      .collect();
    base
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
    // Test: child and sibling combinators, a comma in a SINGLE selector, a pseudo-class, a substring
    // operator, an escape, an unterminated string, a missing bracket, and the empty string are each
    // refused; none is matched loosely. (`.class` and `#id` left this list on the owner's word, 2026-10-24;
    // they are pinned as accepted below.)
    // Justification: a selector that silently matched nothing would turn a missing feature into a
    // wrong answer. The refusal names WHERE, so a vector author can find it.
    for refused in [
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
    match super::parse("a >b") {
      std::result::Result::Err(crate::selector_error::SelectorError::Unsupported {
        at, ..
      }) => std::assert_eq!(at, 2),
      other => std::panic!("expected Unsupported at 2, got {other:?}"),
    }
  }

  #[test]
  fn classes_and_ids_parse_into_classes_and_an_id_test() {
    // Test: `.a`, `.a.b`, `div.a`, `#x`, `div#x.a[hidden]` and the descendant `.a .b`.
    // Justification: `.a` is a class token test, `#x` is exactly `[id="x"]`, and both combine with a tag and
    // attributes in one compound; each of these is derived from the grammar, not from the parser's output.
    std::assert_eq!(
      super::parse(".a"),
      std::result::Result::Ok(super::Selector {
        compounds: std::vec![with_classes(compound(None, &[]), &["a"])]
      })
    );
    std::assert_eq!(
      super::parse(".a.b"),
      std::result::Result::Ok(super::Selector {
        compounds: std::vec![with_classes(compound(None, &[]), &["a", "b"])]
      })
    );
    std::assert_eq!(
      super::parse("div.a"),
      std::result::Result::Ok(super::Selector {
        compounds: std::vec![with_classes(compound(Some("div"), &[]), &["a"])]
      })
    );
    std::assert_eq!(
      super::parse("#x"),
      std::result::Result::Ok(super::Selector {
        compounds: std::vec![compound(None, &[("id", Some("x"))])]
      })
    );
    std::assert_eq!(
      super::parse("div#x.a[hidden]"),
      std::result::Result::Ok(super::Selector {
        compounds: std::vec![with_classes(
          compound(Some("div"), &[("id", Some("x")), ("hidden", None)]),
          &["a"]
        )]
      })
    );
    std::assert_eq!(
      super::parse(".a .b"),
      std::result::Result::Ok(super::Selector {
        compounds: std::vec![
          with_classes(compound(None, &[]), &["a"]),
          with_classes(compound(None, &[]), &["b"])
        ]
      })
    );
  }

  #[test]
  fn an_id_selector_equals_the_attribute_selector() {
    // Test: `#x` and `[id="x"]` parse to the same value.
    // Justification: that is the CSS definition; one representation means one matcher path and no way for
    // the two spellings to drift.
    std::assert_eq!(super::parse("#x"), super::parse("[id=\"x\"]"));
  }

  #[test]
  fn class_and_id_names_follow_the_ascii_identifier_rule() {
    // Test: `_a`, `-a`, `--a`, `a-1_b` are names; `.1a`, `.-1`, `.`, `.-`, `#`, `#1`, `..a`, `.a.` and a
    // non-ASCII name are refused.
    // Justification: a name that starts with a digit is not an identifier in CSS and `querySelector` throws
    // for it; accepting one would match a selector a browser rejects. Escapes and non-ASCII names are not
    // implemented, and are refused rather than half-read.
    for accepted in [".a", "._a", ".-a", ".--a", ".a-1_b", "#_x", "#-x"] {
      std::assert!(super::parse(accepted).is_ok(), "{accepted:?}");
    }
    for refused in [
      ".1a",
      ".-1",
      ".",
      ".-",
      "#",
      "#1",
      "..a",
      ".a.",
      ".caf\u{e9}",
      ".a\\.b",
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
  }

  #[test]
  fn a_list_parses_each_selector_and_a_single_selector_refuses_the_comma() {
    // Test: `input, textarea`, `.a,.b`, `a .b , c` give two selectors in order; a quoted comma inside an
    // attribute value does not split; `parse("a, b")` still refuses with the comma's position.
    // Justification: `querySelector('input, textarea')` is the shipped shape (4 call sites). The comma
    // inside `[a="x,y"]` is data, not a separator. The single-selector parser keeps its old contract.
    let list = super::parse_list("input, textarea");
    std::assert_eq!(
      list,
      std::result::Result::Ok(super::SelectorList {
        selectors: std::vec![
          super::Selector {
            compounds: std::vec![compound(Some("input"), &[])]
          },
          super::Selector {
            compounds: std::vec![compound(Some("textarea"), &[])]
          },
        ]
      })
    );
    std::assert_eq!(
      super::parse_list(".a,.b").map(|list| list.selectors.len()),
      std::result::Result::Ok(2)
    );
    std::assert_eq!(
      super::parse_list("a .b , c").map(|list| list.selectors.len()),
      std::result::Result::Ok(2)
    );
    std::assert_eq!(
      super::parse_list("[a=\"x,y\"]").map(|list| list.selectors.len()),
      std::result::Result::Ok(1)
    );
    std::assert_eq!(
      super::parse_list("a"),
      std::result::Result::Ok(super::SelectorList {
        selectors: std::vec![super::Selector {
          compounds: std::vec![compound(Some("a"), &[])]
        }]
      })
    );
    match super::parse("a, b") {
      std::result::Result::Err(crate::selector_error::SelectorError::Unsupported {
        at,
        what,
        ..
      }) => {
        std::assert_eq!(at, 1);
        std::assert!(what.contains("parse_list"), "{what}");
      }
      other => std::panic!("expected Unsupported at 1, got {other:?}"),
    }
  }

  #[test]
  fn an_empty_selector_in_a_list_is_refused_where_it_is() {
    // Test: `,a`, `a,`, `a,,b` and `a, ,b` are refused with the offset of the missing selector; blank text
    // is `Empty`, as for a single selector.
    // Justification: `querySelector('a,')` throws a SyntaxError; a parser that dropped the empty part would
    // accept it. The offset points at the gap so a vector author can find it.
    for (text, at) in [(",a", 0), ("a,", 2), ("a,,b", 2), ("a, ,b", 3)] {
      match super::parse_list(text) {
        std::result::Result::Err(crate::selector_error::SelectorError::Unsupported {
          at: found,
          ..
        }) => std::assert_eq!(found, at, "{text:?}"),
        other => std::panic!("{text:?}: expected Unsupported at {at}, got {other:?}"),
      }
    }
    std::assert_eq!(
      super::parse_list("  "),
      std::result::Result::Err(crate::selector_error::SelectorError::Empty)
    );
    std::assert_eq!(
      super::parse_list(""),
      std::result::Result::Err(crate::selector_error::SelectorError::Empty)
    );
  }

  #[test]
  fn a_list_still_refuses_what_a_single_selector_refuses() {
    // Test: `a, b > c`, `a, :hover` and `a, [x^=y]` are refused (the unsupported part, not the comma).
    // Justification: the list parser must reuse the one compound grammar; a second, looser path in the list
    // parser would accept in a list what a single selector rejects.
    for refused in ["a, b > c", "a, :hover", "a, [x^=y]", "a, b + c"] {
      std::assert!(
        std::matches!(
          super::parse_list(refused),
          std::result::Result::Err(crate::selector_error::SelectorError::Unsupported { .. })
        ),
        "{refused:?} must be refused, got {:?}",
        super::parse_list(refused)
      );
    }
  }
}
