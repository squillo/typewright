//! `DataShape`: what a declaration of the data model is: a record, an enum or an alias.
//!
//! Revision History
//! - 2026-11-19T13:51:00Z @AI(typewright-v1, the data model, on the owner's ruling "One Rust-semantic core"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The shape of a declaration of the data model.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DataShape {
  /// A struct in Rust, a block with props in N Lang: fields in their declared order.
  Record(std::vec::Vec<crate::domain::data_model::data_field::DataField>),
  /// An enum, externally tagged: variants in their declared order.
  Enum(std::vec::Vec<crate::domain::data_model::data_variant::DataVariant>),
  /// Another name for a type (`type N = T;` in Rust; a named map in N Lang).
  Alias(crate::domain::data_model::data_type::DataType),
}
