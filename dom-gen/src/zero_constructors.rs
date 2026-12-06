//! `ZERO_CONSTRUCTORS`: the classes whose constructor may be called with no argument.
//!
//! A construct signature that takes nothing, or whose every parameter is optional, still builds a value from nothing
//! but the platform's defaults, and many of lib.dom.d.ts's `new()` signatures have no WebIDL constructor behind them
//! at all. So a width of zero is refused for every class unless this list names it, and an entry is added only when
//! the class's WebIDL declares `constructor()` and the owner has ruled that it may be called (the owner's ruling on the TW-7
//! generation plan: zero-argument `new()` is excluded unless a WebIDL-cited allowlist names it). The rule holds even
//! when zero is reached through optional slots. No entry has been ruled yet, so the list is empty.
//!
//! Revision History
//! - 2026-11-29T21:35:05Z @AI(typewright-v1 TW-7 overloads slice 2, on the owner's ruling "Checked args to Block::construct (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The lib names of the classes whose zero-width constructor is generated, each with a WebIDL `constructor()`.
pub const ZERO_CONSTRUCTORS: &[&str] = &[];

#[cfg(test)]
mod tests {
  #[test]
  fn no_class_is_constructed_from_nothing_until_one_is_ruled() {
    // Test: the allowlist names no class.
    // Justification: an entry makes `Class::new_0()` public, which needs the WebIDL citation and the owner's ruling;
    // an entry added by accident would open a constructor no one reviewed.
    let none: &[&str] = &[];
    std::assert_eq!(super::ZERO_CONSTRUCTORS, none);
  }
}
