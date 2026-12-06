//! `split_markup`: a printed Svelte component with each `{...}` taken out and a placeholder put in its place.
//!
//! This is the oracle's OWN splitter, written for the subset the generator prints; it is not Svelte's parser and
//! shares no code with the generator. HTML has no expressions, so before html5ever can read the markup each
//! `{...}` is replaced by one character from the Unicode private-use area (U+E000 for the first, U+E001 for the
//! next, and so on), which html5ever keeps as an ordinary character of a text node or an unquoted attribute value.
//! The reader (`read_component`) maps each placeholder back to the expression it stands for.
//!
//! The end of an expression is found as a JavaScript reader finds it: braces nest, and a brace inside a string
//! (`'` or `"`, which may not run past its line), a template literal (with `${...}` nested to any depth) or a
//! comment is not one. A regular-expression literal is NOT read: the model has none, so a `/` is a division. The
//! `<script` element is copied untouched through the first `</script` (ASCII case ignored): its text is
//! JavaScript, not markup.
//!
//! A COMPONENT TAG is taken out too, whole, since html5ever would read `<Header />` as an element named `header`:
//! a `<` followed by an ASCII capital letter starts one (the markup encoder writes every `<` of text and attribute
//! values as `&lt;`, so a bare one is a tag), its name runs to the first whitespace, `/` or `>`, as Svelte reads a
//! tag name, and the printer's form `<Name />` must follow exactly. Its placeholder's expression is the name, marked
//! as a component.
//!
//! Refused, each by name, rather than guessed:
//!
//! - a source that already holds a private-use character, which a placeholder could not be told apart from;
//! - a `}` that closes nothing: the generator's markup encoder writes every brace of text as `&#123;` or
//!   `&#125;`, so a bare one means text reached the markup unencoded;
//! - an expression, string, template literal, comment or script element that is not closed;
//! - a component tag in any form but `<Name />` (props, children, no space before `/>`);
//! - more expressions than there are placeholders (6400).
//!
//! Revision History
//! - 2026-11-18T14:03:00Z @AI(typewright-v1 TW-11 L12, the Svelte oracle): NEW.
//! - 2026-11-20T03:16:00Z @AI(typewright-v1, Svelte component tags for a consumer's Layout-by-route): a component tag, `<Name />`, is taken out whole as a placeholder marked `component` (`component_end`); any other form is refused. The placeholder's character is found by `placeholder`, for both. Two tests.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The first placeholder character.
const FIRST: u32 = 0xE000;
/// The last placeholder character.
const LAST: u32 = 0xF8FF;

/// A component's text with each expression replaced by its placeholder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitMarkup {
  /// The text html5ever reads.
  pub markup: std::string::String,
  /// The expressions, in source order: the `n`th is the one U+E000 + `n` stands for.
  pub expressions: std::vec::Vec<crate::markup_expression::MarkupExpression>,
}

impl SplitMarkup {
  /// The expression `ch` stands for, when it is one of this split's placeholders.
  pub fn expression(
    &self,
    ch: char,
  ) -> std::option::Option<&crate::markup_expression::MarkupExpression> {
    let index = u32::from(ch).checked_sub(FIRST)?;
    self.expressions.get(usize::try_from(index).ok()?)
  }
}

