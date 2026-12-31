//! `run_lane`: a lane's gates, one after another, stopping at the first outcome that ends the whole run.
//!
//! A lane is a set of gates that can safely run in a row. Gates that edit the same sources must never overlap, so lane
//! B runs ONE gate at a time; lane A (the oracle and dom-gen, each of which edits only its own tree and reads only
//! private snapshots: the corpus, and the crate files dom-gen reads) runs beside it, one gate at a time. The judge's
//! width is 1 per cargo root (the design book ch15 §10: a serial resource's correct width is 1). When a gate ends in a way
//! that stops everything (`STOPPING`: a file may be mutated, the tree moved, the ledger lied), the lane stops; the
//! other lane finishes the gate it is in.
//!
//! Revision History
//! - 2026-10-28T13:30:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-11-28T01:06:53Z @AI(typewright-v1 gate speed SPD-2, on the owner's ruling "dom-gen to lane A"): each gate is given only the variables of `corpus_environment` it declares (the oracle the two corpora, as before; `dom-gen` the crate root), not the whole list.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): takes the file port and passes it on.

/// Runs `gates` in order under `settings`; each is given the variables of `corpus_environment` (the data snapshots)
/// that it declares and no other, since an undeclared one would enter its key by value, a path.
pub fn run_lane(
  files: &dyn crate::files_port::FilesPort,
  settings: &crate::run_settings::RunSettings,
  gates: &[crate::gate::Gate],
  corpus_environment: &[(std::string::String, std::string::String)],
  letter: &str,
  progress: &(dyn std::ops::Fn(&str) + std::marker::Sync),
) -> std::vec::Vec<crate::gate_result::GateResult> {
  let mut results = std::vec::Vec::new();
  for gate in gates {
    progress(&std::format!("lane {letter}: {} ...", gate.name));
    let environment: std::vec::Vec<(std::string::String, std::string::String)> = corpus_environment
      .iter()
      .filter(|(name, _)| gate.reads.contains(&name.as_str()))
      .cloned()
      .collect();
    let result = crate::run_one_gate::run_one_gate(files, settings, gate, &environment);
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
