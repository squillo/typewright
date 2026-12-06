//! Test: a checked slot over a readonly array does not compile.
//! Justification: a slot is how an array element is written (the owner's rulings "All three" and "Write only; reads
//! guarded"), and a readonly array is never written (the owner's ruling "New TsReadonlyArray<T>"), so `Block::if_slot`
//! takes only a `TsArray`.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let read = b.void_arrow1::<
        typewright::rust::ts_readonly_array::TsReadonlyArray<typewright::rust::ts_string::TsString>,
        _,
      >("items", |inner, items| {
        let zero = inner.number(0.0);
        let index = inner.constant("index", &zero)?;
        inner.if_slot(items, &index, |_, _| std::result::Result::Ok(()))?;
        std::result::Result::Ok(())
      })?;
      b.constant("read", &read)?;
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-26T14:24:50Z @AI(typewright-v1 TW-7 arrays, on the owner's ruling "New TsReadonlyArray<T>"): NEW.
