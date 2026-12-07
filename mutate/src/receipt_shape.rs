//! `receipt_shape`: whether a receipt's gates are exactly the gate table's, each in the form a passing gate has.
//!
//! The one check shared by the encoder (which must not write what the decoder would refuse) and the decoder (which
//! must not believe what the table does not say). The first problem found is the one returned, in a fixed order:
//! a gate named twice, a gate the table lacks, a table gate the receipt lacks, the right gates in the wrong order,
//! then gate by gate (in table order) a wrong list name, the wrong judge, no rows at all, and counts that do not
//! add up. Putting duplicate before missing means a receipt with both says `DuplicateGate`, the more specific
//! fault. A name that came from a file is cut to 48 characters before it is put in a problem, so a hostile file
//! cannot make an error message long; the message prints it escaped.
//!
//! The `mutate` gate is judged by the bash tool and every other gate by the runner (the design book ch15 §78: an
//! instrument must not judge its own code), so a receipt that says otherwise is refused here, not later.
//!
//! Revision History
//! - 2026-11-06T19:49:34Z @AI(typewright-v1 P14 phase 5): NEW (lane L2).
//! - 2026-11-06T20:10:20Z @AI(typewright-v1 P14 phase 5, orchestrator): the 48-character name cut had three homes (a private const in receipt_shape, receipt_decode and receipt_verify); it is now `ReceiptProblem::NAME_CUT` and `ReceiptProblem::cut`, ONE home.
//! - 2026-11-06T20:43:29Z @AI(typewright-v1 P14 phase 5, orchestrator): a test for the three call sites of the name cut that no test saw with a long name (`DuplicateGate`, `WrongOrder.found`, `WrongList.found`); found when the mutation rows were written.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T17:26:00Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): the test fixture receipt names no refusal (`refusals` is empty); no code changed.

/// The first gate name that repeats an earlier one, in file order.
fn duplicate(names: &[&str]) -> std::option::Option<crate::receipt_problem::ReceiptProblem> {
  names.iter().enumerate().find_map(|(index, name)| {
    names
      .iter()
      .take(index)
      .any(|earlier| earlier == name)
      .then(|| crate::receipt_problem::ReceiptProblem::DuplicateGate {
        name: crate::receipt_problem::ReceiptProblem::cut(name),
      })
  })
}

/// The first gate name, in file order, that the table does not have.
fn extra(
  names: &[&str],
  gates: &[crate::gate::Gate],
) -> std::option::Option<crate::receipt_problem::ReceiptProblem> {
  names
    .iter()
    .find(|name| !gates.iter().any(|gate| gate.name == **name))
    .map(|name| crate::receipt_problem::ReceiptProblem::ExtraGate {
      name: crate::receipt_problem::ReceiptProblem::cut(name),
    })
}

/// The first table gate, in table order, that the receipt does not have.
fn missing(
  names: &[&str],
  gates: &[crate::gate::Gate],
) -> std::option::Option<crate::receipt_problem::ReceiptProblem> {
  gates
    .iter()
    .find(|gate| !names.contains(&gate.name))
    .map(|gate| crate::receipt_problem::ReceiptProblem::MissingGate {
      name: gate.name.into(),
    })
}

/// The first position (counting from one) where the receipt's gate is not the table's.
fn out_of_order(
  names: &[&str],
  gates: &[crate::gate::Gate],
) -> std::option::Option<crate::receipt_problem::ReceiptProblem> {
  names
    .iter()
    .zip(gates)
    .enumerate()
    .find(|(_, (name, gate))| **name != gate.name)
    .map(
      |(index, (name, gate))| crate::receipt_problem::ReceiptProblem::WrongOrder {
        position: index + 1,
        found: crate::receipt_problem::ReceiptProblem::cut(name),
        expected: gate.name.into(),
      },
    )
}