/// `source` split, or the first reason it cannot be.
pub fn split_markup(
  source: &str,
) -> std::result::Result<SplitMarkup, crate::oracle_error::OracleError> {
  if source
    .chars()
    .any(|ch| (FIRST..=LAST).contains(&u32::from(ch)))
  {
    return std::result::Result::Err(refuse(
      "the source holds a private-use character, which a placeholder could not be told apart from",
    ));
  }
  let bytes = source.as_bytes();
  let mut split = SplitMarkup {
    markup: std::string::String::new(),
    expressions: std::vec::Vec::new(),
  };
  let mut at = 0;
  let mut copied = 0;
  while at < bytes.len() {
    if script_starts(bytes, at) {
      at = find_ignoring_case(bytes, at, b"</script")
        .ok_or_else(|| refuse("a script element is not closed"))?;
      continue;
    }
    match bytes[at] {
      b'{' => {
        let end = code_end(bytes, at + 1)?;
        split.markup.push_str(&source[copied..at]);
        split.markup.push(placeholder(split.expressions.len())?);
        split
          .expressions
          .push(crate::markup_expression::MarkupExpression {
            text: std::string::String::from(&source[at + 1..end]),
            follows_equals: at > 0 && bytes[at - 1] == b'=',
            component: false,
          });
        at = end + 1;
        copied = at;
      }
      b'<' if bytes.get(at + 1).is_some_and(u8::is_ascii_uppercase) => {
        let end = component_end(bytes, at + 1)?;
        split.markup.push_str(&source[copied..at]);
        split.markup.push(placeholder(split.expressions.len())?);
        split
          .expressions
          .push(crate::markup_expression::MarkupExpression {
            text: std::string::String::from(&source[at + 1..end]),
            follows_equals: false,
            component: true,
          });
        at = end + " />".len();
        copied = at;
      }
      b'}' => {
        return std::result::Result::Err(refuse(
          "a `}` closes nothing: the markup encoder writes a brace of text as `&#125;`",
        ));
      }
      _ => at += 1,
    }
  }
  split.markup.push_str(&source[copied..]);
  std::result::Result::Ok(split)
}

/// The placeholder for the expression at `index`, or a refusal when there are more than placeholders.
fn placeholder(index: usize) -> std::result::Result<char, crate::oracle_error::OracleError> {
  u32::try_from(index)
    .ok()
    .and_then(|index| FIRST.checked_add(index))
    .filter(|code| *code <= LAST)
    .and_then(char::from_u32)
    .ok_or_else(|| refuse("more expressions than there are placeholders"))
}

/// The index where the name of the component tag whose name starts at `from` ends: at the first whitespace, `/` or
/// `>`; refused unless ` />` follows it.
fn component_end(
  bytes: &[u8],
  from: usize,
) -> std::result::Result<usize, crate::oracle_error::OracleError> {
  let end = bytes[from..]
    .iter()
    .position(|byte| byte.is_ascii_whitespace() || std::matches!(byte, b'/' | b'>'))
    .map_or(bytes.len(), |offset| from + offset);
  match bytes.get(end..end + " />".len()) {
    std::option::Option::Some(b" />") => std::result::Result::Ok(end),
    _ => std::result::Result::Err(refuse(
      "a component tag is not in the printer's form `<Name />`",
    )),
  }
}

/// A refusal naming why.
fn refuse(reason: &str) -> crate::oracle_error::OracleError {
  crate::oracle_error::OracleError::Component {
    reason: std::string::String::from(reason),
  }
}

/// Whether a script start tag begins at `at`: `<script` (any case) followed by the end of the tag or a space.
fn script_starts(bytes: &[u8], at: usize) -> bool {
  find_ignoring_case(bytes, at, b"<script") == std::option::Option::Some(at)
    && std::matches!(
      bytes.get(at + 7),
      std::option::Option::Some(b'>' | b'/' | b' ' | b'\t' | b'\n' | b'\r' | b'\x0c')
    )
}

/// The index of the first `needle` (ASCII case ignored) at or after `from`.
fn find_ignoring_case(bytes: &[u8], from: usize, needle: &[u8]) -> std::option::Option<usize> {
  let tail = bytes.get(from..)?;
  tail
    .windows(needle.len())
    .position(|window| window.eq_ignore_ascii_case(needle))
    .map(|offset| from + offset)
}

/// The index of the `}` that closes the code starting at `at`.
fn code_end(
  bytes: &[u8],
  mut at: usize,
) -> std::result::Result<usize, crate::oracle_error::OracleError> {
  let mut depth = 0usize;
  while let std::option::Option::Some(&byte) = bytes.get(at) {
    match byte {
      b'\'' | b'"' => at = string_end(bytes, at)?,
      b'`' => at = template_end(bytes, at)?,
      b'/' if bytes.get(at + 1) == std::option::Option::Some(&b'*') => {
        at = find_ignoring_case(bytes, at + 2, b"*/")
          .ok_or_else(|| refuse("a comment in an expression is not closed"))?
          + 2;
      }
      b'/' if bytes.get(at + 1) == std::option::Option::Some(&b'/') => {
        at = find_ignoring_case(bytes, at + 2, b"\n").unwrap_or(bytes.len());
      }
      b'{' => {
        depth += 1;
        at += 1;
      }
      b'}' if depth == 0 => return std::result::Result::Ok(at),
      b'}' => {
        depth -= 1;
        at += 1;
      }
      _ => at += 1,
    }
  }
  std::result::Result::Err(refuse("an expression is not closed"))
}

