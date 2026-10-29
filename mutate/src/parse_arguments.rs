//! `parse_arguments`: the command line to a `Command` and its `Options`, or a usage message.
//!
//! STRICT, as the shipped tool's `case` was not: a flag a command does not take, a flag given twice, a flag without
//! its value, a value that is not a number where a number is wanted, an empty gate name in a list, and a missing or
//! extra positional are all refused. (`mutate-all.sh --only <a typo>` quietly ran nothing and printed
//! `ALL MUTATION GATES OK`; that false green starts here: an argument the tool does not understand is a usage error.)
//! Which gate names exist is `select_gates`' question, not this one's.
//!
//! Revision History
//! - 2026-10-28T09:00:00Z @AI(PRD-875-EXT P14 phase 4): NEW.

/// The usage line.
pub const USAGE: &str = "usage: typewright-mutate <list | preflight | run | pending | recover | prune | compare FIRST SECOND> [flags]\n  preflight: --repository DIR --only A,B\n  run:       --repository DIR --only A,B --ledger DIR --output DIR --reverify N --timeout SECONDS\n  pending, recover: --repository DIR\n  prune:     --repository DIR --ledger DIR --older-than DAYS --yes";

/// The flags each command accepts.
fn allowed_flags(command: &str) -> std::option::Option<&'static [&'static str]> {
  match command {
    "list" | "compare" => std::option::Option::Some(&[]),
    "preflight" => std::option::Option::Some(&["--repository", "--only"]),
    "run" => std::option::Option::Some(&[
      "--repository",
      "--only",
      "--ledger",
      "--output",
      "--reverify",
      "--timeout",
    ]),
    "pending" | "recover" => std::option::Option::Some(&["--repository"]),
    "prune" => std::option::Option::Some(&["--repository", "--ledger", "--older-than", "--yes"]),
    _ => std::option::Option::None,
  }
}

/// `value` as a count for `flag`, at least `least`.
fn count(flag: &str, value: &str, least: u64) -> std::result::Result<u64, std::string::String> {
  crate::ascii_number::ascii_number(value)
    .filter(|number| *number >= least)
    .ok_or_else(|| std::format!("`{flag}` wants a whole number of at least {least}, got `{value}`"))
}

/// `options` with `flag` set to `value`.
fn apply(
  options: crate::options::Options,
  flag: &str,
  value: &str,
) -> std::result::Result<crate::options::Options, std::string::String> {
  match flag {
    "--repository" => std::result::Result::Ok(crate::options::Options {
      repository: std::path::PathBuf::from(value),
      ..options
    }),
    "--ledger" => std::result::Result::Ok(crate::options::Options {
      ledger: std::option::Option::Some(std::path::PathBuf::from(value)),
      ..options
    }),
    "--output" => std::result::Result::Ok(crate::options::Options {
      output: std::option::Option::Some(std::path::PathBuf::from(value)),
      ..options
    }),
    "--only" => {
      let names: std::vec::Vec<std::string::String> =
        value.split(',').map(std::string::String::from).collect();
      if names.iter().any(std::string::String::is_empty) {
        return std::result::Result::Err(std::format!(
          "`--only` wants gate names separated by commas, got `{value}`"
        ));
      }
      std::result::Result::Ok(crate::options::Options {
        only: names,
        ..options
      })
    }
    "--reverify" => std::result::Result::Ok(crate::options::Options {
      reverify: usize::try_from(count(flag, value, 0)?)
        .map_err(|_| std::format!("`--reverify` is too large: `{value}`"))?,
      ..options
    }),
    "--timeout" => std::result::Result::Ok(crate::options::Options {
      timeout_seconds: count(flag, value, 1)?,
      ..options
    }),
    "--older-than" => std::result::Result::Ok(crate::options::Options {
      older_than_days: count(flag, value, 1)?,
      ..options
    }),
    other => std::result::Result::Err(std::format!("`{other}` has no handler")),
  }
}

