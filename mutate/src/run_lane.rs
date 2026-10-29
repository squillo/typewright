//! `run_lane`: a lane's gates, one after another, stopping at the first outcome that ends the whole run.
//!
//! A lane is a set of gates that can safely run in a row. Gates that edit the same sources must never overlap, so
//! lane B runs ONE gate at a time; lane A (the oracle, which edits only its own tree and reads a private corpus
//! snapshot) runs beside it. The judge's width is 1 per cargo root (SQUILLO_BOOK ch15 §10: a serial resource's
//! correct width is 1). When a gate ends in a way that stops everything (`STOPPING`: a file may be mutated, the tree
//! moved, the ledger lied), the lane stops; the other lane finishes the gate it is in.
//!
//! Revision History
//! - 2026-10-28T13:30:00Z @AI(PRD-875-EXT P14 phase 4): NEW.

/// Runs `gates` in order under `settings`; `corpus_environment` goes to gates that declare data they read.
pub fn run_lane(
  settings: &crate::run_settings::RunSettings,
  gates: &[crate::gate::Gate],
  corpus_environment: &[(std::string::String, std::string::String)],
  letter: &str,
  progress: &(dyn std::ops::Fn(&str) + std::marker::Sync),
) -> std::vec::Vec<crate::gate_result::GateResult> {
  let mut results = std::vec::Vec::new();
  for gate in gates {
    progress(&std::format!("lane {letter}: {} ...", gate.name));
    let environment = if gate.reads.is_empty() {
      &[][..]
    } else {
      corpus_environment
    };
    let result = crate::run_one_gate::run_one_gate(settings, gate, environment);
    progress(&std::format!(
      "lane {letter}: {} exit={} ({})",
      gate.name,
      result.exit.code(),
      result.summary.as_deref().unwrap_or("no summary")
    ));
    let stop = crate::run_exit::STOPPING.contains(&result.exit);
    results.push(result);
    if stop {
      break;
    }
  }
  results
}
