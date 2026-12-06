//! Replace-all outside a closed character class: `s.replace(/[^…]/g, () => r)`.
//!
//! The pattern is a `CharClass` const, never a string the program computes, and the replacement is a function's
//! result, so a `$` in it stays literal (the convention `replace` keeps). Each match is one UTF-16 code unit.
//!
//! Revision History
//! - 2026-12-05T21:49:13Z @AI(typewright-v1 19-char-class, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s> crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString> {
  /// `self.replace(/[^…]/g, () => replacement)`: every code unit outside `class` replaced by `replacement`.
  ///
  /// # Errors
  ///
  /// None in practice; `replace` is a fixed member name.
  pub fn replace_all_outside(
    &self,
    class: crate::domain::ts_module::char_class::CharClass,
    replacement: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.class_replace(
      crate::domain::ts_module::regex_literal::RegexLiteral::every_outside(class),
      replacement,
    )
  }

  /// `self.replace(pattern, () => replacement)`.
  fn class_replace(
    &self,
    pattern: crate::domain::ts_module::regex_literal::RegexLiteral,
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
      std::vec![
        crate::domain::ts_module::expr::Expr::Regex(pattern),
        literal
      ],
      replacement.refs(),
    )
  }
}
