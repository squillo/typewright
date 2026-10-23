//! Why a typed script could not be built: the typed layer's closed refusal set.
//!
//! Every way the typed builders refuse is a variant here, and each `Display` message names the
//! candidate and the fix, because a refusal a caller cannot act on is a refusal that gets unwrapped.
//! An identifier refusal is carried through unchanged (`Ident`), so the typed layer adds no second
//! spelling of it. No `Other` arm: a new refusal is a LAST-POSITION variant (SQUILLO_BOOK ch15 §172).
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW. The typed layer's refusals: an identifier
//!   refusal, a re-declared name, an out-of-scope name and an unannotatable type.

/// Why a typed builder refused to build.
#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
pub enum BuildError {
  /// A name or member name was refused by the identifier area; carried through unchanged.
  #[error(transparent)]
  Ident(#[from] crate::error::ident_error::IdentError),
  /// The name is already declared in a visible scope. A typed script never re-declares or shadows a
  /// name: renaming silently would change the printed bytes.
  #[error(
    "name {ident:?} is already declared in a visible scope: a typed script never re-declares or \
     shadows a name; choose another"
  )]
  Redeclared {
    /// The name as given.
    ident: std::string::String,
  },
  /// The name is not in scope: it was never declared in an enclosing scope, or it escaped the scope
  /// that declared it.
  #[error(
    "name {ident:?} is not in scope here: it was never declared in an enclosing scope, or it \
     escaped the scope that declared it"
  )]
  OutOfScope {
    /// The name as printed.
    ident: std::string::String,
  },
  /// A binding needs a type annotation and the type has no TypeScript spelling in the model yet.
  #[error(
    "the type of {ident:?} has no TypeScript spelling in the model yet, so it cannot be \
     annotated: add the type to `TsType` (a LAST-POSITION variant) or restructure the script"
  )]
  Unannotatable {
    /// The binding that needed the annotation.
    ident: std::string::String,
  },
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_identifier_refusal_is_carried_through_unchanged() {
    // Test: `?` converts an `IdentError` into `BuildError::Ident` holding the same value.
    // Justification: the typed layer must not respell the identifier area's refusals.
    let refusal = crate::error::ident_error::IdentError::Empty;
    let built: super::BuildError = refusal.clone().into();
    std::assert_eq!(built, super::BuildError::Ident(refusal));
  }

  #[test]
  fn every_message_names_its_candidate() {
    // Test: the messages that carry a name quote it.
    // Justification: a refusal a caller cannot act on gets unwrapped.
    for refusal in [
      super::BuildError::Redeclared {
        ident: std::string::String::from("film"),
      },
      super::BuildError::OutOfScope {
        ident: std::string::String::from("film"),
      },
      super::BuildError::Unannotatable {
        ident: std::string::String::from("film"),
      },
    ] {
      std::assert!(refusal.to_string().contains("\"film\""), "{refusal}");
    }
  }
}
