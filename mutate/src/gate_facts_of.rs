//! `gate_facts_of`: what is known about ONE gate's list and measurement, as the facts `receipt verify` compares.
//!
//! PURE: it is given the list's RAW bytes (read once by `measure_receipt_facts`), the gate, and what `measure_gate`
//! found. The digest and the rows come from the SAME bytes, so they cannot describe two versions of the list. Each
//! row is its label, its key under the gate's base (`mutant_key`) and its verdict as the LIST gives it
//! (`RowVerdict::of`: a refusal declaration makes it refused, any other note expected), in list order. Only the gate
//! named `BASH_ONLY_GATE` carries a tree: the single root `measure_gate` measured for it, which the receipt binds the
//! bash tool's verdict to. Anything it cannot use is a typed problem naming the gate, never a panic.
//!
//! Revision History
//! - 2026-11-06T19:46:03Z @AI(typewright-v1 P14 phase 5, lane L3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T13:25:20Z @AI(typewright-v1 REFUSED verdict, on the owner's ruling "REFUSED verdict (Recommended)"): the module note says a refusal declaration makes a row refused (documentation only; no code changed).
//! - 2026-12-07T16:34:41Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): the facts also list every row whose note declares a refusal (`refusals`: label, key, declaration), in list order.
//! - 2026-12-14T07:56:45Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "New 20th gate (Recommended)"): a test comment counts the other 19 gates of the table, now the `backstop` gate is in it (it had said 17 since before `dom-gen`); no code or expectation changed.

/// The facts of `gate`, from the raw bytes of its list (`list`) and its `measured` inputs.
pub fn gate_facts_of(
  gate: &crate::gate::Gate,
  list: &[u8],
  measured: &crate::measured_gate::MeasuredGate,
) -> std::result::Result<crate::gate_facts::GateFacts, crate::receipt_problem::ReceiptProblem> {
  let unreadable =
    |reason: std::string::String| crate::receipt_problem::ReceiptProblem::ListUnreadable {
      gate: gate.name.to_string(),
      reason,
    };
  let text = std::str::from_utf8(list).map_err(|error| {
    unreadable(std::format!(
      "the list is not UTF-8 (valid up to byte {})",
      error.valid_up_to()
    ))
  })?;
  let parsed =
    crate::parse_list::parse_list(text).map_err(|error| unreadable(error.to_string()))?;
  let rows: std::vec::Vec<(
    std::string::String,
    crate::key::Key,
    crate::row_verdict::RowVerdict,
  )> = parsed
    .iter()
    .map(|row| {
      (
        row.label.clone(),
        crate::mutant_key::mutant_key(&measured.base, row),
        crate::row_verdict::RowVerdict::of(row),
      )
    })
    .collect();
  let refusals = parsed
    .iter()
    .filter_map(|row| {
      row
        .note
        .as_deref()
        .and_then(crate::refusal::Refusal::parse)
        .map(|refusal| {
          (
            row.label.clone(),
            crate::mutant_key::mutant_key(&measured.base, row),
            refusal,
          )
        })
    })
    .collect();
  std::result::Result::Ok(crate::gate_facts::GateFacts {
    name: gate.name.to_string(),
    list: gate.list.to_string(),
    list_digest: crate::key::Key::of(list),
    base: measured.base.clone(),
    rows,
    tree: tree_of(gate, measured)?,
    refusals,
  })
}

/// The tree a gate's verdict is bound to: the ONE measured root of the bash-judged gate, nothing for any other.
fn tree_of(
  gate: &crate::gate::Gate,
  measured: &crate::measured_gate::MeasuredGate,
) -> std::result::Result<std::option::Option<crate::key::Key>, crate::receipt_problem::ReceiptProblem>
{
  if gate.name != crate::select_gates::BASH_ONLY_GATE {
    return std::result::Result::Ok(std::option::Option::None);
  }
  match measured.roots.as_slice() {
    [(_, tree)] => std::result::Result::Ok(std::option::Option::Some(tree.clone())),
    other => std::result::Result::Err(crate::receipt_problem::ReceiptProblem::Measure {
      gate: gate.name.to_string(),
      error: crate::mutate_error::MutateError::Refused {
        path: gate.name.to_string(),
        reason: std::format!(
          "the bash-judged gate must measure exactly one root, and {} were measured",
          other.len()
        ),
      },
    }),
  }
}

