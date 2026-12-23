//! `module_export!` refuses, at `cargo check`, a signature that names a decoded record (`Data<R>`): its interface is
//! declared only inside the script that decodes it, so the module's declaration file could not name it.
//!
//! Revision History
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): NEW. Replaces the run-time refusal of such a contract (`Unannotatable` from `narrow` and `contract_declaration`), which stays as the backstop of an export whose seal was written by hand (`BuildError::Data`).

typewright::data_record! {
  #[derive(serde::Deserialize, serde::Serialize)]
  pub struct Sheet {
    pub title: String,
  }
}

struct Sheets;

struct Keep;

typewright::module_export! {
  impl ModuleExport for Keep {
    type Contract = Sheets;
    type Signature = typewright::rust::fn1::Fn1<
      typewright::rust::serde_trace::data::Data<Sheet>,
      typewright::rust::ts_void::TsVoid,
    >;
    const NAME = "keep";
  }
}

typewright::module_contract! {
  impl ModuleContract for Sheets {
    exports = [Keep];
  }
}

fn main() {}
