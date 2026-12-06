//! The sealed handle returned by `Block::set_interval`.
//!
//! Revision History
//! - 2026-12-04T03:24:23Z @AI(typewright-v1 12-interval, on the owner's ruling "Later slice, IntervalId (Recommended)"): Keep interval and timeout handles distinct.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// An interval handle. Its TypeScript annotation is `number`.
#[derive(Debug)]
pub enum IntervalId {}

impl crate::rust::seal::Seal for IntervalId {}

impl crate::rust::ty::Ty for IntervalId {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::Some(crate::domain::ts_module::types::TsType::Number)
  }
}
