//! A foreign global names each of its places once: a tuple of places that names one place twice, in two, three or
//! four positions, is not a foreign global's places, so it declares nothing.
//!
//! Revision History
//! - 2026-12-22T02:30:50Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): NEW. The places of `ForeignGlobal<T, P>` replaced a list of environments, which could name one twice.

type Text = typewright::rust::ts_string::TsString;
type Page = typewright::rust::in_page::InPage;
type ContentScript = typewright::rust::in_content_script::InContentScript;
type ServiceWorker = typewright::rust::in_service_worker::InServiceWorker;

fn main() -> Result<(), typewright::error::build_error::BuildError> {
  // Test: declare a global for the page twice, for the page around a content script, and for a content script twice
  // among four places.
  // Justification: a place named twice is a slip for another place, and the declaration would hold one place fewer
  // than its type spells.
  let _ = typewright::rust::foreign_global::ForeignGlobal::<Text, (Page, Page)>::value("widgetTwice")?;
  let _ = typewright::rust::foreign_global::ForeignGlobal::<Text, (Page, ContentScript, Page)>::value("widgetThrice")?;
  let _ = typewright::rust::foreign_global::ForeignGlobal::<Text, (Page, ContentScript, ServiceWorker, ContentScript)>::value("widgetFour")?;
  Ok(())
}
