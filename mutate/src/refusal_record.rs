//! `RefusalRecord`: the ledger's evidence that the compiler REFUSED a mutant as its row declares.
//!
//! A kill leaves a `LedgerRecord` naming the tests that failed; a refusal leaves this. It is stored as a ledger record
//! of the ONE record format (`record_encode`), so the ledger keeps one file format, one writer and one reader, and is
//! told apart in two ways:
//! - its key is `ledger_key(mutant key)`, the SHA-256 of `typewright-mutate refusal record`, a line feed and the
//!   mutant's key, never the mutant's key itself, so a refusal record can never be served as a kill (`Partition`
//!   asks the ledger only for mutant keys) and a kill record never answers for a refusal;
//! - its one `tests` line is `refusal <gate> <CODE> <FILE> <evidence>`, which `from_ledger` reads back strictly.
//!
//! It carries the gate, the row's label (the record's own `label`), the code, the file, and the evidence: the
//! SHA-256 of the compiler's matched line pair (`Refusal::evidence`), plus the gate's base and the time as every
//! record does. `receipt write` copies the evidence into the receipt, so the receipt names it.
//!
//! Revision History
//! - 2026-12-07T16:34:21Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): NEW.

/// A recorded refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusalRecord {
  /// The mutant's key (`mutant_key`); the record is stored under `ledger_key` of it.
  pub key: crate::key::Key,
  /// The gate's base key the mutant was judged under.
  pub base: crate::key::Key,
  /// The gate's name.
  pub gate: std::string::String,
  /// The row's label when it was recorded.
  pub label: std::string::String,
  /// The refusal the compiler showed: the code and the file of the primary span.
  pub refusal: crate::refusal::Refusal,
  /// The SHA-256 of the matched line pair.
  pub evidence: crate::key::Key,
  /// When it was recorded, in seconds since the Unix epoch.
  pub unix_seconds: u64,
}

/// The first word of a refusal record's one `tests` line.
const WORD: &str = "refusal";

impl RefusalRecord {
  /// The ledger key a refusal record of the mutant `key` is stored under.
  pub fn ledger_key(key: &crate::key::Key) -> crate::key::Key {
    crate::key::Key::of(
      std::format!("typewright-mutate refusal record\n{}", key.as_str()).as_bytes(),
    )
  }

  /// The record of `verdict` for the row `label` (key `key`) of the gate `gate` (base `base`), if it is a refusal.
  pub fn of(
    key: &crate::key::Key,
    base: &crate::key::Key,
    gate: &str,
    label: &str,
    verdict: &crate::verdict::Verdict,
    unix_seconds: u64,
  ) -> std::option::Option<RefusalRecord> {
    match verdict {
      crate::verdict::Verdict::Refused {
        code,
        file,
        evidence,
      } => std::option::Option::Some(RefusalRecord {
        key: key.clone(),
        base: base.clone(),
        gate: gate.to_string(),
        label: label.to_string(),
        refusal: crate::refusal::Refusal {
          code: code.clone(),
          file: file.clone(),
        },
        evidence: evidence.clone(),
        unix_seconds,
      }),
      _ => std::option::Option::None,
    }
  }

  /// The ledger record that stores this refusal.
  pub fn to_ledger(&self) -> crate::ledger_record::LedgerRecord {
    crate::ledger_record::LedgerRecord {
      key: RefusalRecord::ledger_key(&self.key),
      base: self.base.clone(),
      label: self.label.clone(),
      tests: std::vec![std::format!(
        "{WORD} {} {} {} {}",
        self.gate,
        self.refusal.code,
        self.refusal.file,
        self.evidence.as_str()
      )],
      unix_seconds: self.unix_seconds,
    }
  }

  /// The refusal stored in `record` for the mutant `key`, or why `record` is not one.
  pub fn from_ledger(
    record: &crate::ledger_record::LedgerRecord,
    key: &crate::key::Key,
  ) -> std::result::Result<RefusalRecord, std::string::String> {
    if record.key != RefusalRecord::ledger_key(key) {
      return std::result::Result::Err(std::string::String::from(
        "the record is not stored under this mutant's refusal key",
      ));
    }
    let [line] = record.tests.as_slice() else {
      return std::result::Result::Err(std::string::String::from(
        "a refusal record has exactly one evidence line",
      ));
    };
    let parts: std::vec::Vec<&str> = line.split(' ').collect();
    let [word, gate, code, file, evidence] = parts.as_slice() else {
      return std::result::Result::Err(std::string::String::from(
        "the evidence line is not `refusal <gate> <CODE> <FILE> <evidence>`",
      ));
    };
    let refusal = crate::refusal::Refusal::parse(&std::format!("refuses {code} {file}"));
    match (
      *word == WORD && !gate.is_empty(),
      refusal,
      crate::key::Key::parse(evidence),
    ) {
      (true, std::option::Option::Some(refusal), std::option::Option::Some(evidence)) => {
        std::result::Result::Ok(RefusalRecord {
          key: key.clone(),
          base: record.base.clone(),
          gate: gate.to_string(),
          label: record.label.clone(),
          refusal,
          evidence,
          unix_seconds: record.unix_seconds,
        })
      }
      _ => std::result::Result::Err(std::string::String::from(
        "the evidence line is not `refusal <gate> <CODE> <FILE> <evidence>`",
      )),
    }
  }
}

