//! Test: calling a method on a possibly-null value does not compile.
//! Justification: `document.querySelector(..)` is `Element | null`; TypeScript only warns under
//! `strictNullChecks`, here the nullable offers no member at all until a guard narrows it.

fn main() {
  let _ = squillo_tsgen::domain::typed::script::Script::iife(
    squillo_tsgen::domain::artifact::script_kind::ScriptKind::Classic,
    squillo_tsgen::domain::ts_module::print_style::PrintStyle::HouseClassic,
    |b| {
      let document = b.document();
      let selector = b.string("p");
      let maybe = document.query_selector(&selector)?;
      let _ = maybe.closest(&selector);
      std::result::Result::Ok(())
    },
  );
}
