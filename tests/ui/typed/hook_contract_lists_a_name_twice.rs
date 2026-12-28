//! `hook_contract!`'s `const ENTRIES` refuses two entries with the same name at `cargo check`.
//!
//! Revision History
//! - 2026-12-28T04:46:28Z @AI(typewright-v1 0.2.0 overlay publish door, on the owner's ruling "Publish over hooks (Recommended)"): NEW.

struct Overlay;
struct Present;
struct PresentAgain;

typewright::hook_contract! {
  impl HookContract for Overlay {
    const GLOBAL = "overlay";
    const ENTRIES = [Present, PresentAgain];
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
  impl HookEntry for PresentAgain {
    type Contract = Overlay;
    type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
    const NAME = "present";
  }
}

fn main() {}
