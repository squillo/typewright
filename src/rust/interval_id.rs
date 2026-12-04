//! The sealed handle returned by `Block::set_interval`.
//!
//! Revision History
//! - 2026-12-04T03:24:23Z @AI(PRD-875-EXT 12-interval, on Scott's ruling "Later slice, IntervalId (Recommended)"): Keep interval and timeout handles distinct.

/// An interval handle. Its TypeScript annotation is `number`.
#[derive(Debug)]
pub enum IntervalId {}

impl crate::rust::seal::Seal for IntervalId {}

impl crate::rust::ty::Ty for IntervalId {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::Some(crate::domain::ts_module::types::TsType::Number)
  }
}
