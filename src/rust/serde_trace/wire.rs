//! `Wire`: a Rust type a field of decoded data can have, with its typed-layer marker and its data-model type.
//!
//! The marker is what a field read gives (`Ex<'s, W::Marker>`), so the Rust type of the author's field decides, at
//! compile time, the type of every read of it. The data-model type is what the field's trace must lower to, which
//! the field reads check when they are built (`FieldReads::next`), so a marker cannot disagree with the declaration
//! the decoder is printed from. Every implementation is here: a scalar, a list, an option and, through the blanket
//! implementation, every `Record`. `Option<Option<T>>` has no implementation, since its marker would be a
//! nullable of a nullable and serde_json writes both `None`s as one `null`.
//!
//! Revision History
//! - 2026-12-01T19:13:32Z @AI(typewright-v1 tour gap G7 design spike, on the owner's ruling "Decoder from data model (Recommended)"): NEW.
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-03T23:18:12Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Follow named dependencies inside options, arrays and maps.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A Rust type a field of decoded data can have.
pub trait Wire:
  crate::rust::serde_trace::wire_seal::WireSeal + serde::de::DeserializeOwned + 'static
{
  /// The marker of a value of this type in a typed script.
  type Marker: crate::rust::ty::Ty;

  /// The data-model type this type's trace lowers to.
  fn data_type() -> std::result::Result<
    crate::domain::data_model::data_type::DataType,
    crate::error::build_error::BuildError,
  >;

  /// Complete the trace of enums reachable through the fields.
  fn trace_nested(
    trace: crate::rust::serde_trace::data_trace::DataTrace,
  ) -> Result<
    crate::rust::serde_trace::data_trace::DataTrace,
    crate::error::serde_trace_error::SerdeTraceError,
  > {
    Ok(trace)
  }
}

impl Wire for std::string::String {
  type Marker = crate::rust::ts_string::TsString;

  fn data_type() -> std::result::Result<
    crate::domain::data_model::data_type::DataType,
    crate::error::build_error::BuildError,
  > {
    std::result::Result::Ok(crate::domain::data_model::data_type::DataType::Scalar(
      crate::domain::data_model::scalar::Scalar::Str,
    ))
  }
}

impl Wire for bool {
  type Marker = crate::rust::ts_boolean::TsBoolean;

  fn data_type() -> std::result::Result<
    crate::domain::data_model::data_type::DataType,
    crate::error::build_error::BuildError,
  > {
    std::result::Result::Ok(crate::domain::data_model::data_type::DataType::Scalar(
      crate::domain::data_model::scalar::Scalar::Bool,
    ))
  }
}

impl Wire for u8 {
  type Marker = crate::rust::ts_number::TsNumber;

  fn data_type() -> std::result::Result<
    crate::domain::data_model::data_type::DataType,
    crate::error::build_error::BuildError,
  > {
    std::result::Result::Ok(crate::domain::data_model::data_type::DataType::Scalar(
      crate::domain::data_model::scalar::Scalar::U8,
    ))
  }
}

impl Wire for u32 {
  type Marker = crate::rust::ts_number::TsNumber;

  fn data_type() -> std::result::Result<
    crate::domain::data_model::data_type::DataType,
    crate::error::build_error::BuildError,
  > {
    std::result::Result::Ok(crate::domain::data_model::data_type::DataType::Scalar(
      crate::domain::data_model::scalar::Scalar::U32,
    ))
  }
}

impl Wire for f64 {
  type Marker = crate::rust::ts_number::TsNumber;

  fn data_type() -> std::result::Result<
    crate::domain::data_model::data_type::DataType,
    crate::error::build_error::BuildError,
  > {
    std::result::Result::Ok(crate::domain::data_model::data_type::DataType::Scalar(
      crate::domain::data_model::scalar::Scalar::F64,
    ))
  }
}

impl<T: Wire> Wire for std::vec::Vec<T> {
  type Marker = crate::rust::ts_array::TsArray<T::Marker>;
  fn trace_nested(
    trace: crate::rust::serde_trace::data_trace::DataTrace,
  ) -> Result<
    crate::rust::serde_trace::data_trace::DataTrace,
    crate::error::serde_trace_error::SerdeTraceError,
  > {
    T::trace_nested(trace)
  }

  fn data_type() -> std::result::Result<
    crate::domain::data_model::data_type::DataType,
    crate::error::build_error::BuildError,
  > {
    std::result::Result::Ok(crate::domain::data_model::data_type::DataType::list(
      T::data_type()?,
    ))
  }
}

impl<T: Wire> Wire for std::option::Option<T>
where
  T::Marker: crate::rust::non_null::NonNull,
{
  type Marker = crate::rust::nullable::Nullable<T::Marker>;
  fn trace_nested(
    trace: crate::rust::serde_trace::data_trace::DataTrace,
  ) -> Result<
    crate::rust::serde_trace::data_trace::DataTrace,
    crate::error::serde_trace_error::SerdeTraceError,
  > {
    T::trace_nested(trace)
  }

  fn data_type() -> std::result::Result<
    crate::domain::data_model::data_type::DataType,
    crate::error::build_error::BuildError,
  > {
    std::result::Result::Ok(crate::domain::data_model::data_type::DataType::option(
      T::data_type()?,
    ))
  }
}

