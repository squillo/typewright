//! `receipt_build`: the pure core of `receipt write`. It is given the measured facts, a way to ask the ledger about a
//! key, and (for the bash gate) the evidence from the bash tool's output, and it returns EVERY problem or the receipt.
//!
//! It never runs a mutant and never touches the file system: the ledger arrives as a function, so the whole of
//! "what may be certified" is decided here and tested without a disk. For a runner gate, each row WITHOUT a note
//! needs a ledger hit recorded under this gate's base (a record for the right key but another base is refused: the
//! ledger's own lookup checks only the key); a row WITH a note is `expected` because the list says so and the ledger
//! is never asked about it (CD-3: a note row leaves no record, and the list alone decides its verdict). For the bash
//! gate the verdict comes from the evidence, never from the ledger: it must be present, its total must equal the list's
//! row count, and it must report no survivor, no invalid mutant and no mutant that was not applied. Evidence given for a
//! table with no bash gate is ignored. `killed` and `expected` are always counted from the list's own verdicts. A row
//! whose note declares a refusal is `refused`: it is counted in `killed`, and its word in the row digest is what tells it
//! apart.
//!
//! A row whose note declares a refusal needs a REFUSAL RECORD (`RefusalRecord`, stored under its own ledger key), made
//! under this gate's base, by this gate, for exactly the declared code and file; its evidence is copied into the
//! receipt's `refusal` line. This holds for every gate, the bash-judged one included: the bash tool keeps no ledger, so
//! a refusal declared in its list cannot be certified and is refused (fail closed).
//!
//! Problems come in table order, then row order; nothing is returned as a receipt when any problem exists.
//!
//! Revision History
//! - 2026-11-06T19:47:59Z @AI(typewright-v1 P14 phase 5): NEW (lane L4).
//! - 2026-11-06T20:49:58Z @AI(typewright-v1 P14 phase 5, lane L11-T): one test no row could be killed by before: a bash gate whose facts carry no measured tree is refused naming the gate.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T13:19:15Z @AI(typewright-v1 REFUSED verdict, on the owner's ruling "REFUSED verdict (Recommended)"): a refused row is counted in `killed` and the ledger is never asked about it; a new test, appended last.
//! - 2026-12-07T16:35:52Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): a declared refusal needs a refusal record under this gate's base for exactly the declared code and file, and its evidence goes into the receipt (`refusal_entry`, appended last); a refused row was certified by the list alone before.

/// The bash gate's judge, or why its facts cannot give one.
fn judged_by(
  gate: &crate::gate_facts::GateFacts,
) -> std::result::Result<crate::judged_by::JudgedBy, crate::receipt_problem::ReceiptProblem> {
  if gate.name != crate::select_gates::BASH_ONLY_GATE {
    return std::result::Result::Ok(crate::judged_by::JudgedBy::Runner);
  }
  match &gate.tree {
    std::option::Option::Some(tree) => {
      std::result::Result::Ok(crate::judged_by::JudgedBy::Bash { tree: tree.clone() })
    }
    std::option::Option::None => {
      std::result::Result::Err(crate::receipt_problem::ReceiptProblem::BashSummary {
        reason: std::format!(
          "gate `{}` is judged by the bash tool but its facts hold no measured `mutate/` tree",
          gate.name
        ),
      })
    }
  }
}

/// The problem with one row without a note, from what the ledger answered; `None` if the answer serves a kill.
fn row_problem(
  gate: &crate::gate_facts::GateFacts,
  label: &str,
  key: &crate::key::Key,
  answer: crate::lookup::Lookup,
) -> std::option::Option<crate::receipt_problem::ReceiptProblem> {
  let name = gate.name.clone();
  let label = label.to_string();
  let key_text = key.as_str().to_string();
  match answer {
    crate::lookup::Lookup::Hit(record) if record.base == gate.base => std::option::Option::None,
    crate::lookup::Lookup::Hit(record) => {
      std::option::Option::Some(crate::receipt_problem::ReceiptProblem::RecordBaseMismatch {
        gate: name,
        label,
        recorded: record.base.as_str().to_string(),
        measured: gate.base.as_str().to_string(),
      })
    }
    crate::lookup::Lookup::Miss => {
      std::option::Option::Some(crate::receipt_problem::ReceiptProblem::RecordMissing {
        gate: name,
        label,
        key: key_text,
      })
    }
    crate::lookup::Lookup::Unreadable(reason) => {
      std::option::Option::Some(crate::receipt_problem::ReceiptProblem::RecordUnreadable {
        gate: name,
        label,
        key: key_text,
        reason,
      })
    }
  }
}

