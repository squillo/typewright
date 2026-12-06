//! `dispatch`: the command line to the work, and the work's result to the exit code.
//!
//! The whole of `main` apart from `std::process::exit`: parse (`parse_arguments`), route each command to the module
//! that does it, print its lines, and return the `GateExit`. A usage error is printed to standard error and is exit
//! 2; the commands' own lines go to standard output.
//!
//! Revision History
//! - 2026-10-28T14:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-11-06T19:44:36Z @AI(typewright-v1 P14 phase 5, lane L5): ADDED the `ReceiptWrite` and `ReceiptVerify` arms (LAST, after `Run`) and `receipt_path`, `receipt_write`, `receipt_verify` (at the end of the file), so no existing mutation row retargets. Both verbs need the orchestrator's identity (`settings(true)`) and use `crate::gates::GATES` whole: the `gates()` closure goes through `select_gates`, which drops the `mutate` gate, and a receipt must cover all eighteen.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

fn emit(
  result: (
    crate::gate_exit::GateExit,
    std::vec::Vec<std::string::String>,
  ),
) -> crate::gate_exit::GateExit {
  result.1.iter().for_each(|line| std::println!("{line}"));
  result.0
}

fn refuse(message: &str) -> crate::gate_exit::GateExit {
  std::eprintln!("{message}");
  crate::gate_exit::GateExit::Refused
}

/// Runs the command in `arguments` (the command line without the program name).
pub fn dispatch(arguments: &[std::string::String]) -> crate::gate_exit::GateExit {
  let (command, options) = match crate::parse_arguments::parse_arguments(arguments) {
    std::result::Result::Ok(parsed) => parsed,
    std::result::Result::Err(message) => return refuse(&message),
  };
  let settings =
    |needs_instrument: bool| crate::resolve_settings::resolve_settings(&options, needs_instrument);
  let gates = || crate::select_gates::select_gates(&options.only, &crate::gates::GATES);
  match command {
    crate::command::Command::List => {
      std::print!(
        "{}",
        crate::render_gate_list::render_gate_list(&crate::gates::GATES)
      );
      crate::gate_exit::GateExit::Ok
    }
    crate::command::Command::Compare(first, second) => {
      emit(crate::compare_command::compare_command(&first, &second))
    }
    crate::command::Command::Pending => match settings(false) {
      std::result::Result::Ok(settings) => {
        emit(crate::pending_command::pending_command(&settings.journal))
      }
      std::result::Result::Err(message) => refuse(&message),
    },
    crate::command::Command::Recover => match settings(false) {
      std::result::Result::Ok(settings) => {
        emit(crate::recover_command::recover_command(&settings.journal))
      }
      std::result::Result::Err(message) => refuse(&message),
    },
    crate::command::Command::Prune => match settings(false) {
      std::result::Result::Ok(settings) => emit(crate::prune_command::prune_command(
        &settings.ledger,
        settings.now_seconds,
        options.older_than_days,
        options.yes,
      )),
      std::result::Result::Err(message) => refuse(&message),
    },
    crate::command::Command::Preflight => match (settings(false), gates()) {
      (std::result::Result::Ok(settings), std::result::Result::Ok(gates)) => {
        match crate::preflight_problems::preflight_problems(&settings, &gates) {
          std::result::Result::Ok(problems) if problems.is_empty() => {
            std::println!("pre-flight OK: every selected mutant fragment occurs, in code");
            crate::gate_exit::GateExit::Ok
          }
          std::result::Result::Ok(problems) => {
            problems.iter().for_each(|line| std::eprintln!("{line}"));
            crate::gate_exit::GateExit::Refused
          }
          std::result::Result::Err(error) => refuse(&std::format!("{error}")),
        }
      }
      (std::result::Result::Err(message), _) | (_, std::result::Result::Err(message)) => {
        refuse(&message)
      }
    },
    crate::command::Command::Run => match (settings(true), gates()) {
      (std::result::Result::Ok(settings), std::result::Result::Ok(gates)) => {
        crate::run_gates::run_gates(&settings, &gates, &|line: &str| std::println!("{line}"))
      }
      (std::result::Result::Err(message), _) | (_, std::result::Result::Err(message)) => {
        refuse(&message)
      }
    },
    crate::command::Command::ReceiptWrite => receipt_write(&options, settings(true)),
    crate::command::Command::ReceiptVerify => receipt_verify(&options, settings(true)),
  }
}

/// The receipt file: `--receipt`, else `receipt::FILE` at the repository root.
fn receipt_path(
  options: &crate::options::Options,
  settings: &crate::run_settings::RunSettings,
) -> std::path::PathBuf {
  options
    .receipt
    .clone()
    .unwrap_or_else(|| settings.repository.join(crate::receipt::FILE))
}

/// `receipt write` on every gate of the table (never the `--only` selection: the receipt covers all of them).
fn receipt_write(
  options: &crate::options::Options,
  settings: std::result::Result<crate::run_settings::RunSettings, std::string::String>,
) -> crate::gate_exit::GateExit {
  match settings {
    std::result::Result::Ok(settings) => emit(crate::receipt_write_command::receipt_write_command(
      &settings,
      &crate::gates::GATES,
      &receipt_path(options, &settings),
      options.bash_output.as_deref(),
    )),
    std::result::Result::Err(message) => refuse(&message),
  }
}

/// `receipt verify` against every gate of the table, `mutate` included (it runs no judge).
fn receipt_verify(
  options: &crate::options::Options,
  settings: std::result::Result<crate::run_settings::RunSettings, std::string::String>,
) -> crate::gate_exit::GateExit {
  match settings {
    std::result::Result::Ok(settings) => {
      emit(crate::receipt_verify_command::receipt_verify_command(
        &settings,
        &crate::gates::GATES,
        &receipt_path(options, &settings),
      ))
    }
    std::result::Result::Err(message) => refuse(&message),
  }
}
