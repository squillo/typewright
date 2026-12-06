//! Share named declarations between record and enum views.
//!
//! Revision History
//! - 2026-12-03T23:18:12Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Share named declarations between record and enum views.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A named wire type, including records and externally tagged enums.
pub trait Schema: serde::de::DeserializeOwned + Sized + 'static {
  /// Visit child schemas after serde has traced this declaration.
  fn trace_fields(
    trace: crate::rust::serde_trace::data_trace::DataTrace,
  ) -> Result<
    crate::rust::serde_trace::data_trace::DataTrace,
    crate::error::serde_trace_error::SerdeTraceError,
  >;
}

impl<R: crate::rust::serde_trace::record::Record> Schema for R {
  fn trace_fields(
    trace: crate::rust::serde_trace::data_trace::DataTrace,
  ) -> Result<
    crate::rust::serde_trace::data_trace::DataTrace,
    crate::error::serde_trace_error::SerdeTraceError,
  > {
    R::trace_fields(trace)
  }
}
