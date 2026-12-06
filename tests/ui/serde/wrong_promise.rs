//! A refused use of the JSON boundary.
//!
//! Revision History
//! - 2026-12-03T21:27:44Z @AI(typewright-v1 G7, on the owner's ruling "data_record! macro (Recommended)"): Pin the rejection of unchecked schema and field uses.

typewright::data_record! {
  #[derive(serde::Deserialize)]
  pub struct Page { pub items: Vec<String> }
}
fn invalid<'s>(value: typewright::rust::ex::Ex<'s,typewright::rust::promise::Promise<typewright::rust::ts_string::TsString>>, b: &mut typewright::rust::block::Block<'s,'_,typewright::rust::ts_void::TsVoid,typewright::rust::in_page::InPage>) {
  let _ = value.then_decode::<Page>(b);
}
fn main() {}
