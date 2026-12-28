//! The decoder door on a `JsonValue`: checked against a data model, synchronously.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-05T02:33:56Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): the test, appended last.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

impl<'s> crate::rust::ex::Ex<'s, crate::rust::json_value::JsonValue> {
  /// `decodeR(self)`: registers `R`'s declarations and its generated decoder and calls it on the value, which
  /// throws a `TypeError` when the value does not match (`Block::try_` recovers from it) and is the value as `R`
  /// otherwise.
  ///
  /// # Errors
  ///
  /// A data model the trace cannot represent, or a held global that is taken.
  pub fn decode<M: crate::rust::serde_trace::schema::Schema>(
    &self,
    b: &mut crate::rust::block::Block<
      's,
      '_,
      impl crate::rust::ty::Ty,
      impl crate::rust::place::Place,
    >,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::serde_trace::data::Data<M>>,
    crate::error::build_error::BuildError,
  > {
    b.scope.check(self.refs())?;
    let root = crate::rust::serde_trace::data::Data::<M>::type_name()?;
    let decls = crate::rust::serde_trace::data::Data::<M>::declarations()?;
    let name = crate::domain::data_model::decoders::Decoders::name_of(
      &crate::domain::data_model::data_type::DataType::Named(root.clone()),
    )
    .map_err(|e| crate::error::build_error::BuildError::Data {
      rust: root.ident().as_str().into(),
      reason: e.to_string(),
    })?;
    for global in ["TypeError", "Array"] {
      b.scope.ambient(global)?;
    }
    b.scope.data.add(decls, &root, true)?;
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::call(
        crate::domain::ts_module::expr::Expr::ident(name),
        std::vec![self.expr().clone()],
      ),
      self.refs().to_vec(),
    ))
  }
}

#[cfg(test)]
mod tests {
  crate::data_record! {
    #[derive(serde::Deserialize,serde::Serialize)]
    pub struct Frame { pub rows: Vec<String> }
  }

  #[test]
  fn a_parsed_value_is_decoded_by_the_generated_decoder_of_its_data_model()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `decode::<Frame>` on a parsed value calls the one generated decoder, `typewright$decode$Frame`, on it,
    // declares `Frame` once in TypeScript, and its result may be stringified.
    // Justification: the door must check the whole value against the model before it is used as one; a door that
    // skipped the decoder would type unchecked JSON as `Frame`.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::DoubleQuote,
      |b| {
        let raw = b.string("{\"rows\":[\"a\"]}");
        let parsed = b.json_parse(&raw)?;
        let decoded = parsed.decode::<Frame>(b)?;
        let frame = b.constant("frame", &decoded)?;
        let text = b.json_stringify(&frame)?;
        b.constant("text", &text)?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    std::assert_eq!(
      artifact.ts().matches("interface Frame").count(),
      1,
      "{}",
      artifact.ts()
    );
    std::assert!(
      artifact.ts().contains(
        "  const frame = typewright$decode$Frame((JSON.parse(\"{\\\"rows\\\":[\\\"a\\\"]}\") as unknown));\n  const text = JSON.stringify(frame);\n"
      ),
      "{}",
      artifact.ts()
    );
    std::result::Result::Ok(())
  }
}
