//! `lower_fields`: the named fields of a struct or a struct variant as fields of the data model.
//!
//! Revision History
//! - 2026-11-19T15:56:14Z @AI(typewright-v1, the Rust front end, on the owner's ruling "Trace its serde impl"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Each of `fields`, in the order serde declares them, as a `DataField` under its serde name.
pub(crate) fn lower_fields(
  container: &str,
  fields: &[serde_reflection::Named<serde_reflection::Format>],
) -> std::result::Result<
  std::vec::Vec<crate::domain::data_model::data_field::DataField>,
  crate::error::serde_trace_error::SerdeTraceError,
> {
  fields
    .iter()
    .map(|field| {
      std::result::Result::Ok(crate::domain::data_model::data_field::DataField::new(
        crate::rust::serde_trace::member_name_of::member_name_of(&field.name)?,
        crate::rust::serde_trace::lower_format::lower_format(container, &field.value)?,
      ))
    })
    .collect()
}

#[cfg(test)]
mod tests {
  fn named(
    name: &str,
    value: serde_reflection::Format,
  ) -> serde_reflection::Named<serde_reflection::Format> {
    serde_reflection::Named {
      name: std::string::String::from(name),
      value,
    }
  }

  #[test]
  fn the_fields_keep_their_names_and_order() {
    // Test: `{ b: u8, a: String }` lowers to `b` then `a`, each with its type.
    // Justification: serde writes fields in declaration order, and the interface keeps it.
    let lowered = super::lower_fields(
      "Run",
      &[
        named("b", serde_reflection::Format::U8),
        named("a", serde_reflection::Format::Str),
      ],
    );
    type DataField = crate::domain::data_model::data_field::DataField;
    type DataType = crate::domain::data_model::data_type::DataType;
    type Scalar = crate::domain::data_model::scalar::Scalar;
    let member = |text| crate::domain::ts_module::member_name::MemberName::new(text).unwrap();
    std::assert_eq!(
      lowered,
      std::result::Result::Ok(std::vec![
        DataField::new(member("b"), DataType::Scalar(Scalar::U8)),
        DataField::new(member("a"), DataType::Scalar(Scalar::Str)),
      ])
    );
  }

  #[test]
  fn a_field_the_model_cannot_hold_refuses_the_fields() {
    // Test: a `char` field and a field named `first-name` are each refused.
    // Justification: one refused field must refuse the declaration, not drop the field.
    std::assert!(
      super::lower_fields("Run", &[named("c", serde_reflection::Format::Char)]).is_err()
    );
    std::assert!(
      super::lower_fields("Run", &[named("first-name", serde_reflection::Format::Str)]).is_err()
    );
  }
}
