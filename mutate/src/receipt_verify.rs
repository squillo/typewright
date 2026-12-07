//! `receipt_verify`: every way a receipt differs from the facts measured on this tree.
//!
//! PURE over (receipt, facts): no file is read, no process run, no ledger asked, so it gives the same answer in a
//! fresh clone as on the machine that wrote the receipt. It returns EVERY problem, not the first: the instrument,
//! then the toolchain, then per gate (in the facts' order, which is the gate table's) the list digest, the base, the
//! counts (`rows`, `killed`, `expected`, each reported on its own), the row digest and the tree. Gates are matched
//! BY NAME, never by position: one the receipt lacks is `MissingGate`, and one the facts lack comes last as
//! `ExtraGate`. The tree is compared only for the gate whose facts carry one (the bash-judged `mutate` gate); a
//! receipt that judges a gate by the other kind than the facts do is `WrongJudge`, so the comparison can never be
//! skipped by a receipt that simply claims the other judge. Last come the refusals (`refusal_problems`): every row
//! whose note declares a refusal must have exactly one `refusal` line naming its gate, label, key, code and file, and
//! every `refusal` line must be such a row's, in the facts' order. The evidence on a line is named, not recomputed:
//! verify runs no compiler. An empty answer means the receipt is what `write` would
//! produce for this tree. Which problem exits how is the problem's own (`ReceiptProblem::exit`).
//!
//! Revision History
//! - 2026-11-06T19:48:02Z @AI(typewright-v1 P14 phase 5, lane L3): NEW.
//! - 2026-11-06T20:10:20Z @AI(typewright-v1 P14 phase 5, orchestrator): the 48-character name cut had three homes (a private const in receipt_shape, receipt_decode and receipt_verify); it is now `ReceiptProblem::NAME_CUT` and `ReceiptProblem::cut`, ONE home.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T13:19:15Z @AI(typewright-v1 REFUSED verdict, on the owner's ruling "REFUSED verdict (Recommended)"): the `killed` count includes refused rows, as `receipt_build` writes it; a new test, appended last.
//! - 2026-12-07T16:36:36Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): the refusals are checked last (`refusal_problems`, appended last): a declared refusal with no `refusal` line, a line no row declares or one named twice, and lines out of order are each a `RefusalMismatch`.

/// Every problem in `receipt` against `facts`, in the documented order; empty when they agree.
pub fn receipt_verify(
  receipt: &crate::receipt::Receipt,
  facts: &crate::receipt_facts::Facts,
) -> std::vec::Vec<crate::receipt_problem::ReceiptProblem> {
  let mut problems = std::vec::Vec::new();
  if receipt.instrument != facts.instrument {
    problems.push(crate::receipt_problem::ReceiptProblem::InstrumentMismatch {
      receipt: text(&receipt.instrument),
      measured: text(&facts.instrument),
    });
  }
  if receipt.toolchain != facts.toolchain {
    problems.push(crate::receipt_problem::ReceiptProblem::ToolchainMismatch {
      receipt: text(&receipt.toolchain),
      measured: text(&facts.toolchain),
    });
  }
  for measured in &facts.gates {
    match receipt
      .gates
      .iter()
      .find(|entry| entry.name == measured.name)
    {
      std::option::Option::None => {
        problems.push(crate::receipt_problem::ReceiptProblem::MissingGate {
          name: measured.name.clone(),
        })
      }
      std::option::Option::Some(entry) => problems.extend(gate_problems(entry, measured)),
    }
  }
  problems.extend(
    receipt
      .gates
      .iter()
      .filter(|entry| {
        !facts
          .gates
          .iter()
          .any(|measured| measured.name == entry.name)
      })
      .map(|entry| crate::receipt_problem::ReceiptProblem::ExtraGate {
        name: crate::receipt_problem::ReceiptProblem::cut(&entry.name),
      }),
  );
  problems.extend(refusal_problems(receipt, facts));
  problems
}

