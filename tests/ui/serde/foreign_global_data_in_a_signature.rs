//! A foreign function's signature is printed in a `declare` outside every script, so it names no decoded record
//! (`Data<R>`): a function taking one, or giving an array of them, does not compile.
//!
//! Revision History
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's rulings "B: Ambient+Reach (Recommended)" and "Yes, all of them (Recommended)"): NEW. Replaces the run-time refusal of such a declaration (`Data`, from `ForeignGlobal`'s annotation), which stays as the backstop of a reach carrier written by hand.

typewright::data_record! {
  #[derive(serde::Deserialize, serde::Serialize)]
  pub struct Sheet {
    pub title: String,
  }
}

type Sheets = typewright::rust::ts_array::TsArray<typewright::rust::serde_trace::data::Data<Sheet>>;
type Page = typewright::rust::in_page::InPage;

fn main() -> Result<(), typewright::error::build_error::BuildError> {
  // Test: declare a function of one argument taking a decoded record, and a function of none giving an array of them.
  // Justification: the ambient declaration would name an interface no declaration file declares.
  let _ = typewright::rust::foreign_global::ForeignGlobal::<
    typewright::rust::fn1::Fn1<typewright::rust::serde_trace::data::Data<Sheet>, typewright::rust::ts_void::TsVoid>,
    Page,
  >::function("keep")?;
  let _ = typewright::rust::foreign_global::ForeignGlobal::<typewright::rust::fn0::Fn0<Sheets>, Page>::function0("sheets")?;
  Ok(())
}
