//! `FieldWrites<'s, R>`: the fields of one data record being built, written in declaration order from typed values.
//!
//! `Block::record_writes::<R>` makes one over the record's traced fields. Each `field::<W>` takes the next traced
//! field, refuses it unless `W`'s data-model type is the field's, and takes a value that writes as `W`'s marker
//! (`WritesAs`), under the key the wire writes (a serde `rename` included). `Block::data_record` refuses a record that
//! left a traced field unwritten. The key comes from the trace and never from the caller.
//!
//! Revision History
//! - 2026-12-05T03:12:52Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and G8 "Guard NaN and blank (Recommended)"): NEW.
//! - 2026-12-05T03:35:33Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): the refusal test, appended last.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The fields of one record being built, written in order.
pub struct FieldWrites<'s, R> {
  /// The traced fields, in declaration order.
  fields: std::vec::Vec<crate::domain::data_model::data_field::DataField>,
  /// The properties written so far.
  written: std::vec::Vec<crate::domain::ts_module::object_property::ObjectProperty>,
  /// The declarations the written values read.
  refs: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  brand: std::marker::PhantomData<fn(&'s ()) -> &'s ()>,
  record: std::marker::PhantomData<fn() -> R>,
}

impl<'s, R: crate::rust::serde_trace::schema::Schema> FieldWrites<'s, R> {
  /// The writes of `R`'s traced fields; only `Block::record_writes` calls this.
  pub(crate) fn over(
    fields: std::vec::Vec<crate::domain::data_model::data_field::DataField>,
  ) -> FieldWrites<'s, R> {
    FieldWrites {
      fields,
      written: std::vec::Vec::new(),
      refs: std::vec::Vec::new(),
      brand: std::marker::PhantomData,
      record: std::marker::PhantomData,
    }
  }

  /// Writes the next field, typed by its Rust type `W`; refused when no traced field is left or when `W` lowers to
  /// another type than the one traced at this position.
  ///
  /// # Errors
  ///
  /// `Data`, naming the record and the field.
  pub fn field<W: crate::rust::serde_trace::wire::Wire>(
    &mut self,
    value: &crate::rust::ex::Ex<'s, impl crate::rust::writes_as::WritesAs<W::Marker>>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    let refused = |reason: std::string::String| crate::error::build_error::BuildError::Data {
      rust: std::string::String::from(std::any::type_name::<R>()),
      reason,
    };
    let at = self.written.len();
    let field = self.fields.get(at).ok_or_else(|| {
      refused(std::format!(
        "it writes more fields than the {} its serde impl declares",
        self.fields.len()
      ))
    })?;
    let rust = W::data_type()?;
    if rust != field.ty {
      return std::result::Result::Err(refused(std::format!(
        "field {} (`{}`) is {:?} in Rust and {:?} in its serde impl",
        at,
        field.name.as_str(),
        rust,
        field.ty
      )));
    }
    self.written.push(
      crate::domain::ts_module::object_property::ObjectProperty::named(
        field.name.as_str(),
        value.expr().clone(),
        at,
      )?,
    );
    self.refs.extend(value.refs().iter().cloned());
    std::result::Result::Ok(())
  }

  /// The object literal and the declarations it reads, refused when a traced field was left unwritten; only
  /// `Block::data_record` calls this.
  pub(crate) fn finish(
    self,
  ) -> std::result::Result<
    (
      crate::domain::ts_module::expr::Expr,
      std::vec::Vec<crate::rust::decl_ref::DeclRef>,
    ),
    crate::error::build_error::BuildError,
  > {
    if self.written.len() != self.fields.len() {
      return std::result::Result::Err(crate::error::build_error::BuildError::Data {
        rust: std::string::String::from(std::any::type_name::<R>()),
        reason: std::format!(
          "it writes {} of the {} fields its serde impl declares",
          self.written.len(),
          self.fields.len()
        ),
      });
    }
    std::result::Result::Ok((
      crate::domain::ts_module::expr::Expr::Object(self.written),
      self.refs,
    ))
  }
}

#[cfg(test)]
mod tests {
  crate::data_record! {
    #[derive(serde::Deserialize,serde::Serialize)]
    pub struct Expiry { pub label: String, pub at_ms: f64 }
  }

  /// The refusal `write` gives, building `Expiry` in a fresh script.
  fn refusal(
    write: impl FnOnce(
      &mut crate::rust::block::Block<
        '_,
        '_,
        crate::rust::ts_void::TsVoid,
        crate::rust::in_page::InPage,
      >,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  ) -> std::string::String {
    match crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::DoubleQuote,
      write,
    ) {
      std::result::Result::Err(crate::error::build_error::BuildError::Data { reason, .. }) => {
        reason
      }
      other => std::panic!("expected a Data refusal, got {other:?}"),
    }
  }

  #[test]
  fn a_field_of_another_type_and_a_missing_field_are_refused() {
    // Test: writing a string where `Expiry` traces a number is refused naming the field, and a record with its
    // number left unwritten is refused naming the counts; a third write is refused as one too many.
    // Justification: the keys and types come from the serde trace, so a record that skipped or mistyped a field
    // would not be the data model it is typed as.
    let mistyped = refusal(|b| {
      let mut writes = b.record_writes::<Expiry>()?;
      writes.field::<String>(&b.string("a"))?;
      writes.field::<String>(&b.string("b"))
    });
    std::assert!(mistyped.contains("field 1 (`at_ms`)"), "{mistyped}");
    let missing = refusal(|b| {
      let mut writes = b.record_writes::<Expiry>()?;
      writes.field::<String>(&b.string("a"))?;
      b.data_record(writes).map(|_| ())
    });
    std::assert!(missing.contains("it writes 1 of the 2 fields"), "{missing}");
    let extra = refusal(|b| {
      let mut writes = b.record_writes::<Expiry>()?;
      writes.field::<String>(&b.string("a"))?;
      writes.field::<f64>(&b.json_number(1))?;
      writes.field::<String>(&b.string("c"))
    });
    std::assert!(extra.contains("more fields than the 2"), "{extra}");
  }
}
