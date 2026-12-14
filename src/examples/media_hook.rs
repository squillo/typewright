//! The media listeners' page hook contract: the one export the page's `globalThis.hook` offers, declared by the
//! consumer (here, the example), never by typewright. One contract table: the contract and its export's marker.
//!
//! Revision History
//! - 2026-12-12T18:24:57Z @AI(typewright-v1 0.2.0 Phase B, on the owner's ruling "Contracts only (Recommended)"): NEW. The contract `media_listeners` narrows the page's hook to, in place of the untyped call it made.
//! - 2026-12-14T15:03:24Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): the contract and its export are declared with `module_contract!` and `module_export!`, the only implementations of the now sealed `ModuleContract` and `ModuleExport`; the same export, name and marker.

/// The page hook's contract, read from `globalThis.hook`.
pub struct MediaHook;

crate::module_contract! {
  impl ModuleContract for MediaHook {
    exports = [Done];
  }
}

/// `done(event: Event): void`: a video in the area has ended.
pub struct Done;

crate::module_export! {
  impl ModuleExport for Done {
    type Contract = MediaHook;
    type Signature = crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>;
    const NAME = "done";
  }
}
