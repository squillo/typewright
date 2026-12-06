//! THE ONE ENCODER, writer form: append one quoted JavaScript string literal to an output buffer.
//!
//! typewright-v1 plan D5, the design book ch15 §527 "The one encoder". Per character, in this order: `\` and
//! the active style's quote are backslash-escaped; LF, CR, TAB, BS and FF take their short escapes;
//! every other C0 control (U+0000-U+001F) is `\u00XX` with lowercase hex; U+2028 and U+2029 are
//! `\u2028` and `\u2029`; a `<` that begins an HTML script-data hazard (`<!--`, `<script`, `</script`,
//! ASCII case-insensitive) is `\u003c`; in `Template`, the `$` of every `${` is `\$`. Everything else
//! is written raw. That is exactly `serde_json`'s escape set plus the hazards and the two line
//! separators, so `Double` output on hazard-free text equals `serde_json::to_string`.
//!
//! Revision History
//! - 2026-10-15T01:40:00Z @AI(typewright-v1 W0-A): NEW. The one encoder (writer form).
//! - 2026-10-23T13:35:21Z @AI(typewright-v1 TW-1): the package and every path in this file renamed the predecessor generator -> typewright (name only; no behaviour change).
//! - 2026-11-17T01:00:00Z @AI(typewright-v1 TW-11 L3): `encode_template_text_into`, the `Template` style's encoding with no quote, for the text parts of a template literal with holes.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Lowercase hexadecimal digits, the spelling `serde_json` writes in a `\u00XX` escape.
const LOWER_HEX_DIGITS: [char; 16] = [
  '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'a', 'b', 'c', 'd', 'e', 'f',
];

/// Appends `value` to `out` as one quoted JavaScript string literal in `style`.
///
/// The literal is a single line, never contains a raw HTML script-data hazard, U+2028, U+2029, a C0
/// control or an unescaped quote of its own style, and evaluates in JavaScript to exactly `value`.
///
/// ```
/// let mut out = std::string::String::from("x = ");
/// typewright::domain::js_literal::encode_into::encode_into(
///   &mut out,
///   "it's",
///   typewright::domain::js_literal::quote_style::QuoteStyle::Single,
/// );
/// std::assert_eq!(out, "x = 'it\\'s'");
/// ```
pub fn encode_into(
  out: &mut std::string::String,
  value: &str,
  style: crate::domain::js_literal::quote_style::QuoteStyle,
) {
  let quote = crate::domain::js_literal::quote_style::QuoteStyle::quote_char(style);
  out.push(quote);
  for (index, ch) in value.char_indices() {
    push_char(out, value, index, ch, style);
  }
  out.push(quote);
}

/// Appends `value` as the TEXT of a template literal, between its backticks or beside a `${ }` hole: the
/// `Template` style's encoding with no quote written. The text never ends the literal, never opens a hole of
/// its own, and is one line.
///
/// ```
/// let mut out = std::string::String::new();
/// typewright::domain::js_literal::encode_into::encode_template_text_into(&mut out, "a`b${c");
/// std::assert_eq!(out, "a\\`b\\${c");
/// ```
pub fn encode_template_text_into(out: &mut std::string::String, value: &str) {
  for (index, ch) in value.char_indices() {
    push_char(
      out,
      value,
      index,
      ch,
      crate::domain::js_literal::quote_style::QuoteStyle::Template,
    );
  }
}

/// Appends the encoded form of the one character `ch`, found at byte `index` of `value`.
fn push_char(
  out: &mut std::string::String,
  value: &str,
  index: usize,
  ch: char,
  style: crate::domain::js_literal::quote_style::QuoteStyle,
) {
  match ch {
    '\\' => out.push_str("\\\\"),
    '\n' => out.push_str("\\n"),
    '\r' => out.push_str("\\r"),
    '\t' => out.push_str("\\t"),
    '\u{8}' => out.push_str("\\b"),
    '\u{c}' => out.push_str("\\f"),
    '\u{2028}' => out.push_str("\\u2028"),
    '\u{2029}' => out.push_str("\\u2029"),
    '<' if begins_hazard(value, index) => out.push_str("\\u003c"),
    '$' if opens_substitution(value, index, style) => out.push_str("\\$"),
    control if control < '\u{20}' => push_control_escape(out, control),
    quote if quote == crate::domain::js_literal::quote_style::QuoteStyle::quote_char(style) => {
      out.push('\\');
      out.push(quote);
    }
    other => out.push(other),
  }
}

/// Whether the `<` at byte `index` of `value` begins an HTML script-data hazard.
fn begins_hazard(value: &str, index: usize) -> bool {
  match value.get(index..) {
    std::option::Option::Some(rest) => {
      crate::domain::js_literal::script_data_hazard::ScriptDataHazard::starting_at(rest).is_some()
    }
    std::option::Option::None => false,
  }
}

