//! `check_es_agreement`: the hand ES markers of the crate against the modelled ES2022 library (the owner's ruling
//! "Hand-typed, lib-checked (Recommended)").
//!
//! The hand ES markers live in `src/rust/es/`, one built-in to a file, as the generated DOM lives in `src/rust/dom/`;
//! only those files are read, with the ES lib's names (`lib_names` of its model), so a DOM marker is never read as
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

/// Every finding and disagreement of the hand `sources` (crate-relative path and text) under `src/rust/es/` against
/// `es`, the ES lib's model, with `ledger` the entries that accept a differing fact.
pub fn check_es_agreement(
  es: &crate::es_lib::EsLib,
  sources: &[(std::string::String, std::string::String)],
  ledger: &[crate::ledger_entry::LedgerEntry],
) -> std::result::Result<crate::agreement::Agreement, crate::dom_gen_error::DomGenError> {
  let lib_names = crate::lib_names::lib_names(&es.declarations)?;
  let es_sources: std::vec::Vec<(std::string::String, std::string::String)> = sources
    .iter()
    .filter(|(path, _)| path.starts_with("src/rust/es/"))
    .cloned()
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
