//! `receipt_decode`: the bytes of a receipt file back into a receipt, or exactly why they are not one.
//!
//! STRICT, because the bytes came from a file that anything may have written and that a push is gated on: the
//! size limit first, then UTF-8, no NUL, a final line feed, the exact header (another version number is
//! `UnknownVersion`, anything else `BadHeader`), the `instrument` and `toolchain` lines in their places, a `check`
//! line that is the last line and is 16 lowercase hex digits, every line between a `gate` line of exactly ten
//! TAB-separated columns up to the first `refusal` line and every line from it on a `refusal` line of exactly seven
//! (a gate line after a refusal line is an unknown field there), every column in its one spelling (64 lowercase hex, a canonical decimal number with no
//! sign, space or leading zero, a closed word for the judge), the gate table (`receipt_shape`), and last of all
//! the check over every byte before the check line. The first problem found is the one returned, in that order,
//! so a value error outranks a shape error and a shape error outranks a stale check.
//!
//! Every accepted text is exactly what `receipt_encode` writes for the receipt it decodes to: there is one
//! spelling of everything and anything else is refused, so equal bytes are equal receipts. The gate table is a
//! parameter (production passes `GATES`), so a test can use a table of two gates.
//!
//! Revision History
//! - 2026-11-06T19:51:25Z @AI(typewright-v1 P14 phase 5): NEW (lane L2).
//! - 2026-11-06T20:10:20Z @AI(typewright-v1 P14 phase 5, orchestrator): the 48-character name cut had three homes (a private const in receipt_shape, receipt_decode and receipt_verify); it is now `ReceiptProblem::NAME_CUT` and `ReceiptProblem::cut`, ONE home.
//! - 2026-11-06T20:14:28Z @AI(typewright-v1 P14 phase 5, orchestrator): three tests were over the 50-line function limit (the 30-row gate-column table, and two that spelled the same assertion out sixteen times); the table is now a helper and the two assertions are `assert_missing` and `assert_bad_value`. Every case and every expected value is unchanged.
//! - 2026-11-06T20:50:08Z @AI(typewright-v1 P14 phase 5, lane L11-T): the judge-column table gains two cases (a wrong first word followed by a valid 64-digit key: capital and runner), the only cases that reach the word comparison; no existing case or expected value changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T16:35:26Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): the `refusal` lines after the gate lines (`starts_a_refusal`, `refusal_entry`, `refusal_lines`, appended last): the gate lines end at the first refusal line, and a receipt with none decodes exactly as before.
//! - 2026-12-07T21:28:23Z @AI(typewright-v1 receipt v2, on the owner's ruling "v2, test example to v3 (Recommended)"): the unknown-version example is now `v3` (v2 is the current header), and the encoded receipt starts with v2. The golden check its malformed-check variants are cut from is now `f9f4744acebb187d`. The zero-padded example is now `v02`, the current version padded, so RDC10 (`v0` read as `v`) is noticed again.
//! - 2026-12-14T07:56:45Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "New 20th gate (Recommended)"): the doc of `MAX_BYTES` counts the table's 20 gates, now the `backstop` gate is in it (it had said 18 since before `dom-gen`); the bound is unchanged.

/// The most bytes a receipt may have. A real receipt is a few kilobytes (about 300 bytes a gate, 20 gates).
pub const MAX_BYTES: usize = 65_536;

/// `line` as the digits of a format version, if it is the header with another number (1 to 20 ASCII digits).
fn version_digits(line: &str) -> std::option::Option<&str> {
  let prefix = crate::receipt_encode::HEADER.trim_end_matches(|c: char| c.is_ascii_digit());
  line.strip_prefix(prefix).filter(|digits| {
    (1..=20).contains(&digits.len()) && digits.bytes().all(|byte| byte.is_ascii_digit())
  })
}

/// The first line must be the header.
fn header(lines: &[&str]) -> std::result::Result<(), crate::receipt_problem::ReceiptProblem> {
  let first = lines.first().copied().unwrap_or_default();
  if first == crate::receipt_encode::HEADER {
    return std::result::Result::Ok(());
  }
  std::result::Result::Err(match version_digits(first) {
    std::option::Option::Some(found) => crate::receipt_problem::ReceiptProblem::UnknownVersion {
      found: found.to_string(),
    },
    std::option::Option::None => crate::receipt_problem::ReceiptProblem::BadHeader,
  })
}

/// The key on line `index + 1`, which must read `<word> <64 hex digits>`.
fn keyed(
  lines: &[&str],
  index: usize,
  word: &'static str,
) -> std::result::Result<crate::key::Key, crate::receipt_problem::ReceiptProblem> {
  let Some(value) = lines
    .get(index)
    .and_then(|line| line.strip_prefix(word))
    .and_then(|rest| rest.strip_prefix(' '))
  else {
    return std::result::Result::Err(crate::receipt_problem::ReceiptProblem::MissingField {
      line: index + 1,
      field: word.into(),
    });
  };
  crate::key::Key::parse(value).ok_or_else(|| crate::receipt_problem::ReceiptProblem::BadValue {
    line: index + 1,
    field: word.into(),
  })
}

/// The check on the last line, which must read `check <16 lowercase hex digits>`.
fn check_value(
  lines: &[&str],
) -> std::result::Result<std::string::String, crate::receipt_problem::ReceiptProblem> {
  let word = crate::receipt_encode::CHECK;
  let Some(value) = lines
    .last()
    .copied()
    .and_then(|line| line.strip_prefix(word))
    .and_then(|rest| rest.strip_prefix(' '))
  else {
    return std::result::Result::Err(crate::receipt_problem::ReceiptProblem::MissingField {
      line: lines.len(),
      field: word.into(),
    });
  };
  if value.len() == 16
    && value
      .bytes()
      .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
  {
    return std::result::Result::Ok(value.to_string());
  }
  std::result::Result::Err(crate::receipt_problem::ReceiptProblem::BadValue {
    line: lines.len(),
    field: word.into(),
  })
}

