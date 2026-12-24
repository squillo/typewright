//! A foreign function is declared for a place with no DOM only with a signature lib.webworker.d.ts can name: an
//! element as its result, or as a later argument, in a function declared for the page and a worker does not compile.
//!
//! Revision History
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's rulings "B: Ambient+Reach (Recommended)" and "Yes, all of them (Recommended)"): NEW. Replaces the run-time refusal of such a declaration (`ForeignAnnotation`, `foreign_signatures_check_types_in_every_advertised_environment`), which stays as the backstop of a reach carrier written by hand.

type Text = typewright::rust::ts_string::TsString;
type Number = typewright::rust::ts_number::TsNumber;
type Video = typewright::rust::html_video_element::HtmlVideoElement;
type PageAndWorker = (typewright::rust::in_page::InPage, typewright::rust::in_worker::InWorker);

fn main() -> Result<(), typewright::error::build_error::BuildError> {
  // Test: place a page-only type in the result or a later parameter and include a worker in the declaration.
  // Justification: a function available in several environments must have a usable signature in all of them.
  let _ = typewright::rust::foreign_global::ForeignGlobal::<typewright::rust::fn0::Fn0<Video>, PageAndWorker>::function0("Widget")?;
  let _ = typewright::rust::foreign_global::ForeignGlobal::<typewright::rust::fn2::Fn2<Text, Video, Number>, PageAndWorker>::function2("Widget")?;
  let _ = typewright::rust::foreign_global::ForeignGlobal::<typewright::rust::fn3::Fn3<Text, Number, Video, Number>, PageAndWorker>::function3("Widget")?;
  Ok(())
}
