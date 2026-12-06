//! THE ONE ENCODER and the validated identifier: every JavaScript string literal the generator prints.
//!
//! typewright-v1 plan D5. The encoder writes a string literal in one of three quote styles; beyond the
//! escapes `serde_json` writes it escapes exactly the HTML script-data hazards (`<!--`, `<script`,
//! `</script`, ASCII case-insensitive) and U+2028/U+2029. The slice printers compose it over ordered
//! slices; `JsIdent` is the one validated identifier for value bindings, refusing the reserved words
//! and the restricted globals (the design book ch15 §527, §187); `check_property_key` is the one rule
//! for which object-literal keys may be printed.
//!
//! Revision History
//! - 2026-10-15T01:40:00Z @AI(typewright-v1 W0-A): NEW. Encoder, hazard scanner, identifier, slice printers.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): `restricted_globals` declared.
//! - 2026-10-15T08:14:00Z @AI(typewright-v1 W0-A review fix, round 2): `property_key` declared (the one
//!   home of the `__proto__` key refusal).
//! - 2026-11-15T00:30:00Z @AI(typewright-v1 TW-11 S1): `encode_comment` declared (the one comment encoder).
//! - 2026-11-15T05:30:00Z @AI(typewright-v1 TW-11 S1, L14): `unicode_ident` declared.
//! - 2026-11-18T14:32:00Z @AI(typewright-v1 TW-11, Unicode names, on the owner's ruling "A name enum per position"): `name`, the `Name` a declaration or a read holds (`Ascii` or `Unicode`).
//! - 2026-11-18T19:20:00Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "Reserve the name"): `trusted_html_wrapper` declared, the reserved name of the printer's Trusted Types wrapper.
//! - 2026-11-28T21:14:17Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Declare the shared generator name set.
//! - 2026-11-29T17:32:37Z @AI(typewright-v1 FU, on the owner's ruling "Intersect with TS 6.0.3"): Declare the two pinned scanner tables.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

pub mod encode;
pub mod encode_comment;
pub mod encode_into;
pub mod js_ident;
pub mod list_separator;
pub mod name;
pub mod object_body;
pub mod pair_rows;
pub mod property_key;
pub mod quote_style;
pub mod reserved_words;
pub mod restricted_globals;
pub mod script_data_hazard;
pub mod string_list;
pub mod trusted_html_wrapper;
// typewright-v1 TW-11 S1 (L14): the Unicode identifier type, a sibling of `js_ident`.
pub mod unicode_ident;

// The names owned by the generator.
pub(crate) mod generator_name;

// The inclusive identifier starts in the pinned TypeScript scanner.
mod typescript_identifier_start;
// The inclusive identifier continuations in the pinned TypeScript scanner.
mod typescript_identifier_part;
