//! `check_es_agreement`: the hand ES markers of the crate against the modelled ES2022 library (the owner's ruling
//! "Hand-typed, lib-checked (Recommended)").
//!
//! The hand ES markers live in `src/rust/es/`, one built-in to a file, as the generated DOM lives in `src/rust/dom/`;
//! those files are read, and the files of the language markers that stand for an ES built-in (`ES_LANGUAGE_MARKERS`:
//! `TsMap` for `Map`, `TsSet` for `Set`, the owner's ruling "Check in place (Recommended)"), each named by the table and
//! read with every `host_member` name it uses written as its text (`core_names`, from `src/domain/ts_module/host_member.rs`
//! among `sources`). Only those are read, with the ES lib's names (`lib_names` of its model), so a DOM marker is never read as
//! an ES one and a language marker that happens to share a built-in's name (`Promise`) is not either. The facts are
//! compared in a fixed order: the markers' (`check_es_markers`: spelling, ancestry, reach), their members
//! (`check_members`, exactly as a DOM marker's), then their constructors (`check_es_constructors`). A differing fact is
//! a disagreement unless an entry of `ledger` (`tests/es-deviations.toml`) names it, with a kind the check proves, as
//! the DOM ledger is read: `Block::new_promise`'s narrowed executor is one (the owner's rulings "resolve + Error reject
//! (Recommended)" and "Keep what lowers (Recommended)").
//!
//! Revision History
//! - 2026-12-24T21:19:32Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Hand-typed, lib-checked (Recommended)"): NEW.
//! - 2026-12-28T15:58:54Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's rulings "resolve + Error reject (Recommended)" and "Keep what lowers (Recommended)"): it takes the ES ledger, and a differing fact is accepted only through one of its entries.
//! - 2026-12-30T06:00:13Z @AI(typewright-v1 0.2.0 Phase D step (b), Map and Set under the ES check, on the owner's ruling "Check in place (Recommended)"): it also reads the files of `ES_LANGUAGE_MARKERS`, each named by the table and read with its `host_member` names written as their text (`core_names` and `with_core_names`, appended last), with a test module.

/// Every finding and disagreement of the hand `sources` (crate-relative path and text) under `src/rust/es/` against
/// `es`, the ES lib's model, with `ledger` the entries that accept a differing fact.
pub fn check_es_agreement(
  es: &crate::es_lib::EsLib,
  sources: &[(std::string::String, std::string::String)],
  ledger: &[crate::ledger_entry::LedgerEntry],
) -> std::result::Result<crate::agreement::Agreement, crate::dom_gen_error::DomGenError> {
  let mut lib_names = crate::lib_names::lib_names(&es.declarations)?;
  for (rust, lib, _) in crate::es_language_markers::ES_LANGUAGE_MARKERS {
    lib_names.insert(
      std::string::String::from(rust),
      std::string::String::from(lib),
    );
  }
  let names = core_names(sources)?;
  let es_sources: std::vec::Vec<(std::string::String, std::string::String)> = sources
    .iter()
    .filter_map(|(path, text)| {
      if path.starts_with("src/rust/es/") {
        std::option::Option::Some((path.clone(), text.clone()))
      } else if crate::es_language_markers::ES_LANGUAGE_MARKERS
        .iter()
        .any(|(_, _, file)| file == path)
      {
        std::option::Option::Some((path.clone(), with_core_names(text, &names)))
      } else {
        std::option::Option::None
      }
    })
    .collect();
  let surface = crate::read_hand_surface::read_hand_surface(&es_sources, &lib_names)?;
  let es_surface = crate::read_es_surface::read_es_surface(&es_sources, &lib_names)?;
  let mut findings =
    crate::check_es_markers::check_es_markers(&es.declarations, &surface, &es_surface, &lib_names);
  findings.extend(crate::check_members::check_members(
    &es.declarations,
    &surface,
    &lib_names,
  ));
  findings.extend(crate::check_es_constructors::check_es_constructors(
    &es.declarations,
    &es_surface,
    &lib_names,
  ));
  let disagreements = crate::reconcile_ledger::reconcile_ledger(&findings, ledger);
  std::result::Result::Ok(crate::agreement::Agreement {
    findings,
    disagreements,
  })
}

