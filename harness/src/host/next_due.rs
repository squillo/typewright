//! `next_due`: which pending timer runs next, given the span of time being advanced.
//!
//! Pure. A timer is `(due, seq)`; the next one is the earliest `due` that is at or before `target`, and
//! among equal `due` the smallest `seq` (the one created or rescheduled first), which is the order a browser
//! runs equal-delay timers in. `None` when nothing falls due within the span.
//!
//! Revision History
//! - 2026-10-24T05:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The index of the timer to run next among `keys` (each `(due, seq)`), if any is due by `target`.
pub fn next_due(keys: &[(u64, u64)], target: u64) -> std::option::Option<usize> {
  keys
    .iter()
    .enumerate()
    .filter(|(_, (due, _))| *due <= target)
    .min_by_key(|(_, key)| **key)
    .map(|(index, _)| index)
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_earliest_due_runs_first_and_a_tie_runs_in_creation_order() {
    // Test: of three timers, the one due earliest is next; of two due together, the lower seq.
    // Justification: this is the whole ordering rule; `min_by_key` on `(due, seq)` is what makes two
    // 5 ms timers run in the order they were set.
    std::assert_eq!(
      super::next_due(&[(5, 1), (1, 2), (5, 3)], 10),
      std::option::Option::Some(1)
    );
    std::assert_eq!(
      super::next_due(&[(5, 3), (5, 1)], 10),
      std::option::Option::Some(1)
    );
  }

  #[test]
  fn a_timer_after_the_target_is_not_due_and_the_target_itself_is() {
    // Test: due 11 is not due by 10; due 10 is; nothing pending is `None`.
    // Justification: the span is inclusive at its end (`AdvanceTime(10)` runs a timer set for 10 ms) and
    // exclusive beyond it; an off-by-one here would fire a timer a millisecond early or late.
    std::assert_eq!(super::next_due(&[(11, 1)], 10), std::option::Option::None);
    std::assert_eq!(
      super::next_due(&[(10, 1)], 10),
      std::option::Option::Some(0)
    );
    std::assert_eq!(super::next_due(&[], 10), std::option::Option::None);
  }

  #[test]
  fn an_overdue_timer_still_runs() {
    // Test: due 0 with a target of 10 runs (a timer can be due before the span starts).
    // Justification: a `setTimeout(f, 0)` set at the start is due now; `AdvanceTime(0)` must run it.
    std::assert_eq!(super::next_due(&[(0, 1)], 0), std::option::Option::Some(0));
  }
}