/// What is wrong with one gate's entry, if anything: list, judge, emptiness, counts, in that order.
fn entry_problem(
  entry: &crate::gate_entry::GateEntry,
  gate: &crate::gate::Gate,
) -> std::option::Option<crate::receipt_problem::ReceiptProblem> {
  if entry.list != gate.list {
    return std::option::Option::Some(crate::receipt_problem::ReceiptProblem::WrongList {
      gate: gate.name.into(),
      found: crate::receipt_problem::ReceiptProblem::cut(&entry.list),
      expected: gate.list.into(),
    });
  }
  let bash = gate.name == crate::select_gates::BASH_ONLY_GATE;
  if bash != std::matches!(entry.judged_by, crate::judged_by::JudgedBy::Bash { .. }) {
    return std::option::Option::Some(crate::receipt_problem::ReceiptProblem::WrongJudge {
      gate: gate.name.into(),
      expected: (if bash {
        crate::receipt_encode::BASH
      } else {
        crate::receipt_encode::RUNNER
      })
      .into(),
    });
  }
  if entry.rows == 0 {
    return std::option::Option::Some(crate::receipt_problem::ReceiptProblem::EmptyGate {
      gate: gate.name.into(),
    });
  }
  match entry.killed.checked_add(entry.expected) {
    std::option::Option::Some(sum) if sum == entry.rows => std::option::Option::None,
    _ => std::option::Option::Some(crate::receipt_problem::ReceiptProblem::NotAllKilled {
      gate: gate.name.into(),
      rows: entry.rows,
      killed: entry.killed,
      expected: entry.expected,
    }),
  }
}

/// `Ok` if `receipt` has exactly the gates of `gates` (the table), in its order, each well formed.
pub fn receipt_shape(
  receipt: &crate::receipt::Receipt,
  gates: &[crate::gate::Gate],
) -> std::result::Result<(), crate::receipt_problem::ReceiptProblem> {
  let names: std::vec::Vec<&str> = receipt
    .gates
    .iter()
    .map(|entry| entry.name.as_str())
    .collect();
  let problem = duplicate(&names)
    .or_else(|| extra(&names, gates))
    .or_else(|| missing(&names, gates))
    .or_else(|| out_of_order(&names, gates))
    .or_else(|| {
      receipt
        .gates
        .iter()
        .zip(gates)
        .find_map(|(entry, gate)| entry_problem(entry, gate))
    });
  match problem {
    std::option::Option::Some(problem) => std::result::Result::Err(problem),
    std::option::Option::None => std::result::Result::Ok(()),
  }
}

#[cfg(test)]
mod tests {
  type Problem = crate::receipt_problem::ReceiptProblem;
  type Receipt = crate::receipt::Receipt;
  type Entry = crate::gate_entry::GateEntry;
  type Judged = crate::judged_by::JudgedBy;

  fn key(hex: &str) -> crate::key::Key {
    crate::key::Key::parse(hex).unwrap_or_else(|| std::panic!("not a key: {hex}"))
  }

  /// The two-gate table of the fixture: `digest` (runner) and `mutate` (bash).
  fn table() -> [crate::gate::Gate; 2] {
    [crate::gates::GATES[0], crate::gates::GATES[16]]
  }

  fn digest_entry() -> Entry {
    Entry {
      name: "digest".to_string(),
      list: "mutants-digest.tsv".to_string(),
      list_digest: key("e227c7971b207c43b84d136236aec55a6bee217fe79226197dcf6e4d1332af39"),
      base: key("e19c44af54725751ae57275c233a9e72aacdce4aea9e135c22a3ac1a3d25f877"),
      rows: 2,
      killed: 1,
      expected: 1,
      judged_by: Judged::Runner,
      row_digest: key("2763319fc50fbd01705d0b3813d7c0b361786db9185441382d94be243f26902a"),
    }
  }

  fn mutate_entry() -> Entry {
    Entry {
      name: "mutate".to_string(),
      list: "mutants-mutate.tsv".to_string(),
      list_digest: key("a343c81f74c8f76f8586ff4cd3790360a068efefd6dd37deeacc84387dfbcb0b"),
      base: key("3b5a07da25548edd076b423418701712dc5db353065783d02a945c40422ab357"),
      rows: 1,
      killed: 1,
      expected: 0,
      judged_by: Judged::Bash {
        tree: key("8fa1c88433224a2347f9dae823781353329222aa372112b3a45f2b17b2153c17"),
      },
      row_digest: key("61ffe42afb79685ccfad7d990575985137bc278789012d82f8d031e137141e27"),
    }
  }

  fn ghost(name: &str) -> Entry {
    Entry {
      name: name.to_string(),
      ..digest_entry()
    }
  }

  fn with(gates: std::vec::Vec<Entry>) -> Receipt {
    Receipt { gates, ..fixture() }
  }

  fn fixture() -> Receipt {
    Receipt {
      instrument: key("7d2f3bcf86abc468621088a259a303935d2a6c1dc6729df093a953c04d421370"),
      toolchain: key("7fad610104550c015cca06bb43664aafdb4c04ae7456f7a1b46fe1661f2a827e"),
      gates: std::vec![digest_entry(), mutate_entry()],
      refusals: std::vec::Vec::new(),
    }
  }

  fn refusal(receipt: &Receipt) -> Problem {
    match super::receipt_shape(receipt, &table()) {
      Err(problem) => problem,
      Ok(()) => std::panic!("the shape check accepted a receipt it must refuse"),
    }
  }

