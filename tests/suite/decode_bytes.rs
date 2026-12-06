//! The checked decoder of a byte list.
//!
//! Revision History
//! - 2026-12-03T21:13:35Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Compare list decoders with serde_json.
//! - 2026-12-03T21:41:02Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Exercise externally tagged payloads through the printer and Boa.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

#[test]
fn the_byte_list_decoder_is_in_the_compiler_corpus() -> Result<(), Box<dyn std::error::Error>> {
  type T = typewright::domain::data_model::data_type::DataType;
  let mut decoders = typewright::domain::data_model::decoders::Decoders::new(vec![]);
  let _name = decoders.need(&T::list(T::Scalar(
    typewright::domain::data_model::scalar::Scalar::U8,
  )))?;
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    decoders.statements(),
  );
  crate::corpus::emit("decoder_byte_list", &module)?;
  Ok(())
}

#[test]
fn map_result_and_closed_string_decoders_are_checked_together()
-> Result<(), Box<dyn std::error::Error>> {
  type T = typewright::domain::data_model::data_type::DataType;
  let choices = T::OneOf(vec!["ready".into(), "not ready".into()]);
  let data = T::map(T::result(
    choices,
    T::Scalar(typewright::domain::data_model::scalar::Scalar::Str),
  ));
  let mut decoders = typewright::domain::data_model::decoders::Decoders::new(vec![]);
  decoders.need(&data)?;
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    decoders.statements(),
  );
  crate::corpus::emit("decoder_map_result", &module)?;
  Ok(())
}

// Shared source of the externally tagged enum.
#[path = "../fixtures/decoder_enum.rs"]
mod decoder_enum;

#[test]
fn an_enum_with_struct_and_newtype_variants_prints_both_projections()
-> Result<(), Box<dyn std::error::Error>> {
  let (code, _) = decoder_enum::interval_result()?;
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    code,
  );
  crate::corpus::emit("decoder_interval_result", &module)?;
  Ok(())
}
