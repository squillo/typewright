//! `check_agreement`: the hand surface of the crate against the modelled lib.dom, through the deviation ledger.
//!
//! The facts are compared in a fixed order (markers, members, event keys, `DomInterface`, the markers' reaches), then
//! reconciled with the ledger (`reconcile_ledger`). The check passes when the result has no disagreements.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-25T23:24:18Z @AI(typewright-v1 TW-7 step (e), on the owner's rulings "Admit in_worker names" and "Re-pin both"): `worker`, lib.webworker's model, a parameter appended last, handed to `check_dom_interfaces` for the hand `in_worker` answers.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): the markers' reach facts (`check_reach`), appended last; the doc lists them.

/// Every finding and disagreement of the hand `sources` (crate-relative path and text) against `declarations`
/// (lib.dom's model) and `worker` (lib.webworker's) under the ledger `ledger` (its TOML).
pub fn check_agreement(
  declarations: &crate::declarations::Declarations,
  sources: &[(std::string::String, std::string::String)],
  ledger: &str,
  worker: &crate::declarations::Declarations,
) -> std::result::Result<crate::agreement::Agreement, crate::dom_gen_error::DomGenError> {
  let lib_names = crate::lib_names::lib_names(declarations)?;
  let surface = crate::read_hand_surface::read_hand_surface(sources, &lib_names)?;
  let entries = crate::parse_ledger::parse_ledger(ledger)?;
  let mut findings = crate::check_markers::check_markers(declarations, &surface, &lib_names);
  findings.extend(crate::check_members::check_members(
    declarations,
    &surface,
    &lib_names,
  ));
  findings.extend(crate::check_event_keys::check_event_keys(
    declarations,
    &surface,
    &lib_names,
  ));
  findings.extend(crate::check_dom_interfaces::check_dom_interfaces(
    declarations,
    &surface,
    &lib_names,
    worker,
  ));
  findings.extend(crate::check_reach::check_reach(
    declarations,
    &surface,
    worker,
  ));
  let disagreements = crate::reconcile_ledger::reconcile_ledger(&findings, &entries);
  std::result::Result::Ok(crate::agreement::Agreement {
    findings,
    disagreements,
  })
}
