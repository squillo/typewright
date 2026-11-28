//! The generator-owned lexical bindings shared by the two identifier checks.
//!
//! Revision History
//! - 2026-11-28T21:14:17Z @AI(PRD-875-EXT CRIT-1, on Scott's ruling "we NEVER hardcord a vendor into typewright"): NEW. Reserve the three generator-owned lexical bindings.

/// A binding the printer or a typed sink may introduce. The public identifier constructors refuse each one.
#[derive(Clone, Copy)]
pub(crate) enum GeneratorName {
  Html,
  ScriptPolicy,
  ScriptElement,
}

impl GeneratorName {
  pub(crate) const fn text(self) -> &'static str {
    match self {
      Self::Html => crate::domain::js_literal::trusted_html_wrapper::TRUSTED_HTML_WRAPPER,
      Self::ScriptPolicy => "typewright$scriptPolicy",
      Self::ScriptElement => "typewright$script",
    }
  }

  pub(crate) fn reserved(text: &str) -> bool {
    [Self::Html, Self::ScriptPolicy, Self::ScriptElement]
      .iter()
      .any(|name| name.text() == text)
  }
}
