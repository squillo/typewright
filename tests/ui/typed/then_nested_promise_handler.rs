//! A native promise adopts its input before calling a fulfilment handler.
//!
//! Revision History
//! - 2026-11-29T03:12:10Z @AI(typewright-v1 unpushed landings review, on the owner's ruling "Adversarial correctness and security review"): NEW.
//! - 2026-11-29T17:29:18Z @AI(typewright-v1 typed fixes, on the owner's ruling "Settled payloads only (Recommended)"): NEW. Reject a nested fulfilment payload.
//! - 2026-12-22T02:30:06Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): the input names its place, `InPage`, in its type, and `value` takes a name alone, on two lines, so the pinned line keeps its number. The pin is unchanged.

fn main() -> Result<(), typewright::error::build_error::BuildError> {
  // Test: a fulfilment handler for a nested promise tries to call then on its argument.
  // Justification: JavaScript has already adopted that inner promise and delivers a number.
  type N = typewright::rust::ts_number::TsNumber;
  type P<T> = typewright::rust::promise::Promise<T>;
  let input =
    typewright::rust::foreign_global::ForeignGlobal::<P<P<N>>, typewright::rust::in_page::InPage>::value("sampleJob")?;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let job = b.foreign_read(&input)?;
      let consume = b.void_arrow1::<P<N>, _>("inner", |b, inner| {
        let visit = b.void_arrow1::<N, _>("value", |_, _| Ok(()))?;
        b.run(&inner.then(&visit)?)
      })?;
      b.run(&job.then(&consume)?)
    },
  )?;
  std::println!("{}", typewright::domain::compile_native::compile_native(&module).ts());
  Ok(())
}
