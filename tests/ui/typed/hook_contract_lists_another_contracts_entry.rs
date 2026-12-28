//! `hook_contract!`'s `const ENTRIES` takes only the contract's own entries: an entry of another contract does not
//! compile.
//!
//! Revision History
//! - 2026-12-28T04:46:28Z @AI(typewright-v1 0.2.0 overlay publish door, on the owner's ruling "Publish over hooks (Recommended)"): NEW.

struct Overlay;
struct Other;
struct Elsewhere;

typewright::hook_contract! {
  impl HookContract for Other {
    const GLOBAL = "other";
  }
}

typewright::hook_entry! {
  impl HookEntry for Elsewhere {
    type Contract = Other;
    type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
    const NAME = "elsewhere";
  }
}

typewright::hook_contract! {
  impl HookContract for Overlay {
    const GLOBAL = "overlay";
    const ENTRIES = [Elsewhere];
  }
}

fn main() {}