/// Every row of a runner gate that has no note and no valid recorded kill, in row order.
fn runner_problems(
  gate: &crate::gate_facts::GateFacts,
  lookup: &dyn Fn(&crate::key::Key) -> crate::lookup::Lookup,
) -> std::vec::Vec<crate::receipt_problem::ReceiptProblem> {
  gate
    .rows
    .iter()
    .filter(|row| row.2 == crate::row_verdict::RowVerdict::Killed)
    .filter_map(|(label, key, _)| row_problem(gate, label, key, lookup(key)))
    .collect()
}

/// What is wrong with the evidence the bash gate was given (nothing, when it certifies the gate).
fn bash_problems(
  gate: &crate::gate_facts::GateFacts,
  evidence: std::option::Option<&crate::bash_evidence::BashEvidence>,
) -> std::vec::Vec<crate::receipt_problem::ReceiptProblem> {
  let std::option::Option::Some(evidence) = evidence else {
    return std::vec![crate::receipt_problem::ReceiptProblem::BashSummary {
      reason: std::format!(
        "gate `{}` is judged by the bash tool and no bash output was given, so nothing certifies it",
        gate.name
      ),
    }];
  };
  let mut problems = std::vec::Vec::new();
  if evidence.total != gate.rows.len() {
    problems.push(crate::receipt_problem::ReceiptProblem::BashSummary {
      reason: std::format!(
        "the bash run judged {} mutant(s) but the list of gate `{}` has {} row(s)",
        evidence.total,
        gate.name,
        gate.rows.len()
      ),
    });
  }
  if evidence.survived > 0 || evidence.invalid > 0 || evidence.not_applied > 0 {
    problems.push(crate::receipt_problem::ReceiptProblem::BashNotClean {
      survived: evidence.survived,
      invalid: evidence.invalid,
      not_applied: evidence.not_applied,
    });
  }
  problems
}

/// The receipt's entry for `gate`, every count taken from the list's own verdicts.
fn entry(
  gate: &crate::gate_facts::GateFacts,
  judged_by: crate::judged_by::JudgedBy,
) -> crate::gate_entry::GateEntry {
  let count = |verdict: crate::row_verdict::RowVerdict| {
    gate.rows.iter().filter(|row| row.2 == verdict).count()
  };
  crate::gate_entry::GateEntry {
    name: gate.name.clone(),
    list: gate.list.clone(),
    list_digest: gate.list_digest.clone(),
    base: gate.base.clone(),
    rows: gate.rows.len(),
    killed: count(crate::row_verdict::RowVerdict::Killed)
      + count(crate::row_verdict::RowVerdict::Refused),
    expected: count(crate::row_verdict::RowVerdict::Expected),
    judged_by,
    row_digest: crate::row_digest::row_digest(&gate.rows),
  }
}

/// The receipt for `facts`, or every reason it cannot be written: `lookup` answers for a row's key, `evidence`
/// is what the bash tool's output said (used only by the bash gate).
pub fn receipt_build(
  facts: &crate::receipt_facts::Facts,
  lookup: &dyn Fn(&crate::key::Key) -> crate::lookup::Lookup,
  evidence: std::option::Option<&crate::bash_evidence::BashEvidence>,
) -> std::result::Result<
  crate::receipt::Receipt,
  std::vec::Vec<crate::receipt_problem::ReceiptProblem>,
> {
  let mut problems = std::vec::Vec::new();
  let mut entries = std::vec::Vec::new();
  let mut refusals = std::vec::Vec::new();
  for gate in &facts.gates {
    problems.extend(if gate.name == crate::select_gates::BASH_ONLY_GATE {
      bash_problems(gate, evidence)
    } else {
      runner_problems(gate, lookup)
    });
    match judged_by(gate) {
      std::result::Result::Ok(judged) => entries.push(entry(gate, judged)),
      std::result::Result::Err(problem) => problems.push(problem),
    }
    for (label, key, refusal) in &gate.refusals {
      match refusal_entry(gate, label, key, refusal, lookup) {
        std::result::Result::Ok(entry) => refusals.push(entry),
        std::result::Result::Err(problem) => problems.push(problem),
      }
    }
  }
  if !problems.is_empty() {
    return std::result::Result::Err(problems);
  }
  std::result::Result::Ok(crate::receipt::Receipt {
    instrument: facts.instrument.clone(),
    toolchain: facts.toolchain.clone(),
    gates: entries,
    refusals,
  })
}

