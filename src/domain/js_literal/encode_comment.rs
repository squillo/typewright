//! THE ONE COMMENT ENCODER: caller text as the body of one JavaScript block comment, on one line.
//!
//! A comment is the one place besides a string literal where caller text reaches the output, and the
//! string encoder does not cover it: a comment has no quote to close, it ends at `*/`. This is the
//! second, equally closed door (the design book ch15 §527 "The one encoder"; canon 151 obligation 4).
//! It is TOTAL: it never refuses, it neutralises. Per character, in this order:
//!
//! - `\` is `\\`, so the escapes below can never be confused with text that already spelled one, and
//!   two different inputs never print the same body;
//! - LF and CR are `\n` and `\r`, and every other line terminator or control (the C0 and C1 controls
//!   except TAB, U+007F, U+2028, U+2029) is `\u{X}` with lowercase hex: the body is ONE line, so a
//!   comment's text can never change where automatic semicolon insertion ends a statement;
//! - the bidirectional controls (U+061C, U+200E, U+200F, U+202A to U+202E, U+2066 to U+2069) are
//!   `\u{X}`: a comment is where reordered text hides code from a reviewer;
//! - the `/` of every `*/` is `\/`, so the body never closes its own comment;
//! - a `<` that begins an HTML script-data hazard (`<!--`, `<script`, `</script`, ASCII
//!   case-insensitive, asked of the one scanner) is `\u{3c}`, and the `>` of every `-->` is `\u{3e}`.
//!
//! Everything else is written raw. An escape is NOT interpreted inside a comment: the reader sees
//! `\u{202e}` as six visible characters, which is the point. The node that prints a comment adds the
//! delimiters; this function writes the body only.
//!
//! Revision History
//! - 2026-11-15T00:30:00Z @AI(typewright-v1 TW-11 S1): NEW. The block-comment encoder the owner ruled
//!   ("Encode them for comments"): total, one line, injective.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Lowercase hexadecimal digits, the spelling of every `\u{X}` escape.
const LOWER_HEX_DIGITS: [char; 16] = [
  '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'a', 'b', 'c', 'd', 'e', 'f',
];

/// Appends `text` to `out` as the body of one block comment.
///
/// The appended text holds no line terminator, no control but TAB, no bidirectional control, no `*/`,
/// no HTML script-data hazard and no `-->`.
///
/// ```
/// let mut out = std::string::String::from("/* ");
/// typewright::domain::js_literal::encode_comment::encode_comment_into(&mut out, "ends */ here");
/// out.push_str(" */");
/// std::assert_eq!(out, "/* ends *\\/ here */");
/// ```
pub fn encode_comment_into(out: &mut std::string::String, text: &str) {
  for (index, ch) in text.char_indices() {
    push_char(out, text, index, ch);
  }
}

/// `text` as the body of one block comment (the allocating form of `encode_comment_into`).
///
/// ```
/// std::assert_eq!(
///   typewright::domain::js_literal::encode_comment::encode_comment("a\nb"),
///   "a\\nb"
/// );
/// ```
pub fn encode_comment(text: &str) -> std::string::String {
  let mut out = std::string::String::with_capacity(text.len());
  encode_comment_into(&mut out, text);
  out
}

/// Appends the encoded form of the one character `ch`, found at byte `index` of `text`.
fn push_char(out: &mut std::string::String, text: &str, index: usize, ch: char) {
  match ch {
    '\\' => out.push_str("\\\\"),
    '\n' => out.push_str("\\n"),
    '\r' => out.push_str("\\r"),
    '\t' => out.push('\t'),
    '/' if follows(text, index, "*") => out.push_str("\\/"),
    '>' if follows(text, index, "--") => push_code_point_escape(out, ch),
    '<' if begins_hazard(text, index) => push_code_point_escape(out, ch),
    hidden if is_hidden(hidden) => push_code_point_escape(out, hidden),
    other => out.push(other),
  }
}

/// Whether the text before byte `index` ends with `before`.
fn follows(text: &str, index: usize, before: &str) -> bool {
  text.get(..index).is_some_and(|head| head.ends_with(before))
}

/// Whether the `<` at byte `index` of `text` begins an HTML script-data hazard.
fn begins_hazard(text: &str, index: usize) -> bool {
  text.get(index..).is_some_and(|rest| {
    crate::domain::js_literal::script_data_hazard::ScriptDataHazard::starting_at(rest).is_some()
  })
}

