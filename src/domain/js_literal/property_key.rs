//! `check_property_key`: the one rule for which object-literal keys the generator may print.
//!
//! In an object literal, a `key: value` entry whose key is not computed and whose name is exactly
//! `__proto__` creates no property: it sets the new object's prototype, so the entry is silently
//! lost, and a second such entry is an early SyntaxError (ECMA-262 §13.2.5.5
//! PropertyDefinitionEvaluation and §13.2.5.1 Early Errors, Object Initializer, the two numbers Boa
//! 0.21.1 quotes from the spec at `boa_engine` `builtins/json/mod.rs:107` and `:104`). Boa 0.21.1
//! does both: its bytecompiler emits a prototype set for a literal key named `__proto__`
//! (`boa_engine` `bytecompiler/expression/object_literal.rs:31`) and its parser refuses a duplicate
//! (`boa_parser` `parser/expression/primary/object_initializer/mod.rs:133`).
//!
//! The rule is about the key's NAME, so it covers every non-computed spelling of the key alike: a
//! string-literal key (`"__proto__"`, `'__proto__'`), the form `object_body` prints, and an
//! identifier key (`__proto__`), a form M1A's object-literal node can print from a `JsIdent`, which
//! accepts the name because it is a valid value binding. This is the refusal's one home:
//! `object_body` calls it, and M1A's object-literal node calls it for every `key: value` entry it
//! prints, whatever the key's form, rather than spelling the name again. The name is matched
//! exactly; a case variant or a longer name is an ordinary property.
//!
//! Revision History
//! - 2026-10-15T08:14:00Z @AI(typewright-v1 W0-A review fix, round 2): NEW. The `__proto__` refusal moved
//!   out of `object_body` into this public leaf, so a second object-literal printer calls it instead
//!   of copying it.
//! - 2026-10-15T08:45:00Z @AI(typewright-v1 W0-A review fix, round 3): PropertyDefinitionEvaluation is
//!   ECMA-262 §13.2.5.5 (this said §13.2.5.6), checked against the spec numbers Boa 0.21.1 quotes
//!   at `builtins/json/mod.rs:104` and `:107`. Docs only.
//! - 2026-10-23T13:35:21Z @AI(typewright-v1 TW-1): the package and every path in this file renamed the predecessor generator -> typewright (name only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The one key name an object literal's `key: value` entry does not turn into an own property.
const PROTO_KEY: &str = "__proto__";

/// Refuses `key` as the name of the `entry`-th `key: value` entry of an object literal when it is
/// exactly `__proto__`, whether the printer writes it as a string literal or as an identifier.
///
/// ```
/// std::assert!(typewright::domain::js_literal::property_key::check_property_key("mode", 0).is_ok());
/// std::assert_eq!(
///   typewright::domain::js_literal::property_key::check_property_key("__proto__", 3),
///   std::result::Result::Err(typewright::error::print_error::PrintError::ProtoKey { entry: 3 })
/// );
/// ```
pub fn check_property_key(
  key: &str,
  entry: usize,
) -> std::result::Result<(), crate::error::print_error::PrintError> {
  if key == PROTO_KEY {
    return std::result::Result::Err(crate::error::print_error::PrintError::ProtoKey { entry });
  }
  std::result::Result::Ok(())
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_the_exact_proto_name_is_refused_with_its_entry() {
    // Test: `__proto__` is refused carrying the entry index it was given; a case variant, a longer
    // name, a shorter name and the empty name pass.
    // Justification: the exact name loses its entry in every engine, whatever the key's spelling;
    // refusing more would refuse valid keys.
    std::assert_eq!(
      super::check_property_key("__proto__", 5),
      std::result::Result::Err(crate::error::print_error::PrintError::ProtoKey { entry: 5 })
    );
    for allowed in ["__PROTO__", "__proto__x", "_proto__", "proto", ""] {
      std::assert_eq!(
        super::check_property_key(allowed, 0),
        std::result::Result::Ok(())
      );
    }
  }
}