/// The receipt's entry for the row `label` (key `key`) of `gate`, which declares `refusal`, from its refusal record;
/// or why the ledger cannot certify it.
fn refusal_entry(
  gate: &crate::gate_facts::GateFacts,
  label: &str,
  key: &crate::key::Key,
  refusal: &crate::refusal::Refusal,
  lookup: &dyn Fn(&crate::key::Key) -> crate::lookup::Lookup,
) -> std::result::Result<crate::refusal_entry::RefusalEntry, crate::receipt_problem::ReceiptProblem>
{
  let problem =
    |reason: std::string::String| crate::receipt_problem::ReceiptProblem::RefusalRecord {
      gate: gate.name.clone(),
      label: label.to_string(),
      reason,
    };
  let record = match lookup(&crate::refusal_record::RefusalRecord::ledger_key(key)) {
    crate::lookup::Lookup::Hit(record) => {
      crate::refusal_record::RefusalRecord::from_ledger(&record, key).map_err(problem)?
    }
    crate::lookup::Lookup::Miss => {
      return std::result::Result::Err(problem(std::format!(
        "the ledger holds no refusal record for key {}: run the gate so the compiler's refusal is recorded",
        key.as_str()
      )));
    }
    crate::lookup::Lookup::Unreadable(reason) => return std::result::Result::Err(problem(reason)),
  };
  if record.base != gate.base {
    return std::result::Result::Err(problem(std::format!(
      "it was recorded under base {}, not this gate's {}",
      record.base.as_str(),
      gate.base.as_str()
    )));
  }
  if record.gate != gate.name || record.refusal != *refusal {
    return std::result::Result::Err(problem(std::format!(
      "it records `{}` in gate `{}`, and the row declares `{}`",
      record.refusal.text(),
      record.gate,
      refusal.text()
    )));
  }
  std::result::Result::Ok(crate::refusal_entry::RefusalEntry {
    gate: gate.name.clone(),
    label: label.to_string(),
    key: key.clone(),
    refusal: refusal.clone(),
    evidence: record.evidence,
  })
}

#[cfg(test)]
mod tests {
  fn key(seed: &str) -> crate::key::Key {
    crate::key::Key::of(seed.as_bytes())
  }

  /// The tree the bash gate is measured at.
  fn tree() -> crate::key::Key {
    key("example mutate tree")
  }

  /// Facts for one gate: its list is `mutants-<name>.tsv`, its row keys are made from the gate and label, and only
  /// the gate named `mutate` has a tree.
  /// The refusal every refused row of these tests declares.
  fn declared() -> crate::refusal::Refusal {
    crate::refusal::Refusal {
      code: "E0599".to_string(),
      file: "src/a.rs".to_string(),
    }
  }

  fn gate(
    name: &str,
    rows: &[(&str, crate::row_verdict::RowVerdict)],
  ) -> crate::gate_facts::GateFacts {
    crate::gate_facts::GateFacts {
      name: name.to_string(),
      list: std::format!("mutants-{name}.tsv"),
      list_digest: key(&std::format!("list {name}")),
      base: key(&std::format!("base {name}")),
      rows: rows
        .iter()
        .map(|(label, verdict)| {
          (
            label.to_string(),
            key(&std::format!("{name}/{label}")),
            *verdict,
          )
        })
        .collect(),
      tree: (name == "mutate").then(tree),
      refusals: rows
        .iter()
        .filter(|(_, verdict)| *verdict == crate::row_verdict::RowVerdict::Refused)
        .map(|(label, _)| {
          (
            label.to_string(),
            key(&std::format!("{name}/{label}")),
            declared(),
          )
        })
        .collect(),
    }
  }

  fn facts(gates: std::vec::Vec<crate::gate_facts::GateFacts>) -> crate::receipt_facts::Facts {
    crate::receipt_facts::Facts {
      instrument: key("example instrument"),
      toolchain: key("example toolchain"),
      gates,
    }
  }

  /// A ledger hit for `key` recorded under `base`.
  fn hit(key: &crate::key::Key, base: &crate::key::Key) -> crate::lookup::Lookup {
    crate::lookup::Lookup::Hit(crate::ledger_record::LedgerRecord {
      key: key.clone(),
      base: base.clone(),
      label: std::string::String::from("recorded"),
      tests: std::vec![std::string::String::from("tests::one")],
      unix_seconds: 1,
    })
  }

