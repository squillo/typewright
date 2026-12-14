//! `distinct_names`: whether no two names of a list are the same. A `const fn`, so that `module_contract!` refuses two
//! listed exports of one name, and `record_keys!` two keys of one name, when their crate is checked.
//!
//! Revision History
//! - 2026-12-14T15:00:01Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW.

/// Whether the names of `entries`, each the first of its pair, are pairwise distinct. A contract's exports are passed
/// with `()` beside each name; a key set's keys with the key beside its name.
pub(crate) const fn distinct_names<K>(entries: &[(&str, K)]) -> bool {
  let mut later = 1;
  while later < entries.len() {
    let mut earlier = 0;
    while earlier < later {
      if crate::rust::same_text::same_text(entries[earlier].0, entries[later].0) {
        return false;
      }
      earlier += 1;
    }
    later += 1;
  }
  true
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_list_with_one_name_twice_anywhere_is_refused() {
    // Test: no names, one name, and `a, b, c` pass, and so do `a, ab`, a name and a longer one it begins; `a, b, c` with
    // any two of the three positions holding one name is refused.
    // Justification: a contract that lists two exports of one name types its namespace with one member twice, and a
    // key set with two keys of one name declares an object literal that holds one key twice (TS1117), the later value
    // replacing the earlier; every pair of positions must be compared, the adjacent and the distant ones.
    std::assert!(super::distinct_names::<()>(&[]));
    std::assert!(super::distinct_names(&[("a", ())]));
    std::assert!(super::distinct_names(&[("a", ()), ("b", ()), ("c", ())]));
    std::assert!(super::distinct_names(&[("a", ()), ("ab", ())]));
    for names in [["a", "a", "c"], ["a", "b", "a"], ["a", "b", "b"]] {
      std::assert!(
        !super::distinct_names(&names.map(|name| (name, ()))),
        "{names:?}"
      );
    }
  }
}
