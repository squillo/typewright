//! Test: comparing a string with a number does not compile.
//! Justification: `===` between types that do not overlap is TypeScript's TS2367; here the two
//! operands must have the SAME type, so the mistake has no constructor.

fn main() {
  let _ = squillo_tsgen::domain::typed::script::Script::iife(
    squillo_tsgen::domain::artifact::script_kind::ScriptKind::Classic,
    squillo_tsgen::domain::ts_module::print_style::PrintStyle::HouseClassic,
    |b| {
      let text = b.string("a");
      let number = b.number(1.0);
      let _ = text.strict_eq(&number);
      std::result::Result::Ok(())
    },
  );
}
