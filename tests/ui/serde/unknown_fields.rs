//! A refused use of the JSON boundary.
//!
//! Revision History
//! - 2026-12-03T21:27:44Z @AI(typewright-v1 G7, on the owner's ruling "data_record! macro (Recommended)"): Pin the rejection of unchecked schema and field uses.

fn invalid<'s>(value: typewright::rust::ex::Ex<'s,typewright::rust::unknown::Unknown>) {
  let _ = value.fields();
}
fn main() {}
