//! The response body of the next page of items.
//!
//! Revision History
//! - 2026-12-03T21:24:35Z @AI(typewright-v1 tour rebuild, on the owner's ruling "Rebuild on typed layer"): Decode before rendering the next page of results.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

crate::data_record! {
  /// The wire body accepted by the tour program.
  #[derive(serde::Deserialize,serde::Serialize)]
  pub struct ItemsPage { pub items: Vec<String> }
}