/// The command and options in `arguments` (without the program name).
pub fn parse_arguments(
  arguments: &[std::string::String],
) -> std::result::Result<(crate::command::Command, crate::options::Options), std::string::String> {
  let Some((name, rest)) = arguments.split_first() else {
    return std::result::Result::Err(std::string::String::from(USAGE));
  };
  let Some(allowed) = allowed_flags(name) else {
    return std::result::Result::Err(std::format!("unknown command `{name}`\n{USAGE}"));
  };
  let mut options = crate::options::Options::default();
  let mut positionals: std::vec::Vec<std::string::String> = std::vec::Vec::new();
  let mut seen: std::vec::Vec<&str> = std::vec::Vec::new();
  let mut index = 0;
  while index < rest.len() {
    let argument = rest[index].as_str();
    if !argument.starts_with("--") {
      positionals.push(argument.to_string());
      index += 1;
      continue;
    }
    if !allowed.contains(&argument) {
      return std::result::Result::Err(std::format!(
        "`{argument}` is not a flag of `{name}`\n{USAGE}"
      ));
    }
    if seen.contains(&argument) {
      return std::result::Result::Err(std::format!("`{argument}` is given twice"));
    }
    seen.push(argument);
    if argument == "--yes" {
      options.yes = true;
      index += 1;
      continue;
    }
    let Some(value) = rest.get(index + 1).filter(|next| !next.starts_with("--")) else {
      return std::result::Result::Err(std::format!("`{argument}` needs a value"));
    };
    options = apply(options, argument, value)?;
    index += 2;
  }
  let command = match (name.as_str(), positionals.as_slice()) {
    ("compare", [first, second]) => crate::command::Command::Compare(
      std::path::PathBuf::from(first),
      std::path::PathBuf::from(second),
    ),
    ("compare", _) => {
      return std::result::Result::Err(std::string::String::from(
        "`compare` wants exactly two files: FIRST SECOND",
      ));
    }
    (other, []) => match other {
      "list" => crate::command::Command::List,
      "preflight" => crate::command::Command::Preflight,
      "run" => crate::command::Command::Run,
      "pending" => crate::command::Command::Pending,
      "recover" => crate::command::Command::Recover,
      _ => crate::command::Command::Prune,
    },
    (other, extra) => {
      return std::result::Result::Err(std::format!(
        "`{other}` takes no positional argument, got `{}`",
        extra.join(" ")
      ));
    }
  };
  std::result::Result::Ok((command, options))
}

#[cfg(test)]
mod tests {
  fn parse(
    line: &str,
  ) -> std::result::Result<(crate::command::Command, crate::options::Options), std::string::String>
  {
    let arguments: std::vec::Vec<std::string::String> = line
      .split_whitespace()
      .map(std::string::String::from)
      .collect();
    super::parse_arguments(&arguments)
  }

  fn refused(line: &str) -> std::string::String {
    match parse(line) {
      std::result::Result::Err(reason) => reason,
      std::result::Result::Ok(parsed) => std::panic!("`{line}` was accepted as {parsed:?}"),
    }
  }

  #[test]
  fn every_command_parses_with_its_defaults() {
    // Test: `list`, `preflight`, `run`, `pending`, `recover` and `prune` with no flags give their command and the
    // default options (current directory, no ledger or output override, no gate named, no reverify, 1800 s, 30
    // days, no deletion); `compare a b` gives the two paths.
    // Justification: the defaults are what a bare `typewright-mutate run` does.
    let defaults = crate::options::Options::default();
    for (line, command) in [
      ("list", crate::command::Command::List),
      ("preflight", crate::command::Command::Preflight),
      ("run", crate::command::Command::Run),
      ("pending", crate::command::Command::Pending),
      ("recover", crate::command::Command::Recover),
      ("prune", crate::command::Command::Prune),
    ] {
      std::assert_eq!(
        parse(line),
        std::result::Result::Ok((command, defaults.clone())),
        "{line}"
      );
    }
    std::assert_eq!(defaults.repository, std::path::PathBuf::from("."));
    std::assert_eq!(
      (defaults.timeout_seconds, defaults.older_than_days),
      (1800, 30)
    );
    std::assert_eq!(
      parse("compare a.out b.out"),
      std::result::Result::Ok((
        crate::command::Command::Compare(
          std::path::PathBuf::from("a.out"),
          std::path::PathBuf::from("b.out")
        ),
        defaults
      ))
    );
  }

