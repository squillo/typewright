//! `Block::json_object`: a JSON object built from typed entries.
//!
//! Revision History
//! - 2026-12-05T03:12:52Z @AI(PRD-875-EXT 14-stc-consumer, on Scott's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and G8 "Guard NaN and blank (Recommended)"): NEW.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `{ [key]: value, … }`, in order: an object of own data properties, so a `__proto__` key is a property like any
  /// other. Each value is `JsonText`, so the object is JSON data.
  ///
  /// # Errors
  ///
  /// `OutOfScope` when an entry reads a declaration whose block has closed.
  pub fn json_object(
    &mut self,
    entries: std::vec::Vec<crate::rust::json_entry::JsonEntry<'s>>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::json_value::JsonValue>,
    crate::error::build_error::BuildError,
  > {
    let mut properties = std::vec::Vec::new();
    let mut refs = std::vec::Vec::new();
    for entry in entries {
      let (property, read) = entry.into_parts();
      self.scope.check(&read)?;
      properties.push(property);
      refs.extend(read);
    }
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::Object(properties),
      refs,
    ))
  }
}