  /// The ledger's answer when every row of `facts` has a kill recorded under its own gate's base: a hit for a
  /// key of some gate, a miss for any other key.
  fn served(facts: &crate::receipt_facts::Facts, asked: &crate::key::Key) -> crate::lookup::Lookup {
    facts
      .gates
      .iter()
      .find(|gate| gate.rows.iter().any(|row| row.1 == *asked))
      .map_or(crate::lookup::Lookup::Miss, |gate| hit(asked, &gate.base))
  }

  /// Evidence of a clean bash run over `total` mutants.
  fn clean(total: usize) -> crate::bash_evidence::BashEvidence {
    crate::bash_evidence::BashEvidence {
      total,
      killed: total,
      survived: 0,
      expected: 0,
      invalid: 0,
      not_applied: 0,
      stale_notes: 0,
    }
  }

  /// `receipt_build` over `facts` with a ledger that knows nothing, so only the bash gate can succeed.
  fn bash_build(
    facts: &crate::receipt_facts::Facts,
    evidence: std::option::Option<&crate::bash_evidence::BashEvidence>,
  ) -> std::result::Result<
    crate::receipt::Receipt,
    std::vec::Vec<crate::receipt_problem::ReceiptProblem>,
  > {
    super::receipt_build(facts, &|_| crate::lookup::Lookup::Miss, evidence)
  }

  fn killed() -> crate::row_verdict::RowVerdict {
    crate::row_verdict::RowVerdict::Killed
  }

  fn expected() -> crate::row_verdict::RowVerdict {
    crate::row_verdict::RowVerdict::Expected
  }

  /// The problems of a build that must have failed; a receipt fails the test.
  fn problems(
    result: std::result::Result<
      crate::receipt::Receipt,
      std::vec::Vec<crate::receipt_problem::ReceiptProblem>,
    >,
  ) -> std::vec::Vec<crate::receipt_problem::ReceiptProblem> {
    match result {
      std::result::Result::Err(problems) => problems,
      std::result::Result::Ok(receipt) => std::panic!("expected problems, got {receipt:?}"),
    }
  }

  /// The receipt of a build that must have succeeded; problems fail the test.
  fn receipt(
    result: std::result::Result<
      crate::receipt::Receipt,
      std::vec::Vec<crate::receipt_problem::ReceiptProblem>,
    >,
  ) -> crate::receipt::Receipt {
    match result {
      std::result::Result::Ok(receipt) => receipt,
      std::result::Result::Err(problems) => std::panic!("expected a receipt, got {problems:?}"),
    }
  }

  #[test]
  fn a_runner_gate_whose_every_noteless_row_has_a_matching_hit_is_written_with_killed_and_expected_counts()
   {
    // Test: a runner gate of two rows without a note and one with a note, each noteless row answered by a hit
    // recorded under the gate's own base, gives a receipt whose entry holds 3 rows, 2 killed, 1 expected, judged by
    // the runner, with the gate's name, list, list digest and base, the `row_digest` of its rows, and the facts'
    // instrument and toolchain.
    // Justification: this is the whole success path for a runner gate; counts that were swapped or a hit counted
    // as an expectation would make the receipt describe a different gate.
    let one = gate(
      "digest",
      &[("A", killed()), ("B", expected()), ("C", killed())],
    );
    let base = one.base.clone();
    let facts = facts(std::vec![one]);
    let built = receipt(super::receipt_build(
      &facts,
      &|key| hit(key, &base),
      std::option::Option::None,
    ));
    std::assert_eq!(built.instrument, key("example instrument"));
    std::assert_eq!(built.toolchain, key("example toolchain"));
    std::assert_eq!(
      built.gates,
      std::vec![crate::gate_entry::GateEntry {
        name: std::string::String::from("digest"),
        list: std::string::String::from("mutants-digest.tsv"),
        list_digest: key("list digest"),
        base: key("base digest"),
        rows: 3,
        killed: 2,
        expected: 1,
        judged_by: crate::judged_by::JudgedBy::Runner,
        row_digest: crate::row_digest::row_digest(&facts.gates[0].rows),
      }]
    );
  }

  #[test]
  fn a_noted_row_is_expected_whatever_the_ledger_says_and_the_ledger_is_never_asked_about_it() {
    // Test: a gate with one noteless row and one noted row, and a ledger that records every key it is asked
    // about, is asked about the noteless row's key and ONLY that key; the noted row still counts as expected.
    // Justification: a note row leaves no ledger record (CD-3), so consulting the ledger for it would turn every
    // honest expectation into a refusal, or, with a stale record, into a kill the list does not claim.
    let one = gate("digest", &[("A", killed()), ("B", expected())]);
    let asked = std::cell::RefCell::new(std::vec::Vec::new());
    let base = one.base.clone();
    let noteless = one.rows[0].1.clone();
    let facts = facts(std::vec![one]);
    let lookup = |key: &crate::key::Key| {
      asked.borrow_mut().push(key.clone());
      hit(key, &base)
    };
    let built = receipt(super::receipt_build(
      &facts,
      &lookup,
      std::option::Option::None,
    ));
    std::assert_eq!(asked.into_inner(), std::vec![noteless]);
    std::assert_eq!((built.gates[0].killed, built.gates[0].expected), (1, 1));
  }

