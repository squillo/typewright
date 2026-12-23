//! Test: a void result cannot select a void body for a value arrow.
//! Justification: Otherwise the body would gain the void-only guards.
//!
//! Revision History
//! - 2026-11-28T20:40:47Z @AI(typewright-v1 iteration landing I2, on the owner's ruling "Expression body when it can"): NEW.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): moved from `tests/ui/typed/` to `tests/ui/dom/`, which run with every area on: `AnyFunction` is crate-private now, so it left the eight types that implement `NonNull` the diagnostic lists, and the eighth is `Made<E>` with `dom-core` on and `Promise<T>` without, so the pin changes with the areas that are on. No program text changes.

fn build(block: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>) {
  let _ = block.arrow1::<typewright::rust::ts_number::TsNumber, typewright::rust::ts_void::TsVoid, _>("n", |_, _| unreachable!());
}

fn main() {}
