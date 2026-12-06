//! `reverify_pick`: which served kills to run again, chosen so a day's runs agree and different days differ.
//!
//! A served kill is a CLAIM that a run once happened (the design book ch15 §312, §401); `--reverify N` re-derives a few
//! of them. Which few must not be random (two runs on one day would then check different things and a failure could
//! not be reproduced) and must not be fixed (the same N would be checked forever and the rest never): it is the N
//! whose SHA-256 of `key:day` sorts first, where `day` is the day number since the Unix epoch. The same keys and the
//! same day always give the same labels; tomorrow gives a different slice.
//!
//! Revision History
//! - 2026-10-28T10:10:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The labels of the `count` served kills to run again, from `candidates` (label and key) on day number `day`.
pub fn reverify_pick(
  candidates: &[(std::string::String, crate::key::Key)],
  count: usize,
  day: u64,
) -> std::vec::Vec<std::string::String> {
  let mut ranked: std::vec::Vec<(std::string::String, &std::string::String)> = candidates
    .iter()
    .map(|(label, key)| {
      (
        crate::digest::sha256_hex(std::format!("{}:{day}", key.as_str()).as_bytes()),
        label,
      )
    })
    .collect();
  ranked.sort();
  ranked
    .into_iter()
    .take(count)
    .map(|(_, label)| label.clone())
    .collect()
}

#[cfg(test)]
mod tests {
  fn candidates(count: usize) -> std::vec::Vec<(std::string::String, crate::key::Key)> {
    (0..count)
      .map(|n| {
        (
          std::format!("M{n:02}"),
          crate::key::Key::of(std::format!("key-{n}").as_bytes()),
        )
      })
      .collect()
  }

  #[test]
  fn the_same_candidates_and_day_always_give_the_same_labels() {
    // Test: picking 5 of 40 twice on day 20000 gives the same five labels, and shuffling the candidates does not
    // change them.
    // Justification: a failed re-verification must be reproducible the same day.
    let all = candidates(40);
    let mut shuffled = all.clone();
    shuffled.reverse();
    let first = super::reverify_pick(&all, 5, 20000);
    std::assert_eq!(first.len(), 5);
    std::assert_eq!(first, super::reverify_pick(&all, 5, 20000));
    std::assert_eq!(first, super::reverify_pick(&shuffled, 5, 20000));
  }

  #[test]
  fn another_day_picks_another_slice_so_the_whole_ledger_is_covered_over_time() {
    // Test: across 30 consecutive days, picking 3 of 40 touches far more than 3 labels (at least 20), and no two
    // adjacent days pick the same three.
    // Justification: if the slice never moved, the other kills would never be checked.
    let all = candidates(40);
    let days: std::vec::Vec<std::vec::Vec<std::string::String>> = (20000..20030)
      .map(|day| super::reverify_pick(&all, 3, day))
      .collect();
    let touched: std::collections::HashSet<&std::string::String> = days.iter().flatten().collect();
    std::assert!(
      touched.len() >= 20,
      "only {} distinct labels in 30 days",
      touched.len()
    );
    std::assert!(days.windows(2).all(|pair| pair[0] != pair[1]));
  }

  #[test]
  fn the_count_is_a_limit_not_a_demand() {
    // Test: 0 gives nothing; more than there are gives every label once; no candidates give nothing.
    // Justification: `--reverify 100` on a gate with 15 served kills must not invent 85.
    let all = candidates(4);
    std::assert!(super::reverify_pick(&all, 0, 1).is_empty());
    let every = super::reverify_pick(&all, 100, 1);
    std::assert_eq!(every.len(), 4);
    std::assert_eq!(
      every.iter().collect::<std::collections::HashSet<_>>().len(),
      4
    );
    std::assert!(super::reverify_pick(&[], 5, 1).is_empty());
  }
}
