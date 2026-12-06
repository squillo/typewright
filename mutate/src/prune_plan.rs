//! `prune_plan`: which ledger records `prune` would remove, from what the ledger said about each.
//!
//! Two reasons, both decidable from the record alone: it cannot be believed (`Unreadable`: it will only ever cost a
//! re-run and clutter), or it is at least `older_than_days` whole days old. Old is not wrong, but a claim nobody has
//! re-derived for a month is worth less than a fresh one (the design book ch15 §401), and the receipt (phase 5), not the
//! ledger, is the evidence. A record dated in the future (a clock that was wrong) is not old. Pure: the clock is an
//! argument.
//!
//! Revision History
//! - 2026-10-28T10:10:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Seconds in a day.
const DAY: u64 = 86_400;

/// The keys to remove and why, from `found` (each key and the ledger's answer for it) at `now_seconds`.
pub fn prune_plan(
  found: &[(crate::key::Key, crate::lookup::Lookup)],
  now_seconds: u64,
  older_than_days: u64,
) -> std::vec::Vec<(crate::key::Key, crate::prune_reason::PruneReason)> {
  found
    .iter()
    .filter_map(|(key, lookup)| match lookup {
      crate::lookup::Lookup::Unreadable(reason) => Some((
        key.clone(),
        crate::prune_reason::PruneReason::Unreadable(reason.clone()),
      )),
      crate::lookup::Lookup::Hit(record) => {
        let days = now_seconds.saturating_sub(record.unix_seconds) / DAY;
        (days >= older_than_days)
          .then(|| (key.clone(), crate::prune_reason::PruneReason::Old { days }))
      }
      crate::lookup::Lookup::Miss => std::option::Option::None,
    })
    .collect()
}

#[cfg(test)]
mod tests {
  fn hit(seed: &str, unix_seconds: u64) -> (crate::key::Key, crate::lookup::Lookup) {
    let key = crate::key::Key::of(seed.as_bytes());
    (
      key.clone(),
      crate::lookup::Lookup::Hit(crate::ledger_record::LedgerRecord {
        key,
        base: crate::key::Key::of(b"b"),
        label: "x".to_string(),
        tests: std::vec!["t".to_string()],
        unix_seconds,
      }),
    )
  }

  #[test]
  fn records_at_or_past_the_age_are_listed_with_their_age_and_younger_ones_are_kept() {
    // Test: with now = 100 days and a limit of 30 days, a record from day 70 (exactly 30 days old) and one from day
    // 0 (100 days) are listed with `Old { days: 30 }` and `Old { days: 100 }`; one from day 71 (29 days) and one
    // from day 100 are kept.
    // Justification: the boundary is inclusive, as `--older-than` says; an off-by-one removes a claim a day early
    // or keeps one a day late.
    let day = 86_400;
    let found = std::vec![
      hit("a", 0),
      hit("b", 70 * day),
      hit("c", 71 * day),
      hit("d", 100 * day)
    ];
    let plan = super::prune_plan(&found, 100 * day, 30);
    std::assert_eq!(
      plan,
      [
        (
          found[0].0.clone(),
          crate::prune_reason::PruneReason::Old { days: 100 }
        ),
        (
          found[1].0.clone(),
          crate::prune_reason::PruneReason::Old { days: 30 }
        ),
      ]
    );
  }

  #[test]
  fn unreadable_records_are_always_listed_and_misses_and_future_records_never_are() {
    // Test: an unreadable record is listed with its reason whatever the age setting; a record dated after now is
    // kept (the clock was wrong, the record is not old); a `Miss` is ignored.
    // Justification: a damaged record is clutter at any age; a future date must not read as "very old" through a
    // wrapped subtraction.
    let day = 86_400;
    let broken = (
      crate::key::Key::of(b"broken"),
      crate::lookup::Lookup::Unreadable("the check does not match".to_string()),
    );
    let missing = (crate::key::Key::of(b"missing"), crate::lookup::Lookup::Miss);
    let future = hit("future", 200 * day);
    let found = std::vec![broken.clone(), missing, future];
    std::assert_eq!(
      super::prune_plan(&found, 100 * day, 1),
      [(
        broken.0,
        crate::prune_reason::PruneReason::Unreadable("the check does not match".to_string())
      )]
    );
  }
}
