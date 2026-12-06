//! `check_digest`: does each printed projection parse to the tree of the model it was printed from?
//!
//! For each projection, oxc's digest of the printed text (`digest`) must equal the generator's digest of
//! the model (read from the pair's `.digest` file). Equality means the printer neither dropped, added nor
//! rearranged anything the grammar covers; a difference is `OracleError::DigestMismatch`, naming the
//! projection and the byte where the two diverge. This is the ladder's R3 lowering check: the part the
//! parse-clean and erasure checks cannot see, because a program that parses and erases consistently can
//! still be a different program than the one built.
//!
//! Revision History
//! - 2026-10-23T22:35:00Z @AI(typewright-v1 P2): NEW.
//! - 2026-11-29T19:25:07Z @AI(typewright-v1 TW-4 audit projection, per the PRD's §3.6 "The audit projection" and §3.2 "derived, never supplied"): share the structural mismatch diagnostic.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `Ok` when both projections' digests equal the model's.
pub fn check_digest(
  typescript: &str,
  javascript: &str,
  kind: crate::source_kind::SourceKind,
  digest_text: &str,
) -> std::result::Result<(), crate::oracle_error::OracleError> {
  let (model_typescript, model_javascript) = crate::digest_file::digest_file(digest_text)?;
  compare(
    typescript,
    crate::language::Language::TypeScript,
    kind,
    &model_typescript,
  )?;
  compare(
    javascript,
    crate::language::Language::JavaScript,
    kind,
    &model_javascript,
  )
}

/// One projection against the model's digest of it.
fn compare(
  text: &str,
  language: crate::language::Language,
  kind: crate::source_kind::SourceKind,
  expected: &str,
) -> std::result::Result<(), crate::oracle_error::OracleError> {
  let found = crate::digest::digest(text, language, kind)?;
  compare_digests(found, expected, language)
}

/// Compare two digests and report the first differing byte.
pub(crate) fn compare_digests(
  found: std::string::String,
  expected: &str,
  language: crate::language::Language,
) -> std::result::Result<(), crate::oracle_error::OracleError> {
  if found == expected {
    return std::result::Result::Ok(());
  }
  let first_difference = found
    .bytes()
    .zip(expected.bytes())
    .position(|(left, right)| left != right)
    .unwrap_or_else(|| found.len().min(expected.len()));
  std::result::Result::Err(crate::oracle_error::OracleError::DigestMismatch {
    language,
    expected: std::string::String::from(expected),
    found,
    first_difference,
  })
}
