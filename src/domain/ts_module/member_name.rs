//! `MemberName`: the checked name after a `.` in a member access, which may be a reserved word.
//!
//! JavaScript reads `promise.catch` and `element.default` with no complaint: the name after a `.`
//! is an IdentifierName, which admits the reserved words a binding may not be (ECMA-262
//! MemberExpression `. IdentifierName`). `JsIdent` is the one identifier check and is deliberately
//! narrower (a VALUE binding), so it refuses `catch`; `domain::vectors::global_path` names the fix
//! for a member that needs one as "a LAST-POSITION widening with its own type", and this is that
//! type. It is NOT a second validator: `new` asks `JsIdent::new` and reads its verdict, accepting
//! exactly the two refusals that are about binding (a reserved word, a restricted global) and
//! passing every refusal about the name's shape (empty, a bad first or later character) through
//! unchanged. The match is exhaustive over `IdentError`, so a new LAST-POSITION refusal there must
//! be classified here before the crate compiles.
//!
//! Language-neutral (Scott's F3): the Python printer (W5-HERMES) refuses its own keywords as
//! attribute names; nothing here is TypeScript-only.
//!
//! Revision History
//! - 2026-10-15T19:50:00Z @AI(PRD-875 M1A + M1B partial, the subset the first generated seam needs):
//!   NEW. `MemberName::new`, `as_str`, `Display`.
//! - 2026-10-23T13:35:21Z @AI(PRD-875-EXT TW-1): the package and every path in this file renamed squillo_tsgen -> typewright (name only; no behaviour change).

/// A name that may follow `.` in a member access: `JsIdent`'s shape, reserved words allowed.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MemberName {
  /// The name text, already checked.
  text: std::string::String,
}

impl MemberName {
  /// Checks `candidate` through the one identifier check and returns it as a member name, or the
  /// shape refusal that check gave.
  ///
  /// ```
  /// let name = typewright::domain::ts_module::member_name::MemberName::new("catch")?;
  /// std::assert_eq!(name.as_str(), "catch");
  /// std::assert!(typewright::domain::ts_module::member_name::MemberName::new("a-b").is_err());
  /// # std::result::Result::Ok::<(), typewright::error::ident_error::IdentError>(())
  /// ```
  pub fn new(
    candidate: &str,
  ) -> std::result::Result<MemberName, crate::error::ident_error::IdentError> {
    match crate::domain::js_literal::js_ident::JsIdent::new(candidate) {
      std::result::Result::Ok(ident) => std::result::Result::Ok(MemberName {
        text: std::string::String::from(ident.as_str()),
      }),
      std::result::Result::Err(
        crate::error::ident_error::IdentError::ReservedWord { .. }
        | crate::error::ident_error::IdentError::RestrictedGlobal { .. },
      ) => std::result::Result::Ok(MemberName {
        text: std::string::String::from(candidate),
      }),
      std::result::Result::Err(
        refusal @ (crate::error::ident_error::IdentError::Empty
        | crate::error::ident_error::IdentError::InvalidStart { .. }
        | crate::error::ident_error::IdentError::InvalidCharacter { .. }),
      ) => std::result::Result::Err(refusal),
    }
  }

  /// The name text.
  pub fn as_str(&self) -> &str {
    &self.text
  }
}

impl std::fmt::Display for MemberName {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter.write_str(&self.text)
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn binding_names_reserved_words_and_restricted_globals_are_member_names() {
    // Test: an ordinary name, the reserved words `catch`, `default` and `class`, and the restricted
    // global `NaN` each construct and print unchanged.
    // Justification: `promise.catch(…)` is the reason this type exists; a member named like a
    // restricted global is an ordinary property read.
    for name in ["play", "catch", "default", "class", "NaN", "$el", "_x9"] {
      std::assert_eq!(
        super::MemberName::new(name).map(|member| member.to_string()),
        std::result::Result::Ok(std::string::String::from(name))
      );
    }
  }

  #[test]
  fn shape_refusals_pass_through_unchanged() {
    // Test: empty, a bad first character and a bad later character are refused with exactly the
    // refusal `JsIdent` gives.
    // Justification: one identifier check; this type only reclassifies the binding refusals.
    for name in ["", "9lives", "a-b", "a.b", "a<b", "caf\u{e9}"] {
      let refusal = match crate::domain::js_literal::js_ident::JsIdent::new(name) {
        std::result::Result::Ok(_) => std::panic!("{name:?} must be refused"),
        std::result::Result::Err(refusal) => refusal,
      };
      std::assert_eq!(
        super::MemberName::new(name),
        std::result::Result::Err(refusal)
      );
    }
  }
}
