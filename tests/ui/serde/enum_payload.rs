//! Refuse a variant payload read at the wrong type.
//!
//! Revision History
//! - 2026-12-03T23:22:58Z @AI(PRD-875-EXT G7 DEC, on Scott's instruction to build the recommended options ("get to work on the obvious")): Refuse a variant payload read at the wrong type.

typewright::data_enum! {
  #[derive(serde::Deserialize)]
  pub enum Reply => ReplyView { Text(String), Retry }
}
fn invalid(view: ReplyView<'_>) {
  if let ReplyView::Text(value) = view {
    let _: typewright::rust::ex::Ex<'_,typewright::rust::ts_number::TsNumber> = value;
  }
}
fn main() {}
