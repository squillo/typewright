//! `ScriptWriter`: the one typed writer under the printer, and the home of the token-boundary rule.
//!
//! The printer never appends text itself. It hands the writer TYPED pieces: a `Token`, a DOM
//! interface name or the list separator from a closed table, a checked `JsIdent` or `MemberName`, a
//! string value (written through the one encoder), a number, a space, a newline, an indent level. No
//! caller text reaches the output verbatim: every byte is a closed table's spelling, a checked name,
//! encoder output or a number's digits (the design book ch15 §527: no node prints caller text
//! verbatim).
//!
//! THE TOKEN-BOUNDARY RULE (plan D5, CORRECTED 2026-10-15). Before each piece the writer looks at
//! the last characters already written and the piece's first character, and writes one space when
//! gluing them would form a different token or an HTML-significant sequence:
//! - `<` before `!`, `/` or an ASCII letter (so `<!--`, `</script` and `<script` never form across
//!   a boundary; in a classic script `<!--` opens an Annex B HTML-like comment);
//! - `--` before `>` (so `-->` never forms; Annex B again);
//! - `-` before `-` and `+` before `+` (so two signs never become a decrement or an increment);
//! - `/` before `/` or `*` (so a division or a regular expression never opens a comment);
//! - an identifier character before an identifier character (so two words never fuse).
//!
//! Inside a piece nothing can form: tokens carry no `<` (proven in `token`), names are ASCII word
//! characters, digits are digits, and the encoder escapes every hazard inside a literal.
//! Crate-private: only the printer writes, so the one printer stays the one printer.
//!
//! Revision History
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   NEW as `writer.rs`. `ScriptWriter` with typed pieces, indentation, and the token-boundary rule.
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial, review fix): RENAMED to `script_writer.rs`, a
//!   file named for its item. Code unchanged; the docs name the DOM interface table as a `fixed`
//!   source (the type printer's inline names moved there).
//! - 2026-10-24T00:40:00Z @AI(typewright-v1 P2): `mark`, `begins_with_since` and `parenthesize_since`: a
//!   statement printer can ask whether what it just wrote begins with a given character and, if that is a
//!   hazard, wrap it. Found by the generated-program check (`tests/printer_roundtrip.rs`): a statement
//!   LED by an object literal but not equal to one (`{}.b;`) printed as a block.
//! - 2026-11-01T18:28:22Z @AI(typewright-v1 P11 step A1, step 10): `spaced(token)`, a token with one space on each side, for the ten
//!   printer sites that open-coded `space, token, space`; `space` already never doubles or leads a line, so no byte moves.
//! - 2026-11-15T02:05:00Z @AI(typewright-v1 TW-11 S1, L11): `comment_line`, the only way caller text reaches a comment: through the one comment encoder.
//! - 2026-11-17T01:00:00Z @AI(typewright-v1 TW-11 L3): the four template writers (`template_start`, `template_hole`, `template_resume`, `template_end`) and one boundary rule: a word character before a backtick is spaced, so a template is never tagged.
//! - 2026-11-18T14:32:00Z @AI(typewright-v1 TW-11, Unicode names, on the owner's ruling "A name enum per position"): `name`, which writes a `js_literal::name::Name` (a binding's or a read's) as its text.
//! - 2026-11-18T19:40:00Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's rulings "Always" and "Per-script, closure-held"): `declare_wrapper`, `wrapper_in_scope`, `note_sink` and `sinks_printed`, the state the Trusted Types prelude needs; no printed byte changes.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-28T22:27:14Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): separate adjacent Unicode identifier characters at token boundaries.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The printer's output buffer and position.
#[derive(Debug)]
pub(crate) struct ScriptWriter {
  /// The script text so far.
  out: std::string::String,
  /// The style: the literal quote and the indent unit.
  style: crate::domain::ts_module::print_style::PrintStyle,
  /// The current indent level.
  depth: usize,
  /// True when nothing has been written on the current line yet (it still owes its indent).
  line_start: bool,
  /// True when the script's Trusted Types wrapper is declared at its top, so a sink write calls it by name.
  wrapper_in_scope: bool,
  /// How many HTML sink writes have been printed.
  sinks_printed: usize,
}

impl ScriptWriter {
  /// An empty writer at indent level zero.
  pub(crate) fn new(style: crate::domain::ts_module::print_style::PrintStyle) -> ScriptWriter {
    ScriptWriter {
      out: std::string::String::new(),
      style,
      depth: 0,
      line_start: true,
      wrapper_in_scope: false,
      sinks_printed: 0,
    }
  }

