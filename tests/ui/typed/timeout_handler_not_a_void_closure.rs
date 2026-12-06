//! Test: `set_timeout` takes neither an arrow built elsewhere nor a closure whose body gives a value.
//! Justification: the callback is a typed arrow of no parameters that returns nothing, built by the door itself
//! over a fresh `void` block (the owner's ruling "Arrow-only, sealed id (Recommended)").
//!
//! Revision History
//! - 2026-12-01T19:39:30Z @AI(typewright-v1 tour gap G5, on the owner's ruling "Arrow-only, sealed id (Recommended)"): NEW.
//! - 2026-12-03T20:29:30Z @AI(typewright-v1 G5/G6, on the owner's ruling "Sealed timer cell (Recommended)"): Integrate the typed timer door and cell on the current scoped builder.

type Page<'s, 'b> = typewright::rust::block::Block<'s, 'b, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>;
type Number<'s> = std::result::Result<typewright::rust::ex::Ex<'s, typewright::rust::ts_number::TsNumber>, typewright::error::build_error::BuildError>;

fn built_elsewhere(b: &mut Page<'_, '_>) -> std::result::Result<(), typewright::error::build_error::BuildError> {
  let delay = b.number(300.0);
  let arrow = b.void_arrow(|_| std::result::Result::Ok(()))?;
  let _ = b.set_timeout(&delay, &arrow);
  std::result::Result::Ok(())
}

fn gives_a_value(b: &mut Page<'_, '_>) {
  let delay = b.number(300.0);
  let _ = b.set_timeout(&delay, |inner: &mut Page<'_, '_>| -> Number<'_> { std::result::Result::Ok(inner.number(1.0)) });
}

fn main() {}