/// Whether `ch` must never appear raw: a control, a line or paragraph separator, or a bidirectional
/// control.
fn is_hidden(ch: char) -> bool {
  ch.is_control()
    || std::matches!(
      ch,
      '\u{2028}'
        | '\u{2029}'
        | '\u{061c}'
        | '\u{200e}'
        | '\u{200f}'
        | '\u{202a}'..='\u{202e}'
        | '\u{2066}'..='\u{2069}'
    )
}

/// Appends `\u{X}`, the code point of `ch` in lowercase hex with no leading zero.
fn push_code_point_escape(out: &mut std::string::String, ch: char) {
  let code = u32::from(ch);
  out.push_str("\\u{");
  let digits = (1..=8)
    .rev()
    .map(|place| (code >> ((place - 1) * 4)) & 0xf)
    .skip_while(|digit| *digit == 0);
  let mut wrote = false;
  for digit in digits {
    out.push(LOWER_HEX_DIGITS[digit as usize]);
    wrote = true;
  }
  if !wrote {
    out.push('0');
  }
  out.push('}');
}

#[cfg(test)]
mod tests {
  #[test]
  fn plain_text_is_written_unchanged() {
    // Test: text with nothing to neutralise, non-ASCII and TAB included, prints byte for byte.
    // Justification: an encoder that rewrites harmless text makes every comment unreadable.
    let text = "returns the caf\u{e9} total\t(in cents) 2 * 3 / 100 -- <b> ok";
    std::assert_eq!(super::encode_comment(text), text);
  }

  #[test]
  fn the_closer_is_broken_and_the_backslash_is_doubled() {
    // Test: `*/` prints as `*\/`; a text that already spelled `*\/` prints differently.
    // Justification: `*/` ends the comment and turns the rest of the text into code; without the
    // doubled backslash the two inputs would print the same body.
    std::assert_eq!(super::encode_comment("a */ b"), "a *\\/ b");
    std::assert_eq!(super::encode_comment("a *\\/ b"), "a *\\\\/ b");
    std::assert_eq!(super::encode_comment("**/"), "**\\/");
    std::assert_eq!(super::encode_comment("/*/"), "/*\\/");
  }

  #[test]
  fn every_line_terminator_is_spelled_out() {
    // Test: LF, CR, U+2028 and U+2029 never reach the output raw.
    // Justification: a block comment that holds a line terminator counts as one for automatic
    // semicolon insertion, so raw text could change where the statement before it ends.
    std::assert_eq!(
      super::encode_comment("a\nb\rc\u{2028}d\u{2029}e"),
      "a\\nb\\rc\\u{2028}d\\u{2029}e"
    );
  }

  #[test]
  fn the_script_data_hazards_and_the_html_comment_closer_are_broken() {
    // Test: each hazard's `<`, in any ASCII case, and the `>` of `-->` are escaped; near-misses are not.
    // Justification: the HTML tokenizer, not the JavaScript parser, decides where an inline script
    // ends, and it reads inside comments.
    std::assert_eq!(super::encode_comment("</script>"), "\\u{3c}/script>");
    std::assert_eq!(super::encode_comment("</SCRIPT"), "\\u{3c}/SCRIPT");
    std::assert_eq!(super::encode_comment("<ScRiPt"), "\\u{3c}ScRiPt");
    std::assert_eq!(
      super::encode_comment("<!-- x -->"),
      "\\u{3c}!-- x --\\u{3e}"
    );
    std::assert_eq!(super::encode_comment("</span> a -> b"), "</span> a -> b");
  }

  #[test]
  fn controls_and_bidirectional_controls_are_made_visible() {
    // Test: NUL, DEL, a C1 control and each bidirectional control print as `\u{X}`.
    // Justification: a right-to-left override in a comment shows a reviewer different text from the
    // text the parser reads.
    std::assert_eq!(super::encode_comment("\u{0}"), "\\u{0}");
    std::assert_eq!(super::encode_comment("\u{7f}\u{85}"), "\\u{7f}\\u{85}");
    std::assert_eq!(
      super::encode_comment("\u{202e}x\u{2066}y\u{200f}z\u{61c}w\u{200e}"),
      "\\u{202e}x\\u{2066}y\\u{200f}z\\u{61c}w\\u{200e}"
    );
  }

  #[test]
  fn the_writer_form_appends_without_disturbing_the_buffer() {
    // Test: the writer form appends after existing text and adds no delimiter of its own.
    // Justification: the printer owns the delimiters and writes many comments into one buffer.
    let mut out = std::string::String::from("/* ");
    super::encode_comment_into(&mut out, "x");
    std::assert_eq!(out, "/* x");
  }
}