  #[test]
  fn a_receipt_that_matches_the_table_is_accepted() {
    // Test: the two-gate fixture receipt (a runner gate `digest` and the bash gate `mutate`) matches the table
    // `[GATES[0], GATES[16]]`.
    // Justification: the accepting case, so that every refusal below is a refusal of a change to something good.
    std::assert_eq!(super::receipt_shape(&fixture(), &table()), Ok(()));
  }

  #[test]
  fn a_gate_named_twice_is_a_duplicate_and_a_duplicate_outranks_a_missing_gate() {
    // Test: `digest` twice (so `mutate` is also missing) is `DuplicateGate` naming `digest`.
    // Justification: when a receipt has several faults the more specific one is named; a duplicate is not a
    // missing gate, and the order of the checks is part of the contract.
    std::assert_eq!(
      refusal(&with(std::vec![digest_entry(), digest_entry()])),
      Problem::DuplicateGate {
        name: "digest".into()
      }
    );
  }

  #[test]
  fn a_gate_the_table_lacks_is_extra_and_its_name_is_cut_at_forty_eight_characters() {
    // Test: a third gate `ghost` is `ExtraGate`; a name of 48 characters is kept whole, one of 49 loses its last
    // character, and 49 two-byte characters are cut to 48 CHARACTERS (not 48 bytes).
    // Justification: the name came from a file nobody trusts; the cut bounds the error message and must count
    // characters so it can never split one.
    let extra = |name: &str| {
      refusal(&with(std::vec![
        digest_entry(),
        mutate_entry(),
        ghost(name)
      ]))
    };
    std::assert_eq!(
      extra("ghost"),
      Problem::ExtraGate {
        name: "ghost".into()
      }
    );
    std::assert_eq!(
      extra(&"x".repeat(48)),
      Problem::ExtraGate {
        name: "x".repeat(48)
      }
    );
    std::assert_eq!(
      extra(&"x".repeat(49)),
      Problem::ExtraGate {
        name: "x".repeat(48)
      }
    );
    std::assert_eq!(
      extra(&"\u{e9}".repeat(49)),
      Problem::ExtraGate {
        name: "\u{e9}".repeat(48)
      }
    );
  }

  #[test]
  fn a_table_gate_the_receipt_lacks_is_missing_and_the_first_in_table_order_is_named() {
    // Test: a receipt with no gates is missing `digest` first (both are absent); with only `mutate` it is missing
    // `digest`, with only `digest` it is missing `mutate`.
    // Justification: a gate added to the table after the receipt was written is the case this exists for; naming
    // the first one in table order makes the message the same however the receipt was damaged.
    std::assert_eq!(
      refusal(&with(std::vec![])),
      Problem::MissingGate {
        name: "digest".into()
      }
    );
    std::assert_eq!(
      refusal(&with(std::vec![mutate_entry()])),
      Problem::MissingGate {
        name: "digest".into()
      }
    );
    std::assert_eq!(
      refusal(&with(std::vec![digest_entry()])),
      Problem::MissingGate {
        name: "mutate".into()
      }
    );
  }

  #[test]
  fn the_right_gates_in_the_wrong_order_name_the_first_position_that_differs_counting_from_one() {
    // Test: the two gates swapped differ at position 1 (found `mutate`, expected `digest`); against the
    // three-gate table `[digest, host-core, mutate]` the receipt `[digest, mutate, host-core]` first differs at
    // position 2, where it has `mutate` and the table `host-core`.
    // Justification: the order is part of the receipt (the check covers it and the table is the one home of the
    // gates' order); the position is for a human, so it counts from one and is the FIRST difference.
    std::assert_eq!(
      refusal(&with(std::vec![mutate_entry(), digest_entry()])),
      Problem::WrongOrder {
        position: 1,
        found: "mutate".into(),
        expected: "digest".into()
      }
    );
    let three = [
      crate::gates::GATES[0],
      crate::gates::GATES[1],
      crate::gates::GATES[16],
    ];
    let host_core = Entry {
      name: "host-core".to_string(),
      list: "mutants-host-core.tsv".to_string(),
      ..digest_entry()
    };
    let receipt = with(std::vec![digest_entry(), mutate_entry(), host_core]);
    std::assert_eq!(
      super::receipt_shape(&receipt, &three),
      Err(Problem::WrongOrder {
        position: 2,
        found: "mutate".into(),
        expected: "host-core".into()
      })
    );
  }