/// `text` (a line that is not a gate line) up to its first TAB or space, cut to `ReceiptProblem::NAME_CUT` characters.
fn first_token(text: &str) -> std::string::String {
  crate::receipt_problem::ReceiptProblem::cut(text.split(['\t', ' ']).next().unwrap_or_default())
}

/// The ten columns of the gate line `text` (line number `line`), the first being the word `gate`.
fn split_columns(
  line: usize,
  text: &str,
) -> std::result::Result<(usize, std::vec::Vec<&str>), crate::receipt_problem::ReceiptProblem> {
  let starts_a_gate = text
    .strip_prefix(crate::receipt_encode::GATE)
    .and_then(|rest| rest.strip_prefix('\t'))
    .is_some();
  if !starts_a_gate {
    return std::result::Result::Err(crate::receipt_problem::ReceiptProblem::UnknownField {
      line,
      name: first_token(text),
    });
  }
  let wanted = crate::receipt_encode::COLUMNS.len();
  let pieces: std::vec::Vec<&str> = text.splitn(wanted + 1, '\t').collect();
  if pieces.len() > wanted {
    return std::result::Result::Err(crate::receipt_problem::ReceiptProblem::UnknownField {
      line,
      name: std::format!("column {}", wanted + 1),
    });
  }
  if pieces.len() < wanted {
    return std::result::Result::Err(crate::receipt_problem::ReceiptProblem::MissingField {
      line,
      field: crate::receipt_encode::COLUMNS
        .get(pieces.len())
        .copied()
        .unwrap_or_default()
        .into(),
    });
  }
  std::result::Result::Ok((line, pieces))
}

/// `text` as a count, only if it is the plain decimal spelling of a number that fits a `usize`.
fn number(text: &str) -> std::option::Option<usize> {
  crate::ascii_number::ascii_number(text)
    .filter(|parsed| parsed.to_string() == text)
    .and_then(|parsed| usize::try_from(parsed).ok())
}

/// The judge column: `runner`, or `bash:` and the 64 digits of the tree key.
fn judged(text: &str) -> std::option::Option<crate::judged_by::JudgedBy> {
  if text == crate::receipt_encode::RUNNER {
    return std::option::Option::Some(crate::judged_by::JudgedBy::Runner);
  }
  text
    .split_once(':')
    .filter(|(word, _)| *word == crate::receipt_encode::BASH)
    .and_then(|(_, tree)| crate::key::Key::parse(tree))
    .map(|tree| crate::judged_by::JudgedBy::Bash { tree })
}

/// One gate line's ten columns as a gate entry, each column in its exact form.
fn gate_entry(
  line: usize,
  pieces: &[&str],
) -> std::result::Result<crate::gate_entry::GateEntry, crate::receipt_problem::ReceiptProblem> {
  let text = |column: usize| pieces.get(column).copied().unwrap_or_default();
  let bad = |column: usize| crate::receipt_problem::ReceiptProblem::BadValue {
    line,
    field: crate::receipt_encode::COLUMNS
      .get(column)
      .copied()
      .unwrap_or_default()
      .into(),
  };
  let word = |column: usize| {
    if text(column).is_empty() {
      std::result::Result::Err(bad(column))
    } else {
      std::result::Result::Ok(text(column).to_string())
    }
  };
  let key = |column: usize| crate::key::Key::parse(text(column)).ok_or_else(|| bad(column));
  let count = |column: usize| number(text(column)).ok_or_else(|| bad(column));
  std::result::Result::Ok(crate::gate_entry::GateEntry {
    name: word(1)?,
    list: word(2)?,
    list_digest: key(3)?,
    base: key(4)?,
    rows: count(5)?,
    killed: count(6)?,
    expected: count(7)?,
    judged_by: judged(text(8)).ok_or_else(|| bad(8))?,
    row_digest: key(9)?,
  })
}

/// The gate lines (every line after `toolchain` and before `check` or the first `refusal` line): all split first,
/// then all parsed.
fn gate_lines(
  lines: &[&str],
) -> std::result::Result<
  std::vec::Vec<crate::gate_entry::GateEntry>,
  crate::receipt_problem::ReceiptProblem,
> {
  lines
    .iter()
    .enumerate()
    .skip(3)
    .take(lines.len().saturating_sub(4))
    .take_while(|(_, line)| !starts_a_refusal(line))
    .map(|(index, line)| split_columns(index + 1, line))
    .collect::<std::result::Result<std::vec::Vec<_>, _>>()?
    .into_iter()
    .map(|(line, pieces)| gate_entry(line, &pieces))
    .collect()
}

