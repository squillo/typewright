//! `dispatch`: the command line to the work, and the work's result to the exit code.
//!
//! The whole of `main` apart from `std::process::exit`: parse (`parse_arguments`), route each command to the module
//! that does it, print its lines, and return the `GateExit`. A usage error is printed to standard error and is exit
//! 2; the commands' own lines go to standard output.
//!
//! Revision History
//! - 2026-10-28T14:00:00Z @AI(PRD-875-EXT P14 phase 4): NEW.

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
  }
}