  #[test]
  fn a_gate_naming_another_gates_list_is_a_wrong_list_with_both_names() {
    // Test: `digest` naming `mutants-sink.tsv` is `WrongList` with that name as `found` and `mutants-digest.tsv`
    // as `expected`.
    // Justification: a gate's rows come from its own list; a receipt that points the gate at another list would
    // let one list's kills stand for another's.
    let mut receipt = fixture();
    receipt.gates[0].list = "mutants-sink.tsv".to_string();
    std::assert_eq!(
      refusal(&receipt),
      Problem::WrongList {
        gate: "digest".into(),
        found: "mutants-sink.tsv".into(),
        expected: "mutants-digest.tsv".into()
      }
    );
  }

  #[test]
  fn the_mutate_gate_must_be_bash_judged_and_every_other_gate_runner_judged() {
    // Test: `mutate` judged by `Runner` is `WrongJudge` expecting `bash`; `digest` judged by `Bash` is
    // `WrongJudge` expecting `runner`.
    // Justification: the orchestrator may not judge its own code (the design book ch15 §78), and a runner gate with
    // a bash judge would carry a tree it never had; both directions are refused.
    let mut receipt = fixture();
    receipt.gates[1].judged_by = Judged::Runner;
    std::assert_eq!(
      refusal(&receipt),
      Problem::WrongJudge {
        gate: "mutate".into(),
        expected: "bash".into()
      }
    );
    let mut receipt = fixture();
    receipt.gates[0].judged_by = Judged::Bash {
      tree: key("8fa1c88433224a2347f9dae823781353329222aa372112b3a45f2b17b2153c17"),
    };
    std::assert_eq!(
      refusal(&receipt),
      Problem::WrongJudge {
        gate: "digest".into(),
        expected: "runner".into()
      }
    );
  }

  #[test]
  fn a_gate_with_no_rows_is_empty_and_one_row_is_enough() {
    // Test: `digest` with 0 rows (and 0 killed, 0 expected, so the counts add up) is `EmptyGate`; with 1 row,
    // killed, it is accepted.
    // Justification: a gate that judged nothing has not passed; the boundary is 0 against 1.
    let mut receipt = fixture();
    receipt.gates[0].rows = 0;
    receipt.gates[0].killed = 0;
    receipt.gates[0].expected = 0;
    std::assert_eq!(
      refusal(&receipt),
      Problem::EmptyGate {
        gate: "digest".into()
      }
    );
    receipt.gates[0].rows = 1;
    receipt.gates[0].killed = 1;
    std::assert_eq!(super::receipt_shape(&receipt, &table()), Ok(()));
  }

  #[test]
  fn killed_plus_expected_one_short_of_the_rows_or_one_over_is_not_all_killed() {
    // Test: with 2 rows, killed 1 and expected 0 (one short) and killed 2 and expected 1 (one over) are each
    // `NotAllKilled` carrying the gate, the rows and both counts.
    // Justification: the counts must add up exactly; either direction means a mutant was not accounted for, and
    // the problem must carry the numbers a person needs.
    let mut receipt = fixture();
    receipt.gates[0].killed = 1;
    receipt.gates[0].expected = 0;
    std::assert_eq!(
      refusal(&receipt),
      Problem::NotAllKilled {
        gate: "digest".into(),
        rows: 2,
        killed: 1,
        expected: 0
      }
    );
    receipt.gates[0].killed = 2;
    receipt.gates[0].expected = 1;
    std::assert_eq!(
      refusal(&receipt),
      Problem::NotAllKilled {
        gate: "digest".into(),
        rows: 2,
        killed: 2,
        expected: 1
      }
    );
  }

  #[test]
  fn a_sum_that_overflows_usize_is_not_all_killed_not_a_panic() {
    // Test: killed `usize::MAX` and expected 3 with 2 rows (a wrapped sum would be exactly 2) is
    // `NotAllKilled`; killed `usize::MAX` and expected 1 with 5 rows is too, and neither panics.
    // Justification: the counts come from a file; an overflowing sum must be a refusal, never a panic and never a
    // wrap that happens to equal the row count.
    let mut receipt = fixture();
    receipt.gates[0].killed = usize::MAX;
    receipt.gates[0].expected = 3;
    std::assert_eq!(
      refusal(&receipt),
      Problem::NotAllKilled {
        gate: "digest".into(),
        rows: 2,
        killed: usize::MAX,
        expected: 3
      }
    );
    receipt.gates[0].rows = 5;
    receipt.gates[0].expected = 1;
    std::assert_eq!(
      refusal(&receipt),
      Problem::NotAllKilled {
        gate: "digest".into(),
        rows: 5,
        killed: usize::MAX,
        expected: 1
      }
    );
  }

