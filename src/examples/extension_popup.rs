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
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-05T03:35:33Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `permissions_request` takes its API permissions; the popup asks for none, so it prints as before.
//! - 2026-12-05T04:10:10Z @AI(typewright-v1 15-r3-elements, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for element insertion): `site_rows`, appended last, with `dom-html`: the popup's five element insertions through the node doors.
//! - 2026-12-05T09:37:26Z @AI(typewright-v1 16-module-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `module_calls`, appended last: the popup's WASM shim imported, its namespace narrowed by the consumer's contract (`examples::popup_module`), and each export called with its declared types.
//! - 2026-12-05T14:54:13Z @AI(typewright-v1 17-r3-tag, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for a found section parent): `site_rows_in_section`, appended last: the site rows with a found `section` holder, narrowed by `guard_tag`.
//! - 2026-12-05T14:59:41Z @AI(typewright-v1 18-hook-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `hook_exports`, appended last: the popup's five typed functions written into a test harness's hook object (`examples::popup_hooks`), when one is there.
//! - 2026-12-05T21:49:13Z @AI(typewright-v1 19-char-class, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `site_key`, appended last: a content-script id from an origin, every code unit outside ASCII letters and digits replaced by `-`.
//! - 2026-12-05T21:49:13Z @AI(typewright-v1 20-widen, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `toggle_listener`, appended last: `change` on a built checkbox, listened on through `widen::<HtmlElement>`.
//! - 2026-12-05T21:59:19Z @AI(typewright-v1 21-literal-guard, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `verb_dispatch`, appended last: a requested verb narrowed by `guard_literal` and matched exhaustively.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): `hook_exports`'s five `set` calls take no `?`: `HookWrites::set` cannot fail now that `hook_entry!` checks each name at `cargo check`. No printed byte changes.
//! - 2026-12-22T02:22:19Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): every foreign global names its place, `InPage`, in its type, and `tell` takes a page global; the constructors take a name alone (census mechanism D). Printed output unchanged.
//! - 2026-12-22T04:06:13Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): the popup's `bare` row passes `t.body().null()`, a bare `null` (`TsNull`), to `call3`, which takes one where its parameter is `string | null`; the printed popup is unchanged.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// The shim's path inside the extension package.
pub struct ShimFile;

impl crate::domain::ts_module::static_path::StaticPath for ShimFile {
  const PATH: &'static str = "wasm/shim.js";
}

/// The program, as a classic script.
///
/// ```
/// let program = typewright::examples::extension_popup::program()?;
/// let js = program.js().to_owned();
/// std::assert!(js.contains("} catch {"));
/// # std::result::Result::Ok::<(), typewright::error::build_error::BuildError>(())
/// ```
///
/// # Errors
///
/// None in practice: every name is fixed.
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
          crate::rust::in_page::InPage,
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

/// The popup's site rows (with `dom-html`): in the `div` that holds `#stc-site-list`, an `h2`, a `p` and a `ul`, each
/// inserted before the previous node's next sibling (`null` appends), then two checkbox rows, each an `input` put into
/// its `label` before the label's first child, a text node.
///
/// # Errors
///
/// A builder's refusal; none is expected.
#[cfg(feature = "dom-html")]
pub fn site_rows()
-> std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError> {
  crate::rust::script::Script::iife(
    crate::domain::artifact::script_kind::ScriptKind::Classic,
    crate::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    |b| {
      let lookup = crate::rust::dom::core::document::DocumentMembers::get_element_by_id(
        &*b.document(),
        &b.string("stc-site-list"),
      )?;
      let list = b.constant("list", &lookup)?;
      let list = b.guard_not_null(&list)?;
      let parent = crate::rust::dom::core::node::NodeMembers::parent_node(&*list)?;
      let holder = b.constant("holder", &parent)?;
      let holder = b
        .guard_instance_of::<_, crate::rust::dom::html::html_div_element::HtmlDivElement>(
          &holder,
        )?;
      let heading = b.build_element("heading", crate::rust::dom::tags::H2Tag)?;
      heading.element().append_text(b, &b.string("Sites"))?;
      let after = crate::rust::dom::core::node::NodeMembers::next_sibling(&*list)?;
      b.insert_node_before(&holder, &heading, &after)?;
      let note = b.build_element("note", crate::rust::dom::tags::PTag)?;
      note
        .element()
        .append_text(b, &b.string("Allowed sites run the extension."))?;
      let after = crate::rust::dom::core::node::NodeMembers::next_sibling(&heading.element())?;
      b.insert_node_before(&holder, &note, &after)?;
      let rows = b.build_element("rows", crate::rust::dom::tags::UlTag)?;
      let after = crate::rust::dom::core::node::NodeMembers::next_sibling(&note.element())?;
      b.insert_node_before(&holder, &rows, &after)?;
      for (label_name, box_name, text) in [
        ("allow", "allowBox", "Allow"),
        ("pause", "pauseBox", "Pause"),
      ] {
        let label = b.build_element(label_name, crate::rust::dom::tags::LabelTag)?;
        label.element().append_text(b, &b.string(text))?;
        let check = b.build_element(box_name, crate::rust::dom::tags::InputTag)?;
        crate::rust::dom::html::html_input_element::HtmlInputElementMembers::set_type(
          &check.element(),
          b,
          &b.string("checkbox"),
        )?;
        let first = crate::rust::dom::core::node::NodeMembers::first_child(&label.element())?;
        b.insert_node_before(&label.element(), &check, &first)?;
        b.insert_node_at_end(&holder, &label)?;
      }
      std::result::Result::Ok(())
    },
  )
}