/// The index just past the string literal whose quote is at `at`.
fn string_end(
  bytes: &[u8],
  at: usize,
) -> std::result::Result<usize, crate::oracle_error::OracleError> {
  let quote = bytes[at];
  let mut index = at + 1;
  while let std::option::Option::Some(&byte) = bytes.get(index) {
    match byte {
      b'\\' => index += 2,
      b'\n' | b'\r' => break,
      _ if byte == quote => return std::result::Result::Ok(index + 1),
      _ => index += 1,
    }
  }
  std::result::Result::Err(refuse(
    "a string in an expression is not closed on its line",
  ))
}

/// The index just past the template literal whose backtick is at `at`.
fn template_end(
  bytes: &[u8],
  at: usize,
) -> std::result::Result<usize, crate::oracle_error::OracleError> {
  let mut index = at + 1;
  while let std::option::Option::Some(&byte) = bytes.get(index) {
    match byte {
      b'\\' => index += 2,
      b'`' => return std::result::Result::Ok(index + 1),
      b'$' if bytes.get(index + 1) == std::option::Option::Some(&b'{') => {
        index = code_end(bytes, index + 2)? + 1;
      }
      _ => index += 1,
    }
  }
  std::result::Result::Err(refuse("a template literal in an expression is not closed"))
}

#[cfg(test)]
mod tests {
  fn split(source: &str) -> super::SplitMarkup {
    match super::split_markup(source) {
      std::result::Result::Ok(split) => split,
      std::result::Result::Err(refusal) => std::panic!("{source:?}: {refusal}"),
    }
  }

  fn texts(split: &super::SplitMarkup) -> std::vec::Vec<&str> {
    split
      .expressions
      .iter()
      .map(|found| found.text.as_str())
      .collect()
  }

  #[test]
  fn each_expression_ends_at_the_brace_a_javascript_reader_would_end_it_at() {
    // Test: braces inside a nested object, a single- and a double-quoted string (with an escaped quote), a
    // template literal with a nested `${...}` holding a brace in a string, a hole holding a backtick in a string,
    // a block comment and a line comment are not the end; each expression's text is what lies between its braces, and each is replaced by the next
    // placeholder.
    // Justification: these are the places a brace does not end an expression in JavaScript; a splitter that ended
    // at one would hand oxc half an expression and html5ever the other half as markup.
    let source = "<p a={{ b: { c: 1 } }}>{'}'}{\"\\\"}\"}{`${'}' + `${x}`}`}{`${'`'}`}{a /* } */}{b // }\n}</p>";
    let found = split(source);
    std::assert_eq!(
      texts(&found),
      std::vec![
        "{ b: { c: 1 } }",
        "'}'",
        "\"\\\"}\"",
        "`${'}' + `${x}`}`",
        "`${'`'}`",
        "a /* } */",
        "b // }\n"
      ]
    );
    std::assert_eq!(
      found.markup,
      "<p a=\u{E000}>\u{E001}\u{E002}\u{E003}\u{E004}\u{E005}\u{E006}</p>"
    );
    std::assert_eq!(
      found.expression('\u{E001}').map(|e| e.text.as_str()),
      std::option::Option::Some("'}'")
    );
    std::assert_eq!(found.expression('\u{E007}'), std::option::Option::None);
    std::assert_eq!(found.expression('a'), std::option::Option::None);
  }

  #[test]
  fn an_expression_records_whether_an_equals_sign_stands_before_it() {
    // Test: `a={x}` follows an equals sign; `a="{x}"`, text, and `a= {x}` do not.
    // Justification: the printer writes an expression-valued attribute only as `name={...}`; the reader accepts an
    // attribute's expression only in that position, so a quoted one (which Svelte reads as text with an
    // interpolation) is not mistaken for it.
    let found = split("<p a={x} b=\"{y}\" c= {z}>{w}</p>");
    let follows: std::vec::Vec<bool> = found.expressions.iter().map(|e| e.follows_equals).collect();
    std::assert_eq!(follows, std::vec![true, false, false, false]);
  }

