//! The corpus a test target hands to the independent verifiers.
//!
//! A fixture that builds a `ScriptArtifact` calls `emit`, which writes the artifact's TypeScript and
//! JavaScript projections side by side under `CARGO_TARGET_TMPDIR/typewright-corpus/` as
//! `<name>.<kind>.ts` and `<name>.<kind>.js` (`<kind>` is `classic` or `module`). The files are the
//! generator's own bytes, unmodified: a verifier reads them and trusts nothing else about the
//! generator, so one fixture builder feeds every verifier (the oracle today, a type checker next) and
//! no fixture is written twice.
//!
//! Shared by the integration targets that include it with `mod corpus;`; cargo does not build this
//! directory as a test target of its own.
//!
//! PRD-875-EXT TW-5. GENERIC ONLY (SQUILLO_BOOK ch15 §478): nothing here names a product or surface.
//!
//! Revision History
//! - 2026-10-23T08:20:00Z @AI(PRD-875-EXT TW-5): NEW.
//! - 2026-10-23T13:35:21Z @AI(PRD-875-EXT TW-1): the package and every path in this file renamed squillo_tsgen -> typewright (name only; no behaviour change).

/// The directory the corpus is written to, under the target directory cargo gives integration tests.
pub fn directory() -> std::path::PathBuf {
  std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("typewright-corpus")
}

/// The kind label a corpus file name carries.
fn label(kind: typewright::domain::artifact::script_kind::ScriptKind) -> &'static str {
  match kind {
    typewright::domain::artifact::script_kind::ScriptKind::Classic => "classic",
    typewright::domain::artifact::script_kind::ScriptKind::Module => "module",
  }
}

/// Write `artifact` as `<name>.<kind>.ts` and `<name>.<kind>.js`, replacing any earlier pair of that
/// name, and return the two paths. `name` is a plain stem: no dot and no path separator, so a pair's
/// file name always splits into exactly name, kind and extension.
pub fn emit(
  name: &str,
  artifact: &typewright::domain::artifact::script_artifact::ScriptArtifact,
) -> std::io::Result<(std::path::PathBuf, std::path::PathBuf)> {
  if name.is_empty() || name.contains(['.', '/', '\\']) {
    return std::result::Result::Err(std::io::Error::new(
      std::io::ErrorKind::InvalidInput,
      "a corpus name is a plain stem: no dot, no path separator",
    ));
  }
  let directory = directory();
  std::fs::create_dir_all(&directory)?;
  let stem = [name, ".", label(artifact.kind())].concat();
  let typescript = directory.join([stem.as_str(), ".ts"].concat());
  let javascript = directory.join([stem.as_str(), ".js"].concat());
  std::fs::write(&typescript, artifact.ts())?;
  std::fs::write(&javascript, artifact.js())?;
  std::result::Result::Ok((typescript, javascript))
}