  #[test]
  fn every_flag_lands_in_its_own_option() {
    // Test: `run` with all six of its flags, and `prune` with all four of its, set exactly the matching options
    // and leave the others at their defaults.
    // Justification: a flag wired to the wrong field is a silent misconfiguration (a ledger written where the
    // output belongs).
    let (command, options) = parse(
      "run --repository /r --only window,host-core --ledger /l --output /o --reverify 3 --timeout 90",
    )
    .unwrap_or_else(|reason| std::panic!("{reason}"));
    std::assert_eq!(command, crate::command::Command::Run);
    std::assert_eq!(options.repository, std::path::PathBuf::from("/r"));
    std::assert_eq!(options.only, ["window", "host-core"]);
    std::assert_eq!(
      options.ledger,
      std::option::Option::Some(std::path::PathBuf::from("/l"))
    );
    std::assert_eq!(
      options.output,
      std::option::Option::Some(std::path::PathBuf::from("/o"))
    );
    std::assert_eq!((options.reverify, options.timeout_seconds), (3, 90));
    std::assert_eq!((options.yes, options.older_than_days), (false, 30));
    let (command, options) = parse("prune --repository /r --ledger /l --older-than 7 --yes")
      .unwrap_or_else(|reason| std::panic!("{reason}"));
    std::assert_eq!(command, crate::command::Command::Prune);
    std::assert_eq!((options.yes, options.older_than_days), (true, 7));
    std::assert_eq!(
      options.ledger,
      std::option::Option::Some(std::path::PathBuf::from("/l"))
    );
    std::assert_eq!((options.reverify, options.timeout_seconds), (0, 1800));
    let (_, preflight) =
      parse("preflight --only digest").unwrap_or_else(|reason| std::panic!("{reason}"));
    std::assert_eq!(preflight.only, ["digest"]);
  }

  #[test]
  fn no_command_and_an_unknown_command_are_usage_errors() {
    // Test: nothing at all gives the usage line; `frobnicate` is refused by name with the usage line.
    // Justification: the first word decides everything after it.
    std::assert!(refused("").starts_with("usage:"));
    let unknown = refused("frobnicate");
    std::assert!(
      unknown.contains("unknown command `frobnicate`") && unknown.contains("usage:"),
      "{unknown}"
    );
  }

  #[test]
  fn a_flag_the_command_does_not_take_is_refused_by_name() {
    // Test: `--yes` on `run`, `--reverify` on `prune`, `--only` on `pending`, and any flag on `list` and on
    // `compare` are each refused as "not a flag of".
    // Justification: a flag that is silently ignored is a flag someone believes in. `run --yes` must not look
    // accepted.
    for line in [
      "run --yes",
      "prune --reverify 1",
      "pending --only a",
      "list --repository /r",
      "compare a b --yes",
    ] {
      std::assert!(refused(line).contains("is not a flag of"), "{line}");
    }
  }

  #[test]
  fn a_repeated_flag_a_missing_value_and_a_value_that_looks_like_a_flag_are_refused() {
    // Test: `--only a --only b`, `--yes --yes`, `--only` at the end, `--only --ledger x` (the value is another
    // flag), and `--timeout --yes` each give their own message.
    // Justification: the last of two values silently winning, or a flag swallowing the next flag, is how a
    // command line means something other than what was typed.
    std::assert!(refused("run --only a --only b").contains("given twice"));
    std::assert!(refused("prune --yes --yes").contains("given twice"));
    std::assert!(refused("run --only").contains("needs a value"));
    std::assert!(refused("run --only --ledger x").contains("needs a value"));
    std::assert!(refused("prune --older-than --yes").contains("needs a value"));
  }

  #[test]
  fn counts_must_be_whole_numbers_within_their_least_and_gate_lists_must_not_have_holes() {
    // Test: `--reverify` takes 0 and refuses `-1`, `+1` and `1x`; `--timeout` and
    // `--older-than` refuse 0 and accept 1; `--reverify` past usize is refused; `--only a,,b`, `--only ,a` and
    // `--only a,` are refused.
    // Justification: a zero timeout would stop every mutant at once and read as "all crashed"; a hole in a gate
    // list would select nothing under a name nobody typed.
    std::assert!(parse("run --reverify 0").is_ok());
    for line in [
      "run --reverify -1",
      "run --reverify +1",
      "run --reverify 1x",
    ] {
      std::assert!(refused(line).contains("whole number"), "{line}");
    }
    std::assert!(refused("run --timeout 0").contains("at least 1"));
    std::assert!(parse("run --timeout 1").is_ok());
    std::assert!(refused("prune --older-than 0").contains("at least 1"));
    std::assert!(parse("prune --older-than 1").is_ok());
    std::assert!(refused("run --reverify 99999999999999999999").contains("whole number"));
    for line in ["run --only a,,b", "run --only ,a", "run --only a,"] {
      std::assert!(refused(line).contains("separated by commas"), "{line}");
    }
  }

  #[test]
  fn positionals_are_for_compare_only_and_compare_wants_exactly_two() {
    // Test: `run extra` and `list extra` are refused; `compare` with none, one and three files is refused.
    // Justification: a stray word after `run` is more likely a gate name that forgot `--only` than nothing.
    std::assert!(refused("run window").contains("takes no positional argument"));
    std::assert!(refused("list now").contains("takes no positional argument"));
    for line in ["compare", "compare a", "compare a b c"] {
      std::assert!(refused(line).contains("exactly two files"), "{line}");
    }
  }
}