/// The popup's module calls: in an async arrow, `import("./wasm/shim.js")` awaited inside a try, its namespace
/// narrowed by the contract `PopupModule` (a mismatch throws into the catch), `default` called and awaited, then
/// each export called and its result passed to `report`. A failed import or a refused namespace reports `refused`.
///
/// # Errors
///
/// A builder's refusal; none is expected.
pub fn module_calls()
-> std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError> {
  type Text = crate::rust::ts_string::TsString;
  type Void = crate::rust::ts_void::TsVoid;
  type Contract = crate::examples::popup_module::PopupModule;
  let report = crate::rust::foreign_global::ForeignGlobal::<
    crate::rust::fn2::Fn2<Text, Text, Void>,
    crate::rust::in_page::InPage,
  >::function2("report")?;
  crate::rust::script::Script::iife(
    crate::domain::artifact::script_kind::ScriptKind::Classic,
    crate::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    |b| {
      let run = b.async_void_arrow(|a| {
        a.try_(
          |t| {
            let loading = t.body().dynamic_import(
              crate::domain::ts_module::import_specifier::ImportSpecifier::literal::<
                crate::examples::popup_module::ShimModule,
              >(),
            )?;
            let loaded = t.await_const("loaded", &loading)?;
            let shim = loaded.narrow::<Contract>(t.body(), "shim")?;
            let wasm = t.body().string("wasm/shim_bg.wasm");
            let ready = shim
              .export::<crate::examples::popup_module::Init>()?
              .call1(&wasm);
            t.wait(&ready)?;
            let origin = t.body().string("https://a.test");
            let state = t.body().string("on");
            let workflow = t.body().string("wf-1");
            let results = [
              (
                "version",
                shim
                  .export::<crate::examples::popup_module::Version>()?
                  .call0(),
              ),
              (
                "key",
                shim
                  .export::<crate::examples::popup_module::OriginKey>()?
                  .call1(&origin),
              ),
              (
                "label",
                shim
                  .export::<crate::examples::popup_module::SiteLabel>()?
                  .call1(&origin),
              ),
              (
                "title",
                shim
                  .export::<crate::examples::popup_module::SiteTitle>()?
                  .call1(&origin),
              ),
              (
                "summary",
                shim
                  .export::<crate::examples::popup_module::Summarize>()?
                  .call3(&origin, &state, &workflow),
              ),
              (
                "composed",
                shim
                  .export::<crate::examples::popup_module::Compose>()?
                  .call3(&workflow, &origin, &state),
              ),
              (
                "row",
                shim.export::<crate::examples::popup_module::Row>()?.call3(
                  &origin,
                  &workflow.or_null(),
                  &state,
                ),
              ),
              (
                "bare",
                shim.export::<crate::examples::popup_module::Row>()?.call3(
                  &origin,
                  &t.body().null(),
                  &state,
                ),
              ),
            ];
            for (key, value) in results {
              let key = t.body().string(key);
              let call = t.body().foreign_call2(&report, &key, &value)?;
              t.body().run(&call)?;
            }
            std::result::Result::Ok(())
          },
          |c| {
            let key = c.body().string("module");
            let refused = c.body().string("refused");
            let call = c.body().foreign_call2(&report, &key, &refused)?;
            c.body().run(&call)
          },
        )
      })?;
      b.run(&run.call0())
    },
  )
}

