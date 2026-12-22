//! The Rust front end of the data model: a Rust type's own serde impl, traced, as declarations of
//! `domain::data_model` (behind the `serde-trace` feature).
//!
//! the owner, 2026-11-19, on a card, "Trace its serde impl": the front end reads what serde itself does, through
//! serde-reflection (MIT OR Apache-2.0), so a field's name, a rename and a variant's order come from the impl that
//! writes the wire and cannot drift from it. The trace reads the type's `Deserialize`, so a traced type needs one.
//!
//! How a trace is used: `DataTrace::of::<Root>()`, then `.and::<E>()` for each enum the types hold (a struct's
//! trace reaches one variant of an enum it holds; serde-reflection traces an enum in full only when it is traced
//! itself), then `.decls()`. The declarations come in the order of their names.
//!
//! What a trace lowers to (the model's one TypeScript spelling is in `domain::data_model`):
//!
//! | serde form | Data model |
//! |---|---|
//! | `bool`, `String`, `u8` to `u64`, `i8` to `i64`, `f32`, `f64` | `DataType::Scalar` of the same width |
//! | `Option<T>` | `DataType::Option` |
//! | a sequence (`Vec<T>`, a set) | `DataType::List` |
//! | a map keyed by strings | `DataType::Map` |
//! | a struct or enum, by name | `DataType::Named` |
//! | a struct with named fields | `DataShape::Record` |
//! | a newtype struct | `DataShape::Alias` of what it wraps |
//! | an enum, externally tagged | `DataShape::Enum`, variants in declaration order |
//! | a unit, newtype or struct variant | `DataVariant::Unit`, `Newtype` or `Struct` |
//!
//! What is refused (`SerdeTraceError`), never guessed: `u128`, `i128`, `char`, bytes, `()`, a tuple, a fixed-length
//! array, a map with another key, a unit or tuple struct, a tuple variant, and any name TypeScript cannot write;
//! and, by the trace itself, untagged, internally tagged and adjacently tagged enums, `flatten`, an enum not traced
//! in full, and two types of one name (two instances of one generic).
//!
//! NOT SEEN by a trace of `Deserialize`: `#[serde(skip_serializing_if = …)]`. A field the Serialize impl may omit is
//! declared as always present. A type that omits fields on the wire is not described exactly.
//!
//! Revision History
//! - 2026-11-19T15:56:14Z @AI(typewright-v1, the Rust front end, on the owner's ruling "Trace its serde impl"): NEW.
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-03T23:18:12Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Expose the typed enum schema and its view.
//! - 2026-12-05T03:35:33Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `field_writes`, appended last: a data record's fields written from typed values.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-09T03:30:58Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): `ts_rs_bindings`, `ts_rs_closure` and `then_decode_shared`, appended last behind the `ts-rs` feature: a decode whose declarations are imported from ts-rs's bindings after the agreement check.
//! - 2026-12-22T03:42:34Z @AI(typewright-v1 0.2.0 Phase C TsRs, on the owner's ruling "Everywhere, bytes kept (Recommended)"): comments only: `ts_rs_bindings` are the bindings a shared decode takes its declarations from, in any script; no declaration changes.

pub mod data_trace;
pub(crate) mod lower_container;
pub(crate) mod lower_fields;
pub(crate) mod lower_format;
pub(crate) mod lower_variant;
pub(crate) mod member_name_of;
pub(crate) mod type_name_of;

// record.
pub mod record;

// wire seal.
mod wire_seal;

// wire.
pub mod wire;

// field reads.
pub mod field_reads;

// data.
pub mod data;

// data record.
pub mod data_record;

// then decode.
pub mod then_decode;

// The annotation of a traced data record.
pub mod local_data;

// Declarations owned by this script.
pub(crate) mod data_registry;

// Named wire types.
pub mod schema;

// Typed branches of externally tagged enums.
pub mod enum_view;

// Enum and view declarations.
pub mod data_enum;

// The typed writes of a data record's fields.
pub mod field_writes;

// The ts-rs bindings a shared decode takes its declarations from, in any script, with `ts-rs`.
#[cfg(feature = "ts-rs")]
pub mod ts_rs_bindings;

// The exported types a root reaches, read through ts-rs's API, with `ts-rs`.
#[cfg(feature = "ts-rs")]
pub(crate) mod ts_rs_closure;

// The decode whose declarations are imported from ts-rs's bindings, with `ts-rs`.
#[cfg(feature = "ts-rs")]
pub mod then_decode_shared;
