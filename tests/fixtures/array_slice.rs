//! `slice` on arrays (G22), shared by the byte pins, the corpus and the Boa vector: a negative start that keeps the
//! last elements, a cap of `0` (which keeps them all, since `-0` is `0`), a cap past the length, a start and an end, a
//! start at the end (an empty array) and a slice of the empty array; and a queue kept to its last `keep` lines by
//! writing `log.lines = log.lines.slice(-keep)` into a state record, the form `while (len > cap) shift()` takes.
//!
//! Revision History
//! - 2026-12-10T14:05:45Z @AI(typewright-v1 G22 for the STC content script, on the owner's ruling "Bounded recursion"): NEW.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

typewright::state_record! {
  /// A log kept to its last lines.
  pub struct Log {
    pub lines: typewright::rust::ts_array::TsArray<typewright::rust::ts_string::TsString>,
  }
}

pub fn program() -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let items = b.constant(
        "items",
        &b.array(&b.number(1.0), &[&b.number(2.0), &b.number(3.0)])?,
      )?;
      b.constant("lastTwo", &items.slice(&b.number(-2.0), None)?)?;
      let cap = b.constant("cap", &b.number(0.0))?;
      b.constant("capZero", &items.slice(&cap.negate(), None)?)?;
      b.constant("capPast", &items.slice(&b.number(-5.0), None)?)?;
      b.constant(
        "middle",
        &items.slice(&b.number(1.0), Some(&b.number(2.0)))?,
      )?;
      let none = b.constant("none", &items.slice(&b.number(3.0), None)?)?;
      b.constant("noneTail", &none.slice(&b.number(-2.0), None)?)?;
      let first = b.array(
        &b.string("a"),
        &[&b.string("b"), &b.string("c"), &b.string("d")],
      )?;
      let log = b.state::<Log>("log", Log { lines: first })?;
      let trim = b.void_arrow1::<typewright::rust::ts_number::TsNumber, _>("keep", |b, keep| {
        let fields = log.places()?;
        b.set_field(
          &fields.lines,
          &fields.lines.get().slice(&keep.negate(), None)?,
        )
      })?;
      let trim = b.constant("trim", &trim)?;
      b.run(&trim.call1(&b.number(2.0)))?;
      b.constant("kept", &log.places()?.lines.get())?;
      Ok(())
    },
  )
}
