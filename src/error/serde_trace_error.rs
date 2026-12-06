//! Why a Rust type traced through its serde impl (`rust::serde_trace`) has no declaration in the data model: the
//! Rust front end's closed refusal set.
//!
//! The front end never guesses. A serde form the data model has no variant for (`u128`, `char`, bytes, the unit
//! type, a tuple, a fixed-length array, a map not keyed by strings, a unit or tuple struct, a tuple variant) is
//! `Unsupported`; a type serde-reflection cannot trace (untagged, internally or adjacently tagged, `flatten`, an
//! enum whose every variant was not traced, two types of one name) is `Trace`, carrying serde-reflection's own
//! reason; a serde name TypeScript cannot write is `Name` or `Print`.
//!
//! The enum is not behind the `serde-trace` feature: it names no serde-reflection type, so it is the same enum with
//! and without the feature (plan D12, no feature-gated variant).
//!
//! Revision History
//! - 2026-11-19T15:56:14Z @AI(typewright-v1, the Rust front end, on the owner's ruling "Trace its serde impl"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Why a traced Rust type was refused.
#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
pub enum SerdeTraceError {
  /// serde-reflection could not trace a type, or found the trace incomplete. `reason` is its own message, such as
  /// `Not supported: deserialize_any` for an untagged or internally tagged enum.
  #[error("serde-reflection could not trace the type: {reason}")]
  Trace {
    /// serde-reflection's message.
    reason: std::string::String,
  },
  /// A serde form the data model has no variant for, inside `container`.
  #[error("`{container}` holds {form}, which the data model has no form for")]
  Unsupported {
    /// The serde name of the type that holds the form.
    container: std::string::String,
    /// The form, such as `u128` or `a tuple variant`.
    form: &'static str,
  },
  /// A serde name (of a field or a variant tag) that is not a TypeScript name.
  #[error("`{name}` is not a TypeScript name: {refusal}")]
  Name {
    /// The serde name.
    name: std::string::String,
    /// Why the one identifier check refused it.
    #[source]
    refusal: crate::error::ident_error::IdentError,
  },
  /// A type's serde name that another type already spells (a DOM interface such as `Event`, a keyword type, one of
  /// the generics the model spells itself); carried through unchanged.
  #[error(transparent)]
  Print(#[from] crate::error::print_error::PrintError),
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_refusal_names_what_was_refused() {
    // Test: `Unsupported` names the container and the form, and `Name` names the serde name and the identifier
    // check's reason.
    // Justification: the reader fixes the Rust type, so the message must say which type and which form.
    let unsupported = super::SerdeTraceError::Unsupported {
      container: std::string::String::from("Run"),
      form: "u128",
    };
    std::assert_eq!(
      unsupported.to_string(),
      "`Run` holds u128, which the data model has no form for"
    );
    let refusal = crate::domain::ts_module::member_name::MemberName::new("first-name").unwrap_err();
    let name = super::SerdeTraceError::Name {
      name: std::string::String::from("first-name"),
      refusal: refusal.clone(),
    };
    std::assert_eq!(
      name.to_string(),
      std::format!("`first-name` is not a TypeScript name: {refusal}")
    );
  }
}
