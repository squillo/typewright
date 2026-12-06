//! `union_of`: the members of a union, nested to the right so the printer writes them flat (`A | B | C`).
//!
//! Revision History
//! - 2026-11-19T13:51:00Z @AI(typewright-v1, the data model, on the owner's ruling "One Rust-semantic core"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `first | second | …`, nested to the right; `None` when there is no member.
pub(crate) fn union_of(
  members: std::vec::Vec<crate::domain::ts_module::types::TsType>,
) -> std::option::Option<crate::domain::ts_module::types::TsType> {
  members
    .into_iter()
    .rev()
    .reduce(|right, left| crate::domain::ts_module::types::TsType::union(left, right))
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_union_nests_to_the_right_and_keeps_its_order() {
    // Test: no member is no union, one member is itself, and three members nest to the right in their order.
    // Justification: the printer writes a right-nested union flat and a left-nested one in parentheses, so the
    // nesting decides the text, and the order is the declaration's.
    let named = |text: &str| {
      crate::domain::ts_module::types::TsType::StringLiteral(std::string::String::from(text))
    };
    std::assert_eq!(
      super::union_of(std::vec::Vec::new()),
      std::option::Option::None
    );
    std::assert_eq!(
      super::union_of(std::vec![named("a")]),
      std::option::Option::Some(named("a"))
    );
    std::assert_eq!(
      super::union_of(std::vec![named("a"), named("b"), named("c")]),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::union(
        named("a"),
        crate::domain::ts_module::types::TsType::union(named("b"), named("c"))
      ))
    );
  }
}