  #[test]
  fn a_noteless_row_with_no_record_is_refused_naming_gate_label_and_key() {
    // Test: a noteless row the ledger answers with a miss gives exactly one problem, `RecordMissing`, carrying the
    // gate name, the row's label and the row's key as 64 hex digits.
    // Justification: a miss may be a survivor, a mutant that did not compile, a crash or a row that never ran;
    // the receipt must not call it killed, and the message must say which row to look at.
    let one = gate("digest", &[("A", killed())]);
    let wanted = one.rows[0].1.as_str().to_string();
    let found = problems(super::receipt_build(
      &facts(std::vec![one]),
      &|_| crate::lookup::Lookup::Miss,
      std::option::Option::None,
    ));
    std::assert_eq!(
      found,
      std::vec![crate::receipt_problem::ReceiptProblem::RecordMissing {
        gate: std::string::String::from("digest"),
        label: std::string::String::from("A"),
        key: wanted,
      }]
    );
  }

  #[test]
  fn an_unreadable_record_is_refused_with_its_reason() {
    // Test: a noteless row whose ledger record is unreadable gives exactly one problem, `RecordUnreadable`, with
    // the gate, the label, the key and the ledger's reason.
    // Justification: a damaged record cannot be believed and is not the same fault as an absent one; folding it
    // into a miss would hide a rotting ledger.
    let one = gate("digest", &[("A", killed())]);
    let wanted = one.rows[0].1.as_str().to_string();
    let found = problems(super::receipt_build(
      &facts(std::vec![one]),
      &|_| crate::lookup::Lookup::Unreadable(std::string::String::from("the checksum is wrong")),
      std::option::Option::None,
    ));
    std::assert_eq!(
      found,
      std::vec![crate::receipt_problem::ReceiptProblem::RecordUnreadable {
        gate: std::string::String::from("digest"),
        label: std::string::String::from("A"),
        key: wanted,
        reason: std::string::String::from("the checksum is wrong"),
      }]
    );
  }

  #[test]
  fn a_record_made_under_another_base_is_refused() {
    // Test: a noteless row answered by a hit whose record names a different base gives exactly one problem,
    // `RecordBaseMismatch`, with the recorded base and the gate's measured base in that order.
    // Justification: `ledger_get` checks the record's key only, so a record for the right edit under another tree
    // (another base) would otherwise certify a kill that was never made on this tree.
    let one = gate("digest", &[("A", killed())]);
    let measured = one.base.as_str().to_string();
    let other = key("another base");
    let found = problems(super::receipt_build(
      &facts(std::vec![one]),
      &|key| hit(key, &other),
      std::option::Option::None,
    ));
    std::assert_eq!(
      found,
      std::vec![crate::receipt_problem::ReceiptProblem::RecordBaseMismatch {
        gate: std::string::String::from("digest"),
        label: std::string::String::from("A"),
        recorded: other.as_str().to_string(),
        measured,
      }]
    );
  }

  #[test]
  fn every_problem_of_every_gate_is_reported_in_table_then_row_order() {
    // Test: two gates with two missing rows each give four problems, in the order gate one row one, gate one row
    // two, gate two row one, gate two row two, each naming its own gate and label.
    // Justification: the operator fixes the ledger in one pass only if every miss is listed, and a stable order
    // makes two runs comparable.
    let facts = facts(std::vec![
      gate("digest", &[("A", killed()), ("B", killed())]),
      gate("sink", &[("C", killed()), ("D", killed())]),
    ]);
    let found = problems(super::receipt_build(
      &facts,
      &|_| crate::lookup::Lookup::Miss,
      std::option::Option::None,
    ));
    let named: std::vec::Vec<(std::string::String, std::string::String)> = found
      .into_iter()
      .map(|problem| match problem {
        crate::receipt_problem::ReceiptProblem::RecordMissing { gate, label, .. } => (gate, label),
        other => std::panic!("expected RecordMissing, got {other:?}"),
      })
      .collect();
    let want = [
      ("digest", "A"),
      ("digest", "B"),
      ("sink", "C"),
      ("sink", "D"),
    ];
    std::assert_eq!(
      named,
      want
        .iter()
        .map(|(gate, label)| (gate.to_string(), label.to_string()))
        .collect::<std::vec::Vec<_>>()
    );
  }