/// The receipt in `bytes`, if they are exactly a receipt whose gates are the gates of `gates` (the table).
pub fn receipt_decode(
  bytes: &[u8],
  gates: &[crate::gate::Gate],
) -> std::result::Result<crate::receipt::Receipt, crate::receipt_problem::ReceiptProblem> {
  if bytes.len() > MAX_BYTES {
    return std::result::Result::Err(crate::receipt_problem::ReceiptProblem::Oversize {
      limit: MAX_BYTES,
      found_at_least: bytes.len(),
    });
  }
  let text = std::str::from_utf8(bytes).map_err(|error| {
    crate::receipt_problem::ReceiptProblem::NotUtf8 {
      valid_up_to: error.valid_up_to(),
    }
  })?;
  if let std::option::Option::Some(offset) = text.find('\0') {
    return std::result::Result::Err(crate::receipt_problem::ReceiptProblem::Nul { offset });
  }
  let Some(rest) = text.strip_suffix('\n') else {
    return std::result::Result::Err(crate::receipt_problem::ReceiptProblem::Truncated);
  };
  let lines: std::vec::Vec<&str> = rest.split('\n').collect();
  header(&lines)?;
  let instrument = keyed(&lines, 1, crate::receipt_encode::INSTRUMENT)?;
  let toolchain = keyed(&lines, 2, crate::receipt_encode::TOOLCHAIN)?;
  let check = check_value(&lines)?;
  let receipt = crate::receipt::Receipt {
    instrument,
    toolchain,
    gates: gate_lines(&lines)?,
    refusals: refusal_lines(&lines)?,
  };
  crate::receipt_shape::receipt_shape(&receipt, gates)?;
  let body = rest
    .rfind('\n')
    .and_then(|index| text.get(..=index))
    .unwrap_or_default();
  if crate::receipt_check::receipt_check(body) != check {
    return std::result::Result::Err(crate::receipt_problem::ReceiptProblem::BadCheck);
  }
  std::result::Result::Ok(receipt)
}

/// Whether `line` starts a refusal line (`refusal` and a TAB).
fn starts_a_refusal(line: &str) -> bool {
  line
    .strip_prefix(crate::receipt_encode::REFUSAL)
    .and_then(|rest| rest.strip_prefix('\t'))
    .is_some()
}

/// One refusal line (line number `line`) as a refusal entry, each of its seven columns in its exact form.
fn refusal_entry(
  line: usize,
  text: &str,
) -> std::result::Result<crate::refusal_entry::RefusalEntry, crate::receipt_problem::ReceiptProblem>
{
  let columns = crate::receipt_encode::REFUSAL_COLUMNS;
  if !starts_a_refusal(text) {
    return std::result::Result::Err(crate::receipt_problem::ReceiptProblem::UnknownField {
      line,
      name: first_token(text),
    });
  }
  let pieces: std::vec::Vec<&str> = text.splitn(columns.len() + 1, '\t').collect();
  if pieces.len() > columns.len() {
    return std::result::Result::Err(crate::receipt_problem::ReceiptProblem::UnknownField {
      line,
      name: std::format!("column {}", columns.len() + 1),
    });
  }
  let bad = |column: usize| crate::receipt_problem::ReceiptProblem::BadValue {
    line,
    field: columns[column].into(),
  };
  if pieces.len() < columns.len() {
    return std::result::Result::Err(crate::receipt_problem::ReceiptProblem::MissingField {
      line,
      field: columns[pieces.len()].into(),
    });
  }
  let word = |column: usize| {
    std::option::Option::Some(pieces[column].to_string())
      .filter(|value| !value.is_empty())
      .ok_or_else(|| bad(column))
  };
  let key = |column: usize| crate::key::Key::parse(pieces[column]).ok_or_else(|| bad(column));
  let gate = word(1)?;
  let label = word(2)?;
  let row_key = key(3)?;
  let code_ok = crate::refusal::Refusal::parse(&std::format!("refuses {} f", pieces[4])).is_some();
  let refusal =
    crate::refusal::Refusal::parse(&std::format!("refuses {} {}", pieces[4], pieces[5]))
      .ok_or_else(|| bad(if code_ok { 5 } else { 4 }))?;
  std::result::Result::Ok(crate::refusal_entry::RefusalEntry {
    gate,
    label,
    key: row_key,
    refusal,
    evidence: key(6)?,
  })
}

/// The refusal lines: every line from the first `refusal` line to the line before `check`.
fn refusal_lines(
  lines: &[&str],
) -> std::result::Result<
  std::vec::Vec<crate::refusal_entry::RefusalEntry>,
  crate::receipt_problem::ReceiptProblem,
> {
  lines
    .iter()
    .enumerate()
    .skip(3)
    .take(lines.len().saturating_sub(4))
    .skip_while(|(_, line)| !starts_a_refusal(line))
    .map(|(index, line)| refusal_entry(index + 1, line))
    .collect()
}

#[cfg(test)]
mod tests {
  type Problem = crate::receipt_problem::ReceiptProblem;
  type Receipt = crate::receipt::Receipt;
  type Entry = crate::gate_entry::GateEntry;
  type Judged = crate::judged_by::JudgedBy;

  /// The two-gate fixture receipt as text: header, instrument, toolchain, two gate lines and the check line (744 bytes, made outside the crate).
  const GOLDEN: &str = include_str!("../tests/logs/receipt_golden.txt");

  fn key(hex: &str) -> crate::key::Key {
    crate::key::Key::parse(hex).unwrap_or_else(|| std::panic!("not a key: {hex}"))
  }

