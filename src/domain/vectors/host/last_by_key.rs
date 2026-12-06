//! `last_by_key`: the last-write-wins rule a seeded host area applies, in one place.
//!
//! A host area a session seeds as an ordered list (a storage area, the cookie jar) is applied in
//! list order, as the script-visible writes would apply it (`setItem`, a `document.cookie`
//! assignment), so a repeated key holds the LAST value written. `StorageSeed::get` and
//! `CookieJar::get` both answer through this function, and `settled_by_key` builds the settled form
//! from it, so no type and no executor decides the rule again.
//!
//! Revision History
//! - 2026-10-15T08:14:00Z @AI(typewright-v1 W0-A review fix, round 2): NEW. Shared by `StorageSeed` and
//!   `CookieJar`, so mirroring the storage rule onto the cookie jar mints no twin.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The LAST item in `items` whose key, as `key_of` reads it, equals `key`: the one a run of writes
/// applied in slice order leaves.
pub fn last_by_key<'items, T, F>(
  items: &'items [T],
  key: &str,
  key_of: F,
) -> std::option::Option<&'items T>
where
  F: Fn(&T) -> &str,
{
  items.iter().rev().find(|item| key_of(*item) == key)
}

#[cfg(test)]
mod tests {
  /// Three writes in order; `step` is written twice.
  const ROWS: [(&str, &str); 3] = [("step", "2"), ("mode", "dark"), ("step", "9")];

  /// A row's key: its first half.
  fn key_of<'row>(row: &'row (&'static str, &'static str)) -> &'row str {
    row.0
  }

  #[test]
  fn the_last_item_with_the_key_wins() {
    // Test: a repeated key answers its last item, a single key its only item, an absent key nothing.
    // Justification: a seed applied in order leaves the last write; every executor must agree.
    std::assert_eq!(
      super::last_by_key(&ROWS, "step", key_of),
      std::option::Option::Some(&("step", "9"))
    );
    std::assert_eq!(
      super::last_by_key(&ROWS, "mode", key_of),
      std::option::Option::Some(&("mode", "dark"))
    );
    std::assert_eq!(
      super::last_by_key(&ROWS, "absent", key_of),
      std::option::Option::None
    );
  }
}
