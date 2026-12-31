//! `run_one_gate`: one gate of a run, with its output kept where the drivers look.
//!
//! The M1 driver and `mutate-all.sh`'s summary read two files per gate: `<output>/<name>.out` (every line the gate
//! printed) and `<output>/<name>.exit` (its exit code and a line break). The old `.exit` is removed FIRST, so a
//! file left by an earlier run can never be read as this run's (the failure the driver already archives against).
//! The gate reports `GateEvent`s; this renders them (`render_event`) into the `.out`. A failure of the tool itself
//! is written into the `.out` as its last line, and mapped to an exit (`error_exit`).
//!
//! Revision History
//! - 2026-10-28T13:30:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-10-28T15:10:00Z @AI(typewright-v1 P14 phase 4): renders `GateEvent`s (the core no longer builds lines).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): takes the file port and passes it on.

/// Runs `gate`; `judge_environment` is what its judge is given.
pub fn run_one_gate(
  files: &dyn crate::files_port::FilesPort,
  settings: &crate::run_settings::RunSettings,
  gate: &crate::gate::Gate,
  judge_environment: &[(std::string::String, std::string::String)],
) -> crate::gate_result::GateResult {
  let out_path = settings.output.join(std::format!("{}.out", gate.name));
  let exit_path = settings.output.join(std::format!("{}.exit", gate.name));
  let _ = files.remove_file(&exit_path);
  let created = files.write(&out_path, b"");
  let mut summary: std::option::Option<std::string::String> = std::option::Option::None;
  let mut write = |line: &str| {
    if line.starts_with("== ") && line.contains(" mutants:") {
      summary = std::option::Option::Some(line.to_string());
    }
    if created.is_ok() {
      let _ = files.append(&out_path, std::format!("{line}\n").as_bytes());
    }
  };
  let outcome = crate::run_gate::run_gate(files, settings, gate, judge_environment, &mut |event| {
    crate::render_event::render_event(event)
      .iter()
      .for_each(|line| write(line));
  });
  let exit = match outcome {
    std::result::Result::Ok(exit) => exit,
    std::result::Result::Err(error) => {
      write(&std::format!("{error}"));
      crate::error_exit::error_exit(&error)
    }
  };
  let _ = files.write(&exit_path, std::format!("{}\n", exit.code()).as_bytes());
  crate::gate_result::GateResult {
    name: gate.name.to_string(),
    exit,
    summary,
  }
}
