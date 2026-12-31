//! `check_corpus`: run the oracle over every pair in a corpus directory, strictly.
//!
//! The corpus is the generator's own output on disk: `<name>.<kind>.ts` beside `<name>.<kind>.js` and
//! `<name>.<kind>.digest`, the generator's structural digest of the MODEL that both were printed from.
//! The reader refuses everything that could let a pair escape unchecked: an empty directory, a `.ts`
//! with no `.js` (or the reverse), an unknown kind label, and any file that is not a corpus file. A
//! gate that passes on nothing is no gate, so "nothing here" is an error, not a pass. The files come in as
//! data, each one's full path to its text (`read_corpus` is the reader that takes them from disk), so every
//! refusal names the path it would name on disk.
//!
//! Revision History
//! - 2026-10-23T08:30:00Z @AI(typewright-v1 TW-5): NEW.
//! - 2026-10-23T22:45:00Z @AI(typewright-v1 P2): a `.digest` file is part of a pair and is REQUIRED beside every
//!   one (a pair with no model digest verifies nothing about the tree, so it is refused, never skipped);
//!   `check_digest` runs after `check_pair`.
//! - 2026-11-16T02:00:00Z @AI(typewright-v1 A2 step E): a pair may carry a `.shipped` marker listing reserved names; such a pair is refused when either projection names one (`reserved_names`). A marker with no pair, or listing nothing, is refused.
//! - 2026-11-18T14:03:00Z @AI(typewright-v1 TW-11 L12, the Svelte oracle): the listing also takes the printed Svelte components (`<name>.ts.svelte`, `<name>.js.svelte`) and their model digests (`<name>.svelte-digest`), which `check_svelte_corpus` checks; `list` and `Listing` are crate-visible for it. `check_corpus` reads pairs only, as before.
//! - 2026-11-20T15:55:39Z @AI(typewright-v1 TW-10 E6, on the owner's rulings "Marker file" and "New audited writer"): a pair may carry a `.environment` marker naming the environment it runs in, for a type checker to choose its library; a marker with no pair, or not exactly one non-blank line, is refused. No type verdict is run.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1, the security landing, on the owner's ruling "One reductive landing first"): after the digest check, each projection's printed text is scanned for a raw script-data hazard or line separator (`check_raw_text`).
//! - 2026-11-29T19:25:08Z @AI(typewright-v1 TW-4 audit projection, per the PRD's §3.6 "The audit projection" and §3.2 "derived, never supplied"): recognize audit siblings and verify their erasure and type-slot digest.
//! - 2026-11-29T21:51:26Z @AI(typewright-v1 the typed-layer label, on the owner's ruling "Typed-layer stems (Recommended)"): a pair may carry a `.layer` marker naming the layer it was built through, the input a type verdict selects by; it is read as the `.environment` marker is: a marker with no pair, or not exactly one non-blank line, is refused. No type verdict is run.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T04:12:25Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)" and "Read fixtures + gate (Recommended)"): `check_corpus` and `list` take the corpus as data (each file's full path to its text) and read nothing from disk, a file's read is a lookup refused by its path when absent, and a `.shipped` marker is one the map holds.

/// A refusal about one path.
fn refuse(path: &std::path::Path, reason: &str) -> crate::oracle_error::OracleError {
  crate::oracle_error::OracleError::Corpus {
    file: path.display().to_string(),
    reason: reason.to_string(),
  }
}

/// The corpus files of a directory, each kind sorted.
pub(crate) struct Listing {
  /// The `.ts` files.
  pub(crate) typescript: std::vec::Vec<std::path::PathBuf>,
  /// The `.js` files.
  pub(crate) javascript: std::vec::Vec<std::path::PathBuf>,
  /// The `.digest` files.
  pub(crate) digests: std::vec::Vec<std::path::PathBuf>,
  /// The `.shipped` markers: a pair that has one is a program meant to ship.
  pub(crate) shipped: std::vec::Vec<std::path::PathBuf>,
  /// The `.svelte` files: the printed components, each projection its own file.
  pub(crate) components: std::vec::Vec<std::path::PathBuf>,
  /// The `.svelte-digest` files: one component's model digests.
  pub(crate) component_digests: std::vec::Vec<std::path::PathBuf>,
  /// The `.environment` markers: a pair that has one names the environment it runs in.
  pub(crate) environments: std::vec::Vec<std::path::PathBuf>,
  /// Audit TypeScript siblings.
  audits: std::vec::Vec<std::path::PathBuf>,
  /// The `.layer` markers: a pair that has one names the layer it was built through.
  pub(crate) layers: std::vec::Vec<std::path::PathBuf>,
}

