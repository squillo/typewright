//! The popup's module contract: the exports its WASM shim module offers, declared by the consumer (here, the example),
//! never by typewright. One contract table: the contract and each export's marker.
//!
//! Revision History
//! - 2026-12-05T09:37:26Z @AI(typewright-v1 16-module-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The shim module's file, `wasm/shim.js`, a compile-time path.
pub struct ShimModule;

impl crate::domain::ts_module::static_path::StaticPath for ShimModule {
  const PATH: &'static str = "./wasm/shim.js";
}

/// The shim module's contract.
pub struct PopupModule;

impl crate::rust::module_contract::ModuleContract for PopupModule {
  fn exports() -> std::vec::Vec<crate::rust::export_spec::ExportSpec> {
    std::vec![
      crate::rust::export_spec::ExportSpec::of::<Init>(),
      crate::rust::export_spec::ExportSpec::of::<Version>(),
      crate::rust::export_spec::ExportSpec::of::<OriginKey>(),
      crate::rust::export_spec::ExportSpec::of::<SiteLabel>(),
      crate::rust::export_spec::ExportSpec::of::<SiteTitle>(),
      crate::rust::export_spec::ExportSpec::of::<Summarize>(),
      crate::rust::export_spec::ExportSpec::of::<Compose>(),
      crate::rust::export_spec::ExportSpec::of::<Row>(),
    ]
  }
}

type Text = crate::rust::ts_string::TsString;

/// `default(wasmUrl: string): Promise<unknown>`: loads the WASM.
pub struct Init;

impl crate::rust::module_export::ModuleExport for Init {
  type Contract = PopupModule;
  type Signature =
    crate::rust::fn1::Fn1<Text, crate::rust::promise::Promise<crate::rust::unknown::Unknown>>;
  const NAME: &'static str = "default";
}

/// `version(): string`.
pub struct Version;

impl crate::rust::module_export::ModuleExport for Version {
  type Contract = PopupModule;
  type Signature = crate::rust::fn0::Fn0<Text>;
  const NAME: &'static str = "version";
}

/// `origin_key(origin: string): string`.
pub struct OriginKey;

impl crate::rust::module_export::ModuleExport for OriginKey {
  type Contract = PopupModule;
  type Signature = crate::rust::fn1::Fn1<Text, Text>;
  const NAME: &'static str = "origin_key";
}

/// `site_label(origin: string): string`.
pub struct SiteLabel;

impl crate::rust::module_export::ModuleExport for SiteLabel {
  type Contract = PopupModule;
  type Signature = crate::rust::fn1::Fn1<Text, Text>;
  const NAME: &'static str = "site_label";
}

/// `site_title(origin: string): string`.
pub struct SiteTitle;

impl crate::rust::module_export::ModuleExport for SiteTitle {
  type Contract = PopupModule;
  type Signature = crate::rust::fn1::Fn1<Text, Text>;
  const NAME: &'static str = "site_title";
}

/// `summarize(a: string, b: string, c: string): string`.
pub struct Summarize;

impl crate::rust::module_export::ModuleExport for Summarize {
  type Contract = PopupModule;
  type Signature = crate::rust::fn3::Fn3<Text, Text, Text, Text>;
  const NAME: &'static str = "summarize";
}

/// `compose(a: string, b: string, c: string): string`.
pub struct Compose;

impl crate::rust::module_export::ModuleExport for Compose {
  type Contract = PopupModule;
  type Signature = crate::rust::fn3::Fn3<Text, Text, Text, Text>;
  const NAME: &'static str = "compose";
}

/// `row(origin: string, workflow: string | null, state: string): string`.
pub struct Row;

impl crate::rust::module_export::ModuleExport for Row {
  type Contract = PopupModule;
  type Signature = crate::rust::fn3::Fn3<Text, crate::rust::nullable::Nullable<Text>, Text, Text>;
  const NAME: &'static str = "row";
}
