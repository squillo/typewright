//! `record_decode`: the text of a record file back into a record, or why it is not one.
//!
//! STRICT, because the text came from a disk that anything may have written: the exact header, every line in
//! its place with its exact prefix, keys that are really keys (`Key::parse`), numbers that are only digits, a
//! test count that matches the lines that follow, a `check` that matches the s before it, and NOTHING after
//! it. Anything else is an error. The caller treats an error as a miss and counts it, so a damaged record costs a
//! re-run and is never believed (the design book ch15 §78: "I could not measure" is not a pass).
//!
//! Revision History
//! - 2026-10-28T00:15:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-10-28T09:30:00Z @AI(typewright-v1 P14 phase 4): the private `digits` is now `ascii_number`, shared with the argument parser (one definition of what a number is). Behaviour unchanged.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The record in `text`.
pub fn record_decode(
  text: &str,
) -> std::result::Result<crate::ledger_record::LedgerRecord, std::string::String> {
  let fail = |reason: &str| std::result::Result::Err(std::string::String::from(reason));
  let Some(whole) = text.strip_suffix('\n') else {
    return fail("the record does not end with a line break");
  };
  let lines: std::vec::Vec<&str> = whole.split('\n').collect();
  if lines.first() != std::option::Option::Some(&crate::record_encode::HEADER) {
    return fail("the header line is not this record format");
  }
  let field =
    |index: usize, prefix: &str| lines.get(index).and_then(|line| line.strip_prefix(prefix));
  let Some(key) = field(1, "key ").and_then(crate::key::Key::parse) else {
    return fail("the key line is missing or not a key");
  };
  let Some(base) = field(2, "base ").and_then(crate::key::Key::parse) else {
    return fail("the base line is missing or not a key");
  };
  let Some(label) = field(3, "label ").filter(|label| !label.is_empty()) else {
    return fail("the label line is missing or empty");
  };
  let Some(unix_seconds) = field(4, "unix ").and_then(crate::ascii_number::ascii_number) else {
    return fail("the unix line is missing or not a number");
  };
  let Some(count) = field(5, "tests ")
    .and_then(crate::ascii_number::ascii_number)
    .and_then(|count| usize::try_from(count).ok())
    .filter(|count| *count >= 1)
  else {
    return fail("the tests line is missing, not a number, or zero");
  };
  let Some(check_index) = count.checked_add(6) else {
    return fail("the tests count is out of range");
  };
  if lines.len() != check_index + 1 {
    return fail("the number of lines does not match the tests count");
  }
  let tests: std::vec::Vec<std::string::String> = lines[6..check_index]
    .iter()
    .map(|name| name.to_string())
    .collect();
  if tests.iter().any(|name| name.is_empty()) {
    return fail("a test name is empty");
  }
  let Some(check) = lines[check_index].strip_prefix("check ") else {
    return fail("the check line is missing");
  };
  let body_length = text.len() - lines[check_index].len() - 1;
  let expected = crate::digest::sha256_hex(&text.as_bytes()[..body_length]);
  if check != &expected[..16] {
    return fail("the check does not match the record");
  }
  std::result::Result::Ok(crate::ledger_record::LedgerRecord {
    key,
    base,
    label: label.to_string(),
    tests,
    unix_seconds,
  })
}

#[cfg(test)]
mod tests {
  fn record() -> crate::ledger_record::LedgerRecord {
    crate::ledger_record::LedgerRecord {
      key: crate::key::Key::of(b"k"),
      base: crate::key::Key::of(b"b"),
      label: "X01 one".to_string(),
      tests: std::vec!["a::t".to_string(), "doc test (line 3)".to_string()],
      unix_seconds: 1_700_000_000,
    }
  }

  fn good() -> std::string::String {
    crate::record_encode::record_encode(&record()).unwrap_or_default()
  }

  /// The record text with one line replaced and the check made correct again, so only the replaced line is wrong.
  fn rechecked(text: &str, line: usize, with: &str) -> std::string::String {
    let mut lines: std::vec::Vec<std::string::String> =
      text.lines().map(|l| l.to_string()).collect();
    lines[line] = with.to_string();
    lines.pop();
    let body: std::string::String = lines.iter().map(|l| std::format!("{l}\n")).collect();
    let check = crate::digest::sha256_hex(body.as_bytes());
    std::format!("{body}check {}\n", &check[..16])
  }

  #[test]
  fn what_record_encode_wrote_reads_back_as_the_same_record() {
    // Test: the encoded record decodes to an equal record (spaces and brackets in a name, a space in the label,
    // and a one-test record included).
    // Justification: the round trip is the property the format exists for.
    std::assert_eq!(
      super::record_decode(&good()),
      std::result::Result::Ok(record())
    );
    let mut one = record();
    one.tests = std::vec!["only".to_string()];
    let text = crate::record_encode::record_encode(&one).unwrap_or_default();
    std::assert_eq!(super::record_decode(&text), std::result::Result::Ok(one));
  }

  /// The reason `record_decode` gives for `text`, or a panic if it was accepted.
  fn why(name: &str, text: &str) -> std::string::String {
    match super::record_decode(text) {
      std::result::Result::Err(reason) => reason,
      std::result::Result::Ok(record) => std::panic!("{name} was accepted as {record:?}"),
    }
  }