/// The core's names: each `const NAME: &str = "text";` of `src/domain/ts_module/host_member.rs` among `sources`, by name.
fn core_names(
  sources: &[(std::string::String, std::string::String)],
) -> std::result::Result<
  std::collections::BTreeMap<std::string::String, std::string::String>,
  crate::dom_gen_error::DomGenError,
> {
  let mut names = std::collections::BTreeMap::new();
  for (path, text) in sources
    .iter()
    .filter(|(path, _)| path == "src/domain/ts_module/host_member.rs")
  {
    let parsed =
      syn::parse_file(text).map_err(|error| crate::dom_gen_error::DomGenError::HandSource {
        file: path.clone(),
        reason: std::format!("does not parse: {error}"),
      })?;
    for item in &parsed.items {
      if let syn::Item::Const(constant) = item
        && let std::option::Option::Some(value) =
          crate::syn_string_literal::syn_string_literal(&constant.expr)
      {
        names.insert(constant.ident.to_string(), value);
      }
    }
  }
  std::result::Result::Ok(names)
}

/// `text` with each `crate::domain::ts_module::host_member::NAME` of `names` written as its string literal, the longest
/// name first, so that no name is replaced inside a longer one (`MAP` inside `MAP_DELETE`).
fn with_core_names(
  text: &str,
  names: &std::collections::BTreeMap<std::string::String, std::string::String>,
) -> std::string::String {
  let mut ordered: std::vec::Vec<(&std::string::String, &std::string::String)> =
    names.iter().collect();
  ordered.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
  ordered
    .into_iter()
    .fold(std::string::String::from(text), |text, (name, value)| {
      text.replace(
        &std::format!("crate::domain::ts_module::host_member::{name}"),
        &std::format!("{value:?}"),
      )
    })
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_cores_names_are_its_string_constants_written_longest_first() {
    // Test: of `src/domain/ts_module/host_member.rs`, its string constant `A` and `A_B` are read, and neither a number
    // constant, a function nor another file's string constant is; a host_member.rs that does not parse is refused,
    // naming it; and `A_B` and `A` written through the core's path become their literals, `A_B` whole, where a bare
    // `host_member::A` is left as written.
    // Justification: the language markers name their classes and members by these constants; a name replaced inside a
    // longer one, or a constant misread, would check a member the marker does not call.
    let path = std::string::String::from("src/domain/ts_module/host_member.rs");
    let source =
      |file: &std::string::String, text: &str| (file.clone(), std::string::String::from(text));
    let names = super::core_names(&[
      source(
        &path,
        "pub const A: &str = \"a\";\npub const A_B: &str = \"ab\";\npub const N: usize = 1;\npub fn f() {}\n",
      ),
      source(
        &std::string::String::from("src/other.rs"),
        "pub const C: &str = \"c\";\n",
      ),
    ]);
    let expected = std::collections::BTreeMap::from([
      (
        std::string::String::from("A"),
        std::string::String::from("a"),
      ),
      (
        std::string::String::from("A_B"),
        std::string::String::from("ab"),
      ),
    ]);
    std::assert_eq!(
      names.as_ref().map_err(std::string::ToString::to_string),
      std::result::Result::Ok(&expected)
    );
    std::assert!(
      super::core_names(&[source(&path, "pub const A: &str = ")])
        .map_err(|error| error.to_string())
        .is_err_and(
          |error| error.starts_with("src/domain/ts_module/host_member.rs: does not parse: ")
        ),
    );
    std::assert_eq!(
      super::with_core_names(
        "f(crate::domain::ts_module::host_member::A, crate::domain::ts_module::host_member::A_B, host_member::A)",
        &expected
      ),
      "f(\"a\", \"ab\", host_member::A)"
    );
  }
}
