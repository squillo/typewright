//! `receipt_encode`: a receipt as the plain text that is the mutation receipt file, or why it cannot be one.
//!
//! The format is plain lines, closed and canonical: a header, `instrument`, `toolchain`, one TAB-separated `gate`
//! line per gate in the table's order, one TAB-separated `refusal` line per declared refusal (gate-table then list
//! order; none at all for a tree that declares none, so such a receipt is byte for byte what version 1 always was),
//! and a final `check` line (the first 16 digits of the SHA-256 of every byte
//! before it, as a ledger record carries). There is ONE spelling of every value (lower-case hex, plain decimal, a
//! closed word for the judge), so one byte string is one receipt and the decoder can demand exactly what this
//! encoder writes. The encoder refuses what the decoder would refuse: the shape check runs first (the gates are
//! the table's, each in the form a passing gate has) and a text over the decoder's size limit is `Oversize`, so
//! `receipt_encode` succeeds only for a receipt that `receipt_decode` accepts (the idiom of `record_encode`).
//!
//! The line words live here, once: the decoder reads these constants, it does not spell them again.
//!
//! Revision History
//! - 2026-11-06T19:48:17Z @AI(typewright-v1 P14 phase 5): NEW (lane L2).
//! - 2026-11-28T01:24:59Z @AI(typewright-v1 SPD-3, on the owner's ruling "Two-stage judge"): the test gates have no first stage (`first`).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T16:34:51Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): one `refusal` line per declared refusal after the gate lines (`REFUSAL`, `REFUSAL_COLUMNS`, `refusal_line`, appended last); a receipt with none is unchanged, byte for byte.
//! - 2026-12-07T21:28:23Z @AI(typewright-v1 receipt v2, on the owner's ruling "v2, test example to v3 (Recommended)"): the header is `typewright-mutate receipt v2`: the refusal line is a new field, and the book says a new field means a new version; its constant test now reads v2.

/// The first line of every receipt; the number is the format version (only version 1 exists).
pub const HEADER: &str = "typewright-mutate receipt v2";

/// The word that starts every gate line, and is the first column name.
pub const GATE: &str = "gate";

/// The word that starts the orchestrator-identity line (`instrument <key>`).
pub const INSTRUMENT: &str = "instrument";

/// The word that starts the toolchain line (`toolchain <key>`).
pub const TOOLCHAIN: &str = "toolchain";

/// The word that starts the last line (`check <16 hex digits>`).
pub const CHECK: &str = "check";

/// The judge column of a gate the runner judged.
pub const RUNNER: &str = "runner";

/// The word before the colon in the judge column of a gate the bash tool judged (`bash:<tree key>`).
pub const BASH: &str = "bash";

/// The ten columns of a gate line, in order; the first is the word that starts the line.
pub const COLUMNS: [&str; 10] = [
  GATE,
  "name",
  "list",
  "list_digest",
  "base",
  "rows",
  "killed",
  "expected",
  "judged_by",
  "row_digest",
];

/// The judge column for `judged_by`.
fn judge_column(judged_by: &crate::judged_by::JudgedBy) -> std::string::String {
  match judged_by {
    crate::judged_by::JudgedBy::Runner => RUNNER.to_string(),
    crate::judged_by::JudgedBy::Bash { tree } => std::format!("{BASH}:{}", tree.as_str()),
  }
}

/// One gate line, without its line feed.
fn gate_line(entry: &crate::gate_entry::GateEntry) -> std::string::String {
  [
    GATE.to_string(),
    entry.name.clone(),
    entry.list.clone(),
    entry.list_digest.as_str().to_string(),
    entry.base.as_str().to_string(),
    entry.rows.to_string(),
    entry.killed.to_string(),
    entry.expected.to_string(),
    judge_column(&entry.judged_by),
    entry.row_digest.as_str().to_string(),
  ]
  .join("\t")
}

