//! `lib_name_order`: the append-only order of the generated variants.
//!
//! The ledger `dom-gen/lib-names.txt` lists one name per line (a line starting with `#` is a comment). TypeScript
//! inserts new names mid-file, so the variants' order cannot be the file's: it is the ledger's, and a name the file
//! declares that the ledger lacks is appended, in declaration order. A ledger name the file no longer declares, or a
//! name listed twice, is refused: a variant is never removed or moved without a ruling.
//!
//! Revision History
//! - 2026-11-21T01:08:15Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The ledger `existing` with every name of `declared` it lacks appended, in `declared` order.
pub fn lib_name_order(
  existing: &str,
  declared: &[std::string::String],
) -> std::result::Result<std::vec::Vec<std::string::String>, crate::dom_gen_error::DomGenError> {
  let refused = |reason: std::string::String| crate::dom_gen_error::DomGenError::Order { reason };
  let mut order: std::vec::Vec<std::string::String> = std::vec::Vec::new();
  for name in existing
    .lines()
    .map(str::trim)
    .filter(|line| !line.is_empty() && !line.starts_with('#'))
  {
    if !declared.iter().any(|known| known == name) {
      return std::result::Result::Err(refused(std::format!(
        "`{name}` is not a generated type name of lib.dom.d.ts"
      )));
    }
    if order.iter().any(|listed| listed == name) {
      return std::result::Result::Err(refused(std::format!("`{name}` is listed twice")));
    }
    order.push(std::string::String::from(name));
  }
  for name in declared {
    if !order.contains(name) {
      order.push(name.clone());
    }
  }
  std::result::Result::Ok(order)
}

#[cfg(test)]
mod tests {
  fn names(names: &[&str]) -> std::vec::Vec<std::string::String> {
    names
      .iter()
      .map(|name| std::string::String::from(*name))
      .collect()
  }

  #[test]
  fn the_ledger_keeps_its_order_and_gains_new_names_at_the_end() {
    // Test: a ledger `C, A` (with a comment and a blank line) over the declared `A, B, C, D` gives `C, A, B, D`; an
    // empty ledger gives the declared order.
    // Justification: a variant's position must never move when TypeScript inserts a name before it, so old names
    // keep the ledger's order and only new ones are appended.
    std::assert_eq!(
      super::lib_name_order("# order\nC\n\n  A  \n", &names(&["A", "B", "C", "D"])),
      std::result::Result::Ok(names(&["C", "A", "B", "D"]))
    );
    std::assert_eq!(
      super::lib_name_order("", &names(&["A", "B"])),
      std::result::Result::Ok(names(&["A", "B"]))
    );
  }

  #[test]
  fn a_stale_or_repeated_name_is_refused() {
    // Test: a ledger naming `Gone`, which the file does not declare, and a ledger naming `A` twice are each refused.
    // Justification: dropping a stale name would remove a variant a consumer may name, and a repeated one would emit
    // two variants of one spelling; both need a person, not a silent fix.
    std::assert_eq!(
      super::lib_name_order("A\nGone\n", &names(&["A"])),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Order {
        reason: std::string::String::from("`Gone` is not a generated type name of lib.dom.d.ts")
      })
    );
    std::assert_eq!(
      super::lib_name_order("A\nA\n", &names(&["A"])),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Order {
        reason: std::string::String::from("`A` is listed twice")
      })
    );
  }
}
