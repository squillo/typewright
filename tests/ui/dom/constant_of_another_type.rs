//! Test: `Event`'s `AT_TARGET` is not read from an `Element`.
//! Justification: an `Element` is not an `Event`, so `element.AT_TARGET` is `undefined` at run time and TypeScript
//! refuses it (TS2339, "Property 'AT_TARGET' does not exist on type 'Element'"); `DomConstant::of` asks that the
//! value's type extend the constant's owner.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let selector = b.string("p");
      let lookup = document.query_selector(&selector)?;
      let maybe = b.constant("maybe", &lookup)?;
      let element = b.guard_not_null(&maybe)?;
      let phase = typewright::rust::event::Event::AT_TARGET.of(&*element)?;
      b.constant("phase", &phase)?;
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-24T16:05:04Z @AI(typewright-v1 TW-7 (c) constants, on the owner's ruling "Read by name"): NEW.