  #[test]
  fn no_receipt_comes_back_when_any_problem_exists() {
    // Test: two gates where only one row of the second is missing give `Err` with exactly that one problem, and
    // the same facts with a ledger that answers every row give `Ok`.
    // Justification: a partial receipt is a certificate for a tree that was not fully killed; the build returns
    // all the problems or the receipt, never both and never a receipt next to a problem.
    let facts = facts(std::vec![
      gate("digest", &[("A", killed())]),
      gate("sink", &[("C", killed()), ("D", killed())]),
    ]);
    let missing = facts.gates[1].rows[1].1.clone();
    let all_but_one = |asked: &crate::key::Key| {
      if *asked == missing {
        crate::lookup::Lookup::Miss
      } else {
        served(&facts, asked)
      }
    };
    std::assert_eq!(
      problems(super::receipt_build(
        &facts,
        &all_but_one,
        std::option::Option::None
      ))
      .len(),
      1
    );
    let everything = |asked: &crate::key::Key| served(&facts, asked);
    std::assert!(super::receipt_build(&facts, &everything, std::option::Option::None).is_ok());
  }

  #[test]
  fn the_bash_gate_takes_its_verdict_from_the_evidence_and_the_ledger_is_never_asked_about_its_rows()
   {
    // Test: the bash gate `mutate` with one noteless and one noted row and clean evidence for two mutants gives a
    // receipt entry with 1 killed and 1 expected, while a counting ledger is asked nothing at all.
    // Justification: no ledger record exists for the bash gate (the runner never runs it), so asking would make
    // every bash row a miss; its verdict comes from the bash output and its counts from the list.
    let asked = std::cell::Cell::new(0_usize);
    let lookup = |_: &crate::key::Key| {
      asked.set(asked.get() + 1);
      crate::lookup::Lookup::Miss
    };
    let facts = facts(std::vec![gate(
      "mutate",
      &[("M1", killed()), ("M2", expected())]
    )]);
    let built = receipt(super::receipt_build(
      &facts,
      &lookup,
      std::option::Option::Some(&clean(2)),
    ));
    std::assert_eq!(asked.get(), 0);
    std::assert_eq!((built.gates[0].killed, built.gates[0].expected), (1, 1));
  }

  #[test]
  fn the_bash_gate_without_evidence_is_refused() {
    // Test: the bash gate given no evidence gives exactly one problem, a `BashSummary` naming the gate.
    // Justification: a bash-judged gate that nothing certifies must not be written as passed; the receipt would
    // claim a bash run that no output backs.
    let facts = facts(std::vec![gate("mutate", &[("M1", killed())])]);
    let found = problems(bash_build(&facts, std::option::Option::None));
    std::assert_eq!(found.len(), 1);
    match &found[0] {
      crate::receipt_problem::ReceiptProblem::BashSummary { reason } => {
        std::assert!(reason.contains("mutate"), "{reason}");
      }
      other => std::panic!("expected BashSummary, got {other:?}"),
    }
  }

  #[test]
  fn bash_evidence_whose_total_differs_from_the_rows_is_refused() {
    // Test: clean evidence for 3 mutants against a bash list of 2 rows, and for 1 against 2, each give exactly one
    // `BashSummary`; evidence for exactly 2 is accepted.
    // Justification: defence in depth beside `bash_summary`: the evidence is bound to the list only by its total,
    // so a stale run (the list grew or shrank after it) must not be written.
    let facts = facts(std::vec![gate(
      "mutate",
      &[("M1", killed()), ("M2", killed())]
    )]);
    for total in [3, 1] {
      let found = problems(bash_build(&facts, std::option::Option::Some(&clean(total))));
      std::assert!(
        matches!(
          found.as_slice(),
          [crate::receipt_problem::ReceiptProblem::BashSummary { .. }]
        ),
        "{total}: {found:?}"
      );
    }
    std::assert!(bash_build(&facts, std::option::Option::Some(&clean(2))).is_ok());
  }

