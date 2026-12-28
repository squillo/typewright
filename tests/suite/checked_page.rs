//! Check the shape of a decoded page.
//!
//! Revision History
//! - 2026-12-03T21:33:31Z @AI(typewright-v1 G7, on the owner's ruling "data_record! macro (Recommended)"): Check names, field views and declarations without a network request.
//! - 2026-12-03T21:41:58Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Refuse conflicting declarations and preserve empty record shapes.
//! - 2026-12-03T23:19:53Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Exercise typed branch scopes and nested enum traces.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

typewright::data_record! {
  #[derive(serde::Deserialize,serde::Serialize)]
  #[serde(rename_all="camelCase")]
  pub struct CheckedPage {
    pub items:Vec<String>,
    pub next_page:Option<u8>,
  }
}

#[test]
fn checked_pages_register_one_local_type_and_one_decoder_and_read_the_wire_keys()
-> Result<(), Box<dyn std::error::Error>> {
  type Data = typewright::rust::serde_trace::data::Data<CheckedPage>;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let input = b.reject::<typewright::rust::unknown::Unknown, _>(&b.string("fixture"))?;
      let decoded = input.then_decode::<CheckedPage>(b)?;
      let handler = b.void_arrow1::<Data, _>("body", |b, body| {
        let view = body.fields()?;
        b.constant("items", &view.items)?;
        b.constant("next", &view.next_page)?;
        Ok(())
      })?;
      let failed = b.void_arrow(|_| Ok(()))?;
      b.run(&decoded.then(&handler)?.catch(&failed)?)?;
      let again = input.then_decode::<CheckedPage>(b)?;
      b.run(&again.then(&handler)?.catch(&failed)?)
    },
  )?;
  let art = typewright::domain::compile_native::compile_native(module.module());
  assert_eq!(art.ts().matches("interface CheckedPage").count(), 1);
  assert!(art.ts().starts_with(
    "(function () {
  interface CheckedPage"
  ));
  assert_eq!(art.js().matches("interface CheckedPage").count(), 0);
  assert_eq!(
    art
      .js()
      .matches("const typewright$decode$CheckedPage")
      .count(),
    1
  );
  assert_eq!(
    art
      .js()
      .matches(".then(typewright$decode$CheckedPage)")
      .count(),
    2
  );
  assert!(art.js().contains("const items = body.items;"));
  assert!(art.js().contains("const next = body.nextPage;"));
  crate::corpus_typed::emit_typed("typed_checked_page", module.module())?;
  Ok(())
}

#[test]
fn an_annotation_alone_introduces_its_local_type_without_a_decoder()
-> Result<(), Box<dyn std::error::Error>> {
  type Data = typewright::rust::serde_trace::data::Data<CheckedPage>;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let handler = b.void_arrow1::<Data, _>("body", |_, _| Ok(()))?;
      b.constant("handler", &handler)?;
      Ok(())
    },
  )?;
  let art = typewright::domain::compile_native::compile_native(module.module());
  assert!(art.ts().contains("interface CheckedPage"));
  assert!(art.ts().contains("body: CheckedPage"));
  assert!(!art.ts().contains("typewright$decode$"));
  for name in [
    "typewright$other",
    "typewright$decode$CheckedPage",
    "typewright$elements",
  ] {
    assert!(typewright::domain::js_literal::js_ident::JsIdent::new(name).is_err());
    assert!(typewright::domain::js_literal::unicode_ident::UnicodeIdent::new(name).is_err());
  }
  crate::corpus_typed::emit_typed("typed_local_page", module.module())?;
  Ok(())
}

typewright::data_record! {
  #[derive(serde::Deserialize)]
  pub struct EmptyPage {}
}

#[test]
fn an_empty_record_has_an_empty_view() -> Result<(), Box<dyn std::error::Error>> {
  type Data = typewright::rust::serde_trace::data::Data<EmptyPage>;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let arrow = b.void_arrow1::<Data, _>("empty", |_, empty| {
        let () = empty.fields()?;
        Ok(())
      })?;
      b.constant("inspect", &arrow)?;
      Ok(())
    },
  )?;
  assert!(
    typewright::domain::compile_native::compile_native(module.module())
      .ts()
      .contains("interface EmptyPage {}")
  );
  Ok(())
}

typewright::data_enum! {
  #[derive(serde::Deserialize, serde::Serialize)]
  pub enum Mode => ModeView { Active, Sleeping }
}

