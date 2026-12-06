//! A find predicate must account for holes in the receiver.
//!
//! Revision History
//! - 2026-11-29T17:44:26Z @AI(typewright-v1 typed fixes, on the owner's ruling "Predicate takes T | undefined"): NEW.

fn main() {
  // Test: try to pass a number-only predicate to find on each array marker.
  // Justification: find visits every index, including an empty slot in either kind of array.
  type N = typewright::rust::ts_number::TsNumber;
  type Pred = typewright::rust::fn1::Fn1<N, typewright::rust::ts_boolean::TsBoolean>;
  fn check<'s>(
    mutable: &typewright::rust::ex::Ex<'s, typewright::rust::ts_array::TsArray<N>>,
    readonly: &typewright::rust::ex::Ex<'s, typewright::rust::ts_readonly_array::TsReadonlyArray<N>>,
    pred: &typewright::rust::ex::Ex<'s, Pred>,
  ) {
    let _ = mutable.find(pred);
    let _ = readonly.find(pred);
  }
}
