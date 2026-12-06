//! `Radix`: the base `Number.prototype.toString(radix)` takes, 2 to 36, as a closed set.
//!
//! Each base is a variant, so a base outside 2..=36 has no spelling: `Radix::R37` does not exist, and there is no
//! constructor from a number (pinned by `tests/ui`). `toString` would throw a `RangeError` for one.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A base from 2 to 36.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Radix {
  /// Base 2.
  R2 = 2,
  /// Base 3.
  R3 = 3,
  /// Base 4.
  R4 = 4,
  /// Base 5.
  R5 = 5,
  /// Base 6.
  R6 = 6,
  /// Base 7.
  R7 = 7,
  /// Base 8.
  R8 = 8,
  /// Base 9.
  R9 = 9,
  /// Base 10.
  R10 = 10,
  /// Base 11.
  R11 = 11,
  /// Base 12.
  R12 = 12,
  /// Base 13.
  R13 = 13,
  /// Base 14.
  R14 = 14,
  /// Base 15.
  R15 = 15,
  /// Base 16.
  R16 = 16,
  /// Base 17.
  R17 = 17,
  /// Base 18.
  R18 = 18,
  /// Base 19.
  R19 = 19,
  /// Base 20.
  R20 = 20,
  /// Base 21.
  R21 = 21,
  /// Base 22.
  R22 = 22,
  /// Base 23.
  R23 = 23,
  /// Base 24.
  R24 = 24,
  /// Base 25.
  R25 = 25,
  /// Base 26.
  R26 = 26,
  /// Base 27.
  R27 = 27,
  /// Base 28.
  R28 = 28,
  /// Base 29.
  R29 = 29,
  /// Base 30.
  R30 = 30,
  /// Base 31.
  R31 = 31,
  /// Base 32.
  R32 = 32,
  /// Base 33.
  R33 = 33,
  /// Base 34.
  R34 = 34,
  /// Base 35.
  R35 = 35,
  /// Base 36.
  R36 = 36,
}

impl Radix {
  /// The base as a number.
  pub const fn base(self) -> u8 {
    self as u8
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_bases_run_from_two_to_thirty_six() {
    // Test: the first base is 2, the tenth is 10, the last is 36.
    // Justification: a base outside 2..=36 makes `toString` throw.
    std::assert_eq!(super::Radix::R2.base(), 2);
    std::assert_eq!(super::Radix::R10.base(), 10);
    std::assert_eq!(super::Radix::R36.base(), 36);
  }
}