/// The popup's site rows in a found `section` (with `dom-html`): in the `section` that holds `#stc-site-list`, narrowed
/// by `guard_tag`, an `h2`, a `p` and a `ul`, each
/// inserted before the previous node's next sibling (`null` appends), then two checkbox rows, each an `input` put into
/// its `label` before the label's first child, a text node.
///
/// # Errors
///
/// A builder's refusal; none is expected.
#[cfg(feature = "dom-html")]
pub fn site_rows_in_section()
-> std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError> {
  crate::rust::script::Script::iife(
    crate::domain::artifact::script_kind::ScriptKind::Classic,
    crate::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    |b| {
      let lookup = crate::rust::dom::core::document::DocumentMembers::get_element_by_id(
        &*b.document(),
        &b.string("stc-site-list"),
      )?;
      let list = b.constant("list", &lookup)?;
      let list = b.guard_not_null(&list)?;
      let parent = crate::rust::dom::core::node::NodeMembers::parent_node(&*list)?;
      let holder = b.constant("holder", &parent)?;
      let holder = b.guard_tag::<_, crate::rust::dom::tags::SectionTag>(&holder)?;
      let heading = b.build_element("heading", crate::rust::dom::tags::H2Tag)?;
      heading.element().append_text(b, &b.string("Sites"))?;
      let after = crate::rust::dom::core::node::NodeMembers::next_sibling(&*list)?;
      b.insert_node_before(&holder, &heading, &after)?;
      let note = b.build_element("note", crate::rust::dom::tags::PTag)?;
      note
        .element()
        .append_text(b, &b.string("Allowed sites run the extension."))?;
      let after = crate::rust::dom::core::node::NodeMembers::next_sibling(&heading.element())?;
      b.insert_node_before(&holder, &note, &after)?;
      let rows = b.build_element("rows", crate::rust::dom::tags::UlTag)?;
      let after = crate::rust::dom::core::node::NodeMembers::next_sibling(&note.element())?;
      b.insert_node_before(&holder, &rows, &after)?;
      for (label_name, box_name, text) in [
        ("allow", "allowBox", "Allow"),
        ("pause", "pauseBox", "Pause"),
      ] {
        let label = b.build_element(label_name, crate::rust::dom::tags::LabelTag)?;
        label.element().append_text(b, &b.string(text))?;
        let check = b.build_element(box_name, crate::rust::dom::tags::InputTag)?;
        crate::rust::dom::html::html_input_element::HtmlInputElementMembers::set_type(
          &check.element(),
          b,
          &b.string("checkbox"),
        )?;
        let first = crate::rust::dom::core::node::NodeMembers::first_child(&label.element())?;
        b.insert_node_before(&label.element(), &check, &first)?;
        b.insert_node_at_end(&holder, &label)?;
      }
      std::result::Result::Ok(())
    },
  )
}

/// The popup's test hooks: five typed functions, each passing what it is given to `report`, written into
/// `globalThis.__STC_TEST_HOOK__` when a harness has set it to an object (`examples::popup_hooks`).
///
/// # Errors
///
/// A builder's refusal; none is expected.
pub fn hook_exports()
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
      let granted = b.void_arrow1::<Text, _>("origin", |b, origin| {
        let call = b.foreign_call2(&report, &b.string("granted"), origin)?;
        b.run(&call)
      })?;
      let denied = b.void_arrow1::<Text, _>("origin", |b, origin| {
        let call = b.foreign_call2(&report, &b.string("denied"), origin)?;
        b.run(&call)
      })?;
      let ready = b.void_arrow(|b| {
        let call = b.foreign_call2(&report, &b.string("ready"), &b.string("yes"))?;
        b.run(&call)
      })?;
      let describe = b.arrow1::<Text, Text, _>("origin", |b, origin| {
        std::result::Result::Ok(b.string("site:").concat(origin))
      })?;
      let row = b.void_arrow3::<Text, Text, Text, _>(
        ["origin", "workflow", "state"],
        |b, origin, workflow, state| {
          let bar = b.string("|");
          let joined = origin
            .concat(&bar)
            .concat(workflow)
            .concat(&bar)
            .concat(state);
          let call = b.foreign_call2(&report, &b.string("row"), &joined)?;
          b.run(&call)
        },
      )?;
      b.export_hooks::<crate::examples::popup_hooks::PopupHook, _>(|h| {
        h.set::<crate::examples::popup_hooks::OnGrantGranted>(&granted);
        h.set::<crate::examples::popup_hooks::OnGrantDenied>(&denied);
        h.set::<crate::examples::popup_hooks::OnReady>(&ready);
        h.set::<crate::examples::popup_hooks::DescribeSite>(&describe);
        h.set::<crate::examples::popup_hooks::OnRow>(&row);
        std::result::Result::Ok(())
      })
    },
  )
}

