//! `PageActivation`: what the extension page stores when a page is activated for a workflow.
//!
//! Revision History
//! - 2026-12-05T03:12:52Z @AI(PRD-875-EXT 14-stc-consumer, on Scott's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and G8 "Guard NaN and blank (Recommended)"): NEW.

crate::data_record! {
  /// A page's activation: the workflow, when it expires, and the class of writes it allows.
  #[derive(serde::Deserialize,serde::Serialize)]
  pub struct PageActivation { pub workflow_id: String, pub expires_at_ms: f64, pub write_class: String }
}
