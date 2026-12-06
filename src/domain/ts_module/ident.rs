//! The model's identifier node — PRE-DECLARED and empty at the charter; owned by M1A.
//!
//! The identifier CHECK already has its one home, `domain::js_literal::js_ident::JsIdent` (W0-A,
//! validated at construction). This module holds the model's node over it and never a second
//! validator (typewright-v1 plan M1A; UCE-JOINT question 8: the nlang_x engine's TypeScript target
//! validates through `JsIdent` too).
//!
//! Revision History
//! - 2026-10-15T02:40:00Z @AI(typewright-v1 W0-A): NEW placeholder, no items. Owner: M1A.
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   `Binding` placed here.
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial, review fix): `Binding` moved to its own leaf
//!   `binding.rs` (a file is named for its item; `Binding` is a declared name plus its annotation, not
//!   the identifier node this leaf is reserved for). W0-A's placeholder text above is restored
//!   verbatim; still no items.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
