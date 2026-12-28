//! `GlobalWrites::set` takes only an entry its contract lists: an entry of the contract left out of `const ENTRIES`
//! does not compile.
//!
//! Revision History
//! - 2026-12-28T04:46:28Z @AI(typewright-v1 0.2.0 overlay publish door, on the owner's ruling "Publish over hooks (Recommended)"): NEW.

struct Overlay;
struct Present;
struct Hidden;

typewright::hook_contract! {
  impl HookContract for Overlay {
    const GLOBAL = "overlay";
    const ENTRIES = [Present];
  }
}

typewright::hook_entry! {
  impl HookEntry for Present {
    type Contract = Overlay;
    type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
    const NAME = "present";
  }
}

typewright::hook_entry! {
  impl HookEntry for Hidden {
    type Contract = Overlay;
    type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
    const NAME = "hidden";
  }
}

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::rust::script_kind::ScriptKind::Classic,
    typewright::rust::print_style::PrintStyle::SingleQuote,
    |b| {
      b.publish_global::<Overlay, _>(|b, entries| {
        let hidden = b.void_arrow(|_| std::result::Result::Ok(()))?;
        entries.set::<Hidden>(&hidden);
        std::result::Result::Ok(())
      })
    },
  );
}
