//! `lower_container`: one traced struct or enum as a declaration of the data model.
//!
//! Revision History
//! - 2026-11-19T15:56:14Z @AI(typewright-v1, the Rust front end, on the owner's ruling "Trace its serde impl"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The container serde names `name`, as a `DataDecl`: a struct with named fields is a record, a newtype struct an
/// alias of what it wraps (serde_json writes only the wrapped value), an enum the union of its variants in
/// declaration order. A unit struct (written `null`) and a tuple struct (an array) are `Unsupported`.
pub(crate) fn lower_container(
  name: &str,
  container: &serde_reflection::ContainerFormat,
) -> std::result::Result<
  crate::domain::data_model::data_decl::DataDecl,
  crate::error::serde_trace_error::SerdeTraceError,
> {
  type ContainerFormat = serde_reflection::ContainerFormat;
  type DataShape = crate::domain::data_model::data_shape::DataShape;
  let unsupported =
    |form: &'static str| crate::error::serde_trace_error::SerdeTraceError::Unsupported {
      container: std::string::String::from(name),
      form,
    };
  let shape = match container {
    ContainerFormat::Struct(fields) => DataShape::Record(
      crate::rust::serde_trace::lower_fields::lower_fields(name, fields)?,
    ),
    ContainerFormat::NewTypeStruct(wrapped) => DataShape::Alias(
      crate::rust::serde_trace::lower_format::lower_format(name, wrapped)?,
    ),
    // The registry keys an enum's variants by their index, so `values` is declaration order.
    ContainerFormat::Enum(variants) => DataShape::Enum(
      variants
        .values()
        .map(|variant| crate::rust::serde_trace::lower_variant::lower_variant(name, variant))
        .collect::<std::result::Result<_, _>>()?,
    ),
    ContainerFormat::UnitStruct => return std::result::Result::Err(unsupported("a unit struct")),
    ContainerFormat::TupleStruct(_) => {
      return std::result::Result::Err(unsupported("a tuple struct"));
    }
  };
  std::result::Result::Ok(crate::domain::data_model::data_decl::DataDecl::new(
    crate::rust::serde_trace::type_name_of::type_name_of(name)?,
    shape,
  ))
}

#[cfg(test)]
mod tests {
  type ContainerFormat = serde_reflection::ContainerFormat;
  type DataShape = crate::domain::data_model::data_shape::DataShape;
  type DataType = crate::domain::data_model::data_type::DataType;
  type Scalar = crate::domain::data_model::scalar::Scalar;

  fn shape(container: ContainerFormat) -> std::option::Option<DataShape> {
    super::lower_container("Run", &container)
      .ok()
      .map(|decl| decl.shape)
  }

  #[test]
  fn a_struct_is_a_record_and_a_newtype_struct_an_alias() {
    // Test: `struct Run { id: String }` is a record of `id`, and `struct Run(u32)` an alias of `u32`, each
    // declared as `Run`.
    // Justification: serde_json writes a newtype struct as the value it wraps, so its TypeScript is that type.
    let member = |text| crate::domain::ts_module::member_name::MemberName::new(text).unwrap();
    let record = super::lower_container(
      "Run",
      &ContainerFormat::Struct(std::vec![serde_reflection::Named {
        name: std::string::String::from("id"),
        value: serde_reflection::Format::Str,
      }]),
    );
    std::assert_eq!(
      record,
      std::result::Result::Ok(crate::domain::data_model::data_decl::DataDecl::new(
        crate::rust::serde_trace::type_name_of::type_name_of("Run").unwrap(),
        DataShape::Record(std::vec![
          crate::domain::data_model::data_field::DataField::new(
            member("id"),
            DataType::Scalar(Scalar::Str)
          )
        ])
      ))
    );
    std::assert_eq!(
      shape(ContainerFormat::NewTypeStruct(std::boxed::Box::new(
        serde_reflection::Format::U32
      ))),
      std::option::Option::Some(DataShape::Alias(DataType::Scalar(Scalar::U32)))
    );
  }

  #[test]
  fn an_enum_keeps_its_variants_in_index_order() {
    // Test: variants keyed 1 then 0 in the registry lower as 0 then 1.
    // Justification: serde-reflection keys a variant by its index, and the union must keep declaration order
    // (a consumer's request), whatever order the variants were traced in.
    let mut variants = std::collections::BTreeMap::new();
    variants.insert(
      1,
      serde_reflection::Named {
        name: std::string::String::from("Done"),
        value: serde_reflection::VariantFormat::Unit,
      },
    );
    variants.insert(
      0,
      serde_reflection::Named {
        name: std::string::String::from("Idle"),
        value: serde_reflection::VariantFormat::Unit,
      },
    );
    type DataVariant = crate::domain::data_model::data_variant::DataVariant;
    std::assert_eq!(
      shape(ContainerFormat::Enum(variants)),
      std::option::Option::Some(DataShape::Enum(std::vec![
        DataVariant::Unit(std::string::String::from("Idle")),
        DataVariant::Unit(std::string::String::from("Done")),
      ]))
    );
  }

  #[test]
  fn a_unit_struct_and_a_tuple_struct_are_refused() {
    // Test: `struct Run;` and `struct Run(u8, u8)` are refused, naming `Run`.
    // Justification: serde_json writes them as `null` and as an array, which the model has no declaration for.
    let refused = |form: &'static str| {
      std::result::Result::Err(
        crate::error::serde_trace_error::SerdeTraceError::Unsupported {
          container: std::string::String::from("Run"),
          form,
        },
      )
    };
    std::assert_eq!(
      super::lower_container("Run", &ContainerFormat::UnitStruct),
      refused("a unit struct")
    );
    std::assert_eq!(
      super::lower_container(
        "Run",
        &ContainerFormat::TupleStruct(std::vec![
          serde_reflection::Format::U8,
          serde_reflection::Format::U8
        ])
      ),
      refused("a tuple struct")
    );
  }
}
