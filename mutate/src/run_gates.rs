//! `run_gates`: a whole run: the lock, the refusals, the corpus, the two lanes, the summary.
//!
//! In order, each a precondition of the next: (1) the run lock (one run at a time; the gates edit sources in place);
//! (2) no journal entry pending (a file may still be mutated: exit 6); (3) the pre-flight (a stale or no-op fragment is
//! caught in seconds, not after hours: exit 2); (4) the output directory; (5) if the oracle gate is selected, its
//! corpus snapshot from the unmutated generator; (6) lane A on a scoped thread beside lane B, one gate at a time;
//! (7) the summary, and the run's exit (`run_exit`). The lock is released when this returns.
//!
//! Revision History
//! - 2026-10-28T13:30:00Z @AI(PRD-875-EXT P14 phase 4): NEW.

/// Runs `gates` under `settings`, printing progress through `progress`.
pub fn run_gates(
  settings: &crate::run_settings::RunSettings,
  gates: &[crate::gate::Gate],
  progress: &(dyn std::ops::Fn(&str) + std::marker::Sync),
) -> crate::gate_exit::GateExit {
  let _lock = match crate::run_lock::RunLock::acquire(&settings.lock) {
    std::result::Result::Ok(lock) => lock,
    std::result::Result::Err(error) => {
      progress(&std::format!("refusing: {error}"));
      return crate::gate_exit::GateExit::Refused;
    }
  };
  let (pending, lines) = crate::pending_command::pending_command(&settings.journal);
  if pending != crate::gate_exit::GateExit::Ok {
    lines.iter().for_each(|line| progress(line));
    progress(
      "refusing: a journal entry is pending, so a file may still hold a mutation (run `typewright-mutate recover`)",
    );
    return pending;
  }
  match crate::preflight_problems::preflight_problems(settings, gates) {
    std::result::Result::Ok(problems) if problems.is_empty() => {}
    std::result::Result::Ok(problems) => {
      problems.iter().for_each(|line| progress(line));
      progress(
        "refusing: stale or no-op mutant fragment(s) above (the code they target moved, or they target a comment or a test): retarget them first",
      );
      return crate::gate_exit::GateExit::Refused;
    }
    std::result::Result::Err(error) => {
      progress(&std::format!("refusing: {error}"));
      return crate::error_exit::error_exit(&error);
    }
  }
  if let std::result::Result::Err(error) = std::fs::create_dir_all(&settings.output) {
    progress(&std::format!(
      "refusing: cannot create {}: {error}",
      settings.output.display()
    ));
    return crate::gate_exit::GateExit::Refused;
  }
  let corpus = if gates.iter().any(|gate| !gate.reads.is_empty()) {
    progress("corpus: regenerating from the unmutated generator ...");
    match crate::oracle_corpus::oracle_corpus(settings) {
      std::result::Result::Ok(environment) => {
        progress(&std::format!(
          "corpus: snapshot taken ({} corpora)",
          environment.len()
        ));
        environment
      }
      std::result::Result::Err(error) => {
        progress(&std::format!("refusing: {error}"));
        return crate::error_exit::error_exit(&error);
      }
    }
  } else {
    std::vec::Vec::new()
  };
  let started = std::time::Instant::now();
  let lane = |wanted: crate::lane::Lane| -> std::vec::Vec<crate::gate::Gate> {
    gates
      .iter()
      .filter(|gate| gate.lane == wanted)
      .copied()
      .collect()
  };
  let (lane_a, lane_b) = (lane(crate::lane::Lane::A), lane(crate::lane::Lane::B));
  let results: std::vec::Vec<crate::gate_result::GateResult> = std::thread::scope(|scope| {
    let beside =
      scope.spawn(|| crate::run_lane::run_lane(settings, &lane_a, &corpus, "A", progress));
    let main = crate::run_lane::run_lane(settings, &lane_b, &corpus, "B", progress);
    let beside = beside.join().unwrap_or_else(|_| {
      std::vec![crate::gate_result::GateResult {
        name: std::string::String::from("lane A"),
        exit: crate::gate_exit::GateExit::Failed,
        summary: std::option::Option::None,
      }]
    });
    gates
      .iter()
      .filter_map(|gate| {
        main
          .iter()
          .chain(beside.iter())
          .find(|result| result.name == gate.name)
          .cloned()
      })
      .chain(
        beside
          .iter()
          .filter(|result| !gates.iter().any(|gate| gate.name == result.name))
          .cloned(),
      )
      .collect()
  });
  let display = settings
    .output
    .strip_prefix(&settings.repository)
    .map_or_else(
      |_| settings.output.display().to_string(),
      |relative| relative.display().to_string(),
    );
  crate::render_run_summary::render_run_summary(
    &results,
    started.elapsed().as_secs() / 60,
    &display,
  )
  .iter()
  .for_each(|line| progress(line));
  crate::run_exit::run_exit(
    &results
      .iter()
      .map(|result| result.exit)
      .collect::<std::vec::Vec<_>>(),
  )
}