/// A key's 64 digits, as the text a problem carries.
fn text(key: &crate::key::Key) -> std::string::String {
  key.as_str().to_string()
}

/// The problems of one gate present on both sides: list digest, base, counts, row digest, tree.
fn gate_problems(
  entry: &crate::gate_entry::GateEntry,
  measured: &crate::gate_facts::GateFacts,
) -> std::vec::Vec<crate::receipt_problem::ReceiptProblem> {
  let mut problems = std::vec::Vec::new();
  if entry.list_digest != measured.list_digest {
    problems.push(crate::receipt_problem::ReceiptProblem::ListDigestMismatch {
      gate: measured.name.clone(),
      receipt: text(&entry.list_digest),
      measured: text(&measured.list_digest),
    });
  }
  if entry.base != measured.base {
    problems.push(crate::receipt_problem::ReceiptProblem::BaseMismatch {
      gate: measured.name.clone(),
      receipt: text(&entry.base),
      measured: text(&measured.base),
    });
  }
  problems.extend(count_problems(entry, measured));
  let digest = crate::row_digest::row_digest(&measured.rows);
  if entry.row_digest != digest {
    problems.push(crate::receipt_problem::ReceiptProblem::RowDigestMismatch {
      gate: measured.name.clone(),
      receipt: text(&entry.row_digest),
      measured: text(&digest),
    });
  }
  problems.extend(tree_problem(entry, measured));
  problems
}

/// One problem per count that differs: `rows`, then `killed` (refused rows included), then `expected`, derived from the
/// measured rows.
fn count_problems(
  entry: &crate::gate_entry::GateEntry,
  measured: &crate::gate_facts::GateFacts,
) -> std::vec::Vec<crate::receipt_problem::ReceiptProblem> {
  let count = |wanted: crate::row_verdict::RowVerdict| {
    measured
      .rows
      .iter()
      .filter(|(_, _, verdict)| *verdict == wanted)
      .count()
  };
  let refused = count(crate::row_verdict::RowVerdict::Refused);
  [
    ("rows", entry.rows, measured.rows.len()),
    (
      "killed",
      entry.killed,
      refused + count(crate::row_verdict::RowVerdict::Killed),
    ),
    (
      "expected",
      entry.expected,
      count(crate::row_verdict::RowVerdict::Expected),
    ),
  ]
  .into_iter()
  .filter(|(_, in_receipt, here)| in_receipt != here)
  .map(
    |(field, in_receipt, here)| crate::receipt_problem::ReceiptProblem::RowCountMismatch {
      gate: measured.name.clone(),
      field: field.into(),
      receipt: in_receipt,
      measured: here,
    },
  )
  .collect()
}

/// The tree problem of a gate: stale if the bash tree moved, or a judge that is not the one the facts call for.
fn tree_problem(
  entry: &crate::gate_entry::GateEntry,
  measured: &crate::gate_facts::GateFacts,
) -> std::option::Option<crate::receipt_problem::ReceiptProblem> {
  let judge = |expected: &'static str| crate::receipt_problem::ReceiptProblem::WrongJudge {
    gate: measured.name.clone(),
    expected: expected.into(),
  };
  match (&entry.judged_by, &measured.tree) {
    (crate::judged_by::JudgedBy::Bash { tree }, std::option::Option::Some(here)) => (tree != here)
      .then(|| crate::receipt_problem::ReceiptProblem::TreeStale {
        gate: measured.name.clone(),
        receipt: text(tree),
        measured: text(here),
      }),
    (crate::judged_by::JudgedBy::Runner, std::option::Option::None) => std::option::Option::None,
    (crate::judged_by::JudgedBy::Runner, std::option::Option::Some(_)) => {
      std::option::Option::Some(judge("bash"))
    }
    (crate::judged_by::JudgedBy::Bash { .. }, std::option::Option::None) => {
      std::option::Option::Some(judge("runner"))
    }
  }
}

