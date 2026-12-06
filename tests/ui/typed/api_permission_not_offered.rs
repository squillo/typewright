//! Only the API permissions in the closed set may be requested: there is no `tabs` variant and no string door.
//!
//! Revision History
//! - 2026-12-05T03:18:19Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and G8 "Guard NaN and blank (Recommended)"): NEW.

fn main() {
  let _ = typewright::rust::api_permission::ApiPermission::Tabs;
}
