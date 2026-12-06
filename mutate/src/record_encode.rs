//! `record_encode`: a record as the text of its file.
//!
//! One record per file, so the format is plain lines a person can read:
//!
//! ```text
//! typewright-mutate ledger record v1
//! key <64 hex>
//! base <64 hex>
//! label <text>
//! unix <digits>
//! tests <count>
//! <one test name per line, count of them>
//! check <16 hex>
//! ```
//!
//! `check` is the first 16 hex digits of the SHA-256 of every byte before the `check` line, so a file that was cut
//! short, edited by hand, or damaged reads back as an error and not as a different record. It is not a defence
//! against someone who can write the ledger (they can write a correct check too): the ledger is a claim, and
//! phase 5's receipt is what a push re-derives.
//!
//! It REFUSES what it could not read back: an empty label, no tests, an empty test name, or a line break in the
//! label or a name (the format is line-based). A refused record is simply not cached.
//!
//! Revision History
//! - 2026-10-28T00:15:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The first line of every record; the version is part of it.
pub const HEADER: &str = "typewright-mutate ledger record v1";

/// The text of `record`, or why it cannot be one.
pub fn record_encode(
  record: &crate::ledger_record::LedgerRecord,
) -> std::result::Result<std::string::String, std::string::String> {
  let broken = |text: &str| text.contains('\n') || text.contains('\r');
  if record.label.is_empty() || broken(&record.label) {
    return std::result::Result::Err(std::string::String::from(
      "the label is empty or has a line break",
    ));
  }
  if record.tests.is_empty() {
    return std::result::Result::Err(std::string::String::from(
      "a kill must name at least one test",
    ));
  }
  if record
    .tests
    .iter()
    .any(|name| name.is_empty() || broken(name))
  {
    return std::result::Result::Err(std::string::String::from(
      "a test name is empty or has a line break",
    ));
  }
  let body = std::format!(
    "{HEADER}\nkey {}\nbase {}\nlabel {}\nunix {}\ntests {}\n{}",
    record.key.as_str(),
    record.base.as_str(),
    record.label,
    record.unix_seconds,
    record.tests.len(),
    record
      .tests
      .iter()
      .map(|name| std::format!("{name}\n"))
      .collect::<std::string::String>()
  );
  let check = crate::digest::sha256_hex(body.as_bytes());
  std::result::Result::Ok(std::format!("{body}check {}\n", &check[..16]))
}

#[cfg(test)]
mod tests {
  fn record() -> crate::ledger_record::LedgerRecord {
    crate::ledger_record::LedgerRecord {
      key: crate::key::Key::of(b"k"),
      base: crate::key::Key::of(b"b"),
      label: "X01-one".to_string(),
      tests: std::vec!["a::t".to_string(), "doc test (line 3)".to_string()],
      unix_seconds: 1_700_000_000,
    }
  }

  #[test]
  fn the_text_is_the_documented_lines_ending_in_a_checksum_of_everything_before_it() {
    // Test: the record encodes to the header, key, base, label, unix, count, the two names (one with spaces and a
    // bracket, as a doc-test is named) and a `check` line whose 16 digits are the SHA-256 prefix of the text
    // above it (the prefix is asserted by hashing the expected body independently here).
    // Justification: the layout is what a decoder, a person and a prune all read.
    let body = std::format!(
      "typewright-mutate ledger record v1\nkey {}\nbase {}\nlabel X01-one\nunix 1700000000\ntests 2\na::t\ndoc test (line 3)\n",
      crate::key::Key::of(b"k").as_str(),
      crate::key::Key::of(b"b").as_str()
    );
    let check = crate::digest::sha256_hex(body.as_bytes());
    std::assert_eq!(
      super::record_encode(&record()),
      std::result::Result::Ok(std::format!("{body}check {}\n", &check[..16]))
    );
  }

  #[test]
  fn a_record_it_could_not_read_back_is_refused() {
    // Test: an empty label, a label with `\n`, a label with `\r`, no tests, an empty test name, and a test name
    // with `\n` and with `\r` are each an error.
    // Justification: the format is line-based; a name with a line break would be read back as two lines and a
    // different record. A refused record is just not cached, which is the safe direction.
    let with = |edit: &dyn Fn(&mut crate::ledger_record::LedgerRecord)| {
      let mut r = record();
      edit(&mut r);
      super::record_encode(&r)
    };
    std::assert!(with(&|r| r.label = std::string::String::new()).is_err());
    std::assert!(with(&|r| r.label = "a\nb".to_string()).is_err());
    std::assert!(with(&|r| r.label = "a\rb".to_string()).is_err());
    std::assert!(with(&|r| r.tests = std::vec::Vec::new()).is_err());
    std::assert!(with(&|r| r.tests = std::vec![std::string::String::new()]).is_err());
    std::assert!(with(&|r| r.tests = std::vec!["a\nb".to_string()]).is_err());
    std::assert!(with(&|r| r.tests = std::vec!["a\rb".to_string()]).is_err());
  }
}
