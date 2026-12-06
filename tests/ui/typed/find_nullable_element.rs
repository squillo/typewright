//! Test: finding a nullable element is refused.
//! Justification: The found element must narrow to a plain value after the undefined guard.
//!
//! Revision History
//! - 2026-11-28T20:40:47Z @AI(typewright-v1 iteration landing I3, on the owner's ruling "Full combinator set"): NEW.

type Item = typewright::rust::nullable::Nullable<typewright::rust::ts_number::TsNumber>;

fn build<'s>(
  xs: &typewright::rust::ex::Ex<'s, typewright::rust::ts_array::TsArray<Item>>,
  predicate: &typewright::rust::ex::Ex<'s, typewright::rust::fn1::Fn1<Item, typewright::rust::ts_boolean::TsBoolean>>,
) {
  let _ = xs.find(predicate);
}

fn main() {}
