//! `parse_arguments`: the command line to a `Command` and its `Options`, or a usage message.
//!
//! STRICT, as the shipped tool's `case` was not: a flag a command does not take, a flag given twice, a flag without
//! its value, a value that is not a number where a number is wanted, an empty gate name in a list, and a missing or
//! extra positional are all refused. (`mutate-all.sh --only <a typo>` quietly ran nothing and printed
//! `ALL MUTATION GATES OK`; that false green starts here: an argument the tool does not understand is a usage error.)
//! Which gate names exist is `select_gates`' question, not this one's.
//!
//! Revision History
//! - 2026-10-28T09:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-11-06T19:44:36Z @AI(typewright-v1 P14 phase 5, lane L5): ADDED the `receipt write` and `receipt verify` commands, every addition LAST in its place so no existing mutation row retargets: the usage text, two `allowed_flags` arms after `prune`, the `--receipt` and `--bash-output` handlers after `--older-than`, one `receipt` arm before the `(other, [])` arm, and `receipt_verb` and `receipt_command` after `parse_arguments`. The flag table is now picked by the verb pair (`receipt verify`), so a bare `receipt`, `receipt bogus` and `receipt --repository /r verify` are unknown commands and can never reach the `prune` default. Extended four tests by added lines and added `PAR1` to `PAR5`.
//! - 2026-11-06T21:08:48Z @AI(typewright-v1 P14 phase 5, orchestrator): `apply` and `every_flag_lands_in_its_own_option` had been pushed past 50 code lines by this landing (53 and 54): the two receipt flag arms' bodies are `set_receipt` and `set_bash_output` (new, LAST before the tests, same lines), and the receipt cases of the flag test are their own test, `every_receipt_flag_lands_in_its_own_option`, with every case and expected value unchanged.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The usage line.
pub const USAGE: &str = "usage: typewright-mutate <list | preflight | run | pending | recover | prune | compare FIRST SECOND | receipt write | receipt verify> [flags]\n  preflight: --repository DIR --only A,B\n  run:       --repository DIR --only A,B --ledger DIR --output DIR --reverify N --timeout SECONDS\n  pending, recover: --repository DIR\n  prune:     --repository DIR --ledger DIR --older-than DAYS --yes\n  receipt write:  --repository DIR --ledger DIR --receipt FILE --bash-output FILE\n  receipt verify: --repository DIR --receipt FILE\n  (the verb comes straight after `receipt`, before any flag)";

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
    "receipt write" => {
      std::option::Option::Some(&["--repository", "--ledger", "--receipt", "--bash-output"])
    }
    "receipt verify" => std::option::Option::Some(&["--repository", "--receipt"]),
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
    "--receipt" => std::result::Result::Ok(set_receipt(options, value)),
    "--bash-output" => std::result::Result::Ok(set_bash_output(options, value)),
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
  let verb = receipt_verb(name, rest);
  let Some(allowed) = allowed_flags(&verb) else {
    return std::result::Result::Err(std::format!("unknown command `{verb}`\n{USAGE}"));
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
        "`{argument}` is not a flag of `{verb}`\n{USAGE}"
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
    ("receipt", words) => receipt_command(words)?,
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

/// The word that picks a command's flag table: `receipt write` or `receipt verify` when the first word after
/// `receipt` is not a flag, else `name` itself. The verb must come first, so a bare `receipt`, `receipt bogus` and
/// `receipt --repository /r verify` are unknown commands (a refusal) and never the `prune` default.
fn receipt_verb(name: &str, rest: &[std::string::String]) -> std::string::String {
  match (name, rest.first()) {
    ("receipt", std::option::Option::Some(word)) if !word.starts_with("--") => {
      std::format!("receipt {word}")
    }
    _ => name.to_string(),
  }
}

/// The command a `receipt` line names, from its positional words: exactly one verb, `write` or `verify`.
fn receipt_command(
  words: &[std::string::String],
) -> std::result::Result<crate::command::Command, std::string::String> {
  match words {
    [verb] if verb == "write" => std::result::Result::Ok(crate::command::Command::ReceiptWrite),
    [verb] if verb == "verify" => std::result::Result::Ok(crate::command::Command::ReceiptVerify),
    _ => std::result::Result::Err(std::string::String::from(
      "`receipt` wants exactly one verb: write or verify",
    )),
  }
}

/// `options` with the receipt file set to `value` (`--receipt`).
fn set_receipt(options: crate::options::Options, value: &str) -> crate::options::Options {
  crate::options::Options {
    receipt: std::option::Option::Some(std::path::PathBuf::from(value)),
    ..options
  }
}

/// `options` with the bash gate's output file set to `value` (`--bash-output`).
fn set_bash_output(options: crate::options::Options, value: &str) -> crate::options::Options {
  crate::options::Options {
    bash_output: std::option::Option::Some(std::path::PathBuf::from(value)),
    ..options
  }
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
    // Phase 5 added `receipt write` and `receipt verify`, which also leave every option at its default.
    // Justification: the defaults are what a bare `typewright-mutate run` does.
    let defaults = crate::options::Options::default();
    for (line, command) in [
      ("list", crate::command::Command::List),
      ("preflight", crate::command::Command::Preflight),
      ("run", crate::command::Command::Run),
      ("pending", crate::command::Command::Pending),
      ("recover", crate::command::Command::Recover),
      ("prune", crate::command::Command::Prune),
      ("receipt write", crate::command::Command::ReceiptWrite),
      ("receipt verify", crate::command::Command::ReceiptVerify),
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
    // Phase 5 added the flags of the OTHER receipt verb: `receipt verify --bash-output x`, `receipt write --reverify 1`.
    // Justification: a flag that is silently ignored is a flag someone believes in. `run --yes` must not look
    // accepted.
    for line in [
      "run --yes",
      "prune --reverify 1",
      "pending --only a",
      "list --repository /r",
      "compare a b --yes",
      "receipt verify --bash-output x",
      "receipt write --reverify 1",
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
    // Phase 5 added: `receipt`, `receipt bogus`, a verb after a flag, and `receipt verify extra` are refused too.
    std::assert!(refused("run window").contains("takes no positional argument"));
    std::assert!(refused("list now").contains("takes no positional argument"));
    for line in ["compare", "compare a", "compare a b c"] {
      std::assert!(refused(line).contains("exactly two files"), "{line}");
    }
    for line in ["receipt", "receipt bogus", "receipt --repository /r verify"] {
      std::assert!(refused(line).contains("unknown command `receipt"), "{line}");
    }
    std::assert!(refused("receipt verify extra").contains("exactly one verb"));
  }

  #[test]
  fn receipt_write_and_receipt_verify_parse_with_their_flags_landing_in_their_own_options() {
    // Test: `receipt write` with its four flags (in an order other than the usage line's) and `receipt verify` with
    // its two give `ReceiptWrite` and `ReceiptVerify`, and the WHOLE `Options` equals the defaults with exactly
    // those fields set, each to its own distinct value.
    // Justification: a receipt flag wired to the wrong field (the receipt path read as the bash output, or the
    // ledger as the repository) would write or check a file nobody named, and only a whole-struct comparison with
    // distinct values catches a swap.
    let (command, options) =
      parse("receipt write --bash-output /b/m.out --receipt /x/r.txt --ledger /l --repository /r")
        .unwrap_or_else(|reason| std::panic!("{reason}"));
    std::assert_eq!(command, crate::command::Command::ReceiptWrite);
    std::assert_eq!(
      options,
      crate::options::Options {
        repository: std::path::PathBuf::from("/r"),
        ledger: std::option::Option::Some(std::path::PathBuf::from("/l")),
        receipt: std::option::Option::Some(std::path::PathBuf::from("/x/r.txt")),
        bash_output: std::option::Option::Some(std::path::PathBuf::from("/b/m.out")),
        ..crate::options::Options::default()
      }
    );
    let (command, options) = parse("receipt verify --receipt /x/r.txt --repository /r2")
      .unwrap_or_else(|reason| std::panic!("{reason}"));
    std::assert_eq!(command, crate::command::Command::ReceiptVerify);
    std::assert_eq!(
      options,
      crate::options::Options {
        repository: std::path::PathBuf::from("/r2"),
        receipt: std::option::Option::Some(std::path::PathBuf::from("/x/r.txt")),
        ..crate::options::Options::default()
      }
    );
  }

  #[test]
  fn a_bare_receipt_and_an_unknown_receipt_verb_are_unknown_commands_and_never_prune() {
    // Test: `receipt` alone and `receipt bogus` are errors that say `unknown command`, and neither parses to
    // `Prune` (the `_ => Command::Prune` arm of the final match, which a bare word with no positionals reaches).
    // Justification: an incomplete `receipt` must fail closed; reading it as `prune` would run the ledger's
    // dry-run listing, and with `--yes` a deletion, for a user who meant to check a receipt (the design book ch15 §126).
    for line in ["receipt", "receipt bogus"] {
      let parsed = parse(line);
      std::assert!(parsed.is_err(), "{line} parsed as {parsed:?}");
      std::assert!(
        !std::matches!(
          parsed,
          std::result::Result::Ok((crate::command::Command::Prune, _))
        ),
        "{line}"
      );
      std::assert!(refused(line).contains("unknown command `receipt"), "{line}");
    }
    std::assert!(refused("receipt").contains("usage:"));
  }

  #[test]
  fn a_flag_of_the_other_receipt_verb_is_refused_by_name() {
    // Test: `--bash-output` on `receipt verify` and `--reverify` on `receipt write` are refused as "not a flag of"
    // the VERB PAIR (`receipt verify`, `receipt write`), as is `--ledger` on `receipt verify`; the receipt flags
    // are refused on `run` and on `prune`.
    // Justification: flags are keyed by the verb pair, not by the word `receipt`: a flag that is silently ignored is
    // a flag someone believes in (`receipt verify --bash-output x` must not look as if it read that output).
    let reason = refused("receipt verify --bash-output x");
    std::assert!(
      reason.contains("`--bash-output` is not a flag of `receipt verify`"),
      "{reason}"
    );
    let reason = refused("receipt write --reverify 1");
    std::assert!(
      reason.contains("`--reverify` is not a flag of `receipt write`"),
      "{reason}"
    );
    std::assert!(
      refused("receipt verify --ledger /l")
        .contains("`--ledger` is not a flag of `receipt verify`")
    );
    std::assert!(refused("receipt write --only a").contains("is not a flag of `receipt write`"));
    std::assert!(refused("run --receipt /x").contains("`--receipt` is not a flag of `run`"));
    std::assert!(refused("prune --bash-output /x").contains("is not a flag of `prune`"));
  }

  #[test]
  fn receipt_verify_with_an_extra_positional_or_the_verb_after_a_flag_is_refused() {
    // Test: `receipt verify extra`, `receipt write extra`, `receipt verify write` and `receipt write write` say
    // "exactly one verb"; the verb after a flag (`receipt --repository /r verify`, `receipt --receipt /x write`)
    // is an unknown command `receipt`.
    // Justification: a second word must not be swallowed (`receipt verify extra` is not `receipt verify`), and the
    // verb comes first so a flag cannot hide a missing verb from the flag-table lookup.
    for line in [
      "receipt verify extra",
      "receipt write extra",
      "receipt verify write",
      "receipt write write",
    ] {
      std::assert!(refused(line).contains("exactly one verb"), "{line}");
    }
    for line in [
      "receipt --repository /r verify",
      "receipt --receipt /x write",
    ] {
      std::assert!(
        refused(line).contains("unknown command `receipt`"),
        "{line}"
      );
    }
  }

  #[test]
  fn the_usage_names_both_receipt_verbs() {
    // Test: `USAGE` holds `receipt write` and `receipt verify`, their flags `--receipt` and `--bash-output`, and the
    // unknown-command message carries it.
    // Justification: the usage line is the only help the tool prints; a verb it does not list is a verb nobody finds.
    std::assert!(super::USAGE.contains("receipt write"));
    std::assert!(super::USAGE.contains("receipt verify"));
    std::assert!(super::USAGE.contains("--receipt") && super::USAGE.contains("--bash-output"));
    std::assert!(refused("frobnicate").contains("receipt verify"));
  }

  #[test]
  fn every_receipt_flag_lands_in_its_own_option() {
    // Test: `receipt write` with its four flags and `receipt verify` with its two each set exactly the matching
    // options, compared as a whole `Options`, and leave the others at their defaults.
    // Justification: a flag wired to the wrong field is a silent misconfiguration (a receipt written where the
    // bash output belongs); comparing the whole `Options` also shows that no other field moved.
    let (command, options) =
      parse("receipt write --repository /r --ledger /l --receipt /rc --bash-output /b")
        .unwrap_or_else(|reason| std::panic!("{reason}"));
    std::assert_eq!(command, crate::command::Command::ReceiptWrite);
    std::assert_eq!(
      options,
      crate::options::Options {
        repository: std::path::PathBuf::from("/r"),
        ledger: std::option::Option::Some(std::path::PathBuf::from("/l")),
        receipt: std::option::Option::Some(std::path::PathBuf::from("/rc")),
        bash_output: std::option::Option::Some(std::path::PathBuf::from("/b")),
        ..crate::options::Options::default()
      }
    );
    let (command, options) = parse("receipt verify --repository /r --receipt /rc")
      .unwrap_or_else(|reason| std::panic!("{reason}"));
    std::assert_eq!(command, crate::command::Command::ReceiptVerify);
    std::assert_eq!(
      options,
      crate::options::Options {
        repository: std::path::PathBuf::from("/r"),
        receipt: std::option::Option::Some(std::path::PathBuf::from("/rc")),
        ..crate::options::Options::default()
      }
    );
  }
}