impl<R: crate::rust::serde_trace::schema::Schema> Wire for R {
  type Marker = crate::rust::serde_trace::data::Data<R>;
  fn trace_nested(
    trace: crate::rust::serde_trace::data_trace::DataTrace,
  ) -> Result<
    crate::rust::serde_trace::data_trace::DataTrace,
    crate::error::serde_trace_error::SerdeTraceError,
  > {
    trace.named::<R>()
  }

  fn data_type() -> std::result::Result<
    crate::domain::data_model::data_type::DataType,
    crate::error::build_error::BuildError,
  > {
    std::result::Result::Ok(crate::domain::data_model::data_type::DataType::Named(
      crate::rust::serde_trace::data::Data::<R>::type_name()?,
    ))
  }
}

impl Wire for u16 {
  type Marker = crate::rust::ts_number::TsNumber;

  fn data_type() -> std::result::Result<
    crate::domain::data_model::data_type::DataType,
    crate::error::build_error::BuildError,
  > {
    std::result::Result::Ok(crate::domain::data_model::data_type::DataType::Scalar(
      crate::domain::data_model::scalar::Scalar::U16,
    ))
  }
}

impl Wire for u64 {
  type Marker = crate::rust::ts_number::TsNumber;

  fn data_type() -> std::result::Result<
    crate::domain::data_model::data_type::DataType,
    crate::error::build_error::BuildError,
  > {
    std::result::Result::Ok(crate::domain::data_model::data_type::DataType::Scalar(
      crate::domain::data_model::scalar::Scalar::U64,
    ))
  }
}

impl Wire for i8 {
  type Marker = crate::rust::ts_number::TsNumber;

  fn data_type() -> std::result::Result<
    crate::domain::data_model::data_type::DataType,
    crate::error::build_error::BuildError,
  > {
    std::result::Result::Ok(crate::domain::data_model::data_type::DataType::Scalar(
      crate::domain::data_model::scalar::Scalar::I8,
    ))
  }
}

impl Wire for i16 {
  type Marker = crate::rust::ts_number::TsNumber;

  fn data_type() -> std::result::Result<
    crate::domain::data_model::data_type::DataType,
    crate::error::build_error::BuildError,
  > {
    std::result::Result::Ok(crate::domain::data_model::data_type::DataType::Scalar(
      crate::domain::data_model::scalar::Scalar::I16,
    ))
  }
}

impl Wire for i32 {
  type Marker = crate::rust::ts_number::TsNumber;

  fn data_type() -> std::result::Result<
    crate::domain::data_model::data_type::DataType,
    crate::error::build_error::BuildError,
  > {
    std::result::Result::Ok(crate::domain::data_model::data_type::DataType::Scalar(
      crate::domain::data_model::scalar::Scalar::I32,
    ))
  }
}

impl Wire for i64 {
  type Marker = crate::rust::ts_number::TsNumber;

  fn data_type() -> std::result::Result<
    crate::domain::data_model::data_type::DataType,
    crate::error::build_error::BuildError,
  > {
    std::result::Result::Ok(crate::domain::data_model::data_type::DataType::Scalar(
      crate::domain::data_model::scalar::Scalar::I64,
    ))
  }
}

impl Wire for f32 {
  type Marker = crate::rust::ts_number::TsNumber;

  fn data_type() -> std::result::Result<
    crate::domain::data_model::data_type::DataType,
    crate::error::build_error::BuildError,
  > {
    std::result::Result::Ok(crate::domain::data_model::data_type::DataType::Scalar(
      crate::domain::data_model::scalar::Scalar::F32,
    ))
  }
}

impl<T: Wire> Wire for std::collections::BTreeMap<String, T> {
  type Marker = crate::rust::ts_record::TsRecord<T::Marker>;
  fn trace_nested(
    trace: crate::rust::serde_trace::data_trace::DataTrace,
  ) -> Result<
    crate::rust::serde_trace::data_trace::DataTrace,
    crate::error::serde_trace_error::SerdeTraceError,
  > {
    T::trace_nested(trace)
  }
  fn data_type()
  -> Result<crate::domain::data_model::data_type::DataType, crate::error::build_error::BuildError>
  {
    Ok(crate::domain::data_model::data_type::DataType::map(
      T::data_type()?,
    ))
  }
}
impl<T: Wire> Wire for std::collections::HashMap<String, T> {
  type Marker = crate::rust::ts_record::TsRecord<T::Marker>;
  fn trace_nested(
    trace: crate::rust::serde_trace::data_trace::DataTrace,
  ) -> Result<
    crate::rust::serde_trace::data_trace::DataTrace,
    crate::error::serde_trace_error::SerdeTraceError,
  > {
    T::trace_nested(trace)
  }
  fn data_type()
  -> Result<crate::domain::data_model::data_type::DataType, crate::error::build_error::BuildError>
  {
    Ok(crate::domain::data_model::data_type::DataType::map(
      T::data_type()?,
    ))
  }
}