#[cfg(test)]
mod tests {
  const LIST: &str = "# example list\nX01-one\tsrc/a.rs\ta + b\ta - b\t1\t-\nX02-two\tsrc/a.rs\ta + b\ta * b\t2\twhy it survives\n";
  const BASE: &str = "e19c44af54725751ae57275c233a9e72aacdce4aea9e135c22a3ac1a3d25f877";

  fn key(text: &str) -> crate::key::Key {
    crate::key::Key::parse(text).unwrap_or_else(|| std::panic!("{text} is not a key"))
  }

  fn gate(name: &str) -> crate::gate::Gate {
    crate::gates::GATES
      .iter()
      .find(|gate| gate.name == name)
      .copied()
      .unwrap_or_else(|| std::panic!("the table has no gate {name}"))
  }

  fn measured(roots: &[(&str, &str)]) -> crate::measured_gate::MeasuredGate {
    crate::measured_gate::MeasuredGate {
      roots: roots
        .iter()
        .map(|(name, seed)| (name.to_string(), crate::key::Key::of(seed.as_bytes())))
        .collect(),
      base: key(BASE),
    }
  }

  fn facts_of(
    name: &str,
    list: &[u8],
  ) -> std::result::Result<crate::gate_facts::GateFacts, crate::receipt_problem::ReceiptProblem> {
    super::gate_facts_of(&gate(name), list, &measured(&[]))
  }

  fn good(name: &str, list: &[u8]) -> crate::gate_facts::GateFacts {
    facts_of(name, list).unwrap_or_else(|problem| std::panic!("{problem}"))
  }

  fn unreadable(
    result: std::result::Result<
      crate::gate_facts::GateFacts,
      crate::receipt_problem::ReceiptProblem,
    >,
  ) -> (std::string::String, std::string::String) {
    match result {
      std::result::Result::Err(crate::receipt_problem::ReceiptProblem::ListUnreadable {
        gate,
        reason,
      }) => (gate, reason),
      other => std::panic!("expected ListUnreadable, got {other:?}"),
    }
  }

  #[test]
  fn the_list_digest_is_the_sha256_of_the_raw_bytes_comments_and_all() {
    // Test: the golden list (a `#` comment line first, a final line feed) digests to `e227c797...af39`, made
    // OUTSIDE this crate with `shasum -a 256`; the same list with no final line feed gives `eb631c5f...3278`; with
    // its comment line cut, `c7939364...5245`; with one more blank line after it, `60f7dae9...c133`.
    // Justification: the receipt's `list_digest` is what makes a comment-only edit stale. A digest over the parsed
    // rows, or over trimmed text, would let such an edit through; each of the four pinned values differs from the
    // others only in bytes that no row-based digest sees.
    std::assert_eq!(
      good("digest", LIST.as_bytes()).list_digest,
      key("e227c7971b207c43b84d136236aec55a6bee217fe79226197dcf6e4d1332af39")
    );
    let no_final_line_feed = LIST.trim_end_matches('\n');
    std::assert_eq!(
      good("digest", no_final_line_feed.as_bytes()).list_digest,
      key("eb631c5f9964ccb015cdd9fdb5648d81b5e4abfd6db2bfa43b94d2f0deaf3278")
    );
    let without_comment = LIST
      .split_once('\n')
      .map(|(_, rest)| rest)
      .unwrap_or_default();
    std::assert_eq!(
      good("digest", without_comment.as_bytes()).list_digest,
      key("c793936458d86f2191d2861b95dffdddb49ccc67ad9469188e07589990b85245")
    );
    let blank_line_after = std::format!("{LIST}\n");
    std::assert_eq!(
      good("digest", blank_line_after.as_bytes()).list_digest,
      key("60f7dae9f1050bc3f9faede9eb96960d6763405a425056dc837ff932ef5fc133")
    );
  }

