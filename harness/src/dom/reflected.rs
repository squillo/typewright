//! `REFLECTED`: the element properties that are views of a string attribute, as `(property, attribute)`.
//!
//! `className` is the `class` attribute and `id` is the `id` attribute. Each is an accessor on
//! `Element.prototype` that reads and writes the attribute table (so `getAttribute`, the selector engine and
//! `classList` all see it); none keeps a copy. A new reflected property is one row here.
//!
//! Revision History
//! - 2026-10-24T16:55:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `(property, attribute)` of every string-reflected property of an element.
pub const REFLECTED: [(&str, &str); 2] = [("className", "class"), ("id", "id")];
