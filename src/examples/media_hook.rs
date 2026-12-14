//! The media listeners' page hook contract: the one export the page's `globalThis.hook` offers, declared by the
//! consumer (here, the example), never by typewright. One contract table: the contract and its export's marker.
//!
//! Revision History
//! - 2026-12-12T18:24:57Z @AI(typewright-v1 0.2.0 Phase B, on the owner's ruling "Contracts only (Recommended)"): NEW. The contract `media_listeners` narrows the page's hook to, in place of the untyped call it made.

/// The page hook's contract, read from `globalThis.hook`.
pub struct MediaHook;

impl crate::rust::module_contract::ModuleContract for MediaHook {
  fn exports() -> std::vec::Vec<crate::rust::export_spec::ExportSpec> {
    std::vec![crate::rust::export_spec::ExportSpec::of::<Done>()]
  }
}

/// `done(event: Event): void`: a video in the area has ended.
pub struct Done;

impl crate::rust::module_export::ModuleExport for Done {
  type Contract = MediaHook;
  type Signature = crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>;
  const NAME: &'static str = "done";
}