/// Every way the receipt's `refusal` lines differ from the declared refusals of `facts`: a declared refusal with no
/// line, a line that no row declares (or that repeats one), and, when neither, lines out of the facts' order.
fn refusal_problems(
  receipt: &crate::receipt::Receipt,
  facts: &crate::receipt_facts::Facts,
) -> std::vec::Vec<crate::receipt_problem::ReceiptProblem> {
  let declared: std::vec::Vec<(&str, &str, &crate::key::Key, &crate::refusal::Refusal)> = facts
    .gates
    .iter()
    .flat_map(|gate| {
      gate
        .refusals
        .iter()
        .map(|(label, key, refusal)| (gate.name.as_str(), label.as_str(), key, refusal))
    })
    .collect();
  let named: std::vec::Vec<(&str, &str, &crate::key::Key, &crate::refusal::Refusal)> = receipt
    .refusals
    .iter()
    .map(|entry| {
      (
        entry.gate.as_str(),
        entry.label.as_str(),
        &entry.key,
        &entry.refusal,
      )
    })
    .collect();
  let mismatch =
    |(gate, label, _, refusal): &(&str, &str, &crate::key::Key, &crate::refusal::Refusal),
     reason: &str| {
      crate::receipt_problem::ReceiptProblem::RefusalMismatch {
        gate: crate::receipt_problem::ReceiptProblem::cut(gate),
        label: crate::receipt_problem::ReceiptProblem::cut(label),
        reason: std::format!("`{}`: {reason}", refusal.text()),
      }
    };
  let mut problems: std::vec::Vec<crate::receipt_problem::ReceiptProblem> = declared
    .iter()
    .filter(|row| !named.contains(row))
    .map(|row| {
      mismatch(
        row,
        "the row declares it and the receipt names no refusal record for it",
      )
    })
    .collect();
  problems.extend(named.iter().enumerate().filter_map(|(index, line)| {
    if !declared.contains(line) {
      std::option::Option::Some(mismatch(
        line,
        "the receipt names a refusal record that no row of this key declares",
      ))
    } else if named[..index].contains(line) {
      std::option::Option::Some(mismatch(line, "the receipt names it twice"))
    } else {
      std::option::Option::None
    }
  }));
  if problems.is_empty()
    && let std::option::Option::Some(line) = named
      .iter()
      .zip(&declared)
      .find(|(a, b)| a != b)
      .map(|(a, _)| a)
  {
    problems.push(mismatch(
      line,
      "the refusal lines are not in the list's order",
    ));
  }
  problems
}

#[cfg(test)]
mod tests {
  type Problem = crate::receipt_problem::ReceiptProblem;
  type Row = (
    std::string::String,
    crate::key::Key,
    crate::row_verdict::RowVerdict,
  );
  type Rows = std::vec::Vec<Row>;

  const KILLED: crate::row_verdict::RowVerdict = crate::row_verdict::RowVerdict::Killed;
  const EXPECTED: crate::row_verdict::RowVerdict = crate::row_verdict::RowVerdict::Expected;

  fn key(seed: &str) -> crate::key::Key {
    crate::key::Key::of(seed.as_bytes())
  }

  fn text(seed: &str) -> std::string::String {
    key(seed).as_str().to_string()
  }

  fn row(label: &str, verdict: crate::row_verdict::RowVerdict) -> Row {
    (
      label.to_string(),
      key(&std::format!("key of {label}")),
      verdict,
    )
  }

  /// The declared refusals of `rows`: each refused row declares `refuses E0599 src/a.rs`.
  fn declared(
    rows: &Rows,
  ) -> std::vec::Vec<(
    std::string::String,
    crate::key::Key,
    crate::refusal::Refusal,
  )> {
    rows
      .iter()
      .filter(|(_, _, verdict)| *verdict == crate::row_verdict::RowVerdict::Refused)
      .map(|(label, key, _)| {
        (
          label.clone(),
          key.clone(),
          crate::refusal::Refusal {
            code: "E0599".to_string(),
            file: "src/a.rs".to_string(),
          },
        )
      })
      .collect()
  }

