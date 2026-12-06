//! `settled_by_key`: the one comparable form of a seeded host area, in one place.
//!
//! An area a session seeds as an ordered list (a storage area, the cookie jar) is reported, as a
//! run leaves it, in a form every executor produces identically: one item per key, the item
//! `last_by_key` answers for that key (the last write wins), in ascending key order (byte order).
//! The order is the core's, never an executor's, because the order a host itself keeps is not
//! comparable across executors (Web Storage's key order is user-agent defined; a cookie jar's
//! order depends on how a host replaces a cookie). `StorageSeed::settled` and
//! `CookieJar::settled` both build through this function.
//!
//! Revision History
//! - 2026-10-15T08:14:00Z @AI(typewright-v1 W0-A review fix, round 2): NEW. Shared by `StorageSeed` and
//!   `CookieJar`, so mirroring the storage rule onto the cookie jar mints no twin.
//! - 2026-10-23T14:18:34Z @AI(typewright-v1 production readiness): `map(&key_of)` instead of a redundant closure (clippy::redundant_closure); same behaviour.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One item per key of `items`, as `key_of` reads keys: the last item written for that key, in
/// ascending key order.
pub fn settled_by_key<T, F>(items: &[T], key_of: F) -> std::vec::Vec<T>
where
  T: Clone,
  F: Fn(&T) -> &str,
{
  let mut keys: std::vec::Vec<&str> = items.iter().map(&key_of).collect();
  keys.sort_unstable();
  keys.dedup();
  keys
    .into_iter()
    .filter_map(|key| {
      crate::domain::vectors::host::last_by_key::last_by_key(items, key, &key_of).cloned()
    })
    .collect()
}

#[cfg(test)]
mod tests {
  /// Four writes in order; `step` is written twice, and the keys are not in key order.
  const ROWS: [(&str, &str); 4] = [("step", "2"), ("mode", "dark"), ("step", "9"), ("a", "1")];

  /// A row's key: its first half.
  fn key_of<'row>(row: &'row (&'static str, &'static str)) -> &'row str {
    row.0
  }

  #[test]
  fn one_item_per_key_holding_the_last_write_in_key_order() {
    // Test: the repeated key collapses to its last write; the result is in ascending key order
    // whatever the write order; an empty list settles to nothing.
    // Justification: two executors are compared on this form, so it may depend only on the writes.
    std::assert_eq!(
      super::settled_by_key(&ROWS, key_of),
      std::vec![("a", "1"), ("mode", "dark"), ("step", "9")]
    );
    let none: [(&str, &str); 0] = [];
    std::assert!(super::settled_by_key(&none, key_of).is_empty());
  }
}
