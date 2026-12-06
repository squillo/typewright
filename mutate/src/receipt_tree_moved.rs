//! `receipt_tree_moved`: whether the cargo roots measured at the start of a check are still the roots at its end.
//!
//! A check has a WINDOW, not a timestamp (the design book ch15 §320, §119): a verdict read off a tree that moved while
//! it was being measured is about a tree that no longer exists. This wraps `changed_roots` (the one comparison the
//! runner already uses) over the (name, key) pairs `measure_receipt_facts` returns, and says so as the typed
//! problem that exits 5. A root present in only one of the two lists counts as moved, as in `changed_roots`.
//!
//! Revision History
//! - 2026-11-06T19:46:25Z @AI(typewright-v1 P14 phase 5, lane L3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `TreeMoved` naming the roots whose hash differs between `before` and `after`, or nothing if none does.
pub fn receipt_tree_moved(
  before: &[(std::string::String, crate::key::Key)],
  after: &[(std::string::String, crate::key::Key)],
) -> std::option::Option<crate::receipt_problem::ReceiptProblem> {
  let roots = crate::changed_roots::changed_roots(before, after);
  (!roots.is_empty()).then_some(crate::receipt_problem::ReceiptProblem::TreeMoved { roots })
}

#[cfg(test)]
mod tests {
  fn root(name: &str, seed: &str) -> (std::string::String, crate::key::Key) {
    (name.to_string(), crate::key::Key::of(seed.as_bytes()))
  }

  fn moved(names: &[&str]) -> std::option::Option<crate::receipt_problem::ReceiptProblem> {
    std::option::Option::Some(crate::receipt_problem::ReceiptProblem::TreeMoved {
      roots: names.iter().map(|name| name.to_string()).collect(),
    })
  }

  #[test]
  fn two_equal_root_lists_have_not_moved() {
    // Test: the same two roots twice give nothing; the same roots in the other order give nothing; two empty
    // lists give nothing.
    // Justification: a still tree must never be reported as moved, or every check would be withheld; the order a
    // measurement lists its roots in is not a change to them.
    let before = [root(".", "a"), root("mutate", "b")];
    std::assert_eq!(
      super::receipt_tree_moved(&before, &before),
      std::option::Option::None
    );
    std::assert_eq!(
      super::receipt_tree_moved(&before, &[root("mutate", "b"), root(".", "a")]),
      std::option::Option::None
    );
    std::assert_eq!(
      super::receipt_tree_moved(&[], &[]),
      std::option::Option::None
    );
  }

  #[test]
  fn a_root_whose_hash_differs_is_named_in_the_tree_moved_problem() {
    // Test: changing the hash of `mutate` alone gives `TreeMoved` naming just `mutate`; changing both roots names
    // both, in the order of the first list.
    // Justification: the exit-5 message tells the author WHICH root moved under the check; naming none, or all,
    // would send them looking in the wrong tree.
    let before = [root(".", "a"), root("mutate", "b")];
    std::assert_eq!(
      super::receipt_tree_moved(&before, &[root(".", "a"), root("mutate", "CHANGED")]),
      moved(&["mutate"])
    );
    std::assert_eq!(
      super::receipt_tree_moved(&before, &[root("mutate", "X"), root(".", "Y")]),
      moved(&[".", "mutate"])
    );
  }

  #[test]
  fn a_root_present_in_only_one_list_counts_as_moved() {
    // Test: a root missing from the second list is named; a root only the second list has is named; one root
    // against none is named, whichever side it is on.
    // Justification: a root that vanished or arrived during the check is as much a moved tree as an edit
    // (`changed_roots` counts it so); a zip over the two lists would stop at the shorter and miss it.
    let before = [root(".", "a"), root("mutate", "b")];
    std::assert_eq!(
      super::receipt_tree_moved(&before, &[root(".", "a")]),
      moved(&["mutate"])
    );
    std::assert_eq!(
      super::receipt_tree_moved(&[root(".", "a")], &before),
      moved(&["mutate"])
    );
    std::assert_eq!(
      super::receipt_tree_moved(&[], &[root("mutate", "b")]),
      moved(&["mutate"])
    );
    std::assert_eq!(
      super::receipt_tree_moved(&[root("mutate", "b")], &[]),
      moved(&["mutate"])
    );
  }
}
