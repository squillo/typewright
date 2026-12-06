//! `JudgedBy`: who judged a gate's mutants, as the receipt records it.
//!
//! `Runner` means the orchestrator's own runner killed them and the ledger holds a record of each kill. `Bash` is
//! for the one gate the runner may not judge (the orchestrator's own code, the design book ch15 §78): the bash tool
//! judged it, and the tree it judged is carried INSIDE the variant, so a bash entry with no tree cannot be written
//! down. Which gate is bash-judged is decided by the gate table (`select_gates::BASH_ONLY_GATE`), not here.
//!
//! Revision History
//! - 2026-11-06T19:42:55Z @AI(typewright-v1 P14 phase 5): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Who judged a gate's mutants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JudgedBy {
  /// The runner: every kill is a record in the ledger.
  Runner,
  /// The bash tool, on the `mutate/` package whose layout hashes to `tree`.
  Bash {
    /// The hash of the `mutate/` package layout the bash run judged, taken when the receipt was written.
    tree: crate::key::Key,
  },
}
