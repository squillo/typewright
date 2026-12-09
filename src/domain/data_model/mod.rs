//! The data model: ONE declaration model shaped like Rust's serde data model, and its ONE mapping to TypeScript.
//!
//! the owner, 2026-11-19: "from a Rust -> N Lang, there are a lot of symatnic similitarities. I'd like to find a
//! holsitic solution", then on cards "One Rust-semantic core" and "Types now, code later". Rust and N Lang meet
//! here: a Rust type and a type of N Lang's type IR (nlang_codegen `type_ir`, whose `rust` target prints it as
//! serde Rust) both lower into these values, and the values have one TypeScript spelling, the type of the value
//! on the wire. A front end is an adapter that builds these values; nothing here knows which one did.
//!
//! What the model holds, and its spelling (N_BOOK §24.8 "Type Mapping", except `Result`, on the owner's ruling
//! "{ Ok: T } | { Err: E }"):
//!
//! | Data model | TypeScript |
//! |---|---|
//! | `Scalar::Bool` | `boolean` |
//! | `Scalar::Str` | `string` |
//! | `Scalar::U8` to `Scalar::U64`, `Scalar::I8` to `Scalar::I64`, `Scalar::F32`, `Scalar::F64` | `number` |
//! | `DataType::Option(T)` | `T \| null` |
//! | `DataType::List(T)` | `T[]` |
//! | `DataType::Map(T)`, keyed by strings | `Record<string, T>` |
//! | `DataType::Result(T, E)`, the enum `Ok(T) \| Err(E)` | `{ Ok: T } \| { Err: E }` |
//! | `DataType::Named(N)` | `N` |
//! | `DataType::OneOf(["a", "b"])` | `'a' \| 'b'` |
//! | `DataShape::Record(fields)` | `export interface N { field: T; … }` |
//! | `DataShape::Enum(variants)`, externally tagged | `export type N = 'Unit' \| { Tag: T } \| { Tag: { a: T } } \| …;` |
//! | `DataShape::Alias(T)` | `export type N = T;` |
//!
//! An enum is externally tagged (serde's default; n_dm D32 for N Lang): a unit variant is its text, a newtype
//! variant is an object with its tag as the one key, and a struct variant is the same with an object of its fields
//! as the value. A unit variant's text is what the wire carries: a Rust
//! variant's serde name, an N Lang variant's type path (`<$::E::v>`, N_BOOK §24.8).
//!
//! Not in the model yet, each waiting for a consumer: bytes (§24.8 says `Uint8Array`, the serde_json wire is an
//! array of numbers: a card when it is needed), `char`, the 128-bit integers, `datetime`, the unit type, tuples
//! and a tuple variant of two or more fields. A front end refuses them; it never guesses.
//!
//! Revision History
//! - 2026-11-19T13:51:00Z @AI(typewright-v1, the data model, on the owner's rulings "One Rust-semantic core", "Types now, code later" and "{ Ok: T } | { Err: E }"): NEW.
//! - 2026-11-19T15:37:44Z @AI(typewright-v1, the data model, for the Rust front end on the owner's ruling "Trace its serde impl"): struct variants (`DataVariant::Struct`) in the table and the tagging paragraph.
//! - 2026-12-03T21:09:14Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Derive checking expressions from the data declarations.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-09T03:30:30Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): `ts_bindings`, `ts_rs_type` and `ts_rs_agreement`, appended last behind the `ts-rs` feature: the checked bindings specifier, ts-rs's spelling read back, and the agreement check of ts-rs's declarations with the serde trace.

pub mod data_decl;
pub mod data_field;
pub mod data_shape;
pub mod data_type;
pub mod data_variant;
pub mod scalar;
pub(crate) mod union_of;

// Checking expressions for data declarations.
pub mod decoders;

// The checked specifier a program imports ts-rs's declarations under.
#[cfg(feature = "ts-rs")]
pub mod ts_bindings;
// A type as ts-rs spells it, read back from its declaration text.
#[cfg(feature = "ts-rs")]
pub mod ts_rs_type;
// The agreement check of ts-rs's declarations with a serde trace.
#[cfg(feature = "ts-rs")]
pub mod ts_rs_agreement;
