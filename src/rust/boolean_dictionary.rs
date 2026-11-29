//! The named dictionaries that occur beside a boolean in a DOM union.
//!
//! Revision History
//! - 2026-11-29T03:23:16Z @AI(PRD-875-EXT TW-7 general unions, on Scott's ruling "Structural name (Recommended)"): NEW.

/// A dictionary arm of `ValueOrBoolean`. Only generated dictionary markers implement this sealed bound.
pub trait BooleanDictionary: crate::rust::non_null::NonNull {}
