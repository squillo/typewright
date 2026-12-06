//! `lower_format`: one traced serde format as a type of the data model.
//!
//! Revision History
//! - 2026-11-19T15:56:14Z @AI(typewright-v1, the Rust front end, on the owner's ruling "Trace its serde impl"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The serde form of `format`, met inside `container`, as a `DataType`, or `Unsupported` for a form the model has
/// no variant for. A map is lowered only when its key is a string; serde_json writes other keys as strings too, but
/// the model does not guess that a key type's text is the one the reader expects.
pub(crate) fn lower_format(
  container: &str,
  format: &serde_reflection::Format,
) -> std::result::Result<
  crate::domain::data_model::data_type::DataType,
  crate::error::serde_trace_error::SerdeTraceError,
> {
  type Format = serde_reflection::Format;
  type DataType = crate::domain::data_model::data_type::DataType;
  type Scalar = crate::domain::data_model::scalar::Scalar;
  let scalar = |scalar: Scalar| std::result::Result::Ok(DataType::Scalar(scalar));
  let unsupported = |form: &'static str| {
    std::result::Result::Err(
      crate::error::serde_trace_error::SerdeTraceError::Unsupported {
        container: std::string::String::from(container),
        form,
      },
    )
  };
  match format {
    Format::Bool => scalar(Scalar::Bool),
    Format::Str => scalar(Scalar::Str),
    Format::U8 => scalar(Scalar::U8),
    Format::U16 => scalar(Scalar::U16),
    Format::U32 => scalar(Scalar::U32),
    Format::U64 => scalar(Scalar::U64),
    Format::I8 => scalar(Scalar::I8),
    Format::I16 => scalar(Scalar::I16),
    Format::I32 => scalar(Scalar::I32),
    Format::I64 => scalar(Scalar::I64),
    Format::F32 => scalar(Scalar::F32),
    Format::F64 => scalar(Scalar::F64),
    Format::Option(of) => std::result::Result::Ok(DataType::option(lower_format(container, of)?)),
    Format::Seq(of) => std::result::Result::Ok(DataType::list(lower_format(container, of)?)),
    Format::Map { key, value } => match key.as_ref() {
      Format::Str => std::result::Result::Ok(DataType::map(lower_format(container, value)?)),
      _ => unsupported("a map not keyed by strings"),
    },
    Format::TypeName(name) => std::result::Result::Ok(DataType::Named(
      crate::rust::serde_trace::type_name_of::type_name_of(name)?,
    )),
    Format::Unit => unsupported("the unit type"),
    Format::U128 => unsupported("u128"),
    Format::I128 => unsupported("i128"),
    Format::Char => unsupported("char"),
    Format::Bytes => unsupported("bytes"),
    Format::Tuple(_) => unsupported("a tuple"),
    Format::TupleArray { .. } => unsupported("a fixed-length array"),
    // `Tracer::registry` resolves every variable or refuses the trace, so none reaches here.
    Format::Variable(_) => unsupported("a form serde-reflection did not finish tracing"),
  }
}

#[cfg(test)]
mod tests {
  type Format = serde_reflection::Format;
  type DataType = crate::domain::data_model::data_type::DataType;
  type Scalar = crate::domain::data_model::scalar::Scalar;

  fn lowered(
    format: Format,
  ) -> std::result::Result<DataType, crate::error::serde_trace_error::SerdeTraceError> {
    super::lower_format("Run", &format)
  }

  fn refused(
    form: &'static str,
  ) -> std::result::Result<DataType, crate::error::serde_trace_error::SerdeTraceError> {
    std::result::Result::Err(
      crate::error::serde_trace_error::SerdeTraceError::Unsupported {
        container: std::string::String::from("Run"),
        form,
      },
    )
  }

  #[test]
  fn each_scalar_is_its_own_width() {
    // Test: every scalar format lowers to the scalar of the same width.
    // Justification: the TypeScript of every width is `number`, so only this table tells a crossed width apart.
    let pairs = [
      (Format::Bool, Scalar::Bool),
      (Format::Str, Scalar::Str),
      (Format::U8, Scalar::U8),
      (Format::U16, Scalar::U16),
      (Format::U32, Scalar::U32),
      (Format::U64, Scalar::U64),
      (Format::I8, Scalar::I8),
      (Format::I16, Scalar::I16),
      (Format::I32, Scalar::I32),
      (Format::I64, Scalar::I64),
      (Format::F32, Scalar::F32),
      (Format::F64, Scalar::F64),
    ];
    for (format, scalar) in pairs {
      std::assert_eq!(
        lowered(format),
        std::result::Result::Ok(DataType::Scalar(scalar))
      );
    }
  }

  #[test]
  fn an_option_a_sequence_and_a_string_keyed_map_keep_their_contents() {
    // Test: `Option<Vec<String>>` and `HashMap<String, u8>` lower with their contents, and a type name to `Named`.
    // Justification: the three containers are the shapes serde_json writes as `null`, an array and an object.
    std::assert_eq!(
      lowered(Format::Option(std::boxed::Box::new(Format::Seq(
        std::boxed::Box::new(Format::Str)
      )))),
      std::result::Result::Ok(DataType::option(DataType::list(DataType::Scalar(
        Scalar::Str
      ))))
    );
    std::assert_eq!(
      lowered(Format::Map {
        key: std::boxed::Box::new(Format::Str),
        value: std::boxed::Box::new(Format::U8),
      }),
      std::result::Result::Ok(DataType::map(DataType::Scalar(Scalar::U8)))
    );
    std::assert_eq!(
      lowered(Format::TypeName(std::string::String::from("State"))),
      std::result::Result::Ok(DataType::Named(
        crate::rust::serde_trace::type_name_of::type_name_of("State").unwrap()
      ))
    );
  }

  #[test]
  fn a_form_the_model_has_no_variant_for_is_refused_by_name() {
    // Test: a map keyed by `u32`, `()`, the 128-bit integers, `char`, bytes, a tuple and `[u8; 4]` are refused,
    // each naming its form and the container.
    // Justification: each has no variant in the model; lowering one to the nearest variant would be a guess.
    std::assert_eq!(
      lowered(Format::Map {
        key: std::boxed::Box::new(Format::U32),
        value: std::boxed::Box::new(Format::Str),
      }),
      refused("a map not keyed by strings")
    );
    std::assert_eq!(lowered(Format::Unit), refused("the unit type"));
    std::assert_eq!(lowered(Format::U128), refused("u128"));
    std::assert_eq!(lowered(Format::I128), refused("i128"));
    std::assert_eq!(lowered(Format::Char), refused("char"));
    std::assert_eq!(lowered(Format::Bytes), refused("bytes"));
    std::assert_eq!(
      lowered(Format::Tuple(std::vec![Format::U8, Format::Str])),
      refused("a tuple")
    );
    std::assert_eq!(
      lowered(Format::TupleArray {
        content: std::boxed::Box::new(Format::U8),
        size: 4,
      }),
      refused("a fixed-length array")
    );
  }

  #[test]
  fn a_refusal_inside_a_container_refuses_the_whole_type() {
    // Test: `Option<Vec<char>>` is refused for its `char`.
    // Justification: a refusal deep in a type must not lower to a partial type.
    std::assert_eq!(
      lowered(Format::Option(std::boxed::Box::new(Format::Seq(
        std::boxed::Box::new(Format::Char)
      )))),
      refused("char")
    );
  }
}