  #[test]
  fn bash_evidence_with_a_survivor_invalid_or_not_applied_is_not_clean() {
    // Test: evidence for 2 mutants with a survivor, with an invalid mutant and with a mutant not applied, each
    // alone, gives exactly `BashNotClean` carrying that count in its own field; stale notes alone are accepted.
    // Justification: the bash gate holds only if nothing survived, nothing failed to compile and nothing failed to
    // apply; a receipt written over a survivor would certify a tree the tests do not defend.
    let facts = facts(std::vec![gate(
      "mutate",
      &[("M1", killed()), ("M2", killed())]
    )]);
    let broken = |survived, invalid, not_applied| crate::bash_evidence::BashEvidence {
      survived,
      invalid,
      not_applied,
      ..clean(2)
    };
    for (survived, invalid, not_applied) in [(1, 0, 0), (0, 1, 0), (0, 0, 1), (2, 3, 4)] {
      let evidence = broken(survived, invalid, not_applied);
      std::assert_eq!(
        problems(bash_build(&facts, std::option::Option::Some(&evidence))),
        std::vec![crate::receipt_problem::ReceiptProblem::BashNotClean {
          survived,
          invalid,
          not_applied,
        }]
      );
    }
    let stale = crate::bash_evidence::BashEvidence {
      stale_notes: 4,
      ..clean(2)
    };
    std::assert!(bash_build(&facts, std::option::Option::Some(&stale)).is_ok());
  }

  #[test]
  fn a_runner_gate_is_judged_by_runner_and_the_bash_gate_by_bash_with_the_measured_tree() {
    // Test: a table of the runner gate `digest` and the bash gate `mutate` gives entries judged `Runner` and
    // `Bash { tree }` where `tree` is the tree the facts hold for `mutate`, not any other key.
    // Justification: the judge a receipt names decides how `verify` treats the entry (a runner gate is re-derived
    // from the ledger, the bash gate is bound to a `mutate/` tree); a wrong or constant tree would let an edited
    // `mutate/` pass as untouched.
    let digest = gate("digest", &[("A", killed())]);
    let base = digest.base.clone();
    let facts = facts(std::vec![digest, gate("mutate", &[("M1", killed())])]);
    let built = receipt(super::receipt_build(
      &facts,
      &|key| hit(key, &base),
      std::option::Option::Some(&clean(1)),
    ));
    std::assert_eq!(built.gates[0].judged_by, crate::judged_by::JudgedBy::Runner);
    std::assert_eq!(
      built.gates[1].judged_by,
      crate::judged_by::JudgedBy::Bash { tree: tree() }
    );
  }

  #[test]
  fn a_receipt_built_from_facts_verifies_against_the_same_facts_with_no_problem() {
    // Test: facts for the two-gate table `digest` and `mutate` build a receipt that encodes, decodes back to
    // itself, and gives no problem from `receipt_verify` against the same facts.
    // Justification: this is the round trip the whole feature rests on: what `write` builds must be exactly what
    // `verify` recomputes, byte for byte, or every receipt would be born stale.
    let digest = gate("digest", &[("X01-one", killed()), ("X02-two", expected())]);
    let base = digest.base.clone();
    let facts = facts(std::vec![digest, gate("mutate", &[("MR01-x", killed())])]);
    let built = receipt(super::receipt_build(
      &facts,
      &|key| hit(key, &base),
      std::option::Option::Some(&clean(1)),
    ));
    let table = [crate::gates::GATES[0], crate::gates::GATES[16]];
    let text = crate::receipt_encode::receipt_encode(&built, &table)
      .unwrap_or_else(|problem| std::panic!("{problem}"));
    let decoded = crate::receipt_decode::receipt_decode(text.as_bytes(), &table)
      .unwrap_or_else(|problem| std::panic!("{problem}"));
    std::assert_eq!(decoded, built);
    std::assert_eq!(
      crate::receipt_verify::receipt_verify(&decoded, &facts),
      std::vec::Vec::new()
    );
  }

  #[test]
  fn evidence_is_used_only_by_the_bash_gate_and_ignored_when_there_is_none() {
    // Test: a table with no bash gate builds the same receipt whether it is given no evidence, clean evidence, or
    // evidence with survivors and a wrong total.
    // Justification: evidence is about the `mutate` list alone; applying it to a runner gate would refuse a good
    // receipt because of an unrelated run, and requiring it where there is no bash gate would make `write`
    // unusable on a table without one.
    let digest = gate("digest", &[("A", killed()), ("B", expected())]);
    let base = digest.base.clone();
    let facts = facts(std::vec![digest]);
    let lookup = |key: &crate::key::Key| hit(key, &base);
    let none = receipt(super::receipt_build(
      &facts,
      &lookup,
      std::option::Option::None,
    ));
    let unclean = crate::bash_evidence::BashEvidence {
      survived: 3,
      invalid: 2,
      not_applied: 1,
      ..clean(99)
    };
    for evidence in [clean(2), unclean] {
      let built = receipt(super::receipt_build(
        &facts,
        &lookup,
        std::option::Option::Some(&evidence),
      ));
      std::assert_eq!(built, none);
    }
  }