  fn gate_facts(
    name: &str,
    tree: std::option::Option<crate::key::Key>,
    rows: Rows,
  ) -> crate::gate_facts::GateFacts {
    crate::gate_facts::GateFacts {
      name: name.to_string(),
      list: std::format!("mutants-{name}.tsv"),
      list_digest: key(&std::format!("list {name}")),
      base: key(&std::format!("base {name}")),
      refusals: declared(&rows),
      rows,
      tree,
    }
  }

  /// Two gates: `digest` (runner; two rows, one killed and one expected) and `mutate` (bash; one killed row).
  fn facts() -> crate::receipt_facts::Facts {
    crate::receipt_facts::Facts {
      instrument: key("instrument"),
      toolchain: key("toolchain"),
      gates: std::vec![
        gate_facts(
          "digest",
          std::option::Option::None,
          std::vec![row("X01", KILLED), row("X02", EXPECTED)]
        ),
        gate_facts(
          "mutate",
          std::option::Option::Some(key("tree")),
          std::vec![row("MR01", KILLED)]
        ),
      ],
    }
  }

  /// The entry `write` would make for `gate`: the counts and digest derived from its rows, the judge from its tree.
  fn entry_for(gate: &crate::gate_facts::GateFacts) -> crate::gate_entry::GateEntry {
    let count = |wanted: crate::row_verdict::RowVerdict| {
      gate
        .rows
        .iter()
        .filter(|(_, _, verdict)| *verdict == wanted)
        .count()
    };
    crate::gate_entry::GateEntry {
      name: gate.name.clone(),
      list: gate.list.clone(),
      list_digest: gate.list_digest.clone(),
      base: gate.base.clone(),
      rows: gate.rows.len(),
      killed: count(KILLED),
      expected: count(EXPECTED),
      judged_by: match &gate.tree {
        std::option::Option::Some(tree) => crate::judged_by::JudgedBy::Bash { tree: tree.clone() },
        std::option::Option::None => crate::judged_by::JudgedBy::Runner,
      },
      row_digest: crate::row_digest::row_digest(&gate.rows),
    }
  }

  fn receipt_for(facts: &crate::receipt_facts::Facts) -> crate::receipt::Receipt {
    crate::receipt::Receipt {
      instrument: facts.instrument.clone(),
      toolchain: facts.toolchain.clone(),
      gates: facts.gates.iter().map(entry_for).collect(),
      refusals: facts
        .gates
        .iter()
        .flat_map(|gate| {
          gate
            .refusals
            .iter()
            .map(|(label, key, refusal)| crate::refusal_entry::RefusalEntry {
              gate: gate.name.clone(),
              label: label.clone(),
              key: key.clone(),
              refusal: refusal.clone(),
              evidence: crate::key::Key::of(label.as_bytes()),
            })
        })
        .collect(),
    }
  }

  fn kind(problem: &Problem) -> std::string::String {
    match problem {
      Problem::InstrumentMismatch { .. } => "instrument".to_string(),
      Problem::ToolchainMismatch { .. } => "toolchain".to_string(),
      Problem::ListDigestMismatch { .. } => "list_digest".to_string(),
      Problem::BaseMismatch { .. } => "base".to_string(),
      Problem::RowCountMismatch { field, .. } => field.to_string(),
      Problem::RowDigestMismatch { .. } => "row_digest".to_string(),
      Problem::TreeStale { .. } => "tree".to_string(),
      Problem::RefusalMismatch { .. } => "refusal".to_string(),
      other => std::panic!("unexpected problem {other:?}"),
    }
  }

