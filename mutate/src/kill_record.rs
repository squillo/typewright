//! `kill_record`: the ONLY way a verdict becomes a ledger record, and only a real kill does.
//!
//! A cached kill is served later INSTEAD of running the judge, so what may be cached is a decision about soundness
//! (plan §4, rules 1 and 2): a `Killed` verdict, which `classify_judge` only gives when the judge compiled AND a
//! test named in libtest's failure list failed. Everything else answers `None` and is re-run every time: a
//! survivor is a gap to be re-reported, an `Expected` one carries a note a person may change, `Invalid` and
//! `NotApplied` are about the list, and `Crashed` is "could not measure" (the design book ch15 §78), which must
//! never be served as if it had been measured. A `Refused` row is not a kill record either: its key does not cover its
//! note, so a served kill could not say which declaration it proved. A refusal leaves a `RefusalRecord` instead, under
//! a key of its own, which is never served and is read only by `receipt write`.
//!
//! Revision History
//! - 2026-10-28T00:15:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T13:18:38Z @AI(typewright-v1 REFUSED verdict, on the owner's ruling "REFUSED verdict (Recommended)"): a `Refused` verdict is never a record (documented, and a new test appended last; the code is unchanged).
//! - 2026-12-07T16:36:14Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): the module note points at `RefusalRecord`, the record a refusal leaves (documentation only; no code changed).

/// The record of `verdict` for the mutant keyed `key` in the gate whose base is `base`, if it is a kill.
pub fn kill_record(
  key: &crate::key::Key,
  base: &crate::key::Key,
  label: &str,
  verdict: &crate::verdict::Verdict,
  unix_seconds: u64,
) -> std::option::Option<crate::ledger_record::LedgerRecord> {
  match verdict {
    crate::verdict::Verdict::Killed { tests, .. } if !tests.is_empty() => {
      std::option::Option::Some(crate::ledger_record::LedgerRecord {
        key: key.clone(),
        base: base.clone(),
        label: label.to_string(),
        tests: tests.clone(),
        unix_seconds,
      })
    }
    _ => std::option::Option::None,
  }
}

#[cfg(test)]
mod tests {
  fn made(
    verdict: &crate::verdict::Verdict,
  ) -> std::option::Option<crate::ledger_record::LedgerRecord> {
    super::kill_record(
      &crate::key::Key::of(b"k"),
      &crate::key::Key::of(b"b"),
      "X01-one",
      verdict,
      7,
    )
  }

  #[test]
  fn a_kill_that_names_its_tests_becomes_a_record_carrying_everything() {
    // Test: `Killed` with two tests (and a stale note) gives a record with the key, base, label, tests in order
    // and the time it was given.
    // Justification: this is the one road into the ledger; what it carries is what a later run serves.
    let record = made(&crate::verdict::Verdict::Killed {
      tests: std::vec!["a::t".to_string(), "b::t".to_string()],
      stale_note: std::option::Option::Some("stale".to_string()),
    });
    std::assert_eq!(
      record,
      std::option::Option::Some(crate::ledger_record::LedgerRecord {
        key: crate::key::Key::of(b"k"),
        base: crate::key::Key::of(b"b"),
        label: "X01-one".to_string(),
        tests: std::vec!["a::t".to_string(), "b::t".to_string()],
        unix_seconds: 7,
      })
    );
  }

  #[test]
  fn nothing_that_is_not_a_named_kill_is_ever_a_record() {
    // Test: `Survived`, `Expected`, `Invalid`, `NotApplied`, `Crashed`, and a `Killed` with no tests all give
    // `None`.
    // Justification: this is rules 1 and 2 of the plan. A `Crashed` served as a kill is the soundness hole phase
    // 1 closed, reopened through the cache; a survivor served would hide a gap.
    for verdict in [
      crate::verdict::Verdict::Survived,
      crate::verdict::Verdict::Expected {
        note: "n".to_string(),
      },
      crate::verdict::Verdict::Invalid,
      crate::verdict::Verdict::NotApplied {
        reason: "r".to_string(),
      },
      crate::verdict::Verdict::Crashed {
        reason: "r".to_string(),
      },
      crate::verdict::Verdict::Killed {
        tests: std::vec::Vec::new(),
        stale_note: std::option::Option::None,
      },
    ] {
      std::assert_eq!(made(&verdict), std::option::Option::None, "{verdict:?}");
    }
  }
  #[test]
  fn a_refusal_and_an_unmet_refusal_are_never_records() {
    // Test: `Refused` and `RefusalUnmet` give `None`.
    // Justification: a served record is shown as a KILLED line by its tests; a refusal served so would lose the
    // declaration it proved, and a later edit of the note would be served the old answer.
    for verdict in [
      crate::verdict::Verdict::Refused {
        code: "E0599".to_string(),
        file: "src/a.rs".to_string(),
        evidence: crate::key::Key::of(b"e"),
      },
      crate::verdict::Verdict::RefusalUnmet {
        reason: "r".to_string(),
        tests: std::vec::Vec::new(),
      },
    ] {
      std::assert_eq!(made(&verdict), std::option::Option::None, "{verdict:?}");
    }
  }
}
