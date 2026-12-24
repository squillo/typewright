//! A decoded record (`Data<R>`) is no foreign global's type in any place: declared for a worker, it does not compile
//! either, though a worker's own types would.
//!
//! Revision History
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's rulings "B: Ambient+Reach (Recommended)" and "Yes, all of them (Recommended)"): NEW. Replaces the run-time refusal of such a declaration (`Data`, from `ForeignGlobal`'s annotation), which stays as the backstop of a reach carrier written by hand.

typewright::data_record! {
  #[derive(serde::Deserialize, serde::Serialize)]
  pub struct Sheet {
    pub title: String,
  }
}

type Worker = typewright::rust::in_worker::InWorker;

fn main() -> Result<(), typewright::error::build_error::BuildError> {
  // Test: declare a decoded record as a worker's global, and as a global of the page and a worker.
  // Justification: a place with no DOM still has no declaration of the record's interface.
  let _ = typewright::rust::foreign_global::ForeignGlobal::<typewright::rust::serde_trace::data::Data<Sheet>, Worker>::value("sheet")?;
  let _ = typewright::rust::foreign_global::ForeignGlobal::<
    typewright::rust::serde_trace::data::Data<Sheet>,
    (typewright::rust::in_page::InPage, Worker),
  >::value("sheetEverywhere")?;
  Ok(())
}
