//! Test: carrying a checked slot out of the body of the check that proved it does not compile.
//! Justification: the check proves the index in bounds for its body only (Scott's rulings "All three" and "Write
//! only; reads guarded"); a slot kept for later could write after the proof no longer holds.

fn main() {
  let _ = typewright::domain::typed::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::HouseClassic,
    |b| {
      let a = b.string("a");
      let list = b.array(&a, &[]);
      let items = b.constant("items", &list)?;
      let zero = b.number(0.0);
      let index = b.constant("index", &zero)?;
      let mut kept = std::option::Option::None;
      b.if_slot(&items, &index, |_, slot| {
        kept = std::option::Option::Some(slot);
        std::result::Result::Ok(())
      })?;
      if let std::option::Option::Some(slot) = kept {
        b.set_slot(slot, &a)?;
      }
      std::result::Result::Ok(())
    },
  );
}
