//! `unix_now`: the current time in whole seconds since the Unix epoch.
//!
//! Used only to stamp a ledger record and to pick the day's re-verification slice; never part of a key (a clock in a
//! key would make the hit rate structurally zero: SQUILLO_BOOK ch15 §235). A clock set before 1970 reads as 0.
//!
//! Revision History
//! - 2026-10-28T14:00:00Z @AI(PRD-875-EXT P14 phase 4): NEW.

/// Seconds since the Unix epoch.
pub fn unix_now() -> u64 {
  std::time::SystemTime::now()
    .duration_since(std::time::UNIX_EPOCH)
    .map_or(0, |elapsed| elapsed.as_secs())
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_clock_is_after_2023_and_does_not_run_backwards_between_two_reads() {
    // Test: the value is past 1_700_000_000 (November 2023) and a second read is not smaller.
    // Justification: a zero here would stamp every record 1970 and make `prune` remove them all as old.
    let first = super::unix_now();
    std::assert!(first > 1_700_000_000 && first < 4_000_000_000, "{first}");
    std::assert!(super::unix_now() >= first);
  }
}
