//! `HostFixture`: the host a session starts from, the state it can change and the answers it can get.
//!
//! `env` is copied into the run and returned, changed or not, in `SessionOutcome::host`; `fetch` is
//! read-only input. HOST-B appends the fixture DOM it seeds from typed data as a LAST-POSITION field
//! (the design book ch15 §172), defined here in the core like every other host type.
//!
//! Build it through `new` or `empty`: the struct is `#[non_exhaustive]`, so HOST-B's field changes
//! these two constructors (its default is an empty DOM), never every vector W0-C and W1-* write.
//!
//! `trusted_types` is the first such widening: whether the document has Trusted Types and enforces them. Both
//! constructors give `Absent`, the host every vector had before it; `with_trusted_types` picks the other.
//!
//! Revision History
//! - 2026-10-15T02:30:00Z @AI(typewright-v1 W0-A): NEW. `env`, `fetch`.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): `new`, `empty` and `#[non_exhaustive]`, so the
//!   announced widening has one construction site.
//! - 2026-10-15T08:14:00Z @AI(typewright-v1 W0-A review fix, round 2): the test builds its location through
//!   the validated `HostLocation::new` (the field is private now); no expectation changed.
//! - 2026-11-18T21:07:58Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "Per-script, closure-held"): `trusted_types`, appended LAST, `Absent` from both constructors; `with_trusted_types`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Everything about the host a session declares up front.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct HostFixture {
  /// The browser state the run starts from.
  pub env: crate::domain::vectors::host::host_env::HostEnv,
  /// The only answers a `fetch` can get.
  pub fetch: crate::domain::vectors::host::fetch_script::FetchScript,
  /// Whether the document has Trusted Types and enforces them.
  pub trusted_types: crate::domain::vectors::host::trusted_types_host::TrustedTypesHost,
}

impl HostFixture {
  /// A fixture from its state and its fetch answers, with no Trusted Types.
  pub fn new(
    env: crate::domain::vectors::host::host_env::HostEnv,
    fetch: crate::domain::vectors::host::fetch_script::FetchScript,
  ) -> HostFixture {
    HostFixture {
      env,
      fetch,
      trusted_types: crate::domain::vectors::host::trusted_types_host::TrustedTypesHost::Absent,
    }
  }

  /// The same fixture with the document's Trusted Types set to `trusted_types`.
  pub fn with_trusted_types(
    self,
    trusted_types: crate::domain::vectors::host::trusted_types_host::TrustedTypesHost,
  ) -> HostFixture {
    HostFixture {
      trusted_types,
      ..self
    }
  }

  /// A document at `location` with empty storage, no cookies and no fetch answers.
  pub fn empty(location: crate::domain::vectors::host::host_location::HostLocation) -> HostFixture {
    HostFixture::new(
      crate::domain::vectors::host::host_env::HostEnv::empty(location),
      crate::domain::vectors::host::fetch_script::FetchScript::empty(),
    )
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_empty_fixture_is_an_empty_env_with_no_fetch_answers() {
    // Test: `empty` equals `new` over an empty env and an empty fetch script.
    // Justification: the default host of a vector; one construction rule for both constructors.
    let location =
      crate::domain::vectors::host::host_location::HostLocation::new("https://a.example/")
        .expect("an absolute location builds");
    let fixture = super::HostFixture::empty(location.clone());
    std::assert_eq!(
      fixture,
      super::HostFixture::new(
        crate::domain::vectors::host::host_env::HostEnv::empty(location),
        crate::domain::vectors::host::fetch_script::FetchScript::empty(),
      )
    );
    std::assert!(fixture.fetch.rows.is_empty());
  }

  #[test]
  fn both_constructors_have_no_trusted_types_and_with_trusted_types_changes_only_that() {
    // Test: `empty` has `Absent`; `with_trusted_types(Enforcing)` gives `Enforcing` with the same env and fetch
    // answers, and `with_trusted_types(Absent)` gives back the fixture it started from.
    // Justification: every vector written before the field has the host it had, which had no `trustedTypes`; a
    // vector that picks the enforcing host must not lose its location, its storage or its fetch rows doing it.
    let location =
      crate::domain::vectors::host::host_location::HostLocation::new("https://a.example/")
        .expect("an absolute location builds");
    let fixture = super::HostFixture::empty(location);
    std::assert_eq!(
      fixture.trusted_types,
      crate::domain::vectors::host::trusted_types_host::TrustedTypesHost::Absent
    );
    let enforcing = fixture.clone().with_trusted_types(
      crate::domain::vectors::host::trusted_types_host::TrustedTypesHost::Enforcing,
    );
    std::assert_eq!(
      enforcing.trusted_types,
      crate::domain::vectors::host::trusted_types_host::TrustedTypesHost::Enforcing
    );
    std::assert_eq!(enforcing.env, fixture.env);
    std::assert_eq!(enforcing.fetch, fixture.fetch);
    std::assert_eq!(
      enforcing.with_trusted_types(
        crate::domain::vectors::host::trusted_types_host::TrustedTypesHost::Absent
      ),
      fixture
    );
  }
}
