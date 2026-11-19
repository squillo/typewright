//! `DataField`: one field of a record of the data model, by the name the wire writes it under.
//!
//! Revision History
//! - 2026-11-19T13:51:00Z @AI(PRD-875-EXT, the data model, on Scott's ruling "One Rust-semantic core"): NEW.

/// A field of a record: its name on the wire and its type.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DataField {
  /// The key the wire writes the field under.
  pub name: crate::domain::ts_module::member_name::MemberName,
  /// The field's type. An optional field is an `Option`, written `null` when it holds nothing.
  pub ty: crate::domain::data_model::data_type::DataType,
}

impl DataField {
  /// The field `name` of type `ty`.
  pub fn new(
    name: crate::domain::ts_module::member_name::MemberName,
    ty: crate::domain::data_model::data_type::DataType,
  ) -> DataField {
    DataField { name, ty }
  }
}
