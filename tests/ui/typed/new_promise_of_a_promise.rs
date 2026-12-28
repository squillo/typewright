//! `Block::new_promise` settles only with a settled value: an executor whose `resolve` takes a `Promise` does not
//! compile, since JavaScript would adopt that promise and the result would not be a promise of a promise.
//!
//! Revision History
//! - 2026-12-28T16:56:50Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's ruling "resolve + Error reject (Recommended)"): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::rust::script_kind::ScriptKind::Classic,
    typewright::rust::print_style::PrintStyle::SingleQuote,
    |b| {
      let settles = b.void_arrow2::<
        typewright::rust::fn1::Fn1<
          typewright::rust::promise::Promise<typewright::rust::ts_string::TsString>,
          typewright::rust::ts_void::TsVoid,
        >,
        typewright::rust::fn1::Fn1<typewright::rust::es::error::Error, typewright::rust::ts_void::TsVoid>,
        _,
      >(["resolve", "reject"], |_, _, _| std::result::Result::Ok(()))?;
      let _ = b.new_promise(&settles)?;
      std::result::Result::Ok(())
    },
  );
}
