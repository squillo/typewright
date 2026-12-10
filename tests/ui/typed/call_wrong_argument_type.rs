//! A call of a function of two, four or five parameters requires each argument's declared type, the last one too.
//!
//! Revision History
//! - 2026-12-10T13:25:11Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): NEW (G11). Pin the rejected calls.

type N = typewright::rust::ts_number::TsNumber;
type S = typewright::rust::ts_string::TsString;
type V = typewright::rust::ts_void::TsVoid;

fn build<'s>(
  b: &mut typewright::rust::block::Block<'s, '_, V, typewright::rust::in_page::InPage>,
  two: &typewright::rust::ex::Ex<'s, typewright::rust::fn2::Fn2<N, S, V>>,
  four: &typewright::rust::ex::Ex<'s, typewright::rust::fn4::Fn4<N, N, N, S, V>>,
  five: &typewright::rust::ex::Ex<'s, typewright::rust::fn5::Fn5<N, N, N, N, S, V>>,
) {
  // Test: pass a number where each function declares a string as its last parameter.
  // Justification: the function relies on the type of each position independently, the last one included.
  let _ = two.call2(&b.number(1.0), &b.number(2.0));
  let _ = four.call4(&b.number(1.0), &b.number(2.0), &b.number(3.0), &b.number(4.0));
  let _ = five.call5(&b.number(1.0), &b.number(2.0), &b.number(3.0), &b.number(4.0), &b.number(5.0));
}

fn main() {}
