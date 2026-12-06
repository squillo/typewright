//! `length`, `slice` and `replace` on a typed string.
//!
//! `replace` takes a string pattern, never a regular expression, and its replacement is printed as an arrow that
//! returns the text, so the replacement's `$&`, `$1` and `$$` are never read as patterns.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
      crate::domain::compile_native::compile_native(&module).js(),
      "(function () {\n  const size = 'abc'.length;\n  const part = 'abc'.slice(1, 2);\n  const swapped = 'a-b'.replace('-', () => '$&');\n})();\n"
    );
    std::result::Result::Ok(())
  }
}
