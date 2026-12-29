//! A function body that may read its own `arguments` is no arrow: a gap's `constant`, which holds a `const` arrow, refuses
//! it, so it never prints where `arguments` would name an enclosing function's.
//!
//! Revision History
//! - 2026-12-29T04:19:53Z @AI(typewright-v1 0.2.0 own arguments, on the owner's rulings "Typed, function bodies only (Recommended)" and "Void, 0-5 params (Recommended)"): NEW.

type Effect = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::rust::script_kind::ScriptKind::Classic,
    typewright::rust::print_style::PrintStyle::SingleQuote,
    |b| {
      b.forward::<Effect, _>("outer", |gap, _| {
        let body = gap.void_function(|_, _| Ok(()))?;
        gap.constant("held", &body)?;
        gap.void_arrow(|_| Ok(()))
      })
      .map(|_| ())
    },
  );
}
