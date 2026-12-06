//! Test: pushing to a readonly array does not compile.
//! Justification: lib.dom gives some arrays as `ReadonlyArray<T>`, which a script reads but does not change (the owner's
//! ruling "New TsReadonlyArray<T>"); `TsReadonlyArray` offers the index read and no `push`, as TypeScript has none on
//! `readonly T[]`.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let read = b.void_arrow1::<
        typewright::rust::ts_readonly_array::TsReadonlyArray<typewright::rust::ts_string::TsString>,
        _,
      >("items", |inner, items| {
        let a = inner.string("a");
        inner.run(&items.push(&a)?)?;
        std::result::Result::Ok(())
      })?;
      b.constant("read", &read)?;
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-26T14:24:50Z @AI(typewright-v1 TW-7 arrays, on the owner's ruling "New TsReadonlyArray<T>"): NEW.
