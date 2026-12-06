//! `Record`: a Rust struct read as data, whose fields a typed script reads by Rust name and at Rust type.
//!
//! The view is a value with one public field per Rust field, each an `Ex<'s, <F as Wire>::Marker>` read of the
//! decoded value: `page.items` is a field access Rust checks, so a misspelled field or a read at the wrong type does
//! not compile, and no string names a field at a read. `typewright::data_record!` writes the struct, the view and
//! this implementation from one struct definition, reading the fields in declaration order; the field reads check,
//! when they are built, that each position's Rust type lowers to the type the trace declares there, and that the
//! counts agree, so a view cannot read a field the decoder does not check.
//!
//! LIMIT (written by hand, not by the macro): an implementation that reads two fields of one type in the wrong order
//! reads each under the other's name. Both reads are still typed, and the decoder still checks both.
//!
//! Revision History
//! - 2026-12-01T19:13:32Z @AI(typewright-v1 tour gap G7 design spike, on the owner's ruling "Decoder from data model (Recommended)"): NEW.
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-03T23:18:12Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Trace the field schemas of a record.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A Rust struct read as data.
pub trait Record: serde::de::DeserializeOwned + 'static {
  /// The typed reads of a decoded value of this struct, one public field per Rust field.
  type View<'s>;

  /// The view, each field taken from `fields` in declaration order.
  fn view<'s>(
    fields: &mut crate::rust::serde_trace::field_reads::FieldReads<'s>,
  ) -> std::result::Result<Self::View<'s>, crate::error::build_error::BuildError>;

  /// Complete the trace of enums reachable through the fields.
  fn trace_fields(
    trace: crate::rust::serde_trace::data_trace::DataTrace,
  ) -> Result<
    crate::rust::serde_trace::data_trace::DataTrace,
    crate::error::serde_trace_error::SerdeTraceError,
  > {
    Ok(trace)
  }
}
