//! `FieldReads<'s>`: the fields of one decoded record, handed out in declaration order as typed member reads.
//!
//! `Ex<'s, Data<R>>::fields` makes one over the record's traced fields and passes it to `R::view`. Each `next::<W>`
//! takes the next traced field, refuses it unless `W`'s data-model type is the field's, and gives `value.key` typed
//! `W::Marker`, under the key the wire writes (a serde `rename` included). `finish` refuses a view that left a
//! traced field unread. The key comes from the trace and never from the caller.
//!
//! Revision History
//! - 2026-12-01T19:13:32Z @AI(typewright-v1 tour gap G7 design spike, on the owner's ruling "Decoder from data model (Recommended)"): NEW.
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The fields of one decoded record, read in order.
pub struct FieldReads<'s> {
  /// The decoded value read from.
  object: crate::domain::ts_module::expr::Expr,
  /// The declarations the value reads.
  refs: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  /// The record's Rust path, for a refusal.
  rust: &'static str,
  /// The traced fields, in declaration order.
  fields: std::vec::Vec<crate::domain::data_model::data_field::DataField>,
  /// How many have been read.
  read: usize,
  brand: std::marker::PhantomData<fn(&'s ()) -> &'s ()>,
}

impl<'s> FieldReads<'s> {
  /// The reads of `fields` on `object`; only `Ex<'s, Data<R>>::fields` calls this.
  pub(crate) fn over(
    object: crate::domain::ts_module::expr::Expr,
    refs: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
    rust: &'static str,
    fields: std::vec::Vec<crate::domain::data_model::data_field::DataField>,
  ) -> FieldReads<'s> {
    FieldReads {
      object,
      refs,
      rust,
      fields,
      read: 0,
      brand: std::marker::PhantomData,
    }
  }

  /// `value.key`, the next field, typed by its Rust type `W`; refused when no traced field is left or when `W`
  /// lowers to another type than the one traced at this position.
  pub fn next_field<W: crate::rust::serde_trace::wire::Wire>(
    &mut self,
  ) -> std::result::Result<crate::rust::ex::Ex<'s, W::Marker>, crate::error::build_error::BuildError>
  {
    let refused = |reason: std::string::String| crate::error::build_error::BuildError::Data {
      rust: std::string::String::from(self.rust),
      reason,
    };
    let field = self.fields.get(self.read).ok_or_else(|| {
      refused(std::format!(
        "its view reads more fields than the {} its serde impl declares",
        self.fields.len()
      ))
    })?;
    let rust = W::data_type()?;
    if rust != field.ty {
      return std::result::Result::Err(refused(std::format!(
        "field {} (`{}`) is {:?} in Rust and {:?} in its serde impl",
        self.read,
        field.name.as_str(),
        rust,
        field.ty
      )));
    }
    let read = crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::member(self.object.clone(), field.name.clone()),
      self.refs.clone(),
    );
    self.read += 1;
    std::result::Result::Ok(read)
  }

  /// Refused when a traced field was left unread.
  pub(crate) fn finish(&self) -> std::result::Result<(), crate::error::build_error::BuildError> {
    match self.read == self.fields.len() {
      true => std::result::Result::Ok(()),
      false => std::result::Result::Err(crate::error::build_error::BuildError::Data {
        rust: std::string::String::from(self.rust),
        reason: std::format!(
          "its view reads {} fields and its serde impl declares {}",
          self.read,
          self.fields.len()
        ),
      }),
    }
  }
}