  #[test]
  fn when_several_things_are_wrong_the_documented_order_decides_which_is_named() {
    // Test: one receipt is repaired fault by fault and each time the next fault in the documented order is named:
    // duplicate, extra, missing, order, then in one gate list, judge, empty, counts.
    // Justification: the order is part of the contract (it decides what a person is told first); every
    // adjacent pair of checks is separated by a case where both apply.
    let mut gates = std::vec![digest_entry(), digest_entry(), ghost("ghost")];
    std::assert!(matches!(
      refusal(&with(gates.clone())),
      Problem::DuplicateGate { .. }
    ));
    let _ = gates.remove(1);
    std::assert!(matches!(
      refusal(&with(gates.clone())),
      Problem::ExtraGate { .. }
    ));
    let _ = gates.remove(1);
    std::assert!(matches!(
      refusal(&with(gates.clone())),
      Problem::MissingGate { .. }
    ));
    let mut broken = digest_entry();
    broken.list = "mutants-sink.tsv".to_string();
    broken.judged_by = Judged::Bash {
      tree: key("8fa1c88433224a2347f9dae823781353329222aa372112b3a45f2b17b2153c17"),
    };
    broken.rows = 0;
    broken.killed = 1;
    broken.expected = 0;
    std::assert!(matches!(
      refusal(&with(std::vec![mutate_entry(), broken.clone()])),
      Problem::WrongOrder { .. }
    ));
    let mut receipt = with(std::vec![broken.clone(), mutate_entry()]);
    std::assert!(matches!(refusal(&receipt), Problem::WrongList { .. }));
    receipt.gates[0].list = "mutants-digest.tsv".to_string();
    std::assert!(matches!(refusal(&receipt), Problem::WrongJudge { .. }));
    receipt.gates[0].judged_by = Judged::Runner;
    std::assert!(matches!(refusal(&receipt), Problem::EmptyGate { .. }));
    receipt.gates[0].rows = 2;
    std::assert!(matches!(refusal(&receipt), Problem::NotAllKilled { .. }));
  }

  #[test]
  fn a_gate_of_only_expected_rows_or_only_killed_rows_is_shaped_correctly() {
    // Test: `digest` with 3 rows, none killed and 3 expected, and with 3 rows, 3 killed and none expected, are
    // both accepted.
    // Justification: a list may be all noted rows or have none; a zero count on either side is not a fault.
    let mut receipt = fixture();
    receipt.gates[0].rows = 3;
    receipt.gates[0].killed = 0;
    receipt.gates[0].expected = 3;
    std::assert_eq!(super::receipt_shape(&receipt, &table()), Ok(()));
    receipt.gates[0].killed = 3;
    receipt.gates[0].expected = 0;
    std::assert_eq!(super::receipt_shape(&receipt, &table()), Ok(()));
  }

  #[test]
  fn a_long_name_is_cut_to_forty_eight_characters_in_a_duplicate_a_wrong_position_and_a_wrong_list()
  {
    // Test: a 49-character name that comes from the receipt is cut to 48 characters in every problem that
    // carries one: twice in a row it is a `DuplicateGate`; first in a receipt against a table that has it, it is
    // the `found` of a `WrongOrder`; and as a gate's list it is the `found` of a `WrongList`.
    // Justification: every name in a problem was read from a file nobody trusts, so the cut belongs to each of
    // them and not only to `ExtraGate`; one call site that stopped cutting would let a hostile receipt put its
    // whole text into an error message, and no other test here would notice.
    const LONG: &str = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
    const CUT: &str = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
    std::assert_eq!(LONG.chars().count(), 49);
    std::assert_eq!(CUT.chars().count(), 48);
    std::assert_eq!(
      refusal(&with(std::vec![ghost(LONG), ghost(LONG)])),
      Problem::DuplicateGate { name: CUT.into() }
    );
    let table = [
      crate::gates::GATES[16],
      crate::gate::Gate {
        name: LONG,
        ..crate::gates::GATES[0]
      },
    ];
    let receipt = with(std::vec![ghost(LONG), mutate_entry()]);
    std::assert_eq!(
      super::receipt_shape(&receipt, &table),
      Err(Problem::WrongOrder {
        position: 1,
        found: CUT.into(),
        expected: "mutate".into()
      })
    );
    let mut listed = fixture();
    listed.gates[0].list = LONG.to_string();
    std::assert_eq!(
      refusal(&listed),
      Problem::WrongList {
        gate: "digest".into(),
        found: CUT.into(),
        expected: "mutants-digest.tsv".into()
      }
    );
  }
}
