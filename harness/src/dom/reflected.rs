//! `REFLECTED`: the element properties that are views of a string attribute, as `(property, attribute)`.
//!
//! `className` is the `class` attribute and `id` is the `id` attribute. Each is an accessor on
//! `Element.prototype` that reads and writes the attribute table (so `getAttribute`, the selector engine and
//! `classList` all see it); none keeps a copy. A new reflected property is one row here.
//!
//! Revision History
//! - 2026-10-24T16:55:00Z @AI(PRD-875-EXT P1): NEW.

/// `(property, attribute)` of every string-reflected property of an element.
pub const REFLECTED: [(&str, &str); 2] = [("className", "class"), ("id", "id")];
