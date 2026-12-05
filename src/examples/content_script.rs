//! `ContentScript`: one content script the extension page registers.
//!
//! Revision History
//! - 2026-12-05T03:12:52Z @AI(PRD-875-EXT 14-stc-consumer, on Scott's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and G8 "Guard NaN and blank (Recommended)"): NEW.

crate::data_record! {
  /// A registered content script: its id, the pages it matches, its files, and when it runs.
  #[derive(serde::Deserialize,serde::Serialize)]
  pub struct ContentScript {
    pub id: String,
    pub matches: Vec<String>,
    pub js: Vec<String>,
    #[serde(rename = "runAt")]
    pub run_at: String,
  }
}
