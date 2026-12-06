//! A binary foreign call needs both arguments.
//!
//! Revision History
//! - 2026-11-29T17:30:35Z @AI(typewright-v1 foreign function arity, on the owner's ruling "Fn0 to Fn3 (Recommended)"): NEW. Pin the rejected call.

type N = typewright::rust::ts_number::TsNumber;
type F = typewright::rust::fn2::Fn2<N, N, N>;

fn build<'s>(
  b: &mut typewright::rust::block::Block<'s, '_, N, typewright::rust::in_page::InPage>,
  host: &typewright::rust::foreign_global::ForeignGlobal<F>,
) {
  // Test: supply only the first argument of a binary function.
  // Justification: omitting a required argument would give the host undefined.
  let _ = b.foreign_call2(host, &b.number(1.0));
}

fn main() {}
