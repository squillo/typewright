//! The extension page's JSON writes, built from typed parts (with `serde-trace`).
//!
//! It stores a per-origin toggle under a computed key, a page activation record under another, a `__proto__` key
//! (an own property, never the prototype), every key of a list denied at once, and a number read from text; it
//! registers a content script built as a record, and asks for host origins and the `debugger` permission in one
//! request. Each value reaches the consumer-declared `report(key, text)` as JSON text. The byte pins are in
//! `tests/suite/printer_roundtrip.rs`; the run against a stand-in `chrome` in `harness/tests/suite/modules.rs`.
//!
//! Revision History
//! - 2026-12-05T03:12:52Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and G8 "Guard NaN and blank (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T02:22:19Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): `report` names its place, `InPage`, in its type, and `tell` takes a page global; `function2` takes a name alone (census mechanism D). Printed output unchanged.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// The program.
///
/// # Errors
///
/// A builder's refusal; none is expected.
pub fn program()
-> std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError> {
  type Text = crate::rust::ts_string::TsString;
  type Void = crate::rust::ts_void::TsVoid;
  let report = crate::rust::foreign_global::ForeignGlobal::<
    crate::rust::fn2::Fn2<Text, Text, Void>,
    crate::rust::in_page::InPage,
  >::function2("report")?;
  crate::rust::script::Script::iife(
    crate::domain::artifact::script_kind::ScriptKind::Classic,
    crate::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    |b| {
      /// `report(key, JSON.stringify(value));`.
      fn tell<'s, T: crate::rust::json_text::JsonText>(
        b: &mut crate::rust::block::Block<
          's,
          '_,
          crate::rust::ts_void::TsVoid,
          crate::rust::in_page::InPage,
        >,
        report: &crate::rust::foreign_global::ForeignGlobal<
          crate::rust::fn2::Fn2<
            crate::rust::ts_string::TsString,
            crate::rust::ts_string::TsString,
            crate::rust::ts_void::TsVoid,
          >,
          crate::rust::in_page::InPage,
        >,
        key: &str,
        value: &crate::rust::ex::Ex<'s, T>,
      ) -> std::result::Result<(), crate::error::build_error::BuildError> {
        let text = b.json_stringify(value)?;
        let key = b.string(key);
        let call = b.foreign_call2(report, &key, &text)?;
        b.run(&call)
      }
      let origin = b.constant("origin", &b.string("https://a.test"))?;
      let on = b.boolean(true);
      let toggle_key = b.string("toggle:").concat(&origin);
      let toggle = b.json_object(std::vec![crate::rust::json_entry::JsonEntry::new(
        &toggle_key,
        &on
      )])?;
      let toggle = b.constant("toggle", &toggle)?;
      let call = b.storage_set(&toggle)?;
      b.run(&call)?;
      tell(b, &report, "toggle", &toggle)?;
      let mut writes = b.record_writes::<crate::examples::page_activation::PageActivation>()?;
      writes.field::<String>(&b.string("wf-1"))?;
      writes.field::<f64>(&b.json_number(1700))?;
      writes.field::<String>(&b.string("drive"))?;
      let activation = b.data_record(writes)?;
      let activation_key = b.string("page_activation:").concat(&origin);
      let page = b.json_object(std::vec![crate::rust::json_entry::JsonEntry::new(
        &activation_key,
        &activation
      )])?;
      let page = b.constant("page", &page)?;
      let call = b.storage_set(&page)?;
      b.run(&call)?;
      tell(b, &report, "activation", &page)?;
      let proto = b.json_object(std::vec![crate::rust::json_entry::JsonEntry::new(
        &b.string("__proto__"),
        &on
      )])?;
      let proto = b.constant("proto", &proto)?;
      tell(b, &report, "proto", &proto)?;
      let keys = b.array(&b.string("a"), &[&b.string("b")])?;
      let denied = b.json_object_of_keys(&keys, &b.boolean(false))?;
      let denied = b.constant("denied", &denied)?;
      let call = b.storage_set(&denied)?;
      b.run(&call)?;
      tell(b, &report, "denied", &denied)?;
      let mut writes = b.record_writes::<crate::examples::content_script::ContentScript>()?;
      writes.field::<String>(&b.string("stc-a"))?;
      writes.field::<Vec<String>>(&b.array(&b.string("https://a.test/*"), &[])?)?;
      writes.field::<Vec<String>>(&b.array(&b.string("content.js"), &[])?)?;
      writes.field::<String>(&b.string("document_idle"))?;
      let script = b.data_record(writes)?;
      let scripts = b.constant("scripts", &b.array(&script, &[])?)?;
      let call = b.register_content_scripts(&scripts)?;
      b.run(&call)?;
      tell(b, &report, "scripts", &scripts)?;
      let limit = b.constant("limit", &b.string("42"))?;
      let limit = b.guard_json_number(&limit)?;
      tell(b, &report, "limit", &limit)?;
      let origins = b.array(&b.string("https://a.test/*"), &[])?;
      let call = b.permissions_request(
        &origins,
        &[crate::rust::api_permission::ApiPermission::Debugger],
      )?;
      b.run(&call)
    },
  )
}
