//! `check_corpus`: run the oracle over every pair in a corpus directory, strictly.
//!
//! The corpus is the generator's own output on disk: `<name>.<kind>.ts` beside `<name>.<kind>.js`.
//! The reader refuses everything that could let a pair escape unchecked: an empty directory, a `.ts`
//! with no `.js` (or the reverse), an unknown kind label, and any file that is not a corpus file. A
//! gate that passes on nothing is no gate, so "nothing here" is an error, not a pass.
//!
//! Revision History
//! - 2026-10-23T08:30:00Z @AI(PRD-875-EXT TW-5): NEW.

/// A refusal about one path.
fn refuse(path: &std::path::Path, reason: &str) -> crate::oracle_error::OracleError {
  crate::oracle_error::OracleError::Corpus {
    file: path.display().to_string(),
    reason: reason.to_string(),
  }
}

/// The `.ts` and the `.js` files of the directory, each sorted. Any other entry is refused.
fn list(
  directory: &std::path::Path,
) -> std::result::Result<
  (
    std::vec::Vec<std::path::PathBuf>,
    std::vec::Vec<std::path::PathBuf>,
  ),
  crate::oracle_error::OracleError,
> {
  let entries = std::fs::read_dir(directory).map_err(|e| refuse(directory, &e.to_string()))?;
  let mut typescript = std::vec::Vec::new();
  let mut javascript = std::vec::Vec::new();
  for entry in entries {
    let path = entry.map_err(|e| refuse(directory, &e.to_string()))?.path();
    match path.extension().and_then(|extension| extension.to_str()) {
      std::option::Option::Some("ts") => typescript.push(path),
      std::option::Option::Some("js") => javascript.push(path),
      _ => return std::result::Result::Err(refuse(&path, "not a .ts or .js corpus file")),
    }
  }
  typescript.sort();
  javascript.sort();
  std::result::Result::Ok((typescript, javascript))
}

/// The pair `<stem>.ts` / `<stem>.js` named by the TypeScript path, checked.
fn check_one(
  typescript: &std::path::Path,
) -> std::result::Result<(), crate::oracle_error::OracleError> {
  let stem_path = typescript.with_extension("");
  let pair = stem_path
    .file_name()
    .and_then(|name| name.to_str())
    .ok_or_else(|| refuse(typescript, "the file name is not UTF-8"))?
    .to_string();
  let label = std::path::Path::new(&pair)
    .extension()
    .and_then(|label| label.to_str())
    .ok_or_else(|| refuse(typescript, "the name has no `<name>.<kind>` stem"))?;
  let kind = crate::source_kind::SourceKind::from_label(label).ok_or_else(|| {
    refuse(
      typescript,
      "the kind label is neither `classic` nor `module`",
    )
  })?;
  let javascript_path = typescript.with_extension("js");
  let ts_text =
    std::fs::read_to_string(typescript).map_err(|e| refuse(typescript, &e.to_string()))?;
  let js_text = std::fs::read_to_string(&javascript_path)
    .map_err(|e| refuse(&javascript_path, &e.to_string()))?;
  crate::check_pair::check_pair(&ts_text, &js_text, kind).map_err(|source| {
    crate::oracle_error::OracleError::InPair {
      pair,
      source: std::boxed::Box::new(source),
    }
  })
}

/// Check every pair under `directory` and return how many were checked. Fails on the first refusal.
pub fn check_corpus(
  directory: &std::path::Path,
) -> std::result::Result<usize, crate::oracle_error::OracleError> {
  let (typescript, javascript) = list(directory)?;
  if typescript.is_empty() && javascript.is_empty() {
    return std::result::Result::Err(crate::oracle_error::OracleError::EmptyCorpus {
      directory: directory.display().to_string(),
    });
  }
  for path in &javascript {
    if !typescript.contains(&path.with_extension("ts")) {
      return std::result::Result::Err(refuse(path, "a .js with no .ts beside it"));
    }
  }
  for path in &typescript {
    if !javascript.contains(&path.with_extension("js")) {
      return std::result::Result::Err(refuse(path, "a .ts with no .js beside it"));
    }
    check_one(path)?;
  }
  std::result::Result::Ok(typescript.len())
}
