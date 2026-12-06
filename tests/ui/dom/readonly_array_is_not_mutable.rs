//! Test: a readonly array does not pass where a mutable array of the same element is wanted.
//! Justification: `navigator.languages` is `ReadonlyArray<string>` and `MutationObserverInit.attributeFilter` is
//! `string[]`; TypeScript refuses the readonly array there, because the one who takes it may push to it. A
//! `TsReadonlyArray<T>` extends nothing but itself (the owner's ruling "New TsReadonlyArray<T>"), so the setter refuses it.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let navigator = b.navigator()?;
      let languages =
        typewright::rust::dom::window::navigator_language::NavigatorLanguageMembers::languages(
          &navigator,
        )?;
      let init = typewright::rust::dom::core::mutation_observer_init::MutationObserverInit::new()
        .attribute_filter(&languages)
        .build()?;
      b.constant("init", &init)?;
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-26T15:49:45Z @AI(typewright-v1 TW-7 arrays, on the owner's ruling "New TsReadonlyArray<T>"): NEW.