/// The popup's content-script id: `"stc-non-catalog-" + siteOrigin.replace(/[^a-zA-Z0-9]/g, () => "-")`, reported as
/// `key`. `siteOrigin` is a consumer-declared global string.
///
/// # Errors
///
/// A builder's refusal; none is expected.
pub fn site_key()
-> std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError> {
  type Text = crate::rust::ts_string::TsString;
  type Void = crate::rust::ts_void::TsVoid;
  let report = crate::rust::foreign_global::ForeignGlobal::<
    crate::rust::fn2::Fn2<Text, Text, Void>,
    crate::rust::in_page::InPage,
  >::function2("report")?;
  let origin =
    crate::rust::foreign_global::ForeignGlobal::<Text, crate::rust::in_page::InPage>::value(
      "siteOrigin",
    )?;
  crate::rust::script::Script::iife(
    crate::domain::artifact::script_kind::ScriptKind::Classic,
    crate::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    |b| {
      let origin = b.foreign_read(&origin)?;
      let dash = b.string("-");
      let safe = origin.replace_all_outside(
        crate::domain::ts_module::char_class::CharClass::ASCII_ALNUM,
        &dash,
      )?;
      let key = b.constant("key", &b.string("stc-non-catalog-").concat(&safe))?;
      let call = b.foreign_call2(&report, &b.string("key"), &key)?;
      b.run(&call)
    },
  )
}

/// The popup's toggle (with `dom-html`): a built checkbox put into `#toggles`, its `change` listened on through
/// `widen::<HtmlElement>`, the handler reporting `checked` as `true` or `false`.
///
/// # Errors
///
/// A builder's refusal; none is expected.
#[cfg(feature = "dom-html")]
pub fn toggle_listener()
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
      let lookup = crate::rust::dom::core::document::DocumentMembers::get_element_by_id(
        &*b.document(),
        &b.string("toggles"),
      )?;
      let found = b.constant("found", &lookup)?;
      let holder =
        b.guard_instance_of::<_, crate::rust::dom::html::html_div_element::HtmlDivElement>(&found)?;
      let toggle = b.build_element("toggle", crate::rust::dom::tags::InputTag)?;
      crate::rust::dom::html::html_input_element::HtmlInputElementMembers::set_type(
        &toggle.element(),
        b,
        &b.string("checkbox"),
      )?;
      b.insert_node_at_end(&holder, &toggle)?;
      let widened = toggle
        .element()
        .widen::<crate::rust::html_element::HtmlElement>();
      b.listen(
        &widened,
        crate::rust::dom::events::Change,
        "event",
        false,
        |h, _| {
          let checked =
            crate::rust::dom::html::html_input_element::HtmlInputElementMembers::checked(
              &toggle.element(),
            )?;
          let text = h.string_of(&checked)?;
          let call = h.foreign_call2(&report, &h.string("checked"), &text)?;
          h.run(&call)
        },
      )
    },
  )
}

/// The popup's verb dispatch (with `dom-core`): a `fallback` verb held as the literal union, then the consumer-declared
/// global `requestedVerb` narrowed to `Verb` by
/// `guard_literal`, then matched exhaustively, each arm reporting its verb.
///
/// # Errors
///
/// A builder's refusal; none is expected.
#[cfg(feature = "dom-core")]
pub fn verb_dispatch()
-> std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError> {
  type Text = crate::rust::ts_string::TsString;
  type Void = crate::rust::ts_void::TsVoid;
  type Verb = crate::rust::literal::Literal<crate::examples::verb::Verb>;
  let report = crate::rust::foreign_global::ForeignGlobal::<
    crate::rust::fn2::Fn2<Text, Text, Void>,
    crate::rust::in_page::InPage,
  >::function2("report")?;
  let requested =
    crate::rust::foreign_global::ForeignGlobal::<Text, crate::rust::in_page::InPage>::value(
      "requestedVerb",
    )?;
  crate::rust::script::Script::iife(
    crate::domain::artifact::script_kind::ScriptKind::Classic,
    crate::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    |b| {
      let fallback = b.literal(crate::rust::literal::Literal::of(
        crate::examples::verb::Verb::Open,
      ));
      b.constant("fallback", &fallback)?;
      let read = b.foreign_read(&requested)?;
      let text = b.constant("verb", &read)?;
      let verb = b.guard_literal::<Verb>(&text)?;
      b.match_literal(&verb, |arm, literal| {
        let done = match literal.value() {
          crate::examples::verb::Verb::Open => "opened",
          crate::examples::verb::Verb::Close => "closed",
          crate::examples::verb::Verb::Toggle => "toggled",
        };
        let call = arm.foreign_call2(&report, &arm.string("verb"), &arm.string(done))?;
        arm.run(&call)
      })
    },
  )
}