  #[test]
  fn each_row_is_its_label_its_key_under_the_gate_base_and_its_verdict_in_list_order() {
    // Test: the golden list gives two rows in list order: `X01-one` with key `885815f3...ccfc8` and the verdict
    // killed (its note column is `-`), then `X02-two` with key `23b2eb64...b6ca` and the verdict expected (it has a
    // note); both keys are under base `e19c44af...f877`, computed OUTSIDE this crate with `printf` and `shasum`.
    // The facts also carry the gate's name, its list name, the base itself, and no tree for a runner gate.
    // Justification: `row_digest` and `verify` are only as right as these three values per row, and their ORDER is
    // the order the receipt commits to; a row keyed under another base, reversed, or given the verdict of the
    // wrong note test would be a receipt for a different list.
    let facts = good("digest", LIST.as_bytes());
    std::assert_eq!(
      facts.rows,
      std::vec![
        (
          "X01-one".to_string(),
          key("885815f30650adda962eb3427630df5cf025d3f4d5de0d59e830e27d579ccfc8"),
          crate::row_verdict::RowVerdict::Killed
        ),
        (
          "X02-two".to_string(),
          key("23b2eb64c3702a67fe80b8727657f48641ab9259db3ccd811bdaa31fe935b6ca"),
          crate::row_verdict::RowVerdict::Expected
        ),
      ]
    );
    std::assert_eq!(facts.base, key(BASE));
    std::assert_eq!(facts.name, "digest");
    std::assert_eq!(facts.list, "mutants-digest.tsv");
    std::assert_eq!(facts.tree, std::option::Option::None);
  }

  #[test]
  fn a_list_that_is_not_utf8_is_unreadable_and_names_the_gate() {
    // Test: a list of the bytes `ff fe`, then `# not utf8`, then a line feed is `ListUnreadable` naming gate
    // `digest`, with a reason that says it is not UTF-8 and where the valid text ends (byte 0).
    // Justification: a lossy decode would replace the bad bytes and parse a list nobody wrote, while the digest
    // (over the raw bytes) described another; the refusal must name the gate so the author knows which list.
    let (gate, reason) = unreadable(facts_of("digest", b"\xff\xfe# not utf8\n"));
    std::assert_eq!(gate, "digest");
    std::assert!(reason.contains("UTF-8"), "{reason}");
    std::assert!(reason.contains("byte 0"), "{reason}");
  }

  #[test]
  fn a_list_with_a_bad_row_is_unreadable_with_the_list_errors_own_words() {
    // Test: a list whose only row has five columns is `ListUnreadable` naming gate `digest`, and the reason is
    // exactly what `ListError::TooFewColumns { line: 1, found: 5 }` prints (it says "5 tab-separated column(s)").
    // Justification: the list parser already says what is wrong and where; wrapping it in a second sentence, or
    // dropping it, would send the author to find the line by hand.
    let (gate, reason) = unreadable(facts_of("digest", b"X01-one\tsrc/a.rs\ta + b\ta - b\t1\n"));
    std::assert_eq!(gate, "digest");
    std::assert_eq!(
      reason,
      crate::list_error::ListError::TooFewColumns { line: 1, found: 5 }.to_string()
    );
    std::assert!(reason.contains("5 tab-separated column(s)"), "{reason}");
  }

