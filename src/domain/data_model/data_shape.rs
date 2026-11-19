//! `DataShape`: what a declaration of the data model is: a record, an enum or an alias.
//!
//! Revision History
//! - 2026-11-19T13:51:00Z @AI(PRD-875-EXT, the data model, on Scott's ruling "One Rust-semantic core"): NEW.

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