  /// A mark at the START of the next piece, for `begins_with_since` and `parenthesize_since`. The line's
  /// owed indent is written first, so the mark is after the indent and a wrap never touches it.
  pub(crate) fn mark(&mut self) -> usize {
    if self.line_start {
      self.begin('(');
    }
    self.out.len()
  }

  /// Whether the text written since `mark` begins with `first`.
  pub(crate) fn begins_with_since(&self, mark: usize, first: char) -> bool {
    self.out[mark..].starts_with(first)
  }

  /// Wraps everything written since `mark` in parentheses.
  pub(crate) fn parenthesize_since(&mut self, mark: usize) {
    self.out.insert(mark, '(');
    self.out.push(')');
  }

  /// Writes one token from the closed token table.
  pub(crate) fn token(&mut self, token: crate::domain::ts_module::token::Token) {
    self.push(crate::domain::ts_module::token::Token::text(token));
  }

  /// Writes a fixed spelling from a closed table (a `DomInterface` name, the list separator); never
  /// caller text.
  pub(crate) fn fixed(&mut self, text: &'static str) {
    self.push(text);
  }

  /// Writes a checked binding or read name.
  pub(crate) fn ident(&mut self, ident: &crate::domain::js_literal::js_ident::JsIdent) {
    self.push(ident.as_str());
  }

  /// Writes a checked declared or read name, ASCII or Unicode, as its text.
  pub(crate) fn name(&mut self, name: &crate::domain::js_literal::name::Name) {
    self.push(name.as_str());
  }

  /// Writes a checked member name (the part after a `.`).
  pub(crate) fn member_name(&mut self, name: &crate::domain::ts_module::member_name::MemberName) {
    self.push(name.as_str());
  }

  /// Writes `value` as one string literal in the style's quote, through the one encoder.
  pub(crate) fn string_literal(&mut self, value: &str) {
    let quote = crate::domain::ts_module::print_style::PrintStyle::quote_style(self.style);
    self.begin(crate::domain::js_literal::quote_style::QuoteStyle::quote_char(quote));
    crate::domain::js_literal::encode_into::encode_into(&mut self.out, value, quote);
  }

  /// Writes a number: `NaN`, an optional `-`, then `Infinity` or the shortest round-trip digits
  /// (Rust's `Display` for `f64`, which never writes an exponent and parses back to the same value).
  pub(crate) fn number(&mut self, value: f64) {
    if value.is_nan() {
      self.token(crate::domain::ts_module::token::Token::NotANumber);
      return;
    }
    if value.is_sign_negative() {
      self.token(crate::domain::ts_module::token::Token::Minus);
    }
    if value.is_infinite() {
      self.token(crate::domain::ts_module::token::Token::Infinity);
      return;
    }
    let digits = value.abs().to_string();
    self.push(&digits);
  }

  /// Writes one space, unless the line is empty so far or a space was just written.
  pub(crate) fn space(&mut self) {
    if self.line_start || self.out.ends_with(' ') {
      return;
    }
    self.out.push(' ');
  }

  /// Writes `token` with one space on each side: the shape of an infix operator, an assignment, an arrow, the
  /// marks of a conditional, `else`, `|`, `from` and `as`. Each space is the ordinary `space`, so none is
  /// doubled and none starts a line.
  pub(crate) fn spaced(&mut self, token: crate::domain::ts_module::token::Token) {
    self.space();
    self.token(token);
    self.space();
  }

  /// Ends the line; the next piece starts the next line at the current indent level.
  pub(crate) fn newline(&mut self) {
    self.out.push('\n');
    self.line_start = true;
  }

  /// Opens one indent level.
  pub(crate) fn indent(&mut self) {
    self.depth = self.depth.saturating_add(1);
  }

  /// Closes one indent level (never below zero).
  pub(crate) fn dedent(&mut self) {
    self.depth = self.depth.saturating_sub(1);
  }

  /// Opens a template literal: the backtick (after the indent or boundary space any piece gets), then `head`
  /// through the one string encoder's template text form.
  pub(crate) fn template_start(&mut self, head: &str) {
    self.begin('`');
    self.out.push('`');
    crate::domain::js_literal::encode_into::encode_template_text_into(&mut self.out, head);
  }

  /// Opens a hole, `${`. Written with NO boundary space: inside a template a space is text.
  pub(crate) fn template_hole(&mut self) {
    self.out.push_str("${");
  }

