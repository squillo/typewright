//! `lower_variant`: one traced enum variant as a variant of the data model, externally tagged.
//!
//! Revision History
//! - 2026-11-19T15:56:14Z @AI(typewright-v1, the Rust front end, on the owner's ruling "Trace its serde impl"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `variant`, of the enum `container`, as a `DataVariant` under its serde name: a unit variant is its name, a
/// newtype variant its name holding the payload, a struct variant its name holding its fields. A tuple variant of
/// two or more fields is `Unsupported`.
pub(crate) fn lower_variant(
  container: &str,
  variant: &serde_reflection::Named<serde_reflection::VariantFormat>,
) -> std::result::Result<
  crate::domain::data_model::data_variant::DataVariant,
  crate::error::serde_trace_error::SerdeTraceError,
> {
  type VariantFormat = serde_reflection::VariantFormat;
  type DataVariant = crate::domain::data_model::data_variant::DataVariant;
  let unsupported = |form: &'static str| {
    std::result::Result::Err(
      crate::error::serde_trace_error::SerdeTraceError::Unsupported {
        container: std::string::String::from(container),
        form,
      },
    )
  };
  let tag = || crate::rust::serde_trace::member_name_of::member_name_of(&variant.name);
  match &variant.value {
    VariantFormat::Unit => std::result::Result::Ok(DataVariant::Unit(variant.name.clone())),
    VariantFormat::NewType(payload) => std::result::Result::Ok(DataVariant::Newtype(
      tag()?,
      crate::rust::serde_trace::lower_format::lower_format(container, payload)?,
    )),
    VariantFormat::Struct(fields) => std::result::Result::Ok(DataVariant::Struct(
      tag()?,
      crate::rust::serde_trace::lower_fields::lower_fields(container, fields)?,
    )),
    VariantFormat::Tuple(_) => unsupported("a tuple variant"),
    // `Tracer::registry` resolves every variable or refuses the trace, so none reaches here.
    VariantFormat::Variable(_) => unsupported("a variant serde-reflection did not finish tracing"),
  }
}

#[cfg(test)]
mod tests {
  type VariantFormat = serde_reflection::VariantFormat;
  type DataVariant = crate::domain::data_model::data_variant::DataVariant;

  fn lowered(
    name: &str,
    value: VariantFormat,
  ) -> std::result::Result<DataVariant, crate::error::serde_trace_error::SerdeTraceError> {
    super::lower_variant(
      "State",
      &serde_reflection::Named {
        name: std::string::String::from(name),
        value,
      },
    )
  }

  #[test]
  fn each_kind_of_variant_keeps_its_serde_name() {
    // Test: a unit, a newtype and a struct variant lower to their kinds under their names.
    // Justification: serde's external tagging writes the name as the text or the one key.
    type DataType = crate::domain::data_model::data_type::DataType;
    type Scalar = crate::domain::data_model::scalar::Scalar;
    let member = |text| crate::domain::ts_module::member_name::MemberName::new(text).unwrap();
    std::assert_eq!(
      lowered("Idle", VariantFormat::Unit),
      std::result::Result::Ok(DataVariant::Unit(std::string::String::from("Idle")))
    );
    std::assert_eq!(
      lowered(
        "Custom",
        VariantFormat::NewType(std::boxed::Box::new(serde_reflection::Format::Str))
      ),
      std::result::Result::Ok(DataVariant::Newtype(
        member("Custom"),
        DataType::Scalar(Scalar::Str)
      ))
    );
    std::assert_eq!(
      lowered(
        "Done",
        VariantFormat::Struct(std::vec![serde_reflection::Named {
          name: std::string::String::from("at"),
          value: serde_reflection::Format::U64,
        }])
      ),
      std::result::Result::Ok(DataVariant::Struct(
        member("Done"),
        std::vec![crate::domain::data_model::data_field::DataField::new(
          member("at"),
          DataType::Scalar(Scalar::U64)
        )]
      ))
    );
  }

  #[test]
  fn a_tuple_variant_is_refused() {
    // Test: `Pair(u8, u8)` is refused, naming the enum.
    // Justification: serde writes it as an array under its tag, which the model has no variant for.
    std::assert_eq!(
      lowered(
        "Pair",
        VariantFormat::Tuple(std::vec![
          serde_reflection::Format::U8,
          serde_reflection::Format::U8
        ])
      ),
      std::result::Result::Err(
        crate::error::serde_trace_error::SerdeTraceError::Unsupported {
          container: std::string::String::from("State"),
          form: "a tuple variant",
        }
      )
    );
  }
}