  #[test]
  fn an_empty_list_has_no_rows_and_the_digest_of_its_bytes() {
    // Test: no bytes at all give no rows and the digest of nothing (`e3b0c442...b855`, the published SHA-256 of the
    // empty message); a list of one comment line gives no rows and `aec77c1a...9db8` (made with `shasum`).
    // Justification: an empty list is the shape check's refusal to make (`EmptyGate`), not this function's: facts
    // must report what the list IS, so a receipt for it can be refused in one place with one cause.
    let empty = good("digest", b"");
    std::assert!(empty.rows.is_empty());
    std::assert_eq!(
      empty.list_digest,
      key("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
    );
    let comment = good("digest", b"# only\n");
    std::assert!(comment.rows.is_empty());
    std::assert_eq!(
      comment.list_digest,
      key("aec77c1a3819c0b531d4235de1574e0682d8781557fbc3eba5581b941a969db8")
    );
  }

  #[test]
  fn the_tree_is_the_single_measured_root_for_the_bash_gate_and_none_for_any_other() {
    // Test: with one measured root, the gate `mutate` gets that root's key as its tree and every one of the other
    // 19 gates of the table gets none, though the root was given to them too; with TWO measured roots the `mutate`
    // gate is a `Measure` problem naming it (neither the first nor the last is picked).
    // Justification: the tree is what ties the bash tool's verdict to the `mutate/` sources; a runner gate carrying
    // one would make `verify` call a runner receipt stale for an unrelated edit, and a guessed root among several
    // would bind the verdict to a tree that is not the one judged.
    let roots = [("mutate", "tree seed")];
    for gate in crate::gates::GATES.iter() {
      let facts = super::gate_facts_of(gate, LIST.as_bytes(), &measured(&roots))
        .unwrap_or_else(|problem| std::panic!("{}: {problem}", gate.name));
      let expected = (gate.name == "mutate").then(|| crate::key::Key::of(b"tree seed"));
      std::assert_eq!(facts.tree, expected, "{}", gate.name);
    }
    let two = measured(&[("mutate", "first"), ("harness", "second")]);
    match super::gate_facts_of(&gate("mutate"), LIST.as_bytes(), &two) {
      std::result::Result::Err(crate::receipt_problem::ReceiptProblem::Measure {
        gate, ..
      }) => {
        std::assert_eq!(gate, "mutate");
      }
      other => std::panic!("expected Measure for two roots, got {other:?}"),
    }
  }

  #[test]
  fn a_bash_gate_whose_measure_has_no_root_is_a_measure_problem_not_a_panic() {
    // Test: the `mutate` gate measured with an empty list of roots is a `Measure` problem naming `mutate`, whose
    // error is the tool's own `Refused`, and the call returns instead of indexing into nothing.
    // Justification: `measure_gate` always returns the roots it was asked for, but this function takes them as a
    // value; a refusal here is the difference between a typed exit 2 and a panic on a malformed measurement.
    match super::gate_facts_of(&gate("mutate"), LIST.as_bytes(), &measured(&[])) {
      std::result::Result::Err(crate::receipt_problem::ReceiptProblem::Measure { gate, error }) => {
        std::assert_eq!(gate, "mutate");
        std::assert!(
          matches!(error, crate::mutate_error::MutateError::Refused { .. }),
          "{error:?}"
        );
      }
      other => std::panic!("expected Measure, got {other:?}"),
    }
  }
  #[test]
  fn the_rows_that_declare_a_refusal_are_listed_with_their_key_and_declaration() {
    // Test: a list of a noteless row, a refused row (`refuses E0599 src/a.rs`) and a noted row gives one refusal,
    // the refused row's label, its key (the same as in `rows`) and its declaration; the golden list gives none.
    // Justification: these are the refusals `receipt write` must find records for and `receipt verify` must find
    // named; a row left out would let a refusal go unevidenced.
    let list = "X01-one\tsrc/a.rs\ta + b\ta - b\t1\t-\nX02-two\tsrc/a.rs\ta + b\ta * b\t2\trefuses E0599 src/a.rs\nX03\tsrc/a.rs\ta\tb\t1\twhy\n";
    let facts = good("digest", list.as_bytes());
    std::assert_eq!(
      facts.refusals,
      std::vec![(
        "X02-two".to_string(),
        facts.rows[1].1.clone(),
        crate::refusal::Refusal {
          code: "E0599".to_string(),
          file: "src/a.rs".to_string()
        }
      )]
    );
    std::assert!(good("digest", LIST.as_bytes()).refusals.is_empty());
  }
}
