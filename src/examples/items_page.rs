//! The response body of the next page of items.
//!
//! Revision History
//! - 2026-12-03T21:24:35Z @AI(PRD-875-EXT tour rebuild, on Scott's ruling "Rebuild on typed layer"): Decode before rendering the next page of results.

crate::data_record! {
  /// The wire body accepted by the tour program.
  #[derive(serde::Deserialize,serde::Serialize)]
  pub struct ItemsPage { pub items: Vec<String> }
}