typewright::data_enum! {
  #[derive(serde::Deserialize, serde::Serialize)]
  pub enum Update => UpdateView {
    Clear,
    #[serde(rename="toString")]
    Message(String),
    Changed { #[serde(rename="newMode")] mode: Mode },
  }
}

typewright::data_record! {
  #[derive(serde::Deserialize, serde::Serialize)]
  pub struct UpdateHistory {
    pub updates: Option<Vec<std::collections::BTreeMap<String, Update>>>,
    pub latest: Result<Update, String>,
    #[serde(rename = "__proto__")]
    pub prototype_label: Option<String>,
  }
}

#[test]
fn a_nested_enum_and_result_expose_only_the_proven_payload()
-> Result<(), Box<dyn std::error::Error>> {
  type Data = typewright::rust::serde_trace::data::Data<UpdateHistory>;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let input = b.reject::<typewright::rust::unknown::Unknown, _>(&b.string("fixture"))?;
      let decoded = input.then_decode::<UpdateHistory>(b)?;
      let show = b.void_arrow1::<Data, _>("history", |b, history| {
        let latest = b.constant("latest", &history.fields()?.latest)?;
        let mut escaped = None;
        latest.match_variants(b, |b, view| match view {
          Ok(update) => {
            let update = b.constant("update", &update)?;
            update.match_variants(b, |b, view| {
              match view {
                UpdateView::Clear => {}
                UpdateView::Message(text) => {
                  b.constant("message", &b.string("received ").concat(&text))?;
                }
                UpdateView::Changed { mode } => {
                  let mode = b.constant("mode", &mode)?;
                  mode.match_variants(b, |b, view| {
                    let active = matches!(view, ModeView::Active);
                    b.constant("active", &b.boolean(active))?;
                    Ok(())
                  })?;
                }
              }
              Ok(())
            })
          }
          Err(reason) => {
            b.constant("reason", &reason)?;
            escaped = Some(reason);
            Ok(())
          }
        })?;
        assert!(matches!(b.constant("escaped", &escaped.unwrap()),
          Err(typewright::error::build_error::BuildError::OutOfScope { ident }) if ident == "latest"));
        Ok(())
      })?;
      b.run(&decoded.then(&show)?)
    },
  )?;
  let art = typewright::domain::compile_native::compile_native(module.module());
  for fragment in [
    "const message = 'received ' + update.toString;",
    "const mode = update.Changed.newMode;",
    "const reason = latest.Err;",
    "mode === 'Sleeping'",
    "typewright$decode$map$Update",
    "Object.hasOwn(update, 'toString')",
    "typeof update.toString !== 'function'",
  ] {
    assert!(art.js().contains(fragment), "{fragment}: {}", art.js());
  }
  crate::corpus_typed::emit_typed("typed_nested_enum", module.module())?;
  Ok(())
}

#[test]
fn each_container_completes_nested_enum_traces() -> Result<(), Box<dyn std::error::Error>> {
  macro_rules! check {
    ($container:ty) => {{
      typewright::data_record! {
        #[derive(serde::Deserialize,serde::Serialize)]
        pub struct Batch { pub values: $container }
      }
      let decls = typewright::rust::serde_trace::data::Data::<Batch>::declarations()?;
      let mode = decls.iter().find(|decl| decl.name.ident().as_str() == "Mode").unwrap();
      assert!(matches!(&mode.shape, typewright::domain::data_model::data_shape::DataShape::Enum(arms)
        if arms.iter().map(|arm| arm.wire()).collect::<Vec<_>>() == ["Active", "Sleeping"]));
    }};
  }
  check!(Option<Mode>);
  check!(Vec<Mode>);
  check!(std::collections::BTreeMap<String, Mode>);
  check!(std::collections::HashMap<String, Mode>);
  check!(Result<Mode, String>);
  check!(Result<String, Mode>);
  Ok(())
}

#[test]
fn distinct_result_payloads_cannot_share_a_decoder_within_one_trace() {
  typewright::data_record! {
    #[derive(serde::Deserialize, serde::Serialize)]
    pub struct TwoOutcomes {
      pub first: Result<u8, String>,
      pub second: Result<u8, bool>,
    }
  }
  assert!(typewright::rust::serde_trace::data::Data::<TwoOutcomes>::declarations().is_err());
}
