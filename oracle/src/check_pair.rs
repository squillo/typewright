//! `check_pair`: the oracle's verdict on one generated TypeScript/JavaScript pair.
//!
//! Three checks, in order, and the first failure is the answer: the TypeScript parses clean, the
//! JavaScript parses clean, and oxc's strip of the TypeScript prints exactly what oxc prints for the
//! JavaScript. A JavaScript that kept an annotation fails the second; a JavaScript that dropped or
//! changed a statement fails the third.
//!
//! Revision History
//! - 2026-10-23T08:30:00Z @AI(typewright-v1 TW-5): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `Ok` when the pair passes all three checks.
pub fn check_pair(
  typescript: &str,
  javascript: &str,
  kind: crate::source_kind::SourceKind,
) -> std::result::Result<(), crate::oracle_error::OracleError> {
  crate::parse_clean::parse_clean(typescript, crate::language::Language::TypeScript, kind)?;
  crate::parse_clean::parse_clean(javascript, crate::language::Language::JavaScript, kind)?;
  let erased = crate::erase::erase(typescript, kind)?;
  let normalised = crate::normalise::normalise_js(javascript, kind)?;
  if erased == normalised {
    std::result::Result::Ok(())
  } else {
    std::result::Result::Err(crate::oracle_error::OracleError::Mismatch {
      erased,
      javascript: normalised,
    })
  }
}
