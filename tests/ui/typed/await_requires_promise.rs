//! Test: an async body awaits only a typed promise.
//! Justification: passing a plain number violates the builder contract.
//!
//! Revision History
//! - 2026-11-28T22:17:34Z @AI(PRD-875-EXT TW-11 typed async, on Scott's ruling "Expression body when it can"): NEW.

fn check<'s>(b: &mut typewright::rust::async_block::AsyncBlock<'s, '_, typewright::rust::ts_number::TsNumber, typewright::rust::in_page::InPage>) {
  let number = b.body().number(1.0);
  let _ = b.await_const("n", &number);
}

fn main() {}
