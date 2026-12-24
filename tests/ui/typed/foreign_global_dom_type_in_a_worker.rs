//! A foreign global is declared for a place with no DOM (a service worker, a worker) only with a type
//! lib.webworker.d.ts declares too: an element, or a state record holding one, declared for a worker, a service
//! worker, or every place, does not compile.
//!
//! Revision History
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's rulings "B: Ambient+Reach (Recommended)" and "Yes, all of them (Recommended)"): NEW. Replaces the run-time refusal of such a declaration (`ForeignAnnotation`, the first assertion of `foreign_annotations_are_checked_in_the_place_that_reads_them`), which stays as the backstop of a reach carrier written by hand.

type Video = typewright::rust::html_video_element::HtmlVideoElement;
type Page = typewright::rust::in_page::InPage;
type ContentScript = typewright::rust::in_content_script::InContentScript;
type ServiceWorker = typewright::rust::in_service_worker::InServiceWorker;
type Worker = typewright::rust::in_worker::InWorker;

typewright::state_record! {
  /// A record holding an element.
  pub struct Held {
    pub video: Video,
  }
}

fn main() -> Result<(), typewright::error::build_error::BuildError> {
  // Test: declare an element for every place, for a worker and for a service worker, and a state record holding
  // one for a worker.
  // Justification: a worker has no DOM, so the declaration would name an interface its lib does not declare, and
  // the record's field would too.
  let _ = typewright::rust::foreign_global::ForeignGlobal::<Video, (Page, ContentScript, ServiceWorker, Worker)>::value("Widget")?;
  let _ = typewright::rust::foreign_global::ForeignGlobal::<Video, Worker>::value("widgetInWorker")?;
  let _ = typewright::rust::foreign_global::ForeignGlobal::<Video, ServiceWorker>::value("widgetInServiceWorker")?;
  let _ = typewright::rust::foreign_global::ForeignGlobal::<typewright::rust::state::State<Held>, Worker>::value("held")?;
  Ok(())
}
