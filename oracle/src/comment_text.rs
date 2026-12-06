//! `comment_text`: what one block comment in the printed text says, read back without the generator.
//!
//! The generator prints a comment in one of four shapes, and writes each line through its comment
//! encoder (`\\`, `\n`, `\r`, `\/` and `\u{X}`). This module restates both in its own words, so the
//! digest can compare the DECODED lines with the lines the generator's model held:
//!
//! ```text
//! /* TEXT */            block, one line        /** TEXT */           doc, one line
//! /*                    block, several lines   /**                   doc, several lines
//!  * LINE                                       * LINE
//!  */                                           */
//! ```
//!
//! A comment in any other shape, or one whose text holds a backslash that begins no escape, is `None`:
//! the digest marks it unsupported, so it can never be mistaken for a comment the model asked for.
//!
//! Revision History
//! - 2026-11-15T01:40:00Z @AI(typewright-v1 TW-11 S1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Whether the comment is a JSDoc comment, and its decoded lines; `content` is the text between `/*`
/// and `*/`.
pub fn comment_text(
  content: &str,
) -> std::option::Option<(bool, std::vec::Vec<std::string::String>)> {
  let (doc, body) = match content.strip_prefix('*') {
    std::option::Option::Some(rest) => (true, rest),
    std::option::Option::None => (false, content),
  };
  let lines = match body.contains('\n') {
    true => several_lines(body)?,
    false => std::vec![decode(body.strip_prefix(' ')?.strip_suffix(' ')?)?],
  };
  std::option::Option::Some((doc, lines))
}

/// The decoded lines of a comment printed over several lines: an empty first line, one ` * LINE` (or a
/// bare ` *` for an empty line) per line, and a last line of indentation only.
fn several_lines(body: &str) -> std::option::Option<std::vec::Vec<std::string::String>> {
  let mut rows: std::vec::Vec<&str> = body.split('\n').collect();
  let last = rows.pop()?;
  if !rows.first()?.is_empty() || !last.chars().all(|ch| ch == ' ') {
    return std::option::Option::None;
  }
  rows
    .iter()
    .skip(1)
    .map(|row| {
      let after_star = row.trim_start_matches(' ').strip_prefix('*')?;
      match after_star.is_empty() {
        true => std::option::Option::Some(std::string::String::new()),
        false => decode(after_star.strip_prefix(' ')?),
      }
    })
    .collect()
}

/// `encoded` with every escape turned back into its character, or `None` for a backslash that begins
/// none of them.
pub fn decode(encoded: &str) -> std::option::Option<std::string::String> {
  let mut out = std::string::String::new();
  let mut rest = encoded.chars();
  while let std::option::Option::Some(ch) = rest.next() {
    if ch != '\\' {
      out.push(ch);
      continue;
    }
    match rest.next()? {
      '\\' => out.push('\\'),
      'n' => out.push('\n'),
      'r' => out.push('\r'),
      '/' => out.push('/'),
      'u' => out.push(code_point(&mut rest)?),
      _ => return std::option::Option::None,
    }
  }
  std::option::Option::Some(out)
}

/// The character of `{X}`, the hexadecimal code point after `\u`.
fn code_point(rest: &mut std::str::Chars) -> std::option::Option<char> {
  if rest.next()? != '{' {
    return std::option::Option::None;
  }
  let mut code: u32 = 0;
  let mut digits = 0;
  loop {
    match rest.next()? {
      '}' if digits > 0 => return std::char::from_u32(code),
      digit => {
        code = code.checked_mul(16)?.checked_add(digit.to_digit(16)?)?;
        digits += 1;
      }
    }
  }
}

#[cfg(test)]
mod tests {
  fn lines(texts: &[&str]) -> std::vec::Vec<std::string::String> {
    texts
      .iter()
      .map(|text| std::string::String::from(*text))
      .collect()
  }

  #[test]
  fn the_four_printed_shapes_are_read_back() {
    // Test: a one-line and a several-line comment, block and doc, give their kind and their lines.
    // Justification: these are the only shapes the generator prints; reading them wrongly would make
    // every comment in the corpus disagree, or worse, agree by accident.
    std::assert_eq!(
      super::comment_text(" a b "),
      std::option::Option::Some((false, lines(&["a b"])))
    );
    std::assert_eq!(
      super::comment_text("* a b "),
      std::option::Option::Some((true, lines(&["a b"])))
    );
    std::assert_eq!(
      super::comment_text("\n   * one\n   *\n   * two\n   "),
      std::option::Option::Some((false, lines(&["one", "", "two"])))
    );
    std::assert_eq!(
      super::comment_text("*\n * one\n "),
      std::option::Option::Some((true, lines(&["one"])))
    );
  }

  #[test]
  fn a_one_line_comment_keeps_its_own_spaces_and_may_be_empty() {
    // Test: exactly one space is taken from each end; an empty text prints as two spaces.
    // Justification: the delimiters' padding is the printer's, the rest is the caller's text.
    std::assert_eq!(
      super::comment_text("  a  "),
      std::option::Option::Some((false, lines(&[" a "])))
    );
    std::assert_eq!(
      super::comment_text("  "),
      std::option::Option::Some((false, lines(&[""])))
    );
  }

  #[test]
  fn every_escape_decodes_and_an_unknown_one_is_refused() {
    // Test: the five escapes decode; `\q`, a lone trailing backslash, `\u{}` and a surrogate do not.
    // Justification: the decoded text is what the digest compares with the model's, so a decoder that
    // guesses would hide a printer that wrote the wrong escape.
    std::assert_eq!(
      super::decode("a\\\\b\\nc\\rd*\\/e\\u{3c}f\\u{202e}"),
      std::option::Option::Some(std::string::String::from("a\\b\nc\rd*/e<f\u{202e}"))
    );
    for refused in [
      "\\q",
      "a\\",
      "\\u{}",
      "\\u{d800}",
      "\\u3c",
      "\\u{3c",
      "\\u{zz}",
    ] {
      std::assert_eq!(
        super::decode(refused),
        std::option::Option::None,
        "{refused:?}"
      );
    }
  }

  #[test]
  fn another_shape_is_not_a_comment_the_generator_printed() {
    // Test: no padding, a several-line comment with text on its first or last line, or a row with no
    // star, is `None`.
    // Justification: a comment the printer did not write must show as a difference, never be read
    // leniently into one it could have written.
    for refused in [
      "a",
      " a",
      "a ",
      "\n a\n ",
      " a\n * b\n ",
      "\n * a\n b ",
      "\n * a\n*/",
      "\n ** a\n ",
    ] {
      std::assert_eq!(
        super::comment_text(refused),
        std::option::Option::None,
        "{refused:?}"
      );
    }
  }
}
