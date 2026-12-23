//! A foreign call requires the argument type at each position.
//!
//! Revision History
//! - 2026-11-29T17:30:35Z @AI(typewright-v1 foreign function arity, on the owner's ruling "Fn0 to Fn3 (Recommended)"): NEW. Pin the rejected call.
//! - 2026-12-22T02:30:06Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): the host function names its place, `InPage`, in its type; a blank line is gone so the pinned line keeps its number. The pin is unchanged.

type N = typewright::rust::ts_number::TsNumber;
type S = typewright::rust::ts_string::TsString;
type F = typewright::rust::fn3::Fn3<N, S, N, S>;
fn build<'s>(
  b: &mut typewright::rust::block::Block<'s, '_, N, typewright::rust::in_page::InPage>,
  host: &typewright::rust::foreign_global::ForeignGlobal<F, typewright::rust::in_page::InPage>,
) {
  // Test: pass a number in the middle position of a number, string, number contract.
  // Justification: the host relies on the type of each position independently.
  let wrong = b.number(2.0);
  let _ = b.foreign_call3(host, &b.number(1.0), &wrong, &b.number(3.0));
}

fn main() {}
