//! `Block::new_promise` takes only an executor whose `reject` takes an `Error`: an executor rejecting with a string
//! does not compile.
//!
//! Revision History
//! - 2026-12-28T16:56:50Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's ruling "resolve + Error reject (Recommended)"): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::rust::script_kind::ScriptKind::Classic,
    typewright::rust::print_style::PrintStyle::SingleQuote,
    |b| {
      let settles = b.void_arrow2::<
        typewright::rust::fn1::Fn1<typewright::rust::ts_string::TsString, typewright::rust::ts_void::TsVoid>,
        typewright::rust::fn1::Fn1<typewright::rust::ts_string::TsString, typewright::rust::ts_void::TsVoid>,
        _,
      >(["resolve", "reject"], |b, _, reject| b.run(&reject.call1(&b.string("stopped"))))?;
      let _ = b.new_promise(&settles)?;
      std::result::Result::Ok(())
    },
  );
}