/// Whether the `$` at byte `index` of `value` opens a `${` substitution in a template literal.
fn opens_substitution(
  value: &str,
  index: usize,
  style: crate::domain::js_literal::quote_style::QuoteStyle,
) -> bool {
  style == crate::domain::js_literal::quote_style::QuoteStyle::Template
    && value
      .get(index + 1..)
      .is_some_and(|rest| rest.starts_with('{'))
}

/// Appends `\u00XX` (lowercase hex) for a C0 control character.
fn push_control_escape(out: &mut std::string::String, control: char) {
  let code = u32::from(control);
  out.push_str("\\u00");
  out.push(LOWER_HEX_DIGITS[((code >> 4) & 0xf) as usize]);
  out.push(LOWER_HEX_DIGITS[(code & 0xf) as usize]);
}

#[cfg(test)]
mod tests {
  fn encoded(
    value: &str,
    style: crate::domain::js_literal::quote_style::QuoteStyle,
  ) -> std::string::String {
    let mut out = std::string::String::new();
    super::encode_into(&mut out, value, style);
    out
  }

  #[test]
  fn appends_without_disturbing_the_buffer() {
    // Test: the writer form appends after existing text and adds nothing else.
    // Justification: the printer writes many literals into one buffer.
    let mut out = std::string::String::from("[");
    super::encode_into(
      &mut out,
      "a",
      crate::domain::js_literal::quote_style::QuoteStyle::Double,
    );
    std::assert_eq!(out, "[\"a\"");
  }

  #[test]
  fn each_style_escapes_only_its_own_quote() {
    // Test: the active quote is escaped; the other two quotes are written raw.
    // Justification: an unescaped active quote is a breakout; an escaped inactive one breaks byte identity.
    let text = "'\"`";
    std::assert_eq!(
      encoded(
        text,
        crate::domain::js_literal::quote_style::QuoteStyle::Single
      ),
      "'\\'\"`'"
    );
    std::assert_eq!(
      encoded(
        text,
        crate::domain::js_literal::quote_style::QuoteStyle::Double
      ),
      "\"'\\\"`\""
    );
    std::assert_eq!(
      encoded(
        text,
        crate::domain::js_literal::quote_style::QuoteStyle::Template
      ),
      "`'\"\\``"
    );
  }

  #[test]
  fn the_hazards_are_escaped_by_their_less_than_sign() {
    // Test: each hazard's `<` becomes `\u003c`, in any ASCII case; a plain closing tag does not.
    // Justification: D5's narrow rule; '</span>' must print byte for byte.
    let double = crate::domain::js_literal::quote_style::QuoteStyle::Double;
    std::assert_eq!(encoded("</script>", double), "\"\\u003c/script>\"");
    std::assert_eq!(encoded("</SCRIPT ", double), "\"\\u003c/SCRIPT \"");
    std::assert_eq!(encoded("<script", double), "\"\\u003cscript\"");
    std::assert_eq!(encoded("<!--", double), "\"\\u003c!--\"");
    std::assert_eq!(encoded("</span>", double), "\"</span>\"");
    std::assert_eq!(encoded("<<script", double), "\"<\\u003cscript\"");
  }

  #[test]
  fn controls_and_line_separators_are_escaped() {
    // Test: short escapes, `\u00XX` lowercase for other C0 controls, and both line separators.
    // Justification: a raw line terminator ends a classic string literal; U+2028/9 are line terminators.
    let double = crate::domain::js_literal::quote_style::QuoteStyle::Double;
    std::assert_eq!(encoded("\n\r\t\u{8}\u{c}", double), "\"\\n\\r\\t\\b\\f\"");
    std::assert_eq!(
      encoded("\u{0}\u{1f}\u{b}", double),
      "\"\\u0000\\u001f\\u000b\""
    );
    std::assert_eq!(encoded("\u{2028}\u{2029}", double), "\"\\u2028\\u2029\"");
    std::assert_eq!(encoded("\\", double), "\"\\\\\"");
    std::assert_eq!(encoded("\u{7f}\u{e9}", double), "\"\u{7f}\u{e9}\"");
  }

  #[test]
  fn template_escapes_only_the_dollar_of_a_substitution() {
    // Test: `${` loses its power; a lone `$` and a `{` alone stay raw.
    // Justification: a template literal must never interpolate caller data.
    let template = crate::domain::js_literal::quote_style::QuoteStyle::Template;
    std::assert_eq!(encoded("${x}", template), "`\\${x}`");
    std::assert_eq!(encoded("$ {", template), "`$ {`");
    std::assert_eq!(encoded("a$", template), "`a$`");
    let single = crate::domain::js_literal::quote_style::QuoteStyle::Single;
    std::assert_eq!(encoded("${x}", single), "'${x}'");
  }
}
