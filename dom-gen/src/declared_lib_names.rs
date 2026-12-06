//! `declared_lib_names`: the type names a generated table holds, in the order lib.dom.d.ts first declares them.
//!
//! Every interface and type alias of the file, apart from the spellings the core's `DomInterface` already has by
//! hand. An interface re-opened later is placed at its first declaration.
//!
//! Revision History
//! - 2026-11-21T01:08:15Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The type names of `dom` that are not in `hand`, by first declaring line (then by name).
pub fn declared_lib_names(
  dom: &crate::declarations::Declarations,
  hand: &std::collections::BTreeSet<std::string::String>,
) -> std::vec::Vec<std::string::String> {
  let mut declared: std::vec::Vec<(u32, &std::string::String)> = dom
    .interfaces
    .iter()
    .map(|(name, interface)| {
      (
        interface.lines.iter().copied().min().unwrap_or_default(),
        name,
      )
    })
    .chain(
      dom
        .type_aliases
        .iter()
        .map(|(name, alias)| (alias.line, name)),
    )
    .filter(|(_, name)| !hand.contains(*name))
    .collect();
  declared.sort();
  declared.into_iter().map(|(_, name)| name.clone()).collect()
}

#[cfg(test)]
mod tests {
  #[test]
  fn names_come_in_first_declaration_order_without_the_hand_ones() {
    // Test: `interface B`, `type A`, `interface C`, then B re-opened and `interface Hand`: the order is B, A, C (B at
    // its first line, not its re-opening), and the hand spelling is left out.
    // Justification: this order seeds the append-only ledger, so a re-opened interface must not move, and a name the
    // core spells by hand must not get a second, generated variant.
    match crate::parse_declarations::parse_declarations(
      "interface B {}\ntype A = string;\ninterface C {}\ninterface B { x: string; }\ninterface Hand {}\n",
    ) {
      std::result::Result::Ok(dom) => std::assert_eq!(
        super::declared_lib_names(
          &dom,
          &std::collections::BTreeSet::from([std::string::String::from("Hand")])
        ),
        ["B", "A", "C"]
      ),
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }
}
