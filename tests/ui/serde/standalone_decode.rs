//! A refused use of the JSON boundary.
//!
//! Revision History
//! - 2026-12-03T21:27:44Z @AI(typewright-v1 G7, on the owner's ruling "data_record! macro (Recommended)"): Pin the rejection of unchecked schema and field uses.

typewright::data_record! {
  #[derive(serde::Deserialize)]
  pub struct Page { pub items: Vec<String> }
}
fn invalid(value: &typewright::rust::ex::Ex<'_,typewright::rust::unknown::Unknown>) {
  let _ = typewright::rust::serde_trace::data::Data::<Page>::decode(value);
}
fn main() {}
