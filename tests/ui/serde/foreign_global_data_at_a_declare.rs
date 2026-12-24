//! A foreign global's type is printed in a `declare` outside every script, so it names no decoded record
//! (`Data<R>`), whose interface is declared only inside the script that decodes it: a decoded record, or a state
//! record holding one, as a global's type does not compile.
//!
//! Revision History
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's rulings "B: Ambient+Reach (Recommended)" and "Yes, all of them (Recommended)"): NEW. Replaces the run-time refusal of such a declaration (`Data`, from `ForeignGlobal`'s annotation), which stays as the backstop of a reach carrier written by hand.

typewright::data_record! {
  #[derive(serde::Deserialize, serde::Serialize)]
  pub struct Sheet {
    pub title: String,
  }
}

typewright::state_record! {
  /// A record holding a decoded record.
  pub struct Desk {
    pub sheet: typewright::rust::serde_trace::data::Data<Sheet>,
  }
}

type Page = typewright::rust::in_page::InPage;

fn main() -> Result<(), typewright::error::build_error::BuildError> {
  // Test: declare a decoded record, and a state record holding one, as a page's globals.
  // Justification: the ambient declaration would name an interface no declaration file declares.
  let _ = typewright::rust::foreign_global::ForeignGlobal::<typewright::rust::serde_trace::data::Data<Sheet>, Page>::value("sheet")?;
  let _ = typewright::rust::foreign_global::ForeignGlobal::<typewright::rust::state::State<Desk>, Page>::value("desk")?;
  Ok(())
}
