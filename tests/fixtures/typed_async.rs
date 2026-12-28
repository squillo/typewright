//! A typed async program shared by the byte pins, corpus and Boa vector.
//!
//! Revision History
//! - 2026-11-28T22:17:33Z @AI(typewright-v1 TW-11 typed async, on the owner's ruling "Expression body when it can"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

pub fn program() -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  type Number = typewright::rust::ts_number::TsNumber;
  type Pending = typewright::rust::promise::Promise<Number>;
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let source = b.async_arrow(|inner| Ok(inner.body().number(7.0)))?;
      let pending = b.constant("pending", &source.call0())?;
      let adopt = b.async_arrow1::<Pending, _, _>("input", |_, input| Ok((**input).clone()))?;
      let adopted = b.constant("adopted", &adopt.call1(&pending))?;
      let check = b.async_arrow1::<Pending, _, _>("job", |inner, job| {
        let value = inner.await_const("value", job)?;
        Ok(value.strict_eq(&inner.body().number(7.0)))
      })?;
      let result = b.constant("result", &check.call1(&adopted))?;
      let done = b.async_void_arrow(|inner| inner.wait(&result))?;
      b.run(&done.call0())?;
      Ok(())
    },
  )
}
