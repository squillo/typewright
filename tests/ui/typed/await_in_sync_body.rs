//! Test: a synchronous body cannot bind an awaited value.
//! Justification: an await must print inside its own async function.
//!
//! Revision History
//! - 2026-11-28T22:17:34Z @AI(PRD-875-EXT TW-11 typed async, on Scott's ruling "Expression body when it can"): NEW.

fn check<'s>(b: &mut typewright::rust::block::Block<'s, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>, p: &typewright::rust::ex::Ex<'s, typewright::rust::promise::Promise<typewright::rust::ts_number::TsNumber>>) {
  let _ = b.await_const("n", p);
}

fn main() {}
