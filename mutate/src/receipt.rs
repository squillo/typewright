//! `Receipt`: the tracked proof that every mutation gate held for one tree, and the name of the file that holds it.
//!
//! A receipt is a value the codec turns into plain lines (`receipt_encode`) and back (`receipt_decode`). It says: the
//! orchestrator that judged was THIS one (`instrument`), under THIS toolchain, and each gate named here judged THIS
//! list under THIS base. It is a claim a later check recomputes from the tree, never a recording of a run.
//!
//! Revision History
//! - 2026-11-06T19:42:55Z @AI(typewright-v1 P14 phase 5): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T16:34:41Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): `refusals`, appended last: the declared refusals a receipt must name evidence for.

/// The receipt's file name, at the repository root. The ONE home of the name: the code and the push script's
/// allow-list read it from here.
pub const FILE: &str = "mutation-receipt.txt";

/// A mutation receipt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
  /// The orchestrator's own identity (`instrument_for`): the code that judged.
  pub instrument: crate::key::Key,
  /// The digest of the repository root's toolchain text (rustc, cargo, OS and architecture).
  pub toolchain: crate::key::Key,
  /// One entry per gate, in the gate table's order.
  pub gates: std::vec::Vec<crate::gate_entry::GateEntry>,
  /// One entry per row whose note declares a refusal, in gate-table then list order: the evidence each names.
  pub refusals: std::vec::Vec<crate::refusal_entry::RefusalEntry>,
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_receipt_is_a_bare_file_named_mutation_receipt_txt() {
    // Test: `FILE` is `mutation-receipt.txt`, holds no path separator of either kind, and ends in `.txt`.
    // Justification: the receipt is tracked at the repository root, named in the push script's allow-list and read
    // back by name, so its name must be one bare file name; the content is plain lines, not JSON, and the
    // extension says so (an extension of `.json` would make every JSON tool reject it).
    std::assert_eq!(super::FILE, "mutation-receipt.txt");
    std::assert!(!super::FILE.contains('/'));
    std::assert!(!super::FILE.contains('\\'));
    std::assert!(super::FILE.ends_with(".txt"));
  }
}
