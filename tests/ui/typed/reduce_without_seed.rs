//! Test: a reduction cannot omit its seed.
//! Justification: An empty input must have a defined result.
//!
//! Revision History
//! - 2026-11-28T20:40:47Z @AI(typewright-v1 iteration landing I3, on the owner's ruling "Full combinator set"): NEW.

type N = typewright::rust::ts_number::TsNumber;

fn build<'s>(
  xs: &typewright::rust::ex::Ex<'s, typewright::rust::ts_array::TsArray<N>>,
  fold: &typewright::rust::ex::Ex<'s, typewright::rust::fn2::Fn2<N, N, N>>,
) {
  let _ = xs.reduce(fold);
}

fn main() {}
