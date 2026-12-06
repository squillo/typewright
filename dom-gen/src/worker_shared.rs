//! `worker_shared`: the interfaces lib.dom and lib.webworker both declare.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The interface names declared by both `dom` and `worker`.
pub fn worker_shared(
  dom: &crate::declarations::Declarations,
  worker: &crate::declarations::Declarations,
) -> std::collections::BTreeSet<std::string::String> {
  dom
    .interfaces
    .keys()
    .filter(|name| worker.interfaces.contains_key(*name))
    .cloned()
    .collect()
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_names_in_both_are_shared() {
    // Test: dom declares A and B, worker B and C (and a type alias A): only B is shared.
    // Justification: plan §4's `in_worker` fact is this set; a name in one file only must not be in it.
    let parse = |source: &str| match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(declarations) => declarations,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let shared = super::worker_shared(
      &parse("interface A {}\ninterface B {}\n"),
      &parse("interface B {}\ninterface C {}\ntype A = B;\n"),
    );
    std::assert_eq!(shared.into_iter().collect::<std::vec::Vec<_>>(), ["B"]);
  }
}
