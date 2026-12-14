//! A source that bypasses `script_url!` through `__private`, with a URL the loader refuses, fails the BUILD at
//! `Block::load_script`'s assert: the backstop of the sealed macro.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW.

struct Sneaky;

impl typewright::__private::script_url_seal::ScriptUrlSeal for Sneaky {}

impl typewright::rust::script_url::ScriptUrl for Sneaky {
  const URL: &'static str = "http://scripts.example/v1/sdk.js";
}

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    |b| {
      let ready = b.void_arrow(|_| Ok(()))?;
      b.load_script::<Sneaky>(&ready)
    },
  );
}
