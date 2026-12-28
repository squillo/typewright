//! `length`, `slice`, `replace`, `trim`, `starts_with` and `split` on a typed string.
//!
//! `replace` takes a string pattern, never a regular expression, and its replacement is printed as an arrow that
//! returns the text, so the replacement's `$&`, `$1` and `$$` are never read as patterns. `starts_with` and `split`
//! take a string too, never a regular expression or a number, so JavaScript never converts their argument. White
//! space has its own named operations (`whitespace_ops`), each with a pattern the library owns.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T13:33:14Z @AI(typewright-v1 G16-G17 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): `trim`, `starts_with` and `split`, appended LAST; the module doc names them; their tests, appended LAST.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

impl<'s> crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString> {
  /// `self.length`: the number of UTF-16 code units.
  ///
  /// # Errors
  ///
  /// None in practice: the member name is fixed.
  pub fn length(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member(crate::domain::ts_module::host_member::LENGTH)
  }

  /// `self.slice(start, end)`: the code units from `start` up to, not including, `end`.
  ///
  /// # Errors
  ///
  /// None in practice: the member name is fixed.
  pub fn slice(
    &self,
    start: &crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    end: &crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      crate::domain::ts_module::host_member::SLICE,
      std::vec![start.expr().clone(), end.expr().clone()],
      &[start.refs(), end.refs()].concat(),
    )
  }

  /// `self.replace(pattern, () => replacement)`: the string with the first occurrence of `pattern` replaced by
  /// `replacement`, character for character.
  ///
  /// # Errors
  ///
  /// None in practice: the member name is fixed.
  pub fn replace(
    &self,
    pattern: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    replacement: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    let literal = crate::domain::ts_module::expr::Expr::value_arrow(
      std::vec::Vec::new(),
      std::option::Option::None,
      replacement.expr().clone(),
    );
    self.call_method(
      "replace",
      std::vec![pattern.expr().clone(), literal],
      &[pattern.refs(), replacement.refs()].concat(),
    )
  }

  /// `self.trim()`: the string without the white space at either end.
  ///
  /// White space is ECMAScript's WhiteSpace and LineTerminator: tab, vertical tab, form feed, space, U+00A0, U+FEFF,
  /// every other Unicode space separator (U+3000 among them), line feed, carriage return, U+2028 and U+2029. It is the
  /// set `\s` matches, so `whitespace_ops` and `trim` agree; U+200B, a zero-width space, is not in it. The receiver
  /// prints grouped where a member access needs it. The value reads what `self` reads.
  pub fn trim(&self) -> crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::method_call(
        self.expr().clone(),
        crate::domain::ts_module::member_name::MemberName::fixed("trim"),
        std::vec::Vec::new(),
      ),
      self.refs().to_vec(),
    )
  }

  /// `self.startsWith(prefix)`: whether `self` begins with `prefix`, as a `boolean`.
  ///
  /// `prefix` is a string, so JavaScript never converts it: lib.es2015.core.d.ts takes a `string` there, a number
  /// would be turned into its text first, and a regular expression would throw a `TypeError`. The two are compared
  /// code unit by code unit, with no case folding and no normalization, and an empty `prefix` begins every string.
  /// The position argument is not offered. The value reads every declaration either operand reads, `self`'s first.
  pub fn starts_with(
    &self,
    prefix: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
  ) -> crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::method_call(
        self.expr().clone(),
        crate::domain::ts_module::member_name::MemberName::fixed("startsWith"),
        std::vec![prefix.expr().clone()],
      ),
      [self.refs(), prefix.refs()].concat(),
    )
  }

  /// `self.split(separator)`: the parts of `self` between the occurrences of `separator`, as a `string[]`.
  ///
  /// `separator` is a string, never a regular expression, so it is matched character for character (white space
  /// has `split_whitespace`). A separator that does not occur gives `[self]`, so the empty string gives `['']`; a
  /// separator at the start or the end gives an empty first or last part; and an empty separator splits `self` into
  /// its UTF-16 code units, so a character outside the Basic Multilingual Plane comes apart into its two surrogates,
  /// and `''` split by `''` is `[]`. The limit argument is not offered. The value reads every declaration either
  /// operand reads, `self`'s first.
  pub fn split(
    &self,
    separator: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
  ) -> crate::rust::ex::Ex<'s, crate::rust::ts_array::TsArray<crate::rust::ts_string::TsString>> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::method_call(
        self.expr().clone(),
        crate::domain::ts_module::member_name::MemberName::fixed("split"),
        std::vec![separator.expr().clone()],
      ),
      [self.refs(), separator.refs()].concat(),
    )
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn length_slice_and_replace_print_and_the_replacement_is_an_arrow()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `'abc'.length`, `'abc'.slice(1, 2)` and `'a-b'.replace('-', () => '$&')` print as written.
    // Justification: a replacement string would be read for `$` patterns; the arrow form returns it as text.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let text = b.string("abc");
        b.constant("size", &text.length()?)?;
        let one = b.number(1.0);
        let two = b.number(2.0);
        b.constant("part", &text.slice(&one, &two)?)?;
        let dashed = b.string("a-b");
        let dash = b.string("-");
        let pattern = b.string("$&");
        b.constant("swapped", &dashed.replace(&dash, &pattern)?)
          .map(|_| ())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).js(),
      "(function () {\n  const size = 'abc'.length;\n  const part = 'abc'.slice(1, 2);\n  const swapped = 'a-b'.replace('-', () => '$&');\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn trim_starts_with_and_split_print_calls_on_their_receiver_and_group_a_joined_one()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: on the constants `text` and `comma`, `text.trim()`, `text.startsWith(comma)` and `text.split(comma)` print
    // as written, the receiver before the dot and the argument in the call; a joined receiver prints
    // `(' ' + text).trim()`, `(' ' + text).startsWith(' ')` and `(' ' + text).split(',')`; and a chain prints
    // `text.trim().split(',')`. The audit projection types the test `boolean` and the parts `string[]`.
    // Justification: swapping the receiver and the argument asks the other question; a member access binds tighter than
    // `+`, so without its parentheses `' ' + text.trim()` would trim only `text` and the printed program would compute
    // something the builder never built; and the types are what the TypeScript checker holds the consumer to.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let text = b.constant("text", &b.string(" a,b "))?;
        let comma = b.constant("comma", &b.string(","))?;
        b.constant("trimmed", &text.trim())?;
        b.constant("opens", &text.starts_with(&comma))?;
        b.constant("parts", &text.split(&comma))?;
        let joined = b.string(" ").concat(&text);
        b.constant("joined_trim", &joined.trim())?;
        b.constant("joined_opens", &joined.starts_with(&b.string(" ")))?;
        b.constant("joined_parts", &joined.split(&b.string(",")))?;
        b.constant("words", &text.trim().split(&b.string(",")))?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    std::assert_eq!(
      artifact.js(),
      "(function () {\n  const text = ' a,b ';\n  const comma = ',';\n  const trimmed = text.trim();\n  const opens = text.startsWith(comma);\n  const parts = text.split(comma);\n  const joined_trim = (' ' + text).trim();\n  const joined_opens = (' ' + text).startsWith(' ');\n  const joined_parts = (' ' + text).split(',');\n  const words = text.trim().split(',');\n})();\n"
    );
    std::assert_eq!(artifact.ts(), artifact.js());
    std::assert_eq!(
      artifact.audit_ts(),
      "(function () {\n  const text: string = ' a,b ';\n  const comma: string = ',';\n  const trimmed: string = text.trim();\n  const opens: boolean = text.startsWith(comma);\n  const parts: string[] = text.split(comma);\n  const joined_trim: string = (' ' + text).trim();\n  const joined_opens: boolean = (' ' + text).startsWith(' ');\n  const joined_parts: string[] = (' ' + text).split(',');\n  const words: string[] = text.trim().split(',');\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn trim_starts_with_and_split_keep_the_reads_of_their_receiver_and_their_argument() {
    // Test: a trim, a test and a split built in an `if` body from that body's `inner`, kept and declared after the
    // body closed, are each `OutOfScope` naming `inner`: the trim of `inner`, and the test and the split whether
    // `inner` is the receiver or the argument.
    // Justification: each value prints its receiver and its argument, so it carries their reads to every statement it
    // reaches; a value that dropped one would let a statement outside the body print a name it cannot see.
    for case in 0..5 {
      let built = crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          let mut trimmed = std::option::Option::None;
          let mut held = std::option::Option::None;
          let mut parts = std::option::Option::None;
          b.if_(&b.boolean(true), |inner| {
            let read = inner.constant("inner", &inner.string("x"))?;
            let plain = inner.string("y");
            match case {
              0 => trimmed = std::option::Option::Some(read.trim()),
              1 => held = std::option::Option::Some(read.starts_with(&plain)),
              2 => held = std::option::Option::Some(plain.starts_with(&read)),
              3 => parts = std::option::Option::Some(read.split(&plain)),
              _ => parts = std::option::Option::Some(plain.split(&read)),
            }
            std::result::Result::Ok(())
          })?;
          if let std::option::Option::Some(trimmed) = trimmed {
            b.constant("trimmed", &trimmed)?;
          }
          if let std::option::Option::Some(held) = held {
            b.constant("held", &held)?;
          }
          if let std::option::Option::Some(parts) = parts {
            b.constant("parts", &parts)?;
          }
          std::result::Result::Ok(())
        },
      );
      std::assert_eq!(
        built.err(),
        std::option::Option::Some(crate::error::build_error::BuildError::OutOfScope {
          ident: std::string::String::from("inner"),
        }),
        "case {case}"
      );
    }
  }
}
