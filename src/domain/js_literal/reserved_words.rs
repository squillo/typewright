//! The words a generated JavaScript binding may never be: one closed list.
//!
//! Generated code may run as a module, and modules are always strict, so the list is the
//! strict-mode one (ECMA-262 ReservedWord, plus the strict-mode future reserved words and the two
//! names strict mode forbids as bindings). Contextual keywords that are ordinary identifiers in
//! every position a generator binds (`async`, `of`, `get`, `set`, `from`, `as`, `type`) are NOT
//! here: refusing them would refuse valid names. The three non-configurable globals a classic script
//! cannot declare (`undefined`, `NaN`, `Infinity`) are not reserved words; they are their own list,
//! `restricted_globals`, with their own refusal. Python's keywords are not here either; the Python
//! printer (`domain::py_module`, W5-HERMES) owns its own refusal set.
//!
//! `JsIdent`'s check is the one reader of this list (an exact, case-sensitive match, as
//! JavaScript's own is), so there is no second predicate to drift from it.
//!
//! Not a twin of `a consumer editor`'s `is_reserved_keyword` (`a consumer's view code
//! rename_resolver.rs`): that is a deliberately partial cross-language set for an editor rename
//! prompt, a different contract with a different consumer.
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(typewright-v1 W0-A): NEW. 48 words in three groups; `is_reserved`.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): one item per file: the predicate
//!   `is_reserved` is gone (its one caller, `JsIdent`'s check, reads the list directly); the three
//!   restricted globals live in `restricted_globals`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Every word a generated binding is refused as, in three groups: the ReservedWord keywords and
/// literals, the strict-mode future reserved words, and the two restricted strict-mode bindings.
pub const RESERVED_WORDS: [&str; 48] = [
  // ECMA-262 ReservedWord: keywords and the three literal words.
  "await",
  "break",
  "case",
  "catch",
  "class",
  "const",
  "continue",
  "debugger",
  "default",
  "delete",
  "do",
  "else",
  "enum",
  "export",
  "extends",
  "false",
  "finally",
  "for",
  "function",
  "if",
  "import",
  "in",
  "instanceof",
  "new",
  "null",
  "return",
  "super",
  "switch",
  "this",
  "throw",
  "true",
  "try",
  "typeof",
  "var",
  "void",
  "while",
  "with",
  "yield",
  // Reserved in strict-mode code only (every module is strict-mode code).
  "implements",
  "interface",
  "let",
  "package",
  "private",
  "protected",
  "public",
  "static",
  // Not reserved words, but strict mode forbids binding them.
  "arguments",
  "eval",
];

#[cfg(test)]
mod tests {
  #[test]
  fn each_group_is_listed() {
    // Test: one word from each group is in the list.
    // Justification: a missing group would let a strict-mode SyntaxError through as a valid name.
    for word in ["class", "null", "let", "eval"] {
      std::assert!(
        super::RESERVED_WORDS.contains(&word),
        "{word} must be reserved"
      );
    }
  }

  #[test]
  fn contextual_keywords_and_case_variants_are_not_listed() {
    // Test: contextual keywords and a capitalised keyword are not in the list.
    // Justification: over-refusal blocks valid generated names; JavaScript matching is case-sensitive.
    for word in ["async", "of", "get", "set", "from", "as", "type", "Class"] {
      std::assert!(
        !super::RESERVED_WORDS.contains(&word),
        "{word} must not be reserved"
      );
    }
  }

  #[test]
  fn the_list_has_no_duplicates() {
    // Test: every entry is distinct.
    // Justification: a duplicate hides a count error in the array length and suggests a missing word.
    for (index, word) in super::RESERVED_WORDS.iter().enumerate() {
      std::assert!(
        !super::RESERVED_WORDS[index + 1..].contains(word),
        "{word} is listed twice"
      );
    }
  }
}