  #[test]
  fn a_receipt_built_from_the_facts_verifies_with_no_problem() {
    // Test: the receipt made from the two-gate facts (a runner gate with a killed and an expected row, a bash gate
    // with the tree in its judge) has no problem against those facts; neither does a receipt with no gate against
    // facts with none.
    // Justification: every other test here changes ONE thing in a receipt that is otherwise right; this is the
    // control that says the starting point is clean, so a problem in them is the change and not the fixture.
    let facts = facts();
    std::assert_eq!(
      super::receipt_verify(&receipt_for(&facts), &facts),
      std::vec::Vec::<Problem>::new()
    );
    let none = crate::receipt_facts::Facts {
      gates: std::vec::Vec::new(),
      ..facts
    };
    std::assert_eq!(
      super::receipt_verify(&receipt_for(&none), &none),
      std::vec::Vec::<Problem>::new()
    );
  }

  #[test]
  fn a_changed_instrument_is_reported_with_both_values() {
    // Test: a receipt written under another instrument gives exactly one problem, `InstrumentMismatch`, whose
    // `receipt` is the receipt's instrument and whose `measured` is this tree's (not the other way round).
    // Justification: the message says "receipt X, this tree Y"; swapped values would send the author to undo the
    // wrong side.
    let facts = facts();
    let mut receipt = receipt_for(&facts);
    receipt.instrument = key("another instrument");
    std::assert_eq!(
      super::receipt_verify(&receipt, &facts),
      std::vec![Problem::InstrumentMismatch {
        receipt: text("another instrument"),
        measured: text("instrument"),
      }]
    );
  }

  #[test]
  fn a_changed_toolchain_is_reported_with_both_values() {
    // Test: a receipt written under another toolchain gives exactly one problem, `ToolchainMismatch`, with the
    // receipt's value as `receipt` and this machine's as `measured`.
    // Justification: as for the instrument: both sides are named so the author can tell which machine is which.
    let facts = facts();
    let mut receipt = receipt_for(&facts);
    receipt.toolchain = key("another toolchain");
    std::assert_eq!(
      super::receipt_verify(&receipt, &facts),
      std::vec![Problem::ToolchainMismatch {
        receipt: text("another toolchain"),
        measured: text("toolchain"),
      }]
    );
  }

  #[test]
  fn a_changed_base_names_the_gate_and_both_bases() {
    // Test: the `digest` entry carrying another base gives exactly one problem, `BaseMismatch`, naming `digest`,
    // with the receipt's base and the measured one in their own fields; the `mutate` gate is not named.
    // Justification: the base covers the judged source, corpus, flags and environment; the problem must say which
    // gate's inputs moved and which value is which.
    let facts = facts();
    let mut receipt = receipt_for(&facts);
    receipt.gates[0].base = key("another base");
    std::assert_eq!(
      super::receipt_verify(&receipt, &facts),
      std::vec![Problem::BaseMismatch {
        gate: "digest".into(),
        receipt: text("another base"),
        measured: text("base digest"),
      }]
    );
  }

  #[test]
  fn a_changed_list_digest_names_the_gate() {
    // Test: the `mutate` entry carrying another list digest gives exactly one problem, `ListDigestMismatch`,
    // naming `mutate`, with the receipt's digest and the measured one.
    // Justification: a comment-only edit to a list changes only this digest, so this comparison is the only thing
    // that notices it.
    let facts = facts();
    let mut receipt = receipt_for(&facts);
    receipt.gates[1].list_digest = key("another list");
    std::assert_eq!(
      super::receipt_verify(&receipt, &facts),
      std::vec![Problem::ListDigestMismatch {
        gate: "mutate".into(),
        receipt: text("another list"),
        measured: text("list mutate"),
      }]
    );
  }

