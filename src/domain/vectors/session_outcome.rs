//! `SessionOutcome`: everything an executor observed in one run, as data.
//!
//! The values read back (in `reads` order), the host state as the run left it, the effects the
//! host recorded (HTML sink writes), the import specifiers the scripts requested, the console lines,
//! and every refusal. Two executors given one session are compared on this value; a Rust vector's
//! expectation is this value (typewright-v1 plan W0-A; the design book ch15 §527 "The law").
//!
//! Build it through `empty` and set the fields a vector expects: the struct is `#[non_exhaustive]`,
//! so what W0-C adds LAST-POSITION (the design book ch15 §172), such as a module's settled state or an
//! expected throw, changes `empty`, never every vector.
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(typewright-v1 W0-A): NEW. Six fields; LAST-POSITION thereafter (ch15 §172).
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): `empty(host)` and `#[non_exhaustive]`, so a
//!   widening has one construction site.
//! - 2026-10-15T08:14:00Z @AI(typewright-v1 W0-A review fix, round 2): the test builds its location through
//!   the validated `HostLocation::new` (the field is private now); no expectation changed.
//! - 2026-10-15T09:50:00Z @AI(typewright-v1 W0-A review fix, round 3 minor sweep): the `host` field doc
//!   names the `HostEnv::settled()` form, the form every executor reports and every expected host
//!   is compared through. Docs only; no test or expectation changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One run's observations.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SessionOutcome {
  /// One row per requested read, in request order.
  pub values: std::vec::Vec<crate::domain::vectors::read_row::ReadRow>,
  /// The host state as the run left it, in `HostEnv::settled()` form: the form every executor
  /// reports and every expected host is compared through (storage, cookies, location).
  pub host: crate::domain::vectors::host::host_env::HostEnv,
  /// What the host recorded instead of performing (HTML sink writes).
  pub effects: crate::domain::vectors::host::effect_log::EffectLog,
  /// Every import specifier a script requested, in request order, served or refused.
  pub requested_specifiers: std::vec::Vec<std::string::String>,
  /// Console lines, in call order.
  pub console: std::vec::Vec<crate::domain::vectors::console_line::ConsoleLine>,
  /// Every refusal, in the order it happened.
  pub refusals: std::vec::Vec<crate::domain::vectors::refusal::Refusal>,
}

impl SessionOutcome {
  /// A run that left `host` and observed nothing else: no reads, effects, imports, console lines
  /// or refusals.
  pub fn empty(host: crate::domain::vectors::host::host_env::HostEnv) -> SessionOutcome {
    SessionOutcome {
      values: std::vec::Vec::new(),
      host,
      effects: crate::domain::vectors::host::effect_log::EffectLog::empty(),
      requested_specifiers: std::vec::Vec::new(),
      console: std::vec::Vec::new(),
      refusals: std::vec::Vec::new(),
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_empty_outcome_holds_only_its_host() {
    // Test: every observation list is empty and the host is the one given.
    // Justification: the expected outcome of a vector whose script only loads.
    let host = crate::domain::vectors::host::host_env::HostEnv::empty(
      crate::domain::vectors::host::host_location::HostLocation::new("https://a.example/")
        .expect("an absolute location builds"),
    );
    let outcome = super::SessionOutcome::empty(host.clone());
    std::assert!(outcome.values.is_empty());
    std::assert!(outcome.effects.effects.is_empty());
    std::assert!(outcome.requested_specifiers.is_empty());
    std::assert!(outcome.console.is_empty());
    std::assert!(outcome.refusals.is_empty());
    std::assert_eq!(outcome.host, host);
  }
}
