//! Test: narrowing an element lookup to an unrelated class does not compile.
//! Justification: `instanceof MouseEvent` on an `Element | null` can never succeed; the guard
//! requires the class to be a subtype of what the value may hold, so it can only NARROW.

fn main() {
  let _ = squillo_tsgen::domain::typed::script::Script::iife(
    squillo_tsgen::domain::artifact::script_kind::ScriptKind::Classic,
    squillo_tsgen::domain::ts_module::print_style::PrintStyle::HouseClassic,
    |b| {
      let document = b.document();
      let selector = b.string("p");
      let lookup = document.query_selector(&selector)?;
      let maybe = b.constant("maybe", &lookup)?;
      let _ =
        b.guard_instance_of::<_, squillo_tsgen::domain::typed::mouse_event::MouseEvent>(&maybe);
      std::result::Result::Ok(())
    },
  );
}