  #[test]
  fn a_bash_gate_whose_facts_hold_no_tree_is_refused_naming_the_gate() {
    // Test: the bash gate `mutate` with clean evidence of the right total but facts that carry no measured tree
    // gives exactly one problem, a `BashSummary` that names the gate and says no tree was measured, and no receipt.
    // Justification: the receipt binds the bash gate to the `mutate/` tree it was judged at; a gate with no tree
    // can only be written with a tree made up or left out, either of which would let an edited `mutate/` pass as
    // untouched, so the build must say which gate lacks one.
    let mut bare = gate("mutate", &[("M1", killed())]);
    bare.tree = std::option::Option::None;
    let found = problems(bash_build(
      &facts(std::vec![bare]),
      std::option::Option::Some(&clean(1)),
    ));
    std::assert_eq!(found.len(), 1, "{found:?}");
    match &found[0] {
      crate::receipt_problem::ReceiptProblem::BashSummary { reason } => {
        std::assert!(
          reason.contains("gate `mutate`") && reason.contains("no measured"),
          "{reason}"
        );
      }
      other => std::panic!("expected BashSummary, got {other:?}"),
    }
  }
  #[test]
  fn a_refused_row_is_counted_with_the_kills_and_needs_its_refusal_record() {
    // Test: a runner gate with one noteless row and one refused row (declaring `refuses E0599 src/a.rs`), and a ledger
    // holding a kill for the first and a refusal record for the second under its refusal key, gives an entry of 2
    // rows, 2 killed, 0 expected and one refusal entry carrying the record's evidence. The same ledger with no refusal
    // record, with one made under another base, or with one for another code each refuses with `RefusalRecord`.
    // Justification: the owner's ruling: a REFUSED row must leave evidence, and the receipt names it; a refusal the
    // ledger cannot certify, exactly as declared and for this tree, must not be written.
    let one = gate(
      "printer",
      &[
        ("A", killed()),
        ("B", crate::row_verdict::RowVerdict::Refused),
      ],
    );
    let base = one.base.clone();
    let killed_key = one.rows[0].1.clone();
    let refused_key = one.rows[1].1.clone();
    let facts = facts(std::vec![one]);
    let stored = |base: &crate::key::Key, code: &str| crate::refusal_record::RefusalRecord {
      key: refused_key.clone(),
      base: base.clone(),
      gate: "printer".to_string(),
      label: "B".to_string(),
      refusal: crate::refusal::Refusal {
        code: code.to_string(),
        file: "src/a.rs".to_string(),
      },
      evidence: key("the pair"),
      unix_seconds: 1,
    };
    let with = |refusal: std::option::Option<crate::refusal_record::RefusalRecord>| {
      super::receipt_build(
        &facts,
        &|asked| {
          if *asked == killed_key {
            hit(asked, &base)
          } else {
            match &refusal {
              std::option::Option::Some(record)
                if *asked == crate::refusal_record::RefusalRecord::ledger_key(&refused_key) =>
              {
                crate::lookup::Lookup::Hit(record.to_ledger())
              }
              _ => crate::lookup::Lookup::Miss,
            }
          }
        },
        std::option::Option::None,
      )
    };
    let built = receipt(with(std::option::Option::Some(stored(&base, "E0599"))));
    std::assert_eq!(
      (
        built.gates[0].rows,
        built.gates[0].killed,
        built.gates[0].expected
      ),
      (2, 2, 0)
    );
    std::assert_eq!(
      built.refusals,
      std::vec![crate::refusal_entry::RefusalEntry {
        gate: "printer".to_string(),
        label: "B".to_string(),
        key: refused_key.clone(),
        refusal: declared(),
        evidence: key("the pair"),
      }]
    );
    for refusal in [
      std::option::Option::None,
      std::option::Option::Some(stored(&key("another base"), "E0599")),
      std::option::Option::Some(stored(&base, "E0308")),
    ] {
      let found = problems(with(refusal.clone()));
      std::assert!(
        matches!(
          found.as_slice(),
          [crate::receipt_problem::ReceiptProblem::RefusalRecord { gate, label, .. }] if gate == "printer" && label == "B"
        ),
        "{refusal:?}: {found:?}"
      );
    }
  }
}
