//! `SharedPage`: the response body of `shared_load`, a data model whose Rust type derives both serde and
//! `ts_rs::TS`. Its `u64` field is spelled `number` by ts-rs only under the large-integer setting `number`, which
//! the example's bindings use.
//!
//! Revision History
//! - 2026-12-09T03:31:17Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): NEW.

crate::data_record! {
  /// A page of shared items and the total count: ts-rs declares it, and the serde trace checks it on the wire.
  #[derive(serde::Deserialize, serde::Serialize, ts_rs::TS)]
  #[serde(rename_all = "camelCase")]
  pub struct SharedPage {
    pub items: Vec<crate::examples::shared_item::SharedItem>,
    pub total_count: u64,
  }
}