/// The `.ts`, `.js`, `.digest`, `.shipped`, `.svelte`, `.svelte-digest`, `.environment` and `.layer` files of the
/// directory among `files` (keyed by full path), each sorted. Any other entry of the directory is refused.
pub(crate) fn list(
  directory: &std::path::Path,
  files: &std::collections::BTreeMap<std::path::PathBuf, std::string::String>,
) -> std::result::Result<Listing, crate::oracle_error::OracleError> {
  let mut listing = Listing {
    typescript: std::vec::Vec::new(),
    javascript: std::vec::Vec::new(),
    digests: std::vec::Vec::new(),
    shipped: std::vec::Vec::new(),
    components: std::vec::Vec::new(),
    component_digests: std::vec::Vec::new(),
    environments: std::vec::Vec::new(),
    audits: std::vec::Vec::new(),
    layers: std::vec::Vec::new(),
  };
  for path in files
    .keys()
    .filter(|path| path.parent() == std::option::Option::Some(directory))
  {
    let path = path.clone();
    match path.extension().and_then(|extension| extension.to_str()) {
      std::option::Option::Some("ts")
        if path
          .file_name()
          .and_then(|name| name.to_str())
          .is_some_and(|name| name.ends_with(".audit.ts")) =>
      {
        listing.audits.push(path)
      }
      std::option::Option::Some("ts") => listing.typescript.push(path),
      std::option::Option::Some("js") => listing.javascript.push(path),
      std::option::Option::Some("digest") => listing.digests.push(path),
      std::option::Option::Some("shipped") => listing.shipped.push(path),
      std::option::Option::Some("svelte") => listing.components.push(path),
      std::option::Option::Some("svelte-digest") => listing.component_digests.push(path),
      std::option::Option::Some("environment") => listing.environments.push(path),
      std::option::Option::Some("layer") => listing.layers.push(path),
      _ => {
        return std::result::Result::Err(refuse(
          &path,
          "not a .ts, .js, .digest, .shipped, .svelte, .svelte-digest, .environment or .layer corpus file",
        ));
      }
    }
  }
  listing.typescript.sort();
  listing.javascript.sort();
  listing.digests.sort();
  listing.components.sort();
  listing.component_digests.sort();
  listing.environments.sort();
  listing.layers.sort();
  std::result::Result::Ok(listing)
}

/// The pair `<stem>.ts` / `<stem>.js` named by the TypeScript path, checked.
fn check_one(
  typescript: &std::path::Path,
  check_audit: bool,
  files: &std::collections::BTreeMap<std::path::PathBuf, std::string::String>,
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
  let ts_text = text(files, typescript)?;
  let js_text = text(files, &javascript_path)?;
  let digest_path = typescript.with_extension("digest");
  let digest_text = text(files, &digest_path)?;
  let in_pair = |source| crate::oracle_error::OracleError::InPair {
    pair: pair.clone(),
    source: std::boxed::Box::new(source),
  };
  crate::check_pair::check_pair(&ts_text, &js_text, kind).map_err(in_pair)?;
  crate::check_digest::check_digest(&ts_text, &js_text, kind, &digest_text).map_err(in_pair)?;
  crate::check_raw_text::check_raw_text(&ts_text, crate::language::Language::TypeScript)
    .map_err(in_pair)?;
  crate::check_raw_text::check_raw_text(&js_text, crate::language::Language::JavaScript)
    .map_err(in_pair)?;
  if check_audit {
    let audit_path = typescript.with_extension("audit.ts");
    let audit = text(files, &audit_path)?;
    crate::check_pair::check_pair(&audit, &js_text, kind).map_err(in_pair)?;
    let language = crate::language::Language::TypeScript;
    let erased = crate::digest::program_digest(
      &audit,
      language,
      kind,
      crate::digest_mode::DigestMode::Erased,
    )
    .map_err(in_pair)?;
    let js_language = crate::language::Language::JavaScript;
    let expected = crate::digest::digest(&js_text, js_language, kind).map_err(in_pair)?;
    crate::check_digest::compare_digests(erased, &expected, js_language).map_err(in_pair)?;
    let digest = |text: &str| {
      crate::digest::program_digest(
        text,
        language,
        kind,
        crate::digest_mode::DigestMode::WithoutAnnotations,
      )
    };
    crate::check_digest::compare_digests(
      digest(&audit).map_err(in_pair)?,
      &digest(&ts_text).map_err(in_pair)?,
      language,
    )
    .map_err(in_pair)?;
  }
  let marker = typescript.with_extension("shipped");
  if !files.contains_key(&marker) {
    return std::result::Result::Ok(());
  }
  // A shipped pair: neither projection may name a capability only the test host provides. The names are the
  // marker's lines, written by the generator; a marker that reserves nothing would check nothing.
  let listed = text(files, &marker)?;
  let reserved: std::vec::Vec<&str> = listed.lines().filter(|line| !line.is_empty()).collect();
  if reserved.is_empty() {
    return std::result::Result::Err(refuse(
      &marker,
      "a .shipped marker that lists no reserved name checks nothing",
    ));
  }
  for (text, language) in [
    (&ts_text, crate::language::Language::TypeScript),
    (&js_text, crate::language::Language::JavaScript),
  ] {
    let found =
      crate::reserved_names::find_reserved(text, language, kind, &reserved).map_err(in_pair)?;
    if let std::option::Option::Some((name, offset)) = found {
      return std::result::Result::Err(in_pair(crate::oracle_error::OracleError::ReservedName {
        name,
        language,
        offset,
      }));
    }
  }
  std::result::Result::Ok(())
}

