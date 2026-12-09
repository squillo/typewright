//! A shared decode of a data record ts-rs does not declare does not compile: `then_decode_shared` needs `ts_rs::TS`.
//!
//! Revision History
//! - 2026-12-09T03:32:22Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): NEW.

typewright::data_record! {
  #[derive(serde::Deserialize, serde::Serialize)]
  pub struct Unshared { pub id: u32 }
}

fn invalid<'s>(
  value: typewright::rust::ex::Ex<'s, typewright::rust::promise::Promise<typewright::rust::unknown::Unknown>>,
  b: &mut typewright::rust::block::Block<'s, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>,
) {
  let _ = value.then_decode_shared::<Unshared>(b);
}

fn main() {}
