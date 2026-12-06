//! The generator-owned lexical bindings shared by the two identifier checks.
//!
//! Revision History
//! - 2026-11-28T21:14:17Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): NEW. Reserve the three generator-owned lexical bindings.
//! - 2026-12-03T21:27:02Z @AI(typewright-v1 G7, on the owner's ruling "typewright$ prefix (Recommended)"): Reserve the helper namespace for generated bindings.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A binding the printer or a typed sink may introduce. The public identifier constructors refuse each one.
#[derive(Clone, Copy)]
pub(crate) enum GeneratorName {
  Html,
  ScriptPolicy,
  ScriptElement,
  DecodeFail,
  DecodeElements,
}

impl GeneratorName {
  pub(crate) const fn text(self) -> &'static str {
    match self {
      Self::Html => crate::domain::js_literal::trusted_html_wrapper::TRUSTED_HTML_WRAPPER,
      Self::ScriptPolicy => "typewright$scriptPolicy",
      Self::ScriptElement => "typewright$script",
      Self::DecodeFail => "typewright$fail",
      Self::DecodeElements => "typewright$elements",
    }
  }

  pub(crate) fn reserved(text: &str) -> bool {
    text.starts_with("typewright$")
  }
}
