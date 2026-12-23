//! A binary foreign call needs both arguments.
//!
//! Revision History
//! - 2026-11-29T17:30:35Z @AI(typewright-v1 foreign function arity, on the owner's ruling "Fn0 to Fn3 (Recommended)"): NEW. Pin the rejected call.
//! - 2026-12-22T02:30:06Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): the host function names its place, `InPage`, in its type; a blank line is gone so the pinned line keeps its number. Its `.stderr` echoes `foreign_call2`'s signature, which gained `P, I`; the error and the line it points at are unchanged.

type N = typewright::rust::ts_number::TsNumber;
type F = typewright::rust::fn2::Fn2<N, N, N>;
fn build<'s>(
  b: &mut typewright::rust::block::Block<'s, '_, N, typewright::rust::in_page::InPage>,
  host: &typewright::rust::foreign_global::ForeignGlobal<F, typewright::rust::in_page::InPage>,
) {
  // Test: supply only the first argument of a binary function.
  // Justification: omitting a required argument would give the host undefined.
  let _ = b.foreign_call2(host, &b.number(1.0));
}

fn main() {}
