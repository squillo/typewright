//! `read_toolchain`: asks the toolchain which one it is.
//!
//! Runs `rustc -vV` and `cargo -V` IN the gate's cargo root (rustup picks a toolchain by directory, from a
//! `rust-toolchain.toml`), with the caller's environment (which can pick one too), and turns the answers into the
//! text a key holds. A tool that does not run, runs out of time or exits non-zero is an error, never an empty
//! identity: an empty one would give every broken machine the same key.
//!
//! Revision History
//! - 2026-10-27T23:50:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-11-30T19:31:45Z @AI(typewright-v1 SPD-1 step R10, the VM gate's survivor RT02): the test also pins the `os:` line; on Linux the OS name, `linux`, is already in rustc's `host:` line, so the bare `contains` let a wrong OS survive.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// How long either tool may take to answer.
const TIMEOUT: std::time::Duration = std::time::Duration::from_secs(60);

fn answer(
  program: &str,
  arguments: &[&str],
  directory: &std::path::Path,
) -> std::result::Result<std::string::String, crate::mutate_error::MutateError> {
  let arguments: std::vec::Vec<std::string::String> = arguments
    .iter()
    .map(|argument| argument.to_string())
    .collect();
  let run = crate::run_command::run_command(program, &arguments, directory, &[], TIMEOUT)?;
  if run.exit_code == std::option::Option::Some(0) && !run.timed_out {
    std::result::Result::Ok(run.output)
  } else {
    std::result::Result::Err(crate::mutate_error::MutateError::Spawn {
      command: std::format!("{program} {}", arguments.join(" ")),
      reason: std::format!(
        "exit {:?}, timed out: {}, output: {}",
        run.exit_code,
        run.timed_out,
        run.output.trim()
      ),
    })
  }
}

/// The toolchain identity as seen from `directory`.
pub fn read_toolchain(
  directory: &std::path::Path,
) -> std::result::Result<std::string::String, crate::mutate_error::MutateError> {
  std::result::Result::Ok(crate::toolchain_identity::toolchain_identity(
    &answer("rustc", &["-vV"], directory)?,
    &answer("cargo", &["-V"], directory)?,
    std::env::consts::OS,
    std::env::consts::ARCH,
  ))
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_real_toolchain_answers_with_its_release_and_host() {
    // Test: from this crate's own directory the identity holds a `release:` line, a `host:` line, a cargo version
    // and this machine's OS and architecture, the OS as its own `os:` line.
    // Justification: the key must name the compiler that really built the mutant, and the answer must come from
    // the real tools, not a stub.
    let made = super::read_toolchain(std::path::Path::new(env!("CARGO_MANIFEST_DIR")));
    let text = made.unwrap_or_else(|error| std::panic!("read_toolchain failed: {error}"));
    std::assert!(text.contains("release: "), "{text}");
    std::assert!(text.contains("host: "), "{text}");
    std::assert!(text.contains("cargo:\ncargo "), "{text}");
    std::assert!(text.contains(std::env::consts::OS), "{text}");
    std::assert!(text.ends_with(std::env::consts::ARCH), "{text}");
    std::assert!(
      text.contains(&std::format!("\nos: {}\n", std::env::consts::OS)),
      "{text}"
    );
  }

  #[test]
  fn a_directory_that_does_not_exist_is_an_error_not_an_empty_identity() {
    // Test: asking from a directory that is not there is `Spawn`.
    // Justification: an empty or partial identity would give every broken machine the same key.
    match super::read_toolchain(std::path::Path::new("/nonexistent/typewright-mutate")) {
      std::result::Result::Err(crate::mutate_error::MutateError::Spawn { .. }) => {}
      other => std::panic!("expected Spawn, got {other:?}"),
    }
  }

  #[test]
  fn a_tool_that_exits_non_zero_is_an_error_carrying_what_it_said() {
    // Test: `rustc` with an argument it rejects exits non-zero, and `answer` reports `Spawn` with its output.
    // Justification: the exit-code check is the only thing between a failing tool and an identity made of its
    // error message.
    match super::answer(
      "rustc",
      &["--definitely-not-a-flag"],
      std::path::Path::new(env!("CARGO_MANIFEST_DIR")),
    ) {
      std::result::Result::Err(crate::mutate_error::MutateError::Spawn { reason, .. }) => {
        std::assert!(reason.contains("exit"), "{reason}");
      }
      other => std::panic!("expected Spawn, got {other:?}"),
    }
  }
}