  #[test]
  fn the_script_element_is_copied_untouched() {
    // Test: braces and a quote in the script are copied as they are, in either case of the tag, and markup after
    // the script is split; `<scripts>` is not a script element and its brace is split.
    // Justification: the script's text is JavaScript; splitting its braces would break the program html5ever hands
    // to oxc.
    let found = split("<SCRIPT lang=\"ts\">\n  const a = { b: '}' };\n</Script>\n<p>{a}</p>\n");
    std::assert_eq!(
      found.markup,
      "<SCRIPT lang=\"ts\">\n  const a = { b: '}' };\n</Script>\n<p>\u{E000}</p>\n"
    );
    std::assert_eq!(texts(&found), std::vec!["a"]);
    std::assert_eq!(texts(&split("<scripts>{a}</scripts>")), std::vec!["a"]);
  }

  #[test]
  fn what_the_splitter_cannot_read_is_refused_by_name() {
    // Test: a private-use character, a `}` that closes nothing, an unclosed expression, string, string broken by a
    // line end, template literal, comment and script element are each refused, with a reason naming it.
    // Justification: a splitter that guessed would hand the parsers text it had not read; every case here fails
    // closed.
    let cases = [
      ("a\u{E000}", "private-use"),
      ("a}b", "closes nothing"),
      ("{a", "expression is not closed"),
      ("{'a}", "string"),
      ("{'a\n'}", "string"),
      ("{`a}", "template literal"),
      ("{a /* }", "comment"),
      ("<script>a", "script element"),
    ];
    for (source, reason) in cases {
      match super::split_markup(source) {
        std::result::Result::Err(refusal) => {
          std::assert!(
            refusal.to_string().contains(reason),
            "{source:?}: {refusal}"
          )
        }
        std::result::Result::Ok(split) => std::panic!("{source:?} split as {split:?}"),
      }
    }
  }

  #[test]
  fn a_component_tag_in_the_printers_form_is_one_placeholder_naming_it() {
    // Test: `<Header />` and `<Fill_HOME_HEADER />` among an element, text and an expression are each replaced by
    // the next placeholder, whose expression is the name marked as a component and not following an equals sign; the
    // expression between them is not a component; a lowercase tag is markup, untouched.
    // Justification: html5ever reads a capitalised tag as an element with its name lowercased, so a component left in
    // the markup would read as `(element header ...)`; the mark is what lets the reader tell `<Header />` from
    // `{Header}`.
    let found = split("<p><Header />{a}<Fill_HOME_HEADER />x</p><header></header>");
    std::assert_eq!(
      found.markup,
      "<p>\u{E000}\u{E001}\u{E002}x</p><header></header>"
    );
    std::assert_eq!(texts(&found), std::vec!["Header", "a", "Fill_HOME_HEADER"]);
    let marks: std::vec::Vec<(bool, bool)> = found
      .expressions
      .iter()
      .map(|e| (e.component, e.follows_equals))
      .collect();
    std::assert_eq!(
      marks,
      std::vec![(true, false), (false, false), (true, false)]
    );
  }

  #[test]
  fn a_component_tag_in_any_other_form_is_refused_by_name() {
    // Test: a component tag with no space before `/>`, with two spaces, with a prop, opened and closed, opened and
    // never closed, cut off at the end of the source, and ended by `/` or `>` before a ` />` are each refused as not
    // in the printer's form; the name ends where Svelte ends a tag name.
    // Justification: the printer writes a component only as `<Name />`; any other form is outside the subset the
    // reader can digest, and a splitter that guessed at its end would hand html5ever the rest as markup.
    for source in [
      "<Header/>",
      "<Header  />",
      "<Header a=\"b\" />",
      "<Header></Header>",
      "<Header>",
      "<Header",
      "<Header /",
      "<Header/> />",
      "<Header> />",
    ] {
      match super::split_markup(source) {
        std::result::Result::Err(refusal) => std::assert!(
          refusal.to_string().contains("component tag"),
          "{source:?}: {refusal}"
        ),
        std::result::Result::Ok(split) => std::panic!("{source:?} split as {split:?}"),
      }
    }
  }
}
