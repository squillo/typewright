//! A shared decode of a data record ts-rs does not declare does not compile: `then_decode_shared` needs `ts_rs::TS`.
//!
//! Revision History
//! - 2026-12-09T03:32:22Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): NEW.
//! - 2026-12-22T03:48:16Z @AI(typewright-v1 0.2.0 Phase C TsRs, on the owner's ruling "Everywhere, bytes kept (Recommended)"): the call gives the bindings, `shared`, as `then_decode_shared` now takes them; the refusal is still the missing `ts_rs::TS` bound, re-pinned.

typewright::data_record! {
  #[derive(serde::Deserialize, serde::Serialize)]
  pub struct Unshared { pub id: u32 }
}

fn invalid<'s>(
  value: typewright::rust::ex::Ex<'s, typewright::rust::promise::Promise<typewright::rust::unknown::Unknown>>,
  b: &mut typewright::rust::block::Block<'s, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>,
  shared: &typewright::rust::serde_trace::ts_rs_bindings::TsRsBindings,
) {
  let _ = value.then_decode_shared::<Unshared>(b, shared);
}

fn main() {}
