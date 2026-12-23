//! `Data<R>`: the marker of a decoded value of the Rust struct `R`, and the typed reads of its fields.
//!
//! A promise of unknown data may be decoded with `then_decode::<R>`. The builder registers the local type
//! and its checking functions in the script. A mismatch rejects the promise. On fulfilment, `fields()`
//! builds typed reads from the same serde trace: `body.fields()?.items` reads the declared wire key
//! and carries the marker for the Rust field type.
//!
//! Revision History
//! - 2026-12-01T19:13:32Z @AI(typewright-v1 tour gap G7 design spike, on the owner's ruling "Decoder from data model (Recommended)"): NEW.
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-03T23:18:12Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Complete the schema before registering its decoders.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): `local_spelling`, appended last in its `Ty`: the interface's name, with its declarations, so a state record's field or a nullable can be spelled by it.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `spelling` (the interface's name, with its declarations, which the annotating door registers) in place of `local_data` and `local_spelling`, and `LOCAL`, true: a decoded record is spelled only inside a script, so `module_export!` refuses it in a signature.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `ts_type` removed: it is made from `spelling` (`None`, as the spelling names the record's declaration), as every marker's is.

/// A decoded value of the Rust struct `R`.
#[derive(Debug)]
pub struct Data<R>(std::marker::PhantomData<fn() -> R>);

impl<R: crate::rust::serde_trace::schema::Schema> Data<R> {
  /// `R`'s serde name as a TypeScript type name: the name its interface and its decoder are printed under.
  pub fn type_name() -> std::result::Result<
    crate::domain::ts_module::type_name::TypeName,
    crate::error::build_error::BuildError,
  > {
    let mut tracer = serde_reflection::Tracer::new(
      serde_reflection::TracerConfig::default().is_human_readable(true),
    );
    let (format, _) = tracer
      .trace_simple_type::<R>()
      .map_err(|refusal| Data::<R>::refused(refusal.to_string()))?;
    match format {
      serde_reflection::Format::TypeName(name) => {
        crate::rust::serde_trace::type_name_of::type_name_of(&name)
          .map_err(|refusal| Data::<R>::refused(refusal.to_string()))
      }
      _ => std::result::Result::Err(Data::<R>::refused(std::string::String::from(
        "its serde impl is not a named type",
      ))),
    }
  }

  /// Every declaration `R`'s trace gives: `R`'s and those of the types it holds.
  pub fn declarations() -> std::result::Result<
    std::vec::Vec<crate::domain::data_model::data_decl::DataDecl>,
    crate::error::build_error::BuildError,
  > {
    crate::rust::serde_trace::data_trace::DataTrace::of::<R>()
      .and_then(R::trace_fields)
      .and_then(crate::rust::serde_trace::data_trace::DataTrace::decls)
      .map_err(|refusal| Data::<R>::refused(refusal.to_string()))
  }

  /// `BuildError::Data` for `R`, giving `reason`.
  fn refused(reason: std::string::String) -> crate::error::build_error::BuildError {
    crate::error::build_error::BuildError::Data {
      rust: std::string::String::from(std::any::type_name::<R>()),
      reason,
    }
  }
}

impl<R: crate::rust::serde_trace::schema::Schema> crate::rust::seal::Seal for Data<R> {}

impl<R: crate::rust::serde_trace::schema::Schema> crate::rust::ty::Ty for Data<R> {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    let name = Self::type_name()?;
    std::result::Result::Ok(crate::rust::spelling::Spelling::local(
      crate::domain::ts_module::types::TsType::Named(name.clone()),
      std::vec![(name, Self::declarations()?)],
    ))
  }

  const LOCAL: bool = true;
}

impl<R: crate::rust::serde_trace::schema::Schema> crate::rust::non_null::NonNull for Data<R> {}

impl<'s, R: crate::rust::serde_trace::record::Record> crate::rust::ex::Ex<'s, Data<R>> {
  /// The typed reads of this value's fields: `R`'s view, each field read under the key its trace declares. Refused
  /// when `R` is not a struct with named fields, or when its view disagrees with its trace.
  pub fn fields(&self) -> std::result::Result<R::View<'s>, crate::error::build_error::BuildError> {
    let name = Data::<R>::type_name()?;
    let fields = Data::<R>::declarations()?
      .into_iter()
      .find(|decl| decl.name == name)
      .and_then(|decl| match decl.shape {
        crate::domain::data_model::data_shape::DataShape::Record(fields) => {
          std::option::Option::Some(fields)
        }
        _ => std::option::Option::None,
      })
      .ok_or_else(|| {
        Data::<R>::refused(std::string::String::from(
          "its serde impl is not a struct with named fields",
        ))
      })?;
    let mut reads = crate::rust::serde_trace::field_reads::FieldReads::over(
      self.expr().clone(),
      self.refs().to_vec(),
      std::any::type_name::<R>(),
      fields,
    );
    let view = R::view(&mut reads)?;
    reads.finish()?;
    std::result::Result::Ok(view)
  }
}

impl<R: crate::rust::serde_trace::schema::Schema> crate::rust::awaited::Awaited for Data<R> {
  type Value = Self;
}
