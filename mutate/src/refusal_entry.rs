//! `RefusalEntry`: one `refusal` line of the receipt, naming the evidence of one REFUSED row.
//!
//! The receipt names, for every row whose note declares a refusal, the refusal record `receipt write` found in the
//! ledger: the gate, the row's label and key, the declared code and file, and the evidence (the SHA-256 of the
//! compiler's matched line pair). `receipt verify` requires exactly one such line for every declared refusal of the
//! tree, in list order, and none for a row that does not declare that refusal.
//!
//! Revision History
//! - 2026-12-07T16:34:21Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): NEW.

/// What the receipt says about one refused row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusalEntry {
  /// The gate's name.
  pub gate: std::string::String,
  /// The row's label.
  pub label: std::string::String,
  /// The row's key under the gate's base.
  pub key: crate::key::Key,
  /// The declared refusal: the code and the file.
  pub refusal: crate::refusal::Refusal,
  /// The SHA-256 of the compiler's matched line pair, from the refusal record.
  pub evidence: crate::key::Key,
}