  /// Closes a hole, `}`, and writes the text after it.
  pub(crate) fn template_resume(&mut self, text: &str) {
    self.out.push('}');
    crate::domain::js_literal::encode_into::encode_template_text_into(&mut self.out, text);
  }

  /// Closes a template literal.
  pub(crate) fn template_end(&mut self) {
    self.out.push('`');
  }

  /// Writes one line of a comment: the fixed `open`, then `text` through the one comment encoder, then the
  /// fixed `close`. This is the only way caller text reaches a comment.
  pub(crate) fn comment_line(&mut self, open: &'static str, text: &str, close: &'static str) {
    self.push(open);
    crate::domain::js_literal::encode_comment::encode_comment_into(&mut self.out, text);
    self.out.push_str(close);
  }

  /// Marks the script's Trusted Types wrapper as declared at its top (`trusted_types_printer`).
  pub(crate) fn declare_wrapper(&mut self) {
    self.wrapper_in_scope = true;
  }

  /// Whether the Trusted Types wrapper is declared at the script's top; when not, each sink write declares its
  /// own in a block.
  pub(crate) fn wrapper_in_scope(&self) -> bool {
    self.wrapper_in_scope
  }

  /// Counts one printed HTML sink write.
  pub(crate) fn note_sink(&mut self) {
    self.sinks_printed += 1;
  }

  /// How many HTML sink writes have been printed.
  pub(crate) fn sinks_printed(&self) -> usize {
    self.sinks_printed
  }

  /// The text written.
  pub(crate) fn finish(self) -> std::string::String {
    self.out
  }

  /// Writes a non-empty piece after its indent or its boundary space.
  fn push(&mut self, text: &str) {
    if let std::option::Option::Some(first) = text.chars().next() {
      self.begin(first);
      self.out.push_str(text);
    }
  }

  /// Prepares to write a piece starting with `first`: the line's indent at a line start, otherwise
  /// the one space the token-boundary rule asks for, if any.
  fn begin(&mut self, first: char) {
    if self.line_start {
      let unit = crate::domain::ts_module::print_style::PrintStyle::indent_unit(self.style);
      for _ in 0..self.depth {
        self.out.push_str(unit);
      }
      self.line_start = false;
      return;
    }
    if needs_space(&self.out, first) {
      self.out.push(' ');
    }
  }
}

/// Whether writing a piece that starts with `next` right after `out` would glue two tokens into a
/// different token or an HTML-significant sequence (the module documentation lists the rule).
fn needs_space(out: &str, next: char) -> bool {
  let mut tail = out.chars().rev();
  let last = match tail.next() {
    std::option::Option::Some(ch) => ch,
    std::option::Option::None => return false,
  };
  if is_word_char(last) && is_word_char(next) {
    return true;
  }
  match (last, next) {
    ('<', '!') | ('<', '/') | ('-', '-') | ('+', '+') | ('/', '/') | ('/', '*') => true,
    ('<', letter) => letter.is_ascii_alphabetic(),
    ('-', '>') => tail.next() == std::option::Option::Some('-'),
    // A name directly before a backtick would TAG the template (call the name with it).
    (word, '`') => is_word_char(word),
    _ => false,
  }
}

/// An identifier character in either validated name form. Dollar is the extra ECMAScript continuation character.
fn is_word_char(ch: char) -> bool {
  unicode_ident::is_xid_continue(ch) || ch == '$'
}

