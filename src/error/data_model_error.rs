//! Why a declaration of the data model (`domain::data_model`) has no TypeScript spelling: the data model's closed
//! refusal set.
//!
//! Every refusal here is a declaration Rust and N Lang refuse too (an enum of no variant, two variants or two
//! members of a closed set written alike, two fields of a struct variant with one name), so no front end can hand
//! one in from a program that compiles. Two
//! members of a record with one name are refused by the one interface check (`InterfaceDecl::new`) and carried
//! through as `Print`.
//!
//! Revision History
//! - 2026-11-19T13:51:00Z @AI(typewright-v1, the data model, on the owner's rulings "One Rust-semantic core", "Types now, code later" and "{ Ok: T } | { Err: E }"): NEW.
//! - 2026-11-19T15:30:47Z @AI(typewright-v1, the data model, for the Rust front end on the owner's ruling "Trace its serde impl"): `DuplicateVariantField`, appended last, returned for a struct variant (`DataVariant::Struct`).
//! - 2026-12-03T21:09:14Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Derive checking expressions from the data declarations.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Why a declaration of the data model was refused.
#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
pub enum DataModelError {
  /// An enum with no variant. TypeScript has no union of nothing, and no value of the type could be written.
  #[error("the enum `{name}` has no variant: give it one")]
  EmptyEnum {
    /// The enum's name.
    name: std::string::String,
  },
  /// Two variants of one enum written alike on the wire (a unit variant's text, or a newtype variant's tag). A
  /// reader could not tell them apart.
  #[error("the enum `{name}` has two variants written `{wire}`: rename one")]
  DuplicateVariant {
    /// The enum's name.
    name: std::string::String,
    /// The text both variants are written as.
    wire: std::string::String,
  },
  /// A closed set of strings with no member. TypeScript has no union of nothing.
  #[error("a closed set of strings has no member: give it one")]
  EmptyOneOf,
  /// A closed set of strings that names one string twice.
  #[error("a closed set of strings names `{text}` twice")]
  DuplicateInOneOf {
    /// The repeated string.
    text: std::string::String,
  },
  /// The declaration was refused when it was built for printing (two members of a record with one name); carried
  /// through unchanged.
  #[error(transparent)]
  Print(#[from] crate::error::print_error::PrintError),
  /// Two fields of one struct variant with one name. TypeScript refuses the object type (a duplicate identifier,
  /// TS2300), and a reader could not tell the fields apart. Appended last.
  #[error("the variant `{variant}` has two fields named `{field}`: rename one")]
  DuplicateVariantField {
    /// The variant's tag.
    variant: std::string::String,
    /// The repeated field name.
    field: std::string::String,
  },
  /// A decoder's name was refused by the identifier check; carried through unchanged. Appended last.
  #[error(transparent)]
  Ident(#[from] crate::error::ident_error::IdentError),
  /// A named decoder target whose declaration is unavailable.
  #[error("no decoder is printed for {form} yet")]
  NoDecoder {
    /// The missing form.
    form: &'static str,
  },
  /// Two different types whose decoders would have one name. Appended last.
  #[error("two types would both be decoded by `{name}`: rename the declaration")]
  DecoderClash {
    /// The decoder name both spell.
    name: std::string::String,
  },
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_print_refusal_is_carried_through_unchanged() {
    // Test: a printer refusal converts into `Print` and keeps its message.
    // Justification: a record's duplicate member is refused by the one interface check, and the reader must see
    // that check's message, not a second wording of it.
    let refusal = crate::error::print_error::PrintError::DuplicateTypeMember {
      name: std::string::String::from("id"),
    };
    let carried: super::DataModelError = refusal.clone().into();
    std::assert_eq!(carried.to_string(), refusal.to_string());
    std::assert_eq!(carried, super::DataModelError::Print(refusal));
  }
}
