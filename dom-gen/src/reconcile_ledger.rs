//! `reconcile_ledger`: the findings that differ, against the ledger that accepts them.
//!
//! A differing fact passes only through an entry that names it, pins the hand's and the file's texts exactly as they
//! are, claims a kind the check proved, and gives a reason. An entry that names no differing fact is stale, and two
//! entries for one fact are a duplicate.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Every way `findings` and `ledger` fail to agree, entries checked first and then facts in order.
pub fn reconcile_ledger(
  findings: &[crate::finding::Finding],
  ledger: &[crate::ledger_entry::LedgerEntry],
) -> std::vec::Vec<crate::disagreement::Disagreement> {
  let mut disagreements = std::vec::Vec::new();
  let mut by_fact: std::collections::BTreeMap<&str, &crate::ledger_entry::LedgerEntry> =
    std::collections::BTreeMap::new();
  for entry in ledger {
    if entry.reason.trim().is_empty() {
      disagreements.push(crate::disagreement::Disagreement::NoReason(
        entry.fact.clone(),
      ));
    }
    if by_fact.insert(&entry.fact, entry).is_some() {
      disagreements.push(crate::disagreement::Disagreement::Duplicate(
        entry.fact.clone(),
      ));
    }
  }
  let mut used = std::collections::BTreeSet::new();
  for finding in findings.iter().filter(|finding| !finding.agrees) {
    let std::option::Option::Some(entry) = by_fact.get(finding.fact.as_str()) else {
      disagreements.push(crate::disagreement::Disagreement::Unledgered(
        finding.clone(),
      ));
      continue;
    };
    used.insert(finding.fact.as_str());
    if entry.hand != finding.hand || entry.lib != finding.lib {
      disagreements.push(crate::disagreement::Disagreement::Changed {
        entry: (*entry).clone(),
        now: finding.clone(),
      });
    } else if !finding.sound.contains(&entry.kind) {
      disagreements.push(crate::disagreement::Disagreement::Unsound {
        entry: (*entry).clone(),
        proved: finding.sound.clone(),
      });
    }
  }
  for entry in ledger
    .iter()
    .filter(|entry| !used.contains(entry.fact.as_str()))
  {
    disagreements.push(crate::disagreement::Disagreement::Stale(entry.clone()));
  }
  disagreements
}

#[cfg(test)]
mod tests {
  fn finding(
    fact: &str,
    hand: &str,
    lib: &str,
    agrees: bool,
    sound: &[crate::deviation_kind::DeviationKind],
  ) -> crate::finding::Finding {
    crate::finding::Finding {
      fact: std::string::String::from(fact),
      hand: std::string::String::from(hand),
      lib: std::string::String::from(lib),
      agrees,
      sound: sound.to_vec(),
    }
  }

  fn entry(
    fact: &str,
    kind: crate::deviation_kind::DeviationKind,
    hand: &str,
    lib: &str,
    reason: &str,
  ) -> crate::ledger_entry::LedgerEntry {
    crate::ledger_entry::LedgerEntry {
      fact: std::string::String::from(fact),
      kind,
      hand: std::string::String::from(hand),
      lib: std::string::String::from(lib),
      reason: std::string::String::from(reason),
    }
  }

  #[test]
  fn only_a_matching_proved_reasoned_entry_accepts_a_difference() {
    // Test: an agreeing fact needs no entry; a differing fact with a matching entry of a proved kind passes; one with
    // no entry is `Unledgered`; an entry pinning other hand or lib text is `Changed`; a kind not proved is
    // `Unsound`; an entry for an agreeing or absent fact is `Stale`; a second entry for a fact is `Duplicate`; a
    // blank reason is `NoReason`.
    // Justification: this is the gate on every deviation; each of these, if passed, would let the hand change (or
    // claim a soundness it lacks) with the ledger saying nothing true about it.
    let owner = crate::deviation_kind::DeviationKind::OwnerSubtype;
    let subset = crate::deviation_kind::DeviationKind::AncestorsSubset;
    let findings = [
      finding("agrees", "a", "a", true, &[]),
      finding("ledgered", "h", "l", false, &[owner]),
      finding("unledgered", "h", "l", false, &[owner]),
      finding("hand moved", "h2", "l", false, &[owner]),
      finding("lib moved", "h", "l2", false, &[owner]),
      finding("unproved", "h", "l", false, &[owner]),
      finding("twice", "h", "l", false, &[owner]),
    ];
    let ledger = [
      entry("ledgered", owner, "h", "l", "a reason"),
      entry("hand moved", owner, "h", "l", "r"),
      entry("lib moved", owner, "h", "l", "r"),
      entry("unproved", subset, "h", "l", "r"),
      entry("agrees", owner, "a", "a", "r"),
      entry("absent", owner, "h", "l", "r"),
      entry("twice", owner, "h", "l", "r"),
      entry("twice", owner, "h", "l", " "),
    ];
    std::assert_eq!(
      super::reconcile_ledger(&findings, &ledger),
      std::vec![
        crate::disagreement::Disagreement::NoReason(std::string::String::from("twice")),
        crate::disagreement::Disagreement::Duplicate(std::string::String::from("twice")),
        crate::disagreement::Disagreement::Unledgered(findings[2].clone()),
        crate::disagreement::Disagreement::Changed {
          entry: ledger[1].clone(),
          now: findings[3].clone()
        },
        crate::disagreement::Disagreement::Changed {
          entry: ledger[2].clone(),
          now: findings[4].clone()
        },
        crate::disagreement::Disagreement::Unsound {
          entry: ledger[3].clone(),
          proved: std::vec![owner]
        },
        crate::disagreement::Disagreement::Stale(ledger[4].clone()),
        crate::disagreement::Disagreement::Stale(ledger[5].clone()),
      ]
    );
    std::assert!(super::reconcile_ledger(&findings[..2], &ledger[..1]).is_empty());
  }
}
