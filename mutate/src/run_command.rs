//! `run_command`: runs a program, captures ALL its output in order, and enforces a time limit that really stops it.
//!
//! Three things the bash tool got from the shell for free and std does not give, each done without `unsafe`:
//! - ONE pipe for standard output and standard error, so the log interleaves exactly as the process wrote it
//!   (`> log 2>&1`); two pipes read separately would not, and `classify_judge` reads the log in order;
//! - the child as the leader of its OWN process group (`process_group(0)`), so a time-out can end `cargo` AND the
//!   `rustc` or test binary under it (`kill_group`);
//! - a bounded wait for the output to finish after the child is gone, so a grandchild that escaped the group and
//!   still holds the pipe cannot hang the run: whatever was read by then is the log.
//!
//! Unix only (process groups). The orchestrator is a dev tool for the machines this repository is developed on.
//!
//! Revision History
//! - 2026-10-26T08:45:00Z @AI(typewright-v1 P14 phase 2): NEW.
//! - 2026-10-26T10:10:00Z @AI(typewright-v1 P14 phase 2): the first test also requires a trivial command to return promptly, which proves the pipe is closed rather than the drain limit expiring.
//! - 2026-10-26T12:30:00Z @AI(typewright-v1 P14 phase 2): returns the group leader's pid; the group test checks that group and no longer searches every process by name (a global pattern a busy machine could satisfy by accident, which under a mutation gate reads as a kill).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// How often the wait loop looks at the child.
const POLL: std::time::Duration = std::time::Duration::from_millis(25);
/// How long output may keep arriving after the child has gone.
const DRAIN: std::time::Duration = std::time::Duration::from_secs(2);

/// Runs `program` with `arguments` in `directory` (with `environment` added), stopping it after `timeout`.
pub fn run_command(
  program: &str,
  arguments: &[std::string::String],
  directory: &std::path::Path,
  environment: &[(std::string::String, std::string::String)],
  timeout: std::time::Duration,
) -> std::result::Result<crate::command_run::CommandRun, crate::mutate_error::MutateError> {
  let line = std::format!("{program} {}", arguments.join(" "));
  let fail = |reason: std::string::String| crate::mutate_error::MutateError::Spawn {
    command: line.clone(),
    reason,
  };
  let (mut reader, writer) = std::io::pipe().map_err(|error| fail(error.to_string()))?;
  let second = writer
    .try_clone()
    .map_err(|error| fail(error.to_string()))?;
  let mut command = std::process::Command::new(program);
  command
    .args(arguments)
    .current_dir(directory)
    .stdin(std::process::Stdio::null())
    .stdout(second)
    .stderr(writer);
  for (name, value) in environment {
    command.env(name, value);
  }
  std::os::unix::process::CommandExt::process_group(&mut command, 0);
  let mut child = command.spawn().map_err(|error| fail(error.to_string()))?;
  let leader = child.id();
  // The command still owns the parent's copies of the pipe's write end; until they are closed the reader never
  // sees the end of the output.
  drop(command);
  let collected = std::sync::Arc::new(std::sync::Mutex::new(std::vec::Vec::<u8>::new()));
  let sink = std::sync::Arc::clone(&collected);
  let collector = std::thread::spawn(move || {
    let mut chunk = [0_u8; 8192];
    loop {
      match std::io::Read::read(&mut reader, &mut chunk) {
        std::result::Result::Ok(0) | std::result::Result::Err(_) => break,
        std::result::Result::Ok(count) => {
          if let std::result::Result::Ok(mut bytes) = sink.lock() {
            bytes.extend_from_slice(&chunk[..count]);
          }
        }
      }
    }
  });
  let started = std::time::Instant::now();
  let mut timed_out = false;
  let status = loop {
    match child.try_wait() {
      std::result::Result::Ok(std::option::Option::Some(status)) => break status,
      std::result::Result::Ok(std::option::Option::None) => {
        if started.elapsed() >= timeout {
          timed_out = true;
          crate::kill_group::kill_group(child.id());
          break child.wait().map_err(|error| fail(error.to_string()))?;
        }
        std::thread::sleep(POLL);
      }
      std::result::Result::Err(error) => return std::result::Result::Err(fail(error.to_string())),
    }
  };
  let drain_until = std::time::Instant::now() + DRAIN;
  while !collector.is_finished() && std::time::Instant::now() < drain_until {
    std::thread::sleep(std::time::Duration::from_millis(10));
  }
  if collector.is_finished() {
    let _ = collector.join();
  }
  let output = collected
    .lock()
    .map(|bytes| std::string::String::from_utf8_lossy(&bytes).into_owned())
    .unwrap_or_default();
  std::result::Result::Ok(crate::command_run::CommandRun {
    exit_code: status.code(),
    timed_out,
    output,
    leader,
  })
}

#[cfg(test)]
mod tests {
  fn shell(script: &str, timeout_ms: u64) -> crate::command_run::CommandRun {
    let result = super::run_command(
      "sh",
      &["-c".to_string(), script.to_string()],
      std::path::Path::new("."),
      &[],
      std::time::Duration::from_millis(timeout_ms),
    );
    match result {
      std::result::Result::Ok(run) => run,
      std::result::Result::Err(error) => std::panic!("run_command failed: {error}"),
    }
  }

