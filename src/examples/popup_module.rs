//! The popup's module contract: the exports its WASM shim module offers, declared by the consumer (here, the example),
//! never by typewright. One contract table: the contract and each export's marker.
//!
//! Revision History
//! - 2026-12-05T09:37:26Z @AI(typewright-v1 16-module-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-14T15:03:24Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): the contract and its eight exports are declared with `module_contract!` and `module_export!`, the only implementations of the now sealed `ModuleContract` and `ModuleExport`; the same exports, in the same order, under the same names and markers.

/// The shim module's file, `wasm/shim.js`, a compile-time path.
pub struct ShimModule;

impl crate::domain::ts_module::static_path::StaticPath for ShimModule {
  const PATH: &'static str = "./wasm/shim.js";
}

/// The shim module's contract.
pub struct PopupModule;

crate::module_contract! {
  impl ModuleContract for PopupModule {
    exports = [Init, Version, OriginKey, SiteLabel, SiteTitle, Summarize, Compose, Row];
  }
}

type Text = crate::rust::ts_string::TsString;

/// `default(wasmUrl: string): Promise<unknown>`: loads the WASM.
pub struct Init;

crate::module_export! {
  impl ModuleExport for Init {
    type Contract = PopupModule;
    type Signature =
      crate::rust::fn1::Fn1<Text, crate::rust::promise::Promise<crate::rust::unknown::Unknown>>;
    const NAME = "default";
  }
}

/// `version(): string`.
pub struct Version;

crate::module_export! {
  impl ModuleExport for Version {
    type Contract = PopupModule;
    type Signature = crate::rust::fn0::Fn0<Text>;
    const NAME = "version";
  }
}

/// `origin_key(origin: string): string`.
pub struct OriginKey;

crate::module_export! {
  impl ModuleExport for OriginKey {
    type Contract = PopupModule;
    type Signature = crate::rust::fn1::Fn1<Text, Text>;
    const NAME = "origin_key";
  }
}

/// `site_label(origin: string): string`.
pub struct SiteLabel;

crate::module_export! {
  impl ModuleExport for SiteLabel {
    type Contract = PopupModule;
    type Signature = crate::rust::fn1::Fn1<Text, Text>;
    const NAME = "site_label";
  }
}

/// `site_title(origin: string): string`.
pub struct SiteTitle;

crate::module_export! {
  impl ModuleExport for SiteTitle {
    type Contract = PopupModule;
    type Signature = crate::rust::fn1::Fn1<Text, Text>;
    const NAME = "site_title";
  }
}

/// `summarize(a: string, b: string, c: string): string`.
pub struct Summarize;

crate::module_export! {
  impl ModuleExport for Summarize {
    type Contract = PopupModule;
    type Signature = crate::rust::fn3::Fn3<Text, Text, Text, Text>;
    const NAME = "summarize";
  }
}

/// `compose(a: string, b: string, c: string): string`.
pub struct Compose;

crate::module_export! {
  impl ModuleExport for Compose {
    type Contract = PopupModule;
    type Signature = crate::rust::fn3::Fn3<Text, Text, Text, Text>;
    const NAME = "compose";
  }
}

/// `row(origin: string, workflow: string | null, state: string): string`.
pub struct Row;

crate::module_export! {
  impl ModuleExport for Row {
    type Contract = PopupModule;
    type Signature = crate::rust::fn3::Fn3<Text, crate::rust::nullable::Nullable<Text>, Text, Text>;
    const NAME = "row";
  }
}
