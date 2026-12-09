//! `SharedItem`: one entry of the shared page, a data model whose Rust type derives both serde and `ts_rs::TS`.
//!
//! Revision History
//! - 2026-12-09T03:31:17Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): NEW.

crate::data_record! {
  /// One entry of a shared page: ts-rs declares it, and the serde trace checks it on the wire.
  #[derive(serde::Deserialize, serde::Serialize, ts_rs::TS)]
  pub struct SharedItem { pub name: String }
}