  fn gates() -> [crate::gate::Gate; 2] {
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
          judged_by: Judged::Bash {
            tree: key("8fa1c88433224a2347f9dae823781353329222aa372112b3a45f2b17b2153c17"),
          },
          row_digest: key("61ffe42afb79685ccfad7d990575985137bc278789012d82f8d031e137141e27"),
        },
      ],
      refusals: std::vec::Vec::new(),
    }
  }

  fn decode(text: &str) -> Result<Receipt, Problem> {
    super::receipt_decode(text.as_bytes(), &gates())
  }

  fn refused(text: &str) -> Problem {
    match decode(text) {
      Err(problem) => problem,
      Ok(_) => std::panic!("the decoder accepted a text it must refuse: {text:?}"),
    }
  }

  /// The golden split on line feeds: six lines (0 is the header, 3 and 4 the gates, 5 the check) and the empty
  /// piece after the last one; `edit` changes the pieces and they are joined again.
  fn edited(edit: impl FnOnce(&mut std::vec::Vec<std::string::String>)) -> std::string::String {
    let mut pieces: std::vec::Vec<std::string::String> =
      GOLDEN.split('\n').map(str::to_string).collect();
    edit(&mut pieces);
    pieces.join("\n")
  }

  /// The golden with column `column` (0 is the word `gate`) of the line at `line_index` set to `value`.
  fn column_edited(line_index: usize, column: usize, value: &str) -> std::string::String {
    edited(|pieces| {
      let replaced = pieces[line_index]
        .split('\t')
        .enumerate()
        .map(|(index, text)| if index == column { value } else { text })
        .collect::<std::vec::Vec<&str>>()
        .join("\t");
      pieces[line_index] = replaced;
    })
  }

  /// `text` is refused as a `MissingField` naming `field` on `line` (the text is in the failure message).
  fn assert_missing(text: &str, line: usize, field: &str) {
    std::assert_eq!(
      refused(text),
      Problem::MissingField {
        line,
        field: field.into()
      },
      "{text:?}"
    );
  }

  /// `text` is refused as a `BadValue` naming `field` on `line` (the text is in the failure message).
  fn assert_bad_value(text: &str, line: usize, field: &str) {
    std::assert_eq!(
      refused(text),
      Problem::BadValue {
        line,
        field: field.into()
      },
      "{text:?}"
    );
  }

  /// `text` with its last line (the `check` line) rewritten to be the right check of everything before it.
  fn rechecked(text: &str) -> std::string::String {
    let body = text.split_at(text.rfind("check ").unwrap_or(0)).0;
    std::format!(
      "{body}check {}\n",
      crate::receipt_check::receipt_check(body)
    )
  }

  #[test]
  fn the_golden_text_decodes_to_the_fixture_receipt_and_encoding_it_again_gives_the_same_bytes() {
    // Test: the 744-byte golden text decodes to the fixture receipt, and encoding the fixture gives the golden
    // bytes again.
    // Justification: the decoder accepts exactly what the encoder writes and nothing else, so each direction is
    // the other's inverse (one byte string per receipt); the golden's digests were made outside the crate.
    std::assert_eq!(decode(GOLDEN), Ok(fixture()));
    std::assert_eq!(
      crate::receipt_encode::receipt_encode(&fixture(), &gates()),
      Ok(GOLDEN.to_string())
    );
  }

  #[test]
  fn text_over_the_limit_is_oversize_and_text_of_exactly_the_limit_reaches_the_later_checks() {
    // Test: `MAX_BYTES` is 65,536; 65,537 bytes of `a` are `Oversize` carrying the limit and the length (and are
    // `Oversize` even when not UTF-8, since size is checked first); 65,536 bytes of `a` pass the size check and
    // fail later, as `Truncated` (no final line feed).
    // Justification: the limit is the receipt format's own constant and the boundary is where an off-by-one
    // hides; the literals here are independent of the constant on purpose.
    std::assert_eq!(super::MAX_BYTES, 65_536);
    let table = gates();
    let oversize = Err(Problem::Oversize {
      limit: 65_536,
      found_at_least: 65_537,
    });
    std::assert_eq!(
      super::receipt_decode(&std::vec![b'a'; 65_537], &table),
      oversize
    );
    std::assert_eq!(
      super::receipt_decode(&std::vec![0xff_u8; 65_537], &table),
      oversize
    );
    std::assert_eq!(
      super::receipt_decode(&std::vec![b'a'; 65_536], &table),
      Err(Problem::Truncated)
    );
  }

  #[test]
  fn bytes_that_are_not_utf8_are_refused_with_the_offset_of_the_first_bad_byte() {
    // Test: the golden with byte 50 set to 0xff is `NotUtf8` valid up to 50, even with a NUL earlier (UTF-8 is
    // checked first); a lone UTF-8 lead byte as the last byte is valid up to the byte before it.
    // Justification: the offset is what a person needs to find the damage, and a lossy conversion would let a
    // damaged file through with a replacement character in it.
    let mut bytes = GOLDEN.as_bytes().to_vec();
    bytes[50] = 0xff;
    std::assert_eq!(
      super::receipt_decode(&bytes, &gates()),
      Err(Problem::NotUtf8 { valid_up_to: 50 })
    );
    bytes[5] = 0;
    std::assert_eq!(
      super::receipt_decode(&bytes, &gates()),
      Err(Problem::NotUtf8 { valid_up_to: 50 })
    );
    let mut cut = GOLDEN.as_bytes().to_vec();
    let last = cut.len() - 1;
    cut[last] = 0xc3;
    std::assert_eq!(
      super::receipt_decode(&cut, &gates()),
      Err(Problem::NotUtf8 { valid_up_to: last })
    );
  }

  #[test]
  fn a_nul_byte_is_refused_with_its_offset_even_though_it_is_valid_utf8() {
    // Test: the golden with byte 80 set to NUL is `Nul` at offset 80, and with byte 0 set to NUL, at offset 0.
    // Justification: NUL is valid UTF-8 and is not a character any field may hold; it is refused outright, with
    // its position.
    let mut bytes = GOLDEN.as_bytes().to_vec();
    bytes[80] = 0;
    std::assert_eq!(
      super::receipt_decode(&bytes, &gates()),
      Err(Problem::Nul { offset: 80 })
    );
    let mut first = GOLDEN.as_bytes().to_vec();
    first[0] = 0;
    std::assert_eq!(
      super::receipt_decode(&first, &gates()),
      Err(Problem::Nul { offset: 0 })
    );
  }

  #[test]
  fn text_with_no_final_line_feed_and_the_empty_file_are_truncated() {
    // Test: the golden without its last byte (the line feed) and the empty text are both `Truncated`.
    // Justification: every line, including the last, ends in a line feed; a file cut short must say so rather
    // than be taken for a shorter receipt.
    std::assert_eq!(
      refused(GOLDEN.strip_suffix('\n').unwrap_or(GOLDEN)),
      Problem::Truncated
    );
    std::assert_eq!(refused(""), Problem::Truncated);
  }

  #[test]
  fn a_wrong_first_line_is_a_bad_header_and_another_version_is_an_unknown_version() {
    // Test: `v3`, `v02` and a 20-digit version are `UnknownVersion` carrying the digits; a 21-digit version, no
    // digits, `v1 `, `v1x`, a different case, a byte order mark and a JSON line are `BadHeader`.
    // Justification: a newer format must say it is newer (update the tool) and not be mistaken for damage; `v02`
    // is not `v2`, so the one spelling holds.
    let with_header = |header: &str| edited(|pieces| pieces[0] = header.to_string());
    let version = |digits: &str| with_header(&std::format!("typewright-mutate receipt v{digits}"));
    std::assert_eq!(
      refused(&version("3")),
      Problem::UnknownVersion { found: "3".into() }
    );
    std::assert_eq!(
      refused(&version("02")),
      Problem::UnknownVersion { found: "02".into() }
    );
    std::assert_eq!(
      refused(&version(&"9".repeat(20))),
      Problem::UnknownVersion {
        found: "9".repeat(20)
      }
    );
    for bad in [
      version(&"9".repeat(21)),
      version(""),
      version("1 "),
      version("1x"),
      with_header("Typewright-mutate receipt v1"),
      with_header("\u{feff}typewright-mutate receipt v1"),
      with_header("{\"version\":1}"),
    ] {
      std::assert_eq!(refused(&bad), Problem::BadHeader, "{bad:?}");
    }
  }

  #[test]
  fn the_instrument_and_toolchain_lines_must_be_where_the_format_puts_them_with_exact_prefixes_and_keys()
   {
    // Test: with the instrument line removed line 2 is a missing `instrument`; with the toolchain line removed
    // line 3 is a missing `toolchain`; a wrong prefix (`Instrument `) is missing too; an upper-case key, a key
    // one digit short, an empty value and a doubled space are `BadValue` for that field and line.
    // Justification: a line in the wrong place is a different file, while a line in the right place with a value
    // that is not exactly a key is a damaged one; the two are told apart by field name and line.
    assert_missing(
      &edited(|pieces| {
        let _ = pieces.remove(1);
      }),
      2,
      "instrument",
    );
    assert_missing(
      &edited(|pieces| {
        let _ = pieces.remove(2);
      }),
      3,
      "toolchain",
    );
    assert_missing(
      &GOLDEN.replacen("instrument ", "Instrument ", 1),
      2,
      "instrument",
    );
    assert_missing(
      &GOLDEN.replacen("toolchain ", "toolchain:", 1),
      3,
      "toolchain",
    );
    for text in [
      GOLDEN.replacen("instrument 7d2f3bcf", "instrument 7D2F3BCF", 1),
      GOLDEN.replacen("421370\n", "42137\n", 1),
      GOLDEN.replacen("instrument ", "instrument  ", 1),
      edited(|pieces| pieces[1] = "instrument ".to_string()),
    ] {
      assert_bad_value(&text, 2, "instrument");
    }
    for text in [
      GOLDEN.replacen("toolchain 7fad", "toolchain 7FAD", 1),
      GOLDEN.replacen("2a827e\n", "2a827\n", 1),
    ] {
      assert_bad_value(&text, 3, "toolchain");
    }
  }

  #[test]
  fn the_last_line_must_be_a_check_line_of_sixteen_lowercase_hex_digits() {
    // Test: the golden without its check line, with a line after the check line, and with `check` spelled
    // another way are a missing `check` naming the LAST line; a check of 15 or 17 digits, upper-case, non-hex or
    // empty is a bad `check` value on line 6.
    // Justification: the check is the last line and the only one of its kind; junk after it must not be
    // ignored, and its value is exactly 16 lowercase hex digits (the ledger-record idiom).
    assert_missing(
      &edited(|pieces| {
        let _ = pieces.remove(5);
      }),
      5,
      "check",
    );
    assert_missing(&std::format!("{GOLDEN}junk\n"), 7, "check");
    for text in [
      GOLDEN.replacen("check f9f4", "checkf9f4", 1),
      GOLDEN.replacen("check f9f4", "Check f9f4", 1),
    ] {
      assert_missing(&text, 6, "check");
    }
    for value in [
      "f9f4744acebb187",
      "f9f4744acebb187d0",
      "F9F4744ACEBB187D",
      "f9f4744acebb187g",
      "",
    ] {
      let text = GOLDEN.replacen("check f9f4744acebb187d", &std::format!("check {value}"), 1);
      assert_bad_value(&text, 6, "check");
    }
  }

  #[test]
  fn a_middle_line_that_is_not_a_gate_line_is_an_unknown_field_naming_its_line() {
    // Test: in the gate position, `gatex` and a copy of the `check` line and a blank line are each an unknown
    // field naming line 4 and the first word of the line.
    // Justification: a decoder that skipped what it did not understand would let a second, unchecked meaning
    // ride along in a file whose check it passed; every line is a field of the format or an error.
    std::assert_eq!(
      refused(&edited(
        |pieces| pieces[3] = pieces[3].replacen("gate", "gatex", 1)
      )),
      Problem::UnknownField {
        line: 4,
        name: "gatex".into()
      }
    );
    std::assert_eq!(
      refused(&edited(
        |pieces| pieces.insert(3, "check f9f4744acebb187d".to_string())
      )),
      Problem::UnknownField {
        line: 4,
        name: "check".into()
      }
    );
    std::assert_eq!(
      refused(&edited(
        |pieces| pieces.insert(3, std::string::String::new())
      )),
      Problem::UnknownField {
        line: 4,
        name: "".into()
      }
    );
  }

  #[test]
  fn a_gate_line_with_eleven_columns_is_unknown_and_one_with_nine_names_the_missing_column() {
    // Test: a gate line with an eleventh (and a twelfth) column is an unknown `column 11`; with the last column
    // gone (nine) it is a missing `row_digest`; with only `gate` and a name it is a missing `list`.
    // Justification: the format is closed, so an extra column is refused rather than ignored, and a short line
    // names the first column it lacks (the tenth column name is the ninth index of the columns).
    std::assert_eq!(
      refused(&edited(|pieces| pieces[3].push_str("\tx"))),
      Problem::UnknownField {
        line: 4,
        name: "column 11".into()
      }
    );
    std::assert_eq!(
      refused(&edited(|pieces| pieces[3].push_str("\tx\ty"))),
      Problem::UnknownField {
        line: 4,
        name: "column 11".into()
      }
    );
    std::assert_eq!(
      refused(&edited(|pieces| {
        let shorter = pieces[3]
          .rsplit_once('\t')
          .map(|(head, _)| head.to_string());
        pieces[3] = shorter.unwrap_or_default();
      })),
      Problem::MissingField {
        line: 4,
        field: "row_digest".into()
      }
    );
    std::assert_eq!(
      refused(&edited(|pieces| pieces[3] = "gate\tdigest".to_string())),
      Problem::MissingField {
        line: 4,
        field: "list".into()
      }
    );
  }

  /// The 32 nearly-right gate-line columns: (column, value, the field the error must name).
  fn nearly_right_columns<'a>(
    short: &'a str,
    over: &'a str,
    upper: &'a str,
    non_hex: &'a str,
    bash_short: &'a str,
    capital_bash: &'a str,
    runner_tree: &'a str,
  ) -> [(usize, &'a str, &'static str); 32] {
    [
      (1, "", "name"),
      (2, "", "list"),
      (3, short, "list_digest"),
      (3, over, "list_digest"),
      (3, upper, "list_digest"),
      (4, short, "base"),
      (4, non_hex, "base"),
      (4, upper, "base"),
      (5, "007", "rows"),
      (5, "+2", "rows"),
      (5, " 2", "rows"),
      (5, "2 ", "rows"),
      (5, "", "rows"),
      (6, "01", "killed"),
      (6, "-1", "killed"),
      (6, "", "killed"),
      (7, "+1", "expected"),
      (7, "0x1", "expected"),
      (7, "", "expected"),
      (8, "bash", "judged_by"),
      (8, "bash:", "judged_by"),
      (8, bash_short, "judged_by"),
      (8, "Runner", "judged_by"),
      (8, "runner:", "judged_by"),
      (8, capital_bash, "judged_by"),
      (8, runner_tree, "judged_by"),
      (8, "", "judged_by"),
      (9, short, "row_digest"),
      (9, upper, "row_digest"),
      (9, over, "row_digest"),
      (9, non_hex, "row_digest"),
      (9, "", "row_digest"),
    ]
  }

  #[test]
  fn every_gate_column_must_be_in_its_exact_form_and_the_error_names_that_column() {
    // Test: on the `digest` gate line (line 4), for each column in turn, a value that is nearly right is a
    // `BadValue` naming exactly that column: an empty name or list; a key one digit short, one over, upper-case
    // or non-hex; `007`, `+5`, ` 5`, `5 `, `-1`, an empty number; the judge words `bash`, `bash:`, `bash:` and a
    // short key, `Runner`, `runner:`, and `Bash:` and `runner:` each followed by a VALID 64-digit key (a wrong
    // word is refused even when what follows it is a good tree).
    // Justification: one spelling per value is what makes equal bytes mean equal receipts; the field name is
    // what lets a person find the column, so the right `COLUMNS` entry must be the one named.
    let short = "a".repeat(63);
    let over = "a".repeat(65);
    let upper = "A".repeat(64);
    let non_hex = "g".repeat(64);
    let bash_short = std::format!("bash:{short}");
    let valid = "a".repeat(64);
    let capital_bash = std::format!("Bash:{valid}");
    let runner_tree = std::format!("runner:{valid}");
    let cases = nearly_right_columns(
      &short,
      &over,
      &upper,
      &non_hex,
      &bash_short,
      &capital_bash,
      &runner_tree,
    );
    for (column, value, field) in cases {
      std::assert_eq!(
        refused(&column_edited(3, column, value)),
        Problem::BadValue {
          line: 4,
          field: field.into()
        },
        "column {column} value {value:?}"
      );
    }
  }

  #[test]
  fn a_number_too_large_for_usize_is_a_bad_value_not_a_panic() {
    // Test: `rows` of 18446744073709551616 (one past u64::MAX) and of twenty nines are `BadValue` for `rows`;
    // `usize::MAX` itself is a number and fails later, as a gate whose counts do not add up.
    // Justification: the numbers come from a file; one that does not fit must be a refusal naming its column,
    // never a wrap, a truncation or a panic.
    for text in ["18446744073709551616", "99999999999999999999"] {
      std::assert_eq!(
        refused(&column_edited(3, 5, text)),
        Problem::BadValue {
          line: 4,
          field: "rows".into()
        }
      );
    }
    std::assert_eq!(
      refused(&column_edited(3, 5, &usize::MAX.to_string())),
      Problem::NotAllKilled {
        gate: "digest".into(),
        rows: usize::MAX,
        killed: 1,
        expected: 1
      }
    );
  }

  #[test]
  fn value_errors_outrank_shape_errors_and_shape_errors_outrank_a_stale_check() {
    // Test: a bad base on line 4 beats a duplicate gate on line 5 (a value error is found first); a duplicate
    // gate is `DuplicateGate` whether the check is stale or fresh; swapped gates are `WrongOrder` with the stale
    // check.
    // Justification: the order of the checks is the order of the documented algorithm; a stale check is the last
    // thing looked at, so a hand edit that breaks the shape is told as that and not as a bad check.
    let both = edited(|pieces| {
      pieces[4] = pieces[3].clone();
      pieces[3] = pieces[3].replacen("e19c44af", "E19C44AF", 1);
    });
    std::assert_eq!(
      refused(&both),
      Problem::BadValue {
        line: 4,
        field: "base".into()
      }
    );
    let duplicate = edited(|pieces| pieces[4] = pieces[3].clone());
    let duplicated = Problem::DuplicateGate {
      name: "digest".into(),
    };
    std::assert_eq!(refused(&duplicate), duplicated);
    std::assert_eq!(refused(&rechecked(&duplicate)), duplicated);
    std::assert_eq!(
      refused(&edited(|pieces| pieces.swap(3, 4))),
      Problem::WrongOrder {
        position: 1,
        found: "mutate".into(),
        expected: "digest".into()
      }
    );
  }

  #[test]
  fn a_valid_looking_edit_to_any_key_is_a_bad_check() {
    // Test: one hex digit changed in the instrument, the toolchain, either gate's list digest, base or row
    // digest, the bash tree, or in the check itself gives exactly `BadCheck`.
    // Justification: each edit leaves a text that is well formed and has the table's shape; only the check can
    // tell it from the real file, so it must cover every byte.
    for (from, to) in [
      ("instrument 7d2f", "instrument 8d2f"),
      ("toolchain 7fad", "toolchain 8fad"),
      ("\te227c797", "\tf227c797"),
      ("\te19c44af", "\tf19c44af"),
      ("\t2763319f", "\t3763319f"),
      ("\ta343c81f", "\tb343c81f"),
      ("\t3b5a07da", "\t4b5a07da"),
      ("bash:8fa1c884", "bash:9fa1c884"),
      ("\t61ffe42a", "\t71ffe42a"),
      ("check f9f4", "check 48fe"),
    ] {
      let text = GOLDEN.replacen(from, to, 1);
      std::assert_ne!(text, GOLDEN, "the edit {from:?} did not apply");
      std::assert_eq!(refused(&text), Problem::BadCheck, "{from:?}");
    }
  }

  #[test]
  fn flipping_any_single_byte_of_the_golden_text_to_any_of_three_other_bytes_never_decodes() {
    // Test: for every byte position of the golden text and three replacement bytes that differ from the original
    // (drawn from `0`, `x`, TAB and 0xff), the damaged bytes are refused.
    // Justification: this is the strictness property in one sweep: no single-byte damage may produce a receipt,
    // whichever step of the decoder is the one to notice it.
    let original = GOLDEN.as_bytes();
    for (index, original_byte) in original.iter().enumerate() {
      for replacement in [b'0', b'x', b'\t', 0xff_u8]
        .into_iter()
        .filter(|byte| byte != original_byte)
        .take(3)
      {
        let mut damaged = original.to_vec();
        damaged[index] = replacement;
        std::assert!(
          super::receipt_decode(&damaged, &gates()).is_err(),
          "byte {index} changed to {replacement:#x} still decodes"
        );
      }
    }
  }

  #[test]
  fn a_carriage_return_a_blank_line_a_comment_line_or_a_leading_bom_is_refused() {
    // Test: CRLF line endings, a lone CR ending a gate line, a CR ending the check line, a blank line at the
    // start and at the end, a comment line after the header and among the gates, and a leading byte order mark
    // are each refused, with the problem the algorithm gives.
    // Justification: the canonical form has no CR, no blank line and no comment; an editor or a pipeline that adds
    // one has changed the file and the check must not be the only thing that notices.
    std::assert_eq!(refused(&GOLDEN.replace('\n', "\r\n")), Problem::BadHeader);
    std::assert_eq!(
      refused(&edited(|pieces| pieces[3].push('\r'))),
      Problem::BadValue {
        line: 4,
        field: "row_digest".into()
      }
    );
    std::assert_eq!(
      refused(&edited(|pieces| pieces[5].push('\r'))),
      Problem::BadValue {
        line: 6,
        field: "check".into()
      }
    );
    std::assert_eq!(refused(&std::format!("\n{GOLDEN}")), Problem::BadHeader);
    std::assert_eq!(
      refused(&std::format!("{GOLDEN}\n")),
      Problem::MissingField {
        line: 7,
        field: "check".into()
      }
    );
    std::assert_eq!(
      refused(&edited(|pieces| pieces.insert(1, "# comment".to_string()))),
      Problem::MissingField {
        line: 2,
        field: "instrument".into()
      }
    );
    std::assert_eq!(
      refused(&edited(|pieces| pieces.insert(3, "# note".to_string()))),
      Problem::UnknownField {
        line: 4,
        name: "#".into()
      }
    );
    std::assert_eq!(
      refused(&std::format!("\u{feff}{GOLDEN}")),
      Problem::BadHeader
    );
  }

  #[test]
  fn a_hostile_name_in_an_error_is_cut_at_forty_eight_characters_and_printed_escaped() {
    // Test: an unknown first word of 100 characters that starts with an escape character is cut to 48
    // characters in `UnknownField`, and a gate name of the same kind is cut to 48 in `ExtraGate`; neither
    // message holds a raw escape character.
    // Justification: these names come from a file anyone may have written and reach a terminal; the cut bounds
    // the message and the escaping stops a control sequence from being played back at the person reading it.
    let hostile = std::format!("\u{1b}[31m{}", "x".repeat(100));
    let cut: std::string::String = hostile.chars().take(48).collect();
    let unknown = refused(&edited(|pieces| {
      pieces[3] = std::format!("{hostile}\tdigest")
    }));
    std::assert_eq!(
      unknown,
      Problem::UnknownField {
        line: 4,
        name: cut.clone()
      }
    );
    std::assert!(!unknown.to_string().contains('\u{1b}'));
    let extra = refused(&column_edited(3, 1, &hostile));
    std::assert_eq!(extra, Problem::ExtraGate { name: cut });
    std::assert!(!extra.to_string().contains('\u{1b}'));
  }

  #[test]
  fn the_gate_table_is_a_parameter_so_a_one_gate_table_refuses_the_two_gate_golden_and_accepts_a_one_gate_receipt()
   {
    // Test: against the one-gate table `[digest]` the two-gate golden is `ExtraGate` naming `mutate`; a one-gate
    // receipt made from the golden (the `mutate` line removed, the check redone) decodes against that table and
    // is a missing `mutate` against the two-gate table.
    // Justification: the table is not read from a global, so the decoder is tested with small tables and the same
    // text means different things under different tables (the caller passes `GATES`).
    let one = [crate::gates::GATES[0]];
    std::assert_eq!(
      super::receipt_decode(GOLDEN.as_bytes(), &one),
      Err(Problem::ExtraGate {
        name: "mutate".into()
      })
    );
    let one_gate_text = rechecked(&edited(|pieces| {
      let _ = pieces.remove(4);
    }));
    let receipt = super::receipt_decode(one_gate_text.as_bytes(), &one)
      .unwrap_or_else(|problem| std::panic!("the one-gate receipt was refused: {problem}"));
    std::assert_eq!(receipt.gates.len(), 1);
    std::assert_eq!(receipt.gates[0].name, "digest");
    std::assert_eq!(
      refused(&one_gate_text),
      Problem::MissingGate {
        name: "mutate".into()
      }
    );
  }
  /// The fixture receipt with one refusal line, for the `digest` gate's row `D01`.
  fn with_a_refusal() -> Receipt {
    let mut receipt = fixture();
    receipt.refusals.push(crate::refusal_entry::RefusalEntry {
      gate: "digest".to_string(),
      label: "D01".to_string(),
      key: crate::key::Key::of(b"row"),
      refusal: crate::refusal::Refusal {
        code: "E0599".to_string(),
        file: "src/a.rs".to_string(),
      },
      evidence: crate::key::Key::of(b"pair"),
    });
    receipt
  }

  #[test]
  fn refusal_lines_follow_the_gate_lines_round_trip_and_each_column_must_be_in_its_exact_form() {
    // Test: a receipt with a refusal encodes it as the line after the gate lines, `refusal`,
    // gate, label, key, code, file and evidence TAB-separated, and decodes back to itself. On line 6 of that text: a
    // gate line moved after it is an unknown field `gate`; a bad code, a file with a space, a short key, an empty
    // label are bad values naming their column; six columns name the missing `evidence`; eight are unknown.
    // Justification: the refusal line is where the receipt names a refusal's evidence; it must have one spelling, and
    // a receipt with none keeps the version 1 bytes (the golden test), so old receipts still read.
    let receipt = with_a_refusal();
    let text = match crate::receipt_encode::receipt_encode(&receipt, &gates()) {
      Ok(text) => text,
      Err(problem) => std::panic!("{problem}"),
    };
    let line = std::format!(
      "refusal\tdigest\tD01\t{}\tE0599\tsrc/a.rs\t{}",
      crate::key::Key::of(b"row").as_str(),
      crate::key::Key::of(b"pair").as_str()
    );
    std::assert_eq!(text.split('\n').nth(5), Some(line.as_str()));
    std::assert!(text.starts_with("typewright-mutate receipt v2\n"));
    std::assert_eq!(decode(&text), Ok(receipt));
    let with_line = |edit: &dyn Fn(&str) -> std::string::String| {
      let mut pieces: std::vec::Vec<std::string::String> =
        text.split('\n').map(str::to_string).collect();
      pieces[5] = edit(&pieces[5]);
      rechecked(&pieces.join("\n"))
    };
    let mut swapped: std::vec::Vec<&str> = text.split('\n').collect();
    swapped.swap(4, 5);
    std::assert_eq!(
      refused(&rechecked(&swapped.join("\n"))),
      Problem::UnknownField {
        line: 6,
        name: "gate".to_string()
      }
    );
    assert_bad_value(
      &with_line(&|line| line.replace("\tE0599\t", "\tE599\t")),
      6,
      "code",
    );
    assert_bad_value(
      &with_line(&|line| line.replace("\tsrc/a.rs\t", "\tsrc/a b.rs\t")),
      6,
      "file",
    );
    assert_bad_value(
      &with_line(&|line| line.replacen(crate::key::Key::of(b"row").as_str(), "abc", 1)),
      6,
      "key",
    );
    assert_bad_value(
      &with_line(&|line| line.replace("\tD01\t", "\t\t")),
      6,
      "label",
    );
    assert_missing(
      &with_line(&|line| {
        line
          .rsplit_once('\t')
          .map(|(head, _)| head.to_string())
          .unwrap_or_default()
      }),
      6,
      "evidence",
    );
    std::assert_eq!(
      refused(&with_line(&|line| std::format!("{line}\tmore"))),
      Problem::UnknownField {
        line: 6,
        name: "column 8".to_string()
      }
    );
  }
}
