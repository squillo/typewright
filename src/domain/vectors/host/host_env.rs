//! `HostEnv`: the browser state a session starts from and a run leaves behind.
//!
//! Both storage areas, the cookie jar and the location. The executor copies it in before the
//! scripts load and returns it, as the run left it, in `SessionOutcome::host` (typewright-v1 plan HOST-A),
//! so a vector asserts what a script stored by comparing two values, never by reading script text.
//!
//! The env a run leaves is REPORTED as `settled()`: each storage area and the cookie jar in its own
//! `settled()` form (one entry per key, the last value written, ascending key order), the location
//! as it is. `SessionOutcome::host` is compared with `==`, so every executor (the Boa host through
//! HOST-A; Chrome and WebKit through QA-BROWSER) reports this form, and a vector's expected host is
//! compared through this same function (W0-C's runner settles the expected side), never through a
//! per-area settle of its own.
//!
//! Build it through `empty` and set the fields a vector needs: the struct is `#[non_exhaustive]`, so
//! a field HOST-A or HOST-B appends LAST-POSITION (the design book ch15 §172) changes `empty` and
//! `settled`, never every vector or executor.
//!
//! Revision History
//! - 2026-10-15T02:30:00Z @AI(typewright-v1 W0-A): NEW. Four fields; LAST-POSITION thereafter (ch15 §172).
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): `empty(location)` and `#[non_exhaustive]`, so
//!   a widening has one construction site.
//! - 2026-10-15T08:14:00Z @AI(typewright-v1 W0-A review fix, round 2): the test builds its location through
//!   the validated `HostLocation::new` (the field is private now); no expectation changed.
//! - 2026-10-15T08:45:00Z @AI(typewright-v1 W0-A review fix, round 3): `settled`, the one comparable form
//!   of a whole env (every area and the jar settled, the location unchanged), which executors
//!   report and expected hosts are compared through; one test.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The browser state one run sees and changes.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct HostEnv {
  /// `localStorage`.
  pub local_storage: crate::domain::vectors::host::storage_seed::StorageSeed,
  /// `sessionStorage`.
  pub session_storage: crate::domain::vectors::host::storage_seed::StorageSeed,
  /// `document.cookie`'s jar.
  pub cookies: crate::domain::vectors::host::cookie_jar::CookieJar,
  /// `location`.
  pub location: crate::domain::vectors::host::host_location::HostLocation,
}

impl HostEnv {
  /// A document at `location` with empty storage and no cookies.
  pub fn empty(location: crate::domain::vectors::host::host_location::HostLocation) -> HostEnv {
    HostEnv {
      local_storage: crate::domain::vectors::host::storage_seed::StorageSeed::empty(),
      session_storage: crate::domain::vectors::host::storage_seed::StorageSeed::empty(),
      cookies: crate::domain::vectors::host::cookie_jar::CookieJar::empty(),
      location,
    }
  }

  /// This env as an executor reports it: both storage areas and the cookie jar settled (one entry
  /// per key, the last value written, ascending key order), the location unchanged. The one
  /// comparable form of a whole env.
  pub fn settled(&self) -> HostEnv {
    HostEnv {
      local_storage: self.local_storage.settled(),
      session_storage: self.session_storage.settled(),
      cookies: self.cookies.settled(),
      location: self.location.clone(),
    }
  }
}

#[cfg(test)]
mod tests {
  /// A storage area holding `writes`, in the order given.
  fn area(writes: &[(&str, &str)]) -> crate::domain::vectors::host::storage_seed::StorageSeed {
    crate::domain::vectors::host::storage_seed::StorageSeed {
      entries: writes
        .iter()
        .map(
          |(key, value)| crate::domain::vectors::host::storage_entry::StorageEntry {
            key: std::string::String::from(*key),
            value: std::string::String::from(*value),
          },
        )
        .collect(),
    }
  }

  /// A cookie jar holding `writes`, in the order given.
  fn jar(writes: &[(&str, &str)]) -> crate::domain::vectors::host::cookie_jar::CookieJar {
    crate::domain::vectors::host::cookie_jar::CookieJar {
      cookies: writes
        .iter()
        .map(|(name, value)| {
          crate::domain::vectors::host::cookie::Cookie::new(name, value)
            .expect("a replayable cookie builds")
        })
        .collect(),
    }
  }

  #[test]
  fn an_empty_env_holds_only_its_location() {
    // Test: both storage areas and the jar are empty; the location is the one given.
    // Justification: the default host of a vector that touches neither storage nor cookies.
    let location =
      crate::domain::vectors::host::host_location::HostLocation::new("https://a.example/app")
        .expect("an absolute location builds");
    let env = super::HostEnv::empty(location.clone());
    std::assert!(env.local_storage.entries.is_empty());
    std::assert!(env.session_storage.entries.is_empty());
    std::assert!(env.cookies.cookies.is_empty());
    std::assert_eq!(env.location, location);
  }

  #[test]
  fn settled_settles_every_area_and_the_jar_and_keeps_the_location() {
    // Test: both storage areas and the jar, each holding a repeated key written out of key order,
    // report one entry per key holding its last value in ascending key order; the location is
    // unchanged.
    // Justification: `SessionOutcome::host` is compared with `==`, so every executor and every
    // expected host settle a whole env through this one function.
    let location =
      crate::domain::vectors::host::host_location::HostLocation::new("https://a.example/app")
        .expect("an absolute location builds");
    let mut env = super::HostEnv::empty(location.clone());
    env.local_storage = area(&[("step", "2"), ("mode", "dark"), ("step", "9")]);
    env.session_storage = area(&[("b", "1"), ("a", "2"), ("b", "3")]);
    env.cookies = jar(&[("y", "1"), ("x", "2"), ("y", "3")]);
    let settled = env.settled();
    std::assert_eq!(
      settled.local_storage,
      area(&[("mode", "dark"), ("step", "9")])
    );
    std::assert_eq!(settled.session_storage, area(&[("a", "2"), ("b", "3")]));
    std::assert_eq!(settled.cookies, jar(&[("x", "2"), ("y", "3")]));
    std::assert_eq!(settled.location, location);
  }
}
