//! The named dictionaries that occur beside a boolean in a DOM union.
//!
//! Revision History
//! - 2026-11-29T03:23:16Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling "Structural name (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A dictionary arm of `ValueOrBoolean`. Only generated dictionary markers implement this sealed bound.
pub trait BooleanDictionary: crate::rust::non_null::NonNull {}
