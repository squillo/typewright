//! The global properties a generated binding may never shadow: one closed list.
//!
//! `undefined`, `NaN` and `Infinity` are properties of the global object that are neither writable
//! nor configurable. In a CLASSIC script a top-level `let`, `const` or `class` of one of them throws
//! a SyntaxError before the script runs (ECMA-262 GlobalDeclarationInstantiation asks
//! `HasRestrictedGlobalProperty`; Boa 0.21.1 does it in `bytecompiler/declarations.rs`, the step
//! commented "Let hasRestrictedGlobal be ? env.HasRestrictedGlobalProperty(name)"), and a top-level
//! `function` of one throws a TypeError. They are not reserved words, so they are a list of their
//! own with a refusal of their own (`IdentError::RestrictedGlobal`): a generated name is refused
//! here in every position, because the generator prints classic scripts as well as modules.
//! `globalThis` is configurable and is not here.
//!
//! Revision History
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): NEW. Three names.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The non-configurable, non-writable value properties of the global object.
pub const RESTRICTED_GLOBALS: [&str; 3] = ["undefined", "NaN", "Infinity"];

#[cfg(test)]
mod tests {
  #[test]
  fn the_three_globals_are_listed_and_are_not_reserved_words() {
    // Test: the list holds exactly the three names, none of them a reserved word.
    // Justification: the two refusals must stay distinct so each message says which rule broke.
    std::assert_eq!(super::RESTRICTED_GLOBALS, ["undefined", "NaN", "Infinity"]);
    for name in super::RESTRICTED_GLOBALS {
      std::assert!(
        !crate::domain::js_literal::reserved_words::RESERVED_WORDS.contains(&name),
        "{name} is a restricted global, not a reserved word"
      );
    }
    std::assert!(!super::RESTRICTED_GLOBALS.contains(&"globalThis"));
  }
}