  #[test]
  fn a_changed_row_count_killed_or_expected_is_reported_per_field() {
    // Test: against the `digest` gate (2 rows, 1 killed, 1 expected) an entry saying rows 3, or killed 5, or
    // expected 0 gives exactly one `RowCountMismatch` each, with `field` `rows`, `killed`, `expected` and the
    // receipt's and measured numbers in their own fields; all three wrong at once give the three in that order.
    // Justification: each count is a separate claim (a row added, a note toggled either way); a combined or
    // mislabelled report would not say which. Distinct numbers keep a swapped label or value from passing.
    let facts = facts();
    let mismatch =
      |field: &'static str, in_receipt: usize, here: usize| Problem::RowCountMismatch {
        gate: "digest".into(),
        field: field.into(),
        receipt: in_receipt,
        measured: here,
      };
    for (field, in_receipt, here) in [("rows", 3, 2), ("killed", 5, 1), ("expected", 0, 1)] {
      let mut receipt = receipt_for(&facts);
      match field {
        "rows" => receipt.gates[0].rows = in_receipt,
        "killed" => receipt.gates[0].killed = in_receipt,
        _ => receipt.gates[0].expected = in_receipt,
      }
      std::assert_eq!(
        super::receipt_verify(&receipt, &facts),
        std::vec![mismatch(field, in_receipt, here)],
        "{field}"
      );
    }
    let mut all = receipt_for(&facts);
    all.gates[0].rows = 3;
    all.gates[0].killed = 5;
    all.gates[0].expected = 0;
    std::assert_eq!(
      super::receipt_verify(&all, &facts),
      std::vec![
        mismatch("rows", 3, 2),
        mismatch("killed", 5, 1),
        mismatch("expected", 0, 1)
      ]
    );
  }

  #[test]
  fn a_changed_row_digest_is_reported_when_only_a_label_a_key_or_a_verdict_differs() {
    // Test: against the receipt made from the right facts, facts whose `digest` gate has (1) one row renamed, (2)
    // one row under another key, or (3) the two verdicts swapped (the counts stay 1 and 1) each give exactly one
    // problem, `RowDigestMismatch`, naming `digest`, with the receipt's digest and the digest of the measured rows.
    // Justification: the row digest is what commits the receipt to the rows themselves; the three cases are the
    // three things in a row's line, and the swap shows the verdict counts alone could not have caught the third.
    let right = facts();
    let receipt = receipt_for(&right);
    let mut renamed = facts();
    renamed.gates[0].rows[0].0 = "X01-renamed".to_string();
    let mut rekeyed = facts();
    rekeyed.gates[0].rows[1].1 = key("another key");
    let mut swapped = facts();
    swapped.gates[0].rows[0].2 = EXPECTED;
    swapped.gates[0].rows[1].2 = KILLED;
    for (case, changed) in [("label", renamed), ("key", rekeyed), ("verdict", swapped)] {
      let measured = crate::row_digest::row_digest(&changed.gates[0].rows);
      std::assert_ne!(
        measured,
        crate::row_digest::row_digest(&right.gates[0].rows),
        "{case}"
      );
      std::assert_eq!(
        super::receipt_verify(&receipt, &changed),
        std::vec![Problem::RowDigestMismatch {
          gate: "digest".into(),
          receipt: receipt.gates[0].row_digest.as_str().to_string(),
          measured: measured.as_str().to_string(),
        }],
        "{case}"
      );
    }
  }

  #[test]
  fn a_bash_gate_whose_tree_changed_is_tree_stale_and_a_runner_gate_never_is() {
    // Test: facts whose `mutate` gate has another tree give exactly one problem, `TreeStale`, naming `mutate`, the
    // receipt's tree as `receipt` and the measured one as `measured`, and the runner gate `digest` is not named;
    // a runner gate the receipt judges by bash is `WrongJudge` expecting `runner`, and the bash gate the receipt
    // judges by runner is `WrongJudge` expecting `bash`, so a receipt cannot dodge the tree by naming the other judge.
    // Justification: the tree is the only thing tying the bash tool's verdict to the `mutate/` sources; a runner
    // gate has none and must never be called stale for one, and a mismatched judge must be refused, not skipped.
    let facts = facts();
    let receipt = receipt_for(&facts);
    let mut moved = facts.clone();
    moved.gates[1].tree = std::option::Option::Some(key("a moved tree"));
    std::assert_eq!(
      super::receipt_verify(&receipt, &moved),
      std::vec![Problem::TreeStale {
        gate: "mutate".into(),
        receipt: text("tree"),
        measured: text("a moved tree"),
      }]
    );
    let mut runner_as_bash = receipt_for(&facts);
    runner_as_bash.gates[0].judged_by = crate::judged_by::JudgedBy::Bash {
      tree: key("claimed"),
    };
    std::assert_eq!(
      super::receipt_verify(&runner_as_bash, &facts),
      std::vec![Problem::WrongJudge {
        gate: "digest".into(),
        expected: "runner".into()
      }]
    );
    let mut bash_as_runner = receipt_for(&facts);
    bash_as_runner.gates[1].judged_by = crate::judged_by::JudgedBy::Runner;
    std::assert_eq!(
      super::receipt_verify(&bash_as_runner, &facts),
      std::vec![Problem::WrongJudge {
        gate: "mutate".into(),
        expected: "bash".into()
      }]
    );
  }

  #[test]
  fn a_gate_in_the_facts_that_the_receipt_lacks_is_missing_and_the_reverse_is_extra() {
    // Test: a receipt without `mutate` gives exactly `MissingGate` naming it; facts without `mutate` against a
    // receipt that has it give exactly `ExtraGate` naming it; the same two gates in the other order give nothing
    // (gates are matched by name); one missing and one extra at once come back missing first, and an extra name
    // of 100 characters is cut to 48.
    // Justification: the receipt and the table are compared by name, not position, so a reordered or renamed gate
    // is one cause named once, and a hostile name from a hand-built receipt cannot fill a terminal.
    let facts = facts();
    let mut without = receipt_for(&facts);
    without.gates.retain(|entry| entry.name != "mutate");
    std::assert_eq!(
      super::receipt_verify(&without, &facts),
      std::vec![Problem::MissingGate {
        name: "mutate".into()
      }]
    );
    let mut fewer = facts.clone();
    fewer.gates.retain(|gate| gate.name != "mutate");
    std::assert_eq!(
      super::receipt_verify(&receipt_for(&facts), &fewer),
      std::vec![Problem::ExtraGate {
        name: "mutate".into()
      }]
    );
    let mut reversed = receipt_for(&facts);
    reversed.gates.reverse();
    std::assert_eq!(
      super::receipt_verify(&reversed, &facts),
      std::vec::Vec::<Problem>::new()
    );
    let mut hostile = receipt_for(&facts);
    hostile.gates[1].name = "x".repeat(100);
    std::assert_eq!(
      super::receipt_verify(&hostile, &facts),
      std::vec![
        Problem::MissingGate {
          name: "mutate".into()
        },
        Problem::ExtraGate {
          name: "x".repeat(48)
        },
      ]
    );
  }

  #[test]
  fn every_difference_is_reported_not_only_the_first_in_the_documented_order() {
    // Test: a receipt wrong in everything gives, in this order: instrument, toolchain, then for `digest` its list
    // digest, base, rows, killed, expected and row digest, then for `mutate` the same six and its tree (15 problems);
    // the first problem is not the only one.
    // Justification: one run should show the author everything that is stale; a verify that stopped at the first
    // difference would turn five edits into five rounds, and the order is what the push script's log shows.
    let facts = facts();
    let mut receipt = receipt_for(&facts);
    receipt.instrument = key("i2");
    receipt.toolchain = key("t2");
    for entry in receipt.gates.iter_mut() {
      entry.list_digest = key("l2");
      entry.base = key("b2");
      entry.rows = 9;
      entry.killed = 8;
      entry.expected = 7;
      entry.row_digest = key("r2");
    }
    receipt.gates[1].judged_by = crate::judged_by::JudgedBy::Bash { tree: key("t3") };
    let kinds: std::vec::Vec<std::string::String> = super::receipt_verify(&receipt, &facts)
      .iter()
      .map(kind)
      .collect();
    std::assert_eq!(
      kinds,
      [
        "instrument",
        "toolchain",
        "list_digest",
        "base",
        "rows",
        "killed",
        "expected",
        "row_digest",
        "list_digest",
        "base",
        "rows",
        "killed",
        "expected",
        "row_digest",
        "tree",
      ]
    );
  }
  #[test]
  fn a_refused_row_is_counted_in_killed_and_must_be_named_on_a_refusal_line() {
    // Test: a gate of one killed and one refused row verifies against an entry with 2 killed and one refusal line;
    // the same receipt with 1 killed is a `killed` count problem; without its refusal line it is a refusal problem;
    // with a second copy of the line, a refusal problem; and facts in which the row no longer declares the refusal
    // (it is a killed row now) give a row digest problem AND a refusal problem.
    // Justification: the refusal is in `killed`, in the digest's word, and on its own evidence line; each must be
    // checked, or a refusal could lose its evidence, or keep evidence for a declaration that is gone, unseen.
    let rows = std::vec![
      row("P01", KILLED),
      row("P02", crate::row_verdict::RowVerdict::Refused)
    ];
    let measured = crate::receipt_facts::Facts {
      instrument: key("instrument"),
      toolchain: key("toolchain"),
      gates: std::vec![gate_facts("printer", std::option::Option::None, rows)],
    };
    let receipt = receipt_for(&measured);
    std::assert_eq!((receipt.gates[0].killed, receipt.refusals.len()), (1, 1));
    let mut receipt = receipt;
    receipt.gates[0].killed = 2;
    let kinds = |receipt: &crate::receipt::Receipt, facts: &crate::receipt_facts::Facts| {
      super::receipt_verify(receipt, facts)
        .iter()
        .map(kind)
        .collect::<std::vec::Vec<_>>()
    };
    std::assert_eq!(super::receipt_verify(&receipt, &measured), std::vec![]);
    let mut short = receipt.clone();
    short.gates[0].killed = 1;
    std::assert_eq!(kinds(&short, &measured), ["killed"]);
    let mut unnamed = receipt.clone();
    unnamed.refusals.clear();
    std::assert_eq!(kinds(&unnamed, &measured), ["refusal"]);
    let mut twice = receipt.clone();
    twice.refusals.push(twice.refusals[0].clone());
    std::assert_eq!(kinds(&twice, &measured), ["refusal"]);
    let mut as_killed = measured.clone();
    as_killed.gates[0].rows[1].2 = KILLED;
    as_killed.gates[0].refusals.clear();
    std::assert_eq!(kinds(&receipt, &as_killed), ["row_digest", "refusal"]);
  }
  #[test]
  fn refusal_lines_out_of_the_lists_order_are_a_refusal_problem() {
    // Test: a gate with two refused rows verifies with its two lines in list order, and the same two lines swapped
    // give exactly one refusal problem.
    // Justification: the receipt has one spelling; two orders of the same lines would be two byte strings for one
    // receipt, and the decoder cannot see the list's order, so verify must.
    let rows = std::vec![
      row("P01", crate::row_verdict::RowVerdict::Refused),
      row("P02", crate::row_verdict::RowVerdict::Refused)
    ];
    let measured = crate::receipt_facts::Facts {
      instrument: key("instrument"),
      toolchain: key("toolchain"),
      gates: std::vec![gate_facts("printer", std::option::Option::None, rows)],
    };
    let mut receipt = receipt_for(&measured);
    receipt.gates[0].killed = 2;
    std::assert_eq!(super::receipt_verify(&receipt, &measured), std::vec![]);
    let mut swapped = receipt.clone();
    swapped.refusals.swap(0, 1);
    std::assert_eq!(
      super::receipt_verify(&swapped, &measured)
        .iter()
        .map(kind)
        .collect::<std::vec::Vec<_>>(),
      ["refusal"]
    );
  }
}
