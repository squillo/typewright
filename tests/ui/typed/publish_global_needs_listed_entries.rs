//! `Block::publish_global` takes only a hook contract that lists its entries: one declared without `const ENTRIES` does
//! not compile.
//!
//! Revision History
//! - 2026-12-28T04:46:28Z @AI(typewright-v1 0.2.0 overlay publish door, on the owner's ruling "Publish over hooks (Recommended)"): NEW.

struct Unlisted;

typewright::hook_contract! {
  impl HookContract for Unlisted {
    const GLOBAL = "unlisted";
  }
}

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::rust::script_kind::ScriptKind::Classic,
    typewright::rust::print_style::PrintStyle::SingleQuote,
    |b| b.publish_global::<Unlisted, _>(|_, _| std::result::Result::Ok(())),
  );
}