#[cfg(test)]
mod tests {
  fn record() -> super::RefusalRecord {
    super::RefusalRecord {
      key: crate::key::Key::of(b"mutant"),
      base: crate::key::Key::of(b"base"),
      gate: "printer".to_string(),
      label: "X862-class".to_string(),
      refusal: crate::refusal::Refusal {
        code: "E0599".to_string(),
        file: "src/examples/load_more.rs".to_string(),
      },
      evidence: crate::key::Key::of(b"pair"),
      unix_seconds: 7,
    }
  }

  #[test]
  fn a_refusal_is_stored_under_its_own_key_and_reads_back_whole() {
    // Test: the ledger record of a refusal is under `ledger_key(key)` (not the mutant's key), holds the label, base
    // and time, and one line `refusal printer E0599 src/examples/load_more.rs <evidence>`; `from_ledger` gives back
    // the same refusal record; and it round-trips through the record file format.
    // Justification: this is the evidence a receipt names; a record the ledger cannot give back unchanged is not one,
    // and a record under the mutant's own key would be served as a kill.
    let original = record();
    let stored = original.to_ledger();
    std::assert_eq!(stored.key, super::RefusalRecord::ledger_key(&original.key));
    std::assert_ne!(stored.key, original.key);
    std::assert_eq!(
      stored.tests,
      std::vec![std::format!(
        "refusal printer E0599 src/examples/load_more.rs {}",
        crate::key::Key::of(b"pair").as_str()
      )]
    );
    std::assert_eq!(
      (stored.label.as_str(), stored.unix_seconds),
      ("X862-class", 7)
    );
    std::assert_eq!(
      super::RefusalRecord::from_ledger(&stored, &original.key),
      std::result::Result::Ok(original.clone())
    );
    let text = crate::record_encode::record_encode(&stored).unwrap_or_default();
    std::assert_eq!(
      crate::record_decode::record_decode(&text),
      std::result::Result::Ok(stored)
    );
  }

  #[test]
  fn a_record_that_is_not_a_refusal_of_this_mutant_is_refused() {
    // Test: a record of another mutant, a kill record (named tests), two lines, a wrong first word, an empty gate, a
    // malformed code, a file with no code and a bad evidence key are each an error.
    // Justification: `from_ledger` is how `receipt write` decides what it may certify; anything looser would let a
    // kill or a damaged file stand in for the compiler's refusal.
    let original = record();
    let other = super::RefusalRecord {
      key: crate::key::Key::of(b"another"),
      ..original.clone()
    };
    std::assert!(super::RefusalRecord::from_ledger(&other.to_ledger(), &original.key).is_err());
    let evidence = crate::key::Key::of(b"pair").as_str().to_string();
    for tests in [
      std::vec!["tests::a".to_string()],
      std::vec![
        std::format!("refusal printer E0599 src/a.rs {evidence}"),
        "x".to_string()
      ],
      std::vec![std::format!("refused printer E0599 src/a.rs {evidence}")],
      std::vec![std::format!("refusal  E0599 src/a.rs {evidence}")],
      std::vec![std::format!("refusal printer E599 src/a.rs {evidence}")],
      std::vec![std::format!("refusal printer src/a.rs {evidence}")],
      std::vec!["refusal printer E0599 src/a.rs nothex".to_string()],
    ] {
      let mut stored = original.to_ledger();
      stored.tests = tests.clone();
      std::assert!(
        super::RefusalRecord::from_ledger(&stored, &original.key).is_err(),
        "{tests:?}"
      );
    }
  }

  #[test]
  fn only_a_refused_verdict_makes_a_record() {
    // Test: `of` gives the record for a Refused verdict (gate, label, code, file, evidence, base, time) and `None`
    // for a kill and for an unmet refusal.
    // Justification: the run writes exactly what this gives; a record for anything but a refusal would be false
    // evidence.
    let refused = crate::verdict::Verdict::Refused {
      code: "E0599".to_string(),
      file: "src/examples/load_more.rs".to_string(),
      evidence: crate::key::Key::of(b"pair"),
    };
    let key = crate::key::Key::of(b"mutant");
    let base = crate::key::Key::of(b"base");
    std::assert_eq!(
      super::RefusalRecord::of(&key, &base, "printer", "X862-class", &refused, 7),
      std::option::Option::Some(record())
    );
    for other in [
      crate::verdict::Verdict::Killed {
        tests: std::vec!["t".to_string()],
        stale_note: std::option::Option::None,
      },
      crate::verdict::Verdict::RefusalUnmet {
        reason: "r".to_string(),
        tests: std::vec::Vec::new(),
      },
    ] {
      std::assert_eq!(
        super::RefusalRecord::of(&key, &base, "printer", "X862-class", &other, 7),
        std::option::Option::None
      );
    }
  }
}
