//! Test: a handle cannot be carried out of the script that made it.
//! Justification: the script's brand is higher-ranked over the build closure, so a handle from one
//! script can never be used in another (which would read a name that script never declared).

fn main() {
  let mut leaked = std::option::Option::None;
  let _ = squillo_tsgen::domain::typed::script::Script::iife(
    squillo_tsgen::domain::artifact::script_kind::ScriptKind::Classic,
    squillo_tsgen::domain::ts_module::print_style::PrintStyle::HouseClassic,
    |b| {
      leaked = std::option::Option::Some(b.string("x"));
      std::result::Result::Ok(())
    },
  );
  let _ = leaked;
}