/// The text of `receipt`, if its gates are exactly `gates` (the table) and the text fits the decoder's limit.
pub fn receipt_encode(
  receipt: &crate::receipt::Receipt,
  gates: &[crate::gate::Gate],
) -> std::result::Result<std::string::String, crate::receipt_problem::ReceiptProblem> {
  crate::receipt_shape::receipt_shape(receipt, gates)?;
  let body = std::iter::once(HEADER.to_string())
    .chain([
      std::format!("{INSTRUMENT} {}", receipt.instrument.as_str()),
      std::format!("{TOOLCHAIN} {}", receipt.toolchain.as_str()),
    ])
    .chain(receipt.gates.iter().map(gate_line))
    .chain(receipt.refusals.iter().map(refusal_line))
    .map(|line| std::format!("{line}\n"))
    .collect::<std::string::String>();
  let text = std::format!(
    "{body}{CHECK} {}\n",
    crate::receipt_check::receipt_check(&body)
  );
  if text.len() > crate::receipt_decode::MAX_BYTES {
    return std::result::Result::Err(crate::receipt_problem::ReceiptProblem::Oversize {
      limit: crate::receipt_decode::MAX_BYTES,
      found_at_least: text.len(),
    });
  }
  std::result::Result::Ok(text)
}

/// The word that starts every refusal line, and is the first refusal column name.
pub const REFUSAL: &str = "refusal";

/// The seven columns of a refusal line, in order; the first is the word that starts the line.
pub const REFUSAL_COLUMNS: [&str; 7] =
  [REFUSAL, "gate", "label", "key", "code", "file", "evidence"];

/// One refusal line, without its line feed.
fn refusal_line(entry: &crate::refusal_entry::RefusalEntry) -> std::string::String {
  [
    REFUSAL.to_string(),
    entry.gate.clone(),
    entry.label.clone(),
    entry.key.as_str().to_string(),
    entry.refusal.code.clone(),
    entry.refusal.file.clone(),
    entry.evidence.as_str().to_string(),
  ]
  .join("\t")
}

#[cfg(test)]
mod tests {
  type Problem = crate::receipt_problem::ReceiptProblem;
  type Receipt = crate::receipt::Receipt;
  type Entry = crate::gate_entry::GateEntry;
  type Judged = crate::judged_by::JudgedBy;

  /// The two-gate fixture receipt, written out by hand (made outside the crate with `shasum -a 256`).
  const GOLDEN: &str = include_str!("../tests/logs/receipt_golden.txt");
  const TREE: &str = "8fa1c88433224a2347f9dae823781353329222aa372112b3a45f2b17b2153c17";

  fn key(hex: &str) -> crate::key::Key {
    crate::key::Key::parse(hex).unwrap_or_else(|| std::panic!("not a key: {hex}"))
  }

  fn table() -> [crate::gate::Gate; 2] {
    [crate::gates::GATES[0], crate::gates::GATES[16]]
  }

