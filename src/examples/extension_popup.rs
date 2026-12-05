//! `extension_popup`: the typed builders an extension popup needs, in one classic script built only through the
//! typed layer (`rust`).
//!
//! It recovers from malformed JSON (`try_`), reads a field of a parsed frame and narrows a list in it
//! (`json_field`, `if_array`), writes JSON back (`json_stringify`), keeps a typed set, edits strings (`slice`,
//! `replace`, `length`), formats a number in base 16, rolls `Math.random`, and calls `chrome.runtime`, a port,
//! `chrome.storage.local`, `chrome.permissions` and the registered content scripts. Each result is handed to the
//! consumer-declared function `report(key, text)`.
//!
//! Where it is pinned. Its printed bytes: `tests/suite/printer_roundtrip.rs`. Its behaviour, run in Boa with a
//! stand-in `chrome` and `report`: `harness/tests/suite/modules.rs`. NOT run in a browser, and `chrome` is the
//! stand-in's, not an extension's.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(PRD-875-EXT 14-stc-consumer, on Scott's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-05T03:35:33Z @AI(PRD-875-EXT 14-stc-consumer, on Scott's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `permissions_request` takes its API permissions; the popup asks for none, so it prints as before.

/// The shim's path inside the extension package.
pub struct ShimFile;

impl crate::domain::ts_module::static_path::StaticPath for ShimFile {
  const PATH: &'static str = "wasm/shim.js";
}

/// The program, as a classic script.
///
/// ```
/// let module = typewright::examples::extension_popup::program()?;
/// let js = typewright::domain::compile_native::compile_native(&module).js().to_owned();
/// std::assert!(js.contains("} catch {"));
/// # std::result::Result::Ok::<(), typewright::error::build_error::BuildError>(())
/// ```
///
/// # Errors
///
/// None in practice: every name is fixed.
pub fn program() -> std::result::Result<
  crate::domain::ts_module::module::TsModule,
  crate::error::build_error::BuildError,
> {
  type Text = crate::rust::ts_string::TsString;
  type Void = crate::rust::ts_void::TsVoid;
  let report = crate::rust::foreign_global::ForeignGlobal::<crate::rust::fn2::Fn2<Text, Text, Void>>::function2(
    "report",
    &[crate::domain::environment::target_environment::Environment::Page],
  )?;
  crate::rust::script::Script::iife(
    crate::domain::artifact::script_kind::ScriptKind::Classic,
    crate::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    |b| {
      /// `report(key, text);`.
      fn tell<'s>(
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
        >,
        key: &str,
        text: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
      ) -> std::result::Result<(), crate::error::build_error::BuildError> {
        let key = b.string(key);
        let call = b.foreign_call2(report, &key, text)?;
        b.run(&call)
      }
      b.try_(
        |t| {
          let broken = t.string("{");
          let parsed = t.json_parse(&broken)?;
          let text = t.json_stringify(&parsed)?;
          tell(t, &report, "broken", &text)
        },
        |c| {
          let caught = c.string("caught");
          tell(c, &report, "broken", &caught)
        },
      )?;
      let raw = b.string("{\"row\":{\"a\":1},\"actions\":[1,2]}");
      let parsed = b.json_parse(&raw)?;
      let frame = b.constant("frame", &parsed)?;
      let row = b.json_field(&frame, "row")?;
      let row_text = b.json_stringify(&row)?;
      tell(b, &report, "row", &row_text)?;
      let actions = b.json_field(&frame, "actions")?;
      let actions = b.constant("actions", &actions.unknown())?;
      b.if_array(&actions, |b, list| {
        let count = b.string_of(&list.length()?)?;
        tell(b, &report, "count", &count)
      })?;
      let seen = b.set_of::<Text>("seen")?;
      let origin = b.string("https://a.test");
      b.run(&seen.add(&origin)?)?;
      let held = seen.has(&origin)?;
      b.if_else(
        &held,
        |t| {
          let yes = t.string("yes");
          tell(t, &report, "held", &yes)
        },
        |e| {
          let no = e.string("no");
          tell(e, &report, "held", &no)
        },
      )?;
      let gone = b.string_of(&seen.delete(&origin)?)?;
      tell(b, &report, "deleted", &gone)?;
      let dashed = b.string("stc-a.test");
      let dot = b.string(".");
      let dollar = b.string("$&");
      let replaced = dashed.replace(&dot, &dollar)?;
      tell(b, &report, "replaced", &replaced)?;
      let four = b.number(4.0);
      let size = dashed.length()?;
      let tail = dashed.slice(&four, &size)?;
      tell(b, &report, "sliced", &tail)?;
      let n = b.number(255.0);
      let hex = n.to_string_radix(crate::rust::radix::Radix::R16)?;
      tell(b, &report, "hex", &hex)?;
      let roll = b.math_random()?;
      let roll = b.string_of(&roll)?;
      tell(b, &report, "roll", &roll)?;
      let url = b.extension_url::<ShimFile>()?;
      tell(b, &report, "url", &url)?;
      let manifest = b.runtime_manifest()?;
      let manifest = b.constant("manifest", &manifest)?;
      let name = b.string("popup");
      let opened = b.runtime_connect(&name)?;
      let port = b.constant("port", &opened)?;
      let on_message =
        b.void_arrow1::<crate::rust::json_value::JsonValue, _>("message", |b, message| {
          let text = b.json_stringify(message)?;
          tell(b, &report, "message", &text)
        })?;
      b.run(&port.on_message(&on_message))?;
      let on_disconnect = b.void_arrow(|b| {
        let yes = b.string("yes");
        tell(b, &report, "disconnected", &yes)
      })?;
      b.run(&port.on_disconnect(&on_disconnect))?;
      b.run(&port.post_message(&manifest))?;
      let key = b.string("grant");
      let keys = b.array(&key, &[])?;
      let call = b.storage_get(&keys)?;
      b.run(&call)?;
      let call = b.storage_set(&frame)?;
      b.run(&call)?;
      let call = b.storage_remove(&keys)?;
      b.run(&call)?;
      let pattern = b.string("https://a.test/*");
      let origins = b.array(&pattern, &[])?;
      let granted =
        b.void_arrow1::<crate::rust::ts_boolean::TsBoolean, _>("granted", |b, granted| {
          let text = b.string_of(granted)?;
          tell(b, &report, "granted", &text)
        })?;
      let contains = b.permissions_contains(&origins)?;
      b.run(&contains.then(&granted)?)?;
      let call = b.permissions_request(&origins, &[])?;
      b.run(&call)?;
      let call = b.permissions_remove(&origins)?;
      b.run(&call)?;
      let call = b.register_content_scripts(&row)?;
      b.run(&call)?;
      let id = b.string("stc-a");
      let ids = b.array(&id, &[])?;
      let call = b.unregister_content_scripts(&ids)?;
      b.run(&call)?;
      let failed = b.runtime_failed()?;
      b.if_else(
        &failed,
        |t| {
          let yes = t.string("yes");
          tell(t, &report, "failed", &yes)
        },
        |e| {
          let no = e.string("no");
          tell(e, &report, "failed", &no)
        },
      )
    },
  )
}
