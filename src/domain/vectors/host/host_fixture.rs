//! `HostFixture`: the host a session starts from, the state it can change and the answers it can get.
//!
//! `env` is copied into the run and returned, changed or not, in `SessionOutcome::host`; `fetch` is
//! read-only input. HOST-B appends the fixture DOM it seeds from typed data as a LAST-POSITION field
//! (SQUILLO_BOOK ch15 §172), defined here in the core like every other host type.
//!
//! Build it through `new` or `empty`: the struct is `#[non_exhaustive]`, so HOST-B's field changes
//! these two constructors (its default is an empty DOM), never every vector W0-C and W1-* write.
//!
//! Revision History
//! - 2026-10-15T02:30:00Z @AI(PRD-875 W0-A): NEW. `env`, `fetch`.
//! - 2026-10-15T05:00:00Z @AI(PRD-875 W0-A review fix): `new`, `empty` and `#[non_exhaustive]`, so the
//!   announced widening has one construction site.
//! - 2026-10-15T08:14:00Z @AI(PRD-875 W0-A review fix, round 2): the test builds its location through
//!   the validated `HostLocation::new` (the field is private now); no expectation changed.

/// Everything about the host a session declares up front.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct HostFixture {
  /// The browser state the run starts from.
  pub env: crate::domain::vectors::host::host_env::HostEnv,
  /// The only answers a `fetch` can get.
  pub fetch: crate::domain::vectors::host::fetch_script::FetchScript,
}

impl HostFixture {
  /// A fixture from its state and its fetch answers.
  pub fn new(
    env: crate::domain::vectors::host::host_env::HostEnv,
    fetch: crate::domain::vectors::host::fetch_script::FetchScript,
  ) -> HostFixture {
    HostFixture { env, fetch }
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
}