  fn fixture() -> Receipt {
    Receipt {
      instrument: key("7d2f3bcf86abc468621088a259a303935d2a6c1dc6729df093a953c04d421370"),
      toolchain: key("7fad610104550c015cca06bb43664aafdb4c04ae7456f7a1b46fe1661f2a827e"),
      gates: std::vec![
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
        },
        Entry {
          name: "mutate".to_string(),
          list: "mutants-mutate.tsv".to_string(),
          list_digest: key("a343c81f74c8f76f8586ff4cd3790360a068efefd6dd37deeacc84387dfbcb0b"),
          base: key("3b5a07da25548edd076b423418701712dc5db353065783d02a945c40422ab357"),
          rows: 1,
          killed: 1,
          expected: 0,
          judged_by: Judged::Bash { tree: key(TREE) },
          row_digest: key("61ffe42afb79685ccfad7d990575985137bc278789012d82f8d031e137141e27"),
        },
      ],
      refusals: std::vec::Vec::new(),
    }
  }

  fn encoded(receipt: &Receipt) -> std::string::String {
    super::receipt_encode(receipt, &table())
      .unwrap_or_else(|problem| std::panic!("the receipt was refused: {problem}"))
  }

  /// A one-gate table whose only gate has the (leaked, so `'static`) name `name`, and a receipt for it.
  fn one_gate(name: &str) -> ([crate::gate::Gate; 1], Receipt) {
    let leaked: &'static str = std::boxed::Box::leak(name.to_string().into_boxed_str());
    let gate = crate::gate::Gate {
      name: leaked,
      list: "l.tsv",
      root: ".",
      flags: &[],
      lane: crate::lane::Lane::B,
      compiles: &["."],
      reads: &[],
      first: &[],
    };
    let hex = "a".repeat(64);
    let receipt = Receipt {
      instrument: key(&hex),
      toolchain: key(&hex),
      gates: std::vec![Entry {
        name: name.to_string(),
        list: "l.tsv".to_string(),
        list_digest: key(&hex),
        base: key(&hex),
        rows: 1,
        killed: 1,
        expected: 0,
        judged_by: Judged::Runner,
        row_digest: key(&hex),
      }],
      refusals: std::vec::Vec::new(),
    };
    ([gate], receipt)
  }

  #[test]
  fn the_two_gate_fixture_encodes_to_the_golden_text_byte_for_byte() {
    // Test: the fixture receipt (a runner gate `digest` with one killed and one expected row, and the bash gate
    // `mutate`) encodes to exactly the 744 bytes of `tests/logs/receipt_golden.txt`, whose digests and check
    // were made outside the crate with `shasum -a 256`.
    // Justification: the file is read back by a decoder and by an auditor with a shell; its bytes must be what
    // the contract says, not merely something that decodes.
    std::assert_eq!(
      super::receipt_encode(&fixture(), &table()),
      Ok(GOLDEN.to_string())
    );
  }

  #[test]
  fn the_header_and_the_ten_column_names_are_the_documented_constants() {
    // Test: `HEADER` is `typewright-mutate receipt v2` and `COLUMNS` holds the ten column names in the documented
    // order, each written out here.
    // Justification: these two constants are the format; the decoder reads the same ones, so only an independent
    // spelling can notice a wrong word.
    std::assert_eq!(super::HEADER, "typewright-mutate receipt v2");
    std::assert_eq!(
      super::COLUMNS,
      [
        "gate",
        "name",
        "list",
        "list_digest",
        "base",
        "rows",
        "killed",
        "expected",
        "judged_by",
        "row_digest"
      ]
    );
  }

  #[test]
  fn every_line_ends_in_one_line_feed_and_no_carriage_return_or_trailing_space_appears() {
    // Test: the encoded fixture has exactly 3 + 2 + 1 line feeds, ends with one, holds no carriage return and no
    // blank line, and no line starts or ends with a space or a tab.
    // Justification: the canonical form has no trailing whitespace and no CR, so an editor that adds either is
    // detected by the decoder; the encoder must never write them itself.
    let text = encoded(&fixture());
    std::assert_eq!(text.matches('\n').count(), 6);
    std::assert!(text.ends_with('\n') && !text.ends_with("\n\n"));
    std::assert!(!text.contains('\r'));
    for line in text.lines() {
      std::assert!(!line.is_empty(), "a blank line");
      std::assert!(!line.starts_with([' ', '\t']), "leading blank: {line:?}");
      std::assert!(!line.ends_with([' ', '\t']), "trailing blank: {line:?}");
    }
  }

  #[test]
  fn a_receipt_the_shape_check_refuses_is_not_encoded_and_the_shapes_problem_comes_back() {
    // Test: the fixture with its two gates swapped is refused with the shape check's own `WrongOrder`, at
    // position 1, naming `mutate` where the table has `digest`.
    // Justification: a receipt that decoding would refuse must never be written; the encoder must not produce text
    // for a receipt whose gates are not the table's.
    let mut receipt = fixture();
    receipt.gates.reverse();
    std::assert_eq!(
      super::receipt_encode(&receipt, &table()),
      Err(Problem::WrongOrder {
        position: 1,
        found: "mutate".into(),
        expected: "digest".into()
      })
    );
  }

  #[test]
  fn a_text_of_exactly_the_decoders_limit_encodes_and_one_byte_more_is_oversize() {
    // Test: a one-gate receipt whose gate name is padded so the whole text is exactly `MAX_BYTES` encodes (and the
    // decoder accepts it back), and one more character in the name gives `Oversize` with `found_at_least` one past
    // the limit. The gate table is built from the leaked name, as a fixture `Gate` needs a `'static` name.
    // Justification: encode succeeds only for what decode accepts; the boundary is where an off-by-one hides.
    let limit = crate::receipt_decode::MAX_BYTES;
    let (short_table, short) = one_gate("a");
    let base_length = super::receipt_encode(&short, &short_table)
      .unwrap_or_else(|problem| std::panic!("the short receipt was refused: {problem}"))
      .len();
    let exact_name = std::format!("a{}", "b".repeat(limit - base_length));
    let (exact_table, exact) = one_gate(&exact_name);
    let text = super::receipt_encode(&exact, &exact_table)
      .unwrap_or_else(|problem| std::panic!("the exact-limit receipt was refused: {problem}"));
    std::assert_eq!(text.len(), limit);
    std::assert_eq!(
      crate::receipt_decode::receipt_decode(text.as_bytes(), &exact_table),
      Ok(exact.clone())
    );
    let (over_table, over) = one_gate(&std::format!("{exact_name}b"));
    std::assert_eq!(
      super::receipt_encode(&over, &over_table),
      Err(Problem::Oversize {
        limit,
        found_at_least: limit + 1
      })
    );
  }

  #[test]
  fn the_check_line_is_the_check_of_everything_before_it() {
    // Test: the last line of the encoded fixture is `check ` and `receipt_check` of every byte before it, that
    // body ends with the line feed of the last gate line, and the check is NOT the check of the body with the
    // `check ` prefix or the final line feed included.
    // Justification: the check is what lets the decoder tell a hand edit from the real file; it must cover
    // exactly the body, no more and no less.
    let text = encoded(&fixture());
    let split = text
      .rfind("check ")
      .unwrap_or_else(|| std::panic!("no check line"));
    let (body, last) = text.split_at(split);
    std::assert!(body.ends_with('\n'));
    std::assert_eq!(
      last,
      std::format!("check {}\n", crate::receipt_check::receipt_check(body))
    );
    std::assert_ne!(
      crate::receipt_check::receipt_check(body),
      crate::receipt_check::receipt_check(text.trim_end_matches('\n'))
    );
  }

  #[test]
  fn numbers_print_as_plain_decimal_and_the_judge_prints_as_runner_or_bash_colon_tree() {
    // Test: counts of 100, 90, 10 and 7, 7, 0 appear as plain decimal in their columns, the runner gate's judge
    // column is `runner` and the bash gate's is `bash:` and the 64-digit tree key.
    // Justification: one spelling per value is what makes the encoding injective; a padded or signed number, or a
    // different judge word, would be a second spelling the decoder must refuse.
    let mut receipt = fixture();
    receipt.gates[0].rows = 100;
    receipt.gates[0].killed = 90;
    receipt.gates[0].expected = 10;
    receipt.gates[1].rows = 7;
    receipt.gates[1].killed = 7;
    receipt.gates[1].expected = 0;
    let text = encoded(&receipt);
    let lines: std::vec::Vec<std::vec::Vec<&str>> = text
      .lines()
      .map(|line| line.split('\t').collect())
      .collect();
    std::assert_eq!(lines[3][5..8], ["100", "90", "10"]);
    std::assert_eq!(lines[3][8], "runner");
    std::assert_eq!(lines[4][5..8], ["7", "7", "0"]);
    std::assert_eq!(lines[4][8], std::format!("bash:{TREE}"));
  }

  #[test]
  fn decoding_what_was_encoded_gives_the_receipt_back() {
    // Test: `receipt_decode` of `receipt_encode` of the fixture is the fixture, with both gates and the bash tree.
    // Justification: the round trip is the property the whole file rests on: what `write` stores, `verify` reads.
    let text = encoded(&fixture());
    std::assert_eq!(
      crate::receipt_decode::receipt_decode(text.as_bytes(), &table()),
      Ok(fixture())
    );
  }
}