  #[test]
  fn damage_of_every_kind_is_refused_for_its_own_reason_and_never_read_as_a_different_record() {
    // Test: empty text and text with no final line break are refused as such; a wrong header (with a correct
    // check) is refused as a header; a changed label and a changed check are refused as a check mismatch; an extra
    // line after the check, a missing check line and a stray blank line are refused as a wrong number of lines; a
    // cut-off file is refused.
    // Justification: a damaged record must cost a re-run and never be believed. The REASON is asserted because
    // several of these are also caught by the checksum, so "is an error" alone could not tell the individual
    // checks apart: a deleted header check would go unnoticed (the checksum still fails) and the report would
    // name the wrong cause.
    let text = good();
    let cut = &text[..text.len() / 2];
    let changed_label = text.replacen("X01 one", "X01 ONE", 1);
    let mut changed_check = text.clone();
    // Change the last digit of the check to a different one (whatever it is).
    let last = text.len() - 2;
    let flipped = if text.as_bytes()[last] == b'0' {
      "1"
    } else {
      "0"
    };
    changed_check.replace_range(last..last + 1, flipped);
    let without_check = text[..text.rfind("check ").unwrap_or(0)].to_string();
    for (name, broken, reason) in [
      ("empty", std::string::String::new(), "line break"),
      (
        "no final line break",
        text.trim_end().to_string(),
        "line break",
      ),
      (
        "wrong header",
        rechecked(&text, 0, "typewright-mutate ledger record v2"),
        "header",
      ),
      ("changed label", changed_label, "check does not match"),
      ("changed check", changed_check, "check does not match"),
      (
        "trailing line",
        std::format!("{text}extra\n"),
        "number of lines",
      ),
      ("no check", without_check, "number of lines"),
      (
        "blank line",
        text.replacen("tests 2\n", "tests 2\n\n", 1),
        "number of lines",
      ),
    ] {
      let given = why(name, &broken);
      std::assert!(given.contains(reason), "{name}: refused for `{given}`");
    }
    std::assert!(super::record_decode(cut).is_err());
  }

  #[test]
  fn each_line_must_have_its_exact_prefix_and_a_valid_value_even_with_a_correct_check() {
    // Test: with the check recomputed so that ONLY the one line is wrong, a key that is not 64 lowercase hex, an
    // upper-case key, a missing key line, a base that is not a key, an empty label, a unix number with a sign or
    // a space, a tests count of zero, of `+2`, and of text, an empty test name and a count that disagrees with
    // the lines are each refused, for the reason that names that line.
    // Justification: the check only proves the text is as written; the values still have to be valid, because
    // `ledger_get` trusts a decoded key to name a path.
    let text = good();
    let key = crate::key::Key::of(b"k");
    for (name, line, with, reason) in [
      ("short key", 1, "key abc".to_string(), "key line"),
      (
        "upper-case key",
        1,
        std::format!("key {}", key.as_str().to_uppercase()),
        "key line",
      ),
      (
        "no key prefix",
        1,
        std::format!("kex {}", key.as_str()),
        "key line",
      ),
      ("bad base", 2, "base zz".to_string(), "base line"),
      ("empty label", 3, "label ".to_string(), "label line"),
      ("signed unix", 4, "unix +5".to_string(), "unix line"),
      ("spaced unix", 4, "unix 5 ".to_string(), "unix line"),
      ("zero tests", 5, "tests 0".to_string(), "tests line"),
      ("signed tests", 5, "tests +2".to_string(), "tests line"),
      ("text tests", 5, "tests two".to_string(), "tests line"),
      (
        "more tests than lines",
        5,
        "tests 3".to_string(),
        "number of lines",
      ),
      (
        "fewer tests than lines",
        5,
        "tests 1".to_string(),
        "number of lines",
      ),
      ("empty test name", 6, std::string::String::new(), "empty"),
    ] {
      let given = why(name, &rechecked(&text, line, &with));
      std::assert!(given.contains(reason), "{name}: refused for `{given}`");
    }
  }

  #[test]
  fn a_record_with_no_tests_is_refused_even_when_it_is_well_formed_and_checksummed() {
    // Test: a record whose `tests` line says 0, with no names and a correct check, is refused as "zero".
    // Justification: a kill that names no test must never be served (plan §4, rule 1); every other line of this
    // text is valid, so nothing else can be the reason it is refused.
    let body = std::format!(
      "{}\nkey {}\nbase {}\nlabel x\nunix 1\ntests 0\n",
      crate::record_encode::HEADER,
      crate::key::Key::of(b"k").as_str(),
      crate::key::Key::of(b"b").as_str()
    );
    let check = crate::digest::sha256_hex(body.as_bytes());
    let zero = std::format!("{body}check {}\n", &check[..16]);
    std::assert!(why("zero tests, well formed", &zero).contains("zero"));
  }

  #[test]
  fn a_huge_tests_count_is_an_error_not_an_allocation() {
    // Test: `tests 18446744073709551615` is refused without trying to read that many lines.
    // Justification: the count comes from a file anything may have written.
    let broken = rechecked(&good(), 5, "tests 18446744073709551615");
    std::assert!(super::record_decode(&broken).is_err());
  }
}
