//! A foreign function is called only in the places its type names: `foreign_call`, `foreign_call0`,
//! `foreign_call2` and `foreign_call3` of a contract in a place it does not name do not compile, whether its
//! places are one place marker or a tuple.
//!
//! Revision History
//! - 2026-12-22T02:30:50Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): NEW. Each call reads its function through `Block::foreign_read`, which raised `BuildError::ForeignGlobal` at run time before.

type Text = typewright::rust::ts_string::TsString;
type Number = typewright::rust::ts_number::TsNumber;
type Void = typewright::rust::ts_void::TsVoid;
type Page = typewright::rust::in_page::InPage;
type ContentScript = typewright::rust::in_content_script::InContentScript;
type ServiceWorker = typewright::rust::in_service_worker::InServiceWorker;
type Worker = typewright::rust::in_worker::InWorker;
type Global<T, P> = typewright::rust::foreign_global::ForeignGlobal<T, P>;
type Script = typewright::rust::script::Script;
const KIND: typewright::domain::artifact::script_kind::ScriptKind =
  typewright::domain::artifact::script_kind::ScriptKind::Classic;
const STYLE: typewright::domain::ts_module::print_style::PrintStyle =
  typewright::domain::ts_module::print_style::PrintStyle::SingleQuote;

fn main() -> Result<(), typewright::error::build_error::BuildError> {
  // Test: call a page function in a worker, a page-and-content-script function in a service worker, a page-and-worker
  // function in a content script and a function of three places in the fourth.
  // Justification: a call reads the function from the host first, so a place the host does not supply it in would
  // throw where the script calls it.
  let one = Global::<typewright::rust::fn1::Fn1<Text, Void>, Page>::function("widgetOne")?;
  let none = Global::<typewright::rust::fn0::Fn0<Number>, (Page, ContentScript)>::function0("widgetNone")?;
  let two = Global::<typewright::rust::fn2::Fn2<Text, Text, Void>, (Page, Worker)>::function2("widgetTwo")?;
  let three = Global::<typewright::rust::fn3::Fn3<Text, Text, Text, Void>, (Page, ContentScript, ServiceWorker)>::function3("widgetThree")?;
  let _ = Script::worker_iife(KIND, STYLE, |b| b.foreign_call(&one, &b.string("a")).map(drop));
  let _ = Script::service_worker_iife(KIND, STYLE, |b| b.foreign_call0(&none).map(drop));
  let _ = Script::content_script_iife(KIND, STYLE, |b| {
    b.foreign_call2(&two, &b.string("a"), &b.string("b")).map(drop)
  });
  let _ = Script::worker_iife(KIND, STYLE, |b| {
    b.foreign_call3(&three, &b.string("a"), &b.string("b"), &b.string("c")).map(drop)
  });
  Ok(())
}
