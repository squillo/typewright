//! Checked JSON data in the current script.
//!
//! Revision History
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-03T23:18:12Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Admit named enum schemas.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

pub trait WireSeal {}
impl WireSeal for String {}
impl WireSeal for bool {}
impl WireSeal for u8 {}
impl WireSeal for u16 {}
impl WireSeal for u32 {}
impl WireSeal for u64 {}
impl WireSeal for i8 {}
impl WireSeal for i16 {}
impl WireSeal for i32 {}
impl WireSeal for i64 {}
impl WireSeal for f32 {}
impl WireSeal for f64 {}
impl<T: crate::rust::serde_trace::wire::Wire> WireSeal for Vec<T> {}
impl<T: crate::rust::serde_trace::wire::Wire> WireSeal for Option<T> {}
impl<T: crate::rust::serde_trace::schema::Schema> WireSeal for T {}

impl<T: crate::rust::serde_trace::wire::Wire> WireSeal for std::collections::BTreeMap<String, T> {}
impl<T: crate::rust::serde_trace::wire::Wire> WireSeal for std::collections::HashMap<String, T> {}