#[cfg(test)]
mod tests {
  /// What a writer holds after writing `pieces` in order on one line, with no explicit space.
  fn glued(pieces: &[&'static str]) -> std::string::String {
    let mut writer =
      super::ScriptWriter::new(crate::domain::ts_module::print_style::PrintStyle::SingleQuote);
    for piece in pieces.iter().copied() {
      writer.fixed(piece);
    }
    writer.finish()
  }

  #[test]
  fn a_name_before_a_backtick_is_spaced_so_a_template_is_never_tagged() {
    // Test: a backtick written after a word character gets one space; after punctuation it gets none.
    // Justification: `name` directly followed by a template is a tagged template, a call of `name`.
    std::assert!(super::needs_space("f", '`'));
    std::assert!(super::needs_space("return", '`'));
    std::assert!(!super::needs_space("(", '`'));
    std::assert!(!super::needs_space("= ", '`'));
  }

  #[test]
  fn html_comment_and_script_sequences_never_form_across_a_boundary() {
    // Test: `<` then `!`, `/` or a letter, and `--` then `>`, each get one space between them;
    // `-` then `>` alone does not.
    // Justification: plan D5 (CORRECTED): in a classic script `<!--` and `-->` are Annex B comments
    // (`a < !--b` must never print as `a<!--b`, nor `x-- > y` as `x-->y`), and `</script` ends an
    // inline script, whatever the tokens around them mean.
    std::assert_eq!(glued(&["a", "<", "!", "--", "b"]), "a< !--b");
    std::assert_eq!(glued(&["x", "--", ">", "y"]), "x-- >y");
    std::assert_eq!(glued(&["<", "/"]), "< /");
    std::assert_eq!(glued(&["<", "script"]), "< script");
    std::assert_eq!(glued(&["<", "S"]), "< S");
    std::assert_eq!(glued(&["-", ">"]), "->");
  }

  #[test]
  fn signs_comments_and_words_never_fuse() {
    // Test: `a - -b`, `a + +b`, `/` `/`, `/` `*` and two words each keep a separating space; the
    // harmless pairs `+-`, `()` and `a(` stay glued.
    // Justification: a fused pair is a different token (a decrement, an increment, a comment, one
    // longer name), so the program would parse into a different tree.
    std::assert_eq!(glued(&["a", "-", "-", "b"]), "a- -b");
    std::assert_eq!(glued(&["a", "+", "+", "b"]), "a+ +b");
    std::assert_eq!(glued(&["/", "/"]), "/ /");
    std::assert_eq!(glued(&["/", "*"]), "/ *");
    std::assert_eq!(glued(&["return", "value"]), "return value");
    std::assert_eq!(glued(&["+", "-"]), "+-");
    std::assert_eq!(glued(&["(", ")"]), "()");
    std::assert_eq!(glued(&["a", "("]), "a(");
  }

  #[test]
  fn an_explicit_space_is_never_doubled() {
    // Test: `a`, space, `-`, space, `-`, `b` prints `a - -b`: the boundary rule adds no second space
    // after an explicit one, and still separates the two signs.
    // Justification: the printer writes explicit spaces around binary operators; the rule must
    // compose with them without moving a byte.
    let mut writer =
      super::ScriptWriter::new(crate::domain::ts_module::print_style::PrintStyle::SingleQuote);
    writer.fixed("a");
    writer.space();
    writer.fixed("-");
    writer.space();
    writer.fixed("-");
    writer.fixed("b");
    std::assert_eq!(writer.finish(), "a - -b");
  }

  #[test]
  fn a_spaced_token_has_one_space_each_side_and_composes_with_explicit_spaces() {
    // Test: `a`, spaced `?`, `b`, an explicit space, spaced `:`, an explicit space, `c`, a newline and a spaced
    // `=>` then `d` prints `a ? b : c` and, on the next line, `=> d`: one space each side, no second space beside
    // an explicit one, and none before a token that starts a line.
    // Justification: ten infix sites (operators, `=`, `=>`, `?`, `:`, `else`, `|`, `from`, `as`) take their
    // spacing from this one method, so the rule that none is doubled and none leads a line is pinned once.
    let style = crate::domain::ts_module::print_style::PrintStyle::SingleQuote;
    let mut writer = super::ScriptWriter::new(style);
    writer.fixed("a");
    writer.spaced(crate::domain::ts_module::token::Token::Question);
    writer.fixed("b");
    writer.space();
    writer.spaced(crate::domain::ts_module::token::Token::Colon);
    writer.space();
    writer.fixed("c");
    writer.newline();
    writer.spaced(crate::domain::ts_module::token::Token::Arrow);
    writer.fixed("d");
    std::assert_eq!(writer.finish(), "a ? b : c\n=> d");
  }

  #[test]
  fn a_line_starts_with_its_indent_and_never_with_a_space() {
    // Test: after a newline at level two the next piece is indented twice; a space requested at a
    // line start or after a space is not written; dedent below zero stays at zero.
    // Justification: the byte pins depend on the indent being the writer's depth and nothing else.
    let style = crate::domain::ts_module::print_style::PrintStyle::SingleQuote;
    let mut writer = super::ScriptWriter::new(style);
    writer.space();
    writer.fixed("a");
    writer.space();
    writer.space();
    writer.indent();
    writer.indent();
    writer.newline();
    writer.space();
    writer.fixed("b");
    writer.dedent();
    writer.dedent();
    writer.dedent();
    writer.newline();
    writer.fixed("c");
    std::assert_eq!(writer.finish(), "a \n    b\nc");
  }

  #[test]
  fn a_mark_is_taken_after_the_owed_indent_and_a_wrap_never_precedes_it() {
    // Test: at level two with an indent owed, `mark` writes the indent and returns the offset after it;
    // `begins_with_since` reads the text after the mark; `parenthesize_since` puts `(` right after the
    // indent and `)` at the end.
    // Justification: the wrap is spliced into the buffer, so a mark taken before the indent was written
    // would put the parenthesis in front of the indentation.
    let style = crate::domain::ts_module::print_style::PrintStyle::SingleQuote;
    let mut writer = super::ScriptWriter::new(style);
    writer.indent();
    writer.indent();
    let mark = writer.mark();
    std::assert_eq!(mark, 4);
    writer.fixed("x");
    std::assert!(writer.begins_with_since(mark, 'x'));
    std::assert!(!writer.begins_with_since(mark, 'y'));
    writer.parenthesize_since(mark);
    std::assert_eq!(writer.finish(), "    (x)");
  }

  #[test]
  fn a_wrap_touches_only_what_was_written_since_its_mark() {
    // Test: text written before the mark, on an earlier line, is left exactly as it was.
    // Justification: `parenthesize_since` must splice at the mark and nowhere else.
    let style = crate::domain::ts_module::print_style::PrintStyle::SingleQuote;
    let mut writer = super::ScriptWriter::new(style);
    writer.fixed("pre");
    writer.newline();
    let mark = writer.mark();
    std::assert_eq!(mark, 4);
    writer.fixed("x");
    writer.fixed(".");
    writer.fixed("y");
    writer.parenthesize_since(mark);
    std::assert_eq!(writer.finish(), "pre\n(x.y)");
  }

  #[test]
  fn a_mark_in_the_middle_of_a_line_writes_nothing() {
    // Test: with a line already started, `mark` returns the current length and changes nothing.
    // Justification: only an owed indent is written by `mark`; it must not add a space or a character.
    let style = crate::domain::ts_module::print_style::PrintStyle::SingleQuote;
    let mut writer = super::ScriptWriter::new(style);
    writer.fixed("a");
    std::assert_eq!(writer.mark(), 1);
    std::assert_eq!(writer.finish(), "a");
  }

  #[test]
  fn a_string_literal_is_exactly_the_encoder_output_in_the_style_quote() {
    // Test: hazards, the style's own quote, a backslash, a newline and the line separators come out
    // as the one encoder writes them, single-quoted.
    // Justification: the writer must never escape on its own (one encoder, plan D5).
    let style = crate::domain::ts_module::print_style::PrintStyle::SingleQuote;
    let value = "it's \\ </script> <!-- \u{2028}\u{2029}\n";
    let mut writer = super::ScriptWriter::new(style);
    writer.string_literal(value);
    let printed = writer.finish();
    std::assert_eq!(
      printed,
      "'it\\'s \\\\ \\u003c/script> \\u003c!-- \\u2028\\u2029\\n'"
    );
    let expected = crate::domain::js_literal::encode::encode(
      value,
      crate::domain::ts_module::print_style::PrintStyle::quote_style(style),
    );
    std::assert_eq!(printed, expected);
  }

  #[test]
  fn numbers_print_shortest_digits_signs_and_global_reads() {
    // Test: finite values print their shortest round-trip digits with no exponent; the sign is a
    // separate `-`; NaN and the infinities print as the two global reads.
    // Justification: the number printer is total over every f64, and its digits must parse back to
    // the same value in JavaScript.
    let cases: [(f64, &str); 9] = [
      (0.0, "0"),
      (1.5, "1.5"),
      (0.1, "0.1"),
      (1e21, "1000000000000000000000"),
      (-2.0, "-2"),
      (-0.0, "-0"),
      (f64::NAN, "NaN"),
      (f64::INFINITY, "Infinity"),
      (f64::NEG_INFINITY, "-Infinity"),
    ];
    for (value, expected) in cases {
      let mut writer =
        super::ScriptWriter::new(crate::domain::ts_module::print_style::PrintStyle::SingleQuote);
      writer.number(value);
      std::assert_eq!(writer.finish(), expected, "{value:?}");
    }
  }

  #[test]
  fn unicode_name_boundaries_separate_words_and_untagged_templates() {
    // Test: a non-ASCII letter, combining continuation, astral letter and dollar all delimit printed words.
    // Justification: joining adjacent name characters merges tokens, and a name touching a backtick tags it.
    std::assert_eq!(glued(&["π", "in", "𐐀"]), "π in 𐐀");
    std::assert_eq!(glued(&["a\u{0305}", "`v`"]), "a\u{0305} `v`");
    std::assert_eq!(glued(&["$", "π"]), "$ π");
  }
}
