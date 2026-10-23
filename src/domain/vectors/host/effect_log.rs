//! `EffectLog`: every effect the host recorded during one run, in the order it happened.
//!
//! The host's `effect_log` binding (HOST-B) only appends to this value; a vector asserts what was
//! written by comparing logs, which is how an HTML sink write is tested without parsing it
//! (PRD-875 plan D10, §10).
//!
//! Revision History
//! - 2026-10-15T02:30:00Z @AI(PRD-875 W0-A): NEW. `effects`, `empty`.

/// The recorded effects, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectLog {
  /// The effects, in the order they happened.
  pub effects: std::vec::Vec<crate::domain::vectors::host::host_effect::HostEffect>,
}

impl EffectLog {
  /// A log with nothing recorded.
  pub fn empty() -> EffectLog {
    EffectLog {
      effects: std::vec::Vec::new(),
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_empty_log_records_nothing() {
    // Test: `empty` holds no effect.
    // Justification: the expected log of a vector whose script writes no HTML.
    std::assert!(super::EffectLog::empty().effects.is_empty());
  }
}
