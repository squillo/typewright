//! `function_line`: the FnN revision line of a generated file whose members take or return functions.
//!
//! A generated file is altered by the FnN mechanism exactly when its items name an `FnN` marker, so the line is
//! derived from the items rather than kept by hand, as `assignable_line` is.
//!
//! Revision History
//! - 2026-11-22T22:19:00Z @AI(typewright-v1 TW-7 (c) FnN, on the owner's rulings "Exact type only", "Fn1 through Fn5 now", "Void returns only" and "Map structurally"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The revision line for a generated file holding `items`: the FnN line when they name `Fn0` to `Fn5`, else nothing.
pub fn function_line(items: &str) -> &'static str {
  if (0..=5).any(|arity| items.contains(&std::format!("crate::rust::fn{arity}::Fn{arity}<"))) {
    "//! - 2026-11-22T22:19:00Z @AI(typewright-v1 TW-7 (c) FnN, on the owner's rulings \"Exact type only\", \"Fn1 through Fn5 now\", \"Void returns only\" and \"Map structurally\"): its members take or return functions (`Fn0` to `Fn5`), generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_items_that_name_a_function_marker_get_the_line() {
    // Test: items naming `Fn0` or `Fn5` get the FnN line; items naming no function marker, and the empty items of a
    // marker without members, get nothing.
    // Justification: a file whose text the FnN mechanism did not change must keep its revision history, or every
    // generated file would claim an edit it never had.
    for items in [
      "fn on(&self) -> Ex<'s, crate::rust::fn0::Fn0<crate::rust::ts_void::TsVoid>>;",
      "V: Assignable<crate::rust::fn5::Fn5<A, B, C, D, E, crate::rust::ts_void::TsVoid>>",
    ] {
      std::assert!(
        super::function_line(items)
          .ends_with("its members take or return functions (`Fn0` to `Fn5`), generated.\n"),
        "{items}"
      );
    }
    std::assert_eq!(super::function_line("fn x(&self) -> S;"), "");
    std::assert_eq!(super::function_line(""), "");
  }
}
