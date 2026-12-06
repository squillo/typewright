//! `StorageSeed`: the contents of one Web Storage area, as a session seeds it and as a run leaves it.
//!
//! An ordered list rather than a map (typewright-v1 plan D11: no map iteration whose order reaches an
//! output; `domain::vectors::json_member_order` is the one sorted walk of a `serde_json::Map`). A
//! session's seed is applied in list order, as `setItem` calls, so a repeated key holds the LAST
//! value written (Web Storage's own rule). `get` is that rule for an area: every executor, whether
//! it replays the seed through `setItem` (Chrome, WebKit) or answers from it directly (Boa), sees
//! the same value. The rule itself is `last_by_key`, which `CookieJar::get` shares, and the
//! settled form is `settled_by_key`, which `CookieJar::settled` shares.
//!
//! The area a run leaves is reported in `settled()` form: one entry per key, the last value
//! written, in ascending key order (byte order). Executors report `HostEnv::settled()`, which
//! settles each area through this function, and a vector's expected host is compared through that
//! same function. The order is the core's, never the executor's, because Web Storage's key order is
//! user-agent defined (WHATWG HTML, `key(n)`), so two browsers' insertion orders are not
//! comparable.
//!
//! Revision History
//! - 2026-10-15T02:30:00Z @AI(typewright-v1 W0-A): NEW. `entries`, `empty`, `get`.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): `get` is LAST-wins (the order `setItem`
//!   applies a seed in), and `settled` is the one comparable form of an area (one entry per key, the
//!   last value, ascending key order).
//! - 2026-10-15T08:14:00Z @AI(typewright-v1 W0-A review fix, round 2): the D11 clause restated (no map
//!   iteration whose order reaches an output; it had said "no map iteration in `domain/`", which
//!   `json_member_order` made false). `get` and `settled` delegate to the shared `last_by_key` and
//!   `settled_by_key`, which `CookieJar` uses too (one home for the rule); behavior and tests
//!   unchanged.
//! - 2026-10-15T08:45:00Z @AI(typewright-v1 W0-A review fix, round 3): executors report
//!   `HostEnv::settled()`, which settles each area through `settled`, and a vector's expected host
//!   is compared through that same function. Docs only.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One storage area's entries, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageSeed {
  /// The entries, in the order they are applied (as a seed) or as `settled` orders them (as a
  /// reported area).
  pub entries: std::vec::Vec<crate::domain::vectors::host::storage_entry::StorageEntry>,
}

impl StorageSeed {
  /// An area with no entries.
  pub fn empty() -> StorageSeed {
    StorageSeed {
      entries: std::vec::Vec::new(),
    }
  }

  /// The value the area holds under `key` once the seed is applied in order: the LAST entry with
  /// that key, as Web Storage's `setItem` leaves it.
  pub fn get(&self, key: &str) -> std::option::Option<&str> {
    crate::domain::vectors::host::last_by_key::last_by_key(&self.entries, key, |entry| {
      entry.key.as_str()
    })
    .map(|entry| entry.value.as_str())
  }

  /// The area this seed leaves when applied in order: one entry per key holding the last value
  /// written, in ascending key order. The one comparable form of an area.
  pub fn settled(&self) -> StorageSeed {
    StorageSeed {
      entries: crate::domain::vectors::host::settled_by_key::settled_by_key(
        &self.entries,
        |entry| entry.key.as_str(),
      ),
    }
  }
}

#[cfg(test)]
mod tests {
  fn entry(key: &str, value: &str) -> crate::domain::vectors::host::storage_entry::StorageEntry {
    crate::domain::vectors::host::storage_entry::StorageEntry {
      key: std::string::String::from(key),
      value: std::string::String::from(value),
    }
  }

  fn seed() -> super::StorageSeed {
    super::StorageSeed {
      entries: std::vec![
        entry("step", "2"),
        entry("mode", "dark"),
        entry("step", "9")
      ],
    }
  }

  #[test]
  fn get_finds_the_last_entry_with_the_key() {
    // Test: a present key, an absent key, and a repeated key (the last write wins).
    // Justification: an executor that replays the seed through `setItem` ends with the last value,
    // so every executor must answer it.
    let seed = seed();
    std::assert_eq!(seed.get("step"), std::option::Option::Some("9"));
    std::assert_eq!(seed.get("mode"), std::option::Option::Some("dark"));
    std::assert_eq!(seed.get("absent"), std::option::Option::None);
  }

  #[test]
  fn settled_keeps_one_entry_per_key_in_key_order() {
    // Test: the repeated key collapses to its last value; the result is in ascending key order
    // whatever the seed's order.
    // Justification: two executors are compared on this form; Web Storage's own key order is
    // user-agent defined, so it cannot be the comparison.
    std::assert_eq!(
      seed().settled(),
      super::StorageSeed {
        entries: std::vec![entry("mode", "dark"), entry("step", "9")],
      }
    );
    std::assert_eq!(
      super::StorageSeed::empty().settled(),
      super::StorageSeed::empty()
    );
  }

  #[test]
  fn an_empty_area_holds_nothing() {
    // Test: `empty` has no entries and answers no key.
    // Justification: the default seed of a vector that does not touch storage.
    let seed = super::StorageSeed::empty();
    std::assert!(seed.entries.is_empty());
    std::assert_eq!(seed.get(""), std::option::Option::None);
  }
}
