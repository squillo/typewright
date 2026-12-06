//! `Block::record_writes` and `Block::data_record`: a data record built from typed field values.
//!
//! Revision History
//! - 2026-12-05T03:12:52Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and G8 "Guard NaN and blank (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// The writes of `M`'s fields, to be given each field in declaration order and then to `data_record`.
  ///
  /// # Errors
  ///
  /// `Data` when `M`'s serde impl is not a struct with named fields.
  pub fn record_writes<M: crate::rust::serde_trace::schema::Schema>(
    &self,
  ) -> std::result::Result<
    crate::rust::serde_trace::field_writes::FieldWrites<'s, M>,
    crate::error::build_error::BuildError,
  > {
    let name = crate::rust::serde_trace::data::Data::<M>::type_name()?;
    let fields = crate::rust::serde_trace::data::Data::<M>::declarations()?
      .into_iter()
      .find(|decl| decl.name == name)
      .and_then(|decl| match decl.shape {
        crate::domain::data_model::data_shape::DataShape::Record(fields) => {
          std::option::Option::Some(fields)
        }
        _ => std::option::Option::None,
      })
      .ok_or_else(|| crate::error::build_error::BuildError::Data {
        rust: std::string::String::from(std::any::type_name::<M>()),
        reason: std::string::String::from("its serde impl is not a struct with named fields"),
      })?;
    std::result::Result::Ok(crate::rust::serde_trace::field_writes::FieldWrites::over(
      fields,
    ))
  }

  /// `{ key: value, … }`, every field written, typed as the record: JSON data by construction, since each value
  /// writes as its field's marker.
  ///
  /// # Errors
  ///
  /// `Data` when a field was left unwritten; `OutOfScope` when a value reads a declaration whose block has closed.
  pub fn data_record<M: crate::rust::serde_trace::schema::Schema>(
    &mut self,
    writes: crate::rust::serde_trace::field_writes::FieldWrites<'s, M>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::serde_trace::data::Data<M>>,
    crate::error::build_error::BuildError,
  > {
    let (object, refs) = writes.finish()?;
    self.scope.check(&refs)?;
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(object, refs))
  }
}