/// Check every pair under `directory` among `files` (each corpus file's full path to its text, as `read_corpus`
/// reads them) and return how many were checked. Fails on the first refusal.
pub fn check_corpus(
  directory: &std::path::Path,
  files: &std::collections::BTreeMap<std::path::PathBuf, std::string::String>,
) -> std::result::Result<usize, crate::oracle_error::OracleError> {
  let Listing {
    typescript,
    javascript,
    digests,
    shipped,
    environments,
    audits,
    layers,
    ..
  } = list(directory, files)?;
  for audit in &audits {
    if !typescript.contains(&audit.with_extension("").with_extension("ts")) {
      return Err(refuse(
        audit,
        "an .audit.ts with no shipped TypeScript sibling",
      ));
    }
  }
  if typescript.is_empty() && javascript.is_empty() && digests.is_empty() {
    return std::result::Result::Err(crate::oracle_error::OracleError::EmptyCorpus {
      directory: directory.display().to_string(),
    });
  }
  for path in &javascript {
    if !typescript.contains(&path.with_extension("ts")) {
      return std::result::Result::Err(refuse(path, "a .js with no .ts beside it"));
    }
  }
  for path in &digests {
    if !typescript.contains(&path.with_extension("ts")) {
      return std::result::Result::Err(refuse(path, "a .digest with no .ts beside it"));
    }
  }
  for path in &shipped {
    if !typescript.contains(&path.with_extension("ts")) {
      return std::result::Result::Err(refuse(path, "a .shipped with no .ts beside it"));
    }
  }
  // A label is read by a type checker to choose the environment's library, so it must name one environment and
  // belong to a pair. Which names exist is the generator's; the oracle does not spell them a second time.
  for path in &environments {
    if !typescript.contains(&path.with_extension("ts")) {
      return std::result::Result::Err(refuse(path, "a .environment with no .ts beside it"));
    }
    let label = text(files, path)?;
    let lines: std::vec::Vec<&str> = label.lines().collect();
    if !std::matches!(lines.as_slice(), [name] if !name.trim().is_empty()) {
      return std::result::Result::Err(refuse(
        path,
        "a .environment marker names one environment, on one line",
      ));
    }
  }
  // A layer label is read by a type verdict to choose the stems it applies to, so it is checked as the environment
  // label is: one layer, on one line, belonging to a pair. Which layers exist is the generator's.
  for path in &layers {
    if !typescript.contains(&path.with_extension("ts")) {
      return std::result::Result::Err(refuse(path, "a .layer with no .ts beside it"));
    }
    let marker = text(files, path)?;
    let lines: std::vec::Vec<&str> = marker.lines().collect();
    if !std::matches!(lines.as_slice(), [layer] if !layer.trim().is_empty()) {
      return std::result::Result::Err(refuse(
        path,
        "a .layer marker names one layer, on one line",
      ));
    }
  }
  for path in &typescript {
    if !javascript.contains(&path.with_extension("js")) {
      return std::result::Result::Err(refuse(path, "a .ts with no .js beside it"));
    }
    if !digests.contains(&path.with_extension("digest")) {
      return std::result::Result::Err(refuse(
        path,
        "a .ts with no .digest beside it (a pair with no model digest verifies nothing about the tree)",
      ));
    }
    check_one(path, !audits.is_empty(), files)?;
  }
  std::result::Result::Ok(typescript.len())
}

/// The text of the corpus file at `path`, or a refusal naming it when the corpus holds no such file.
fn text(
  files: &std::collections::BTreeMap<std::path::PathBuf, std::string::String>,
  path: &std::path::Path,
) -> std::result::Result<std::string::String, crate::oracle_error::OracleError> {
  files
    .get(path)
    .cloned()
    .ok_or_else(|| refuse(path, "no such file in the corpus"))
}