  /// Whether any process is in the process group led by `leader` (`kill -0` reaches it or fails).
  fn group_exists(leader: u32) -> bool {
    std::process::Command::new("kill")
      .args(["-0", "--", &std::format!("-{leader}")])
      .stdout(std::process::Stdio::null())
      .stderr(std::process::Stdio::null())
      .status()
      .is_ok_and(|status| status.success())
  }

  /// Whether the process `pid` exists.
  fn process_exists(pid: u32) -> bool {
    std::process::Command::new("kill")
      .args(["-0", &pid.to_string()])
      .stdout(std::process::Stdio::null())
      .stderr(std::process::Stdio::null())
      .status()
      .is_ok_and(|status| status.success())
  }

  #[test]
  fn output_and_exit_code_are_captured_and_stderr_interleaves_with_stdout_in_order() {
    // Test: a script that writes to stdout, stderr, stdout and exits 3 gives exit 3, no time-out, and the three
    // lines in the order written.
    // Justification: `classify_judge` reads the log in order (a `running N tests` line before a failure list);
    // two separately-read pipes would scramble it.
    let started = std::time::Instant::now();
    let run = shell("echo one; echo two 1>&2; echo three; exit 3", 10_000);
    std::assert_eq!(run.exit_code, std::option::Option::Some(3));
    std::assert!(!run.timed_out);
    std::assert_eq!(run.output, "one\ntwo\nthree\n");
    // The output ended because the pipe CLOSED (the parent let go of its copies of the write end), not because
    // the 2 s drain limit ran out: a run that finishes at once must return at once.
    std::assert!(
      started.elapsed() < std::time::Duration::from_millis(1500),
      "a trivial command took {:?}: the pipe was not closed",
      started.elapsed()
    );
  }

  #[test]
  fn a_run_past_its_limit_is_stopped_flagged_and_has_no_exit_code() {
    // Test: `sleep 30` with a 300 ms limit returns well before 30 s, `timed_out`, and no exit code (it was ended by
    // a signal).
    // Justification: a hung mutant must end the run, not the afternoon.
    let started = std::time::Instant::now();
    let run = shell("sleep 30", 300);
    std::assert!(run.timed_out);
    std::assert_eq!(run.exit_code, std::option::Option::None);
    std::assert!(
      started.elapsed() < std::time::Duration::from_secs(10),
      "took {:?}",
      started.elapsed()
    );
  }

  #[test]
  fn a_time_out_ends_the_whole_process_group_not_only_the_child() {
    // Test: a shell starts a background `sleep` and waits; after the time-out NO process remains in the process
    // group the command ran in (`kill -0` on the group fails), while a control group that was never killed still
    // answers it.
    // Justification: the judge is `cargo`, and the thing that hangs is the test binary under it. Killing only the
    // direct child leaves it running forever, holding the pipe and the CPU. The check names THIS command's group
    // by its leader's pid, not a pattern over every process on the machine (the first version used `pgrep -f
    // "sleep 31"`, which any other `sleep 31` on a busy shared box would have failed).
    let run = shell("(sleep 31 && echo done) & wait", 400);
    std::assert!(run.timed_out);
    std::thread::sleep(std::time::Duration::from_millis(300));
    std::assert!(
      !group_exists(run.leader),
      "a process of the command's group survived the time-out"
    );
    // The control: a command that is still alive in its own group IS found, so "not found" above means gone.
    let alive = std::process::Command::new("sleep").arg("30").spawn();
    if let std::result::Result::Ok(mut child) = alive {
      std::assert!(
        process_exists(child.id()),
        "the control process was not found"
      );
      let _ = child.kill();
      let _ = child.wait();
    }
  }

  #[test]
  fn the_environment_is_added_and_a_missing_program_is_a_spawn_error() {
    // Test: a variable passed in is visible to the child; a program that does not exist is `Spawn`, not a panic
    // and not a run.
    // Justification: the oracle gate's judge needs its corpus variables; and "could not even start" is the
    // tool's failure, never a verdict about a mutant.
    let seen = super::run_command(
      "sh",
      &[
        "-c".to_string(),
        "printf %s \"$MUTATE_TEST_VARIABLE\"".to_string(),
      ],
      std::path::Path::new("."),
      &[("MUTATE_TEST_VARIABLE".to_string(), "visible".to_string())],
      std::time::Duration::from_secs(10),
    );
    std::assert_eq!(
      seen.map(|run| run.output),
      std::result::Result::Ok("visible".to_string())
    );
    match super::run_command(
      "typewright-mutate-no-such-program",
      &[],
      std::path::Path::new("."),
      &[],
      std::time::Duration::from_secs(10),
    ) {
      std::result::Result::Err(crate::mutate_error::MutateError::Spawn { .. }) => {}
      other => std::panic!("expected Spawn, got {other:?}"),
    }
  }
}
