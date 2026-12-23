//! Consumer contracts, their two projections and the audited constant script loader.
//!
//! Revision History
//! - 2026-11-28T21:09:51Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): NEW. Projection, corpus, environment and scope tests.
//! - 2026-11-29T01:02:50Z @AI(typewright-v1 CRIT-1 integrity, on the owner's ruling "Optional SHA-384 (Recommended)"): two tests appended last: a pinned digest prints `integrity` and `crossOrigin` before `src` (corpus pair `foreign_script_integrity`), and a malformed digest fails before emission.
//! - 2026-11-29T17:30:17Z @AI(typewright-v1 foreign function arity, on the owner's ruling "Fn0 to Fn3 (Recommended)"): Pin the added function arities, argument scope and environment checks.
//! - 2026-11-29T17:29:11Z @AI(typewright-v1 FS, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Pin discarded and refused nested loads and committed policy order.
//! - 2026-11-29T17:29:04Z @AI(typewright-v1 environment audit, on the owner's ruling "Refuse in every env (Recommended)"): pin printed foreign types and the scopes of module runs and constructor arguments.
//! - 2026-11-29T21:47:31Z @AI(typewright-v1 the typed-layer label, on the owner's ruling "Typed-layer stems (Recommended)"): the pairs built through the typed layer (`foreign_script`, `foreign_script_integrity`, `foreign_arities`, `discarded_loader`, `committed_loaders`) are written by `corpus_typed::emit_typed`, labelled; the model-built pairs (`foreign_empty`, `foreign_import_only`, `foreign_mixed_policies`) stay on `corpus::emit`. No expected value changes.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): every source is declared with `script_url!`, the only implementation of the now sealed `ScriptUrl`. Two run-time refusals became compile-fail pins, as the census lists: the bad-URL half of `each_source_is_listed_once_and_bad_urls_fail_before_emission` (renamed `each_source_is_listed_once`; its policy assertions are unchanged) is `tests/ui/typed/script_url_relative.rs`, and `a_malformed_digest_fails_before_emission` (deleted) is `tests/ui/typed/script_url_bad_integrity.rs`, with the same three digests.
//! - 2026-12-22T02:28:11Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): every contract names its places in its type (`Global<T, P>`, `Page` for `InPage`) and its constructor takes a name alone. Two run-time refusals became compile-fail pins: the worker read of a page contract in `contracts_preserve_names_types_and_scope` is `tests/ui/typed/foreign_read_in_another_place.rs`, and `the_four_typed_places_read_only_their_own_contracts` keeps its four allowed reads, each now asserting the declaration lists its place alone, while its twelve refused reads are in the same pin. `a_contract_for_several_places_is_read_in_each_of_them`, appended last, reads a two-place and a four-place contract in each of their places. No other expected value changes (census mechanism D).
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): in `contracts_preserve_names_types_and_scope`, a global of a function marker, and a function global whose parameter or result is one, are declared (`is_ok`) where they were refused as `Unannotatable`: every marker is spelled, so the three asserts flip; no printed value changes.

type Failure = Box<dyn std::error::Error>;
type Env = typewright::domain::environment::target_environment::Environment;
type Decl = typewright::domain::ts_module::decl::ForeignDecl;
type Type = typewright::domain::ts_module::types::TsType;
type Expr = typewright::domain::ts_module::expr::Expr;
type Stmt = typewright::domain::ts_module::stmt::Stmt;
type Module = typewright::domain::ts_module::module::TsModule;
type Ident = typewright::domain::js_literal::js_ident::JsIdent;
type Script = typewright::rust::script::Script;
type Text = typewright::rust::ts_string::TsString;
type Number = typewright::rust::ts_number::TsNumber;
type Global<T, P> = typewright::rust::foreign_global::ForeignGlobal<T, P>;
type Page = typewright::rust::in_page::InPage;
type Widget = Global<typewright::rust::fn1::Fn1<Text, Number>, Page>;
const KIND: typewright::domain::artifact::script_kind::ScriptKind =
  typewright::domain::artifact::script_kind::ScriptKind::Classic;
const STYLE: typewright::domain::ts_module::print_style::PrintStyle =
  typewright::domain::ts_module::print_style::PrintStyle::SingleQuote;

struct Source;
typewright::script_url! {
  impl ScriptUrl for Source {
    const URL = "https://scripts.example/v1/sdk.js";
  }
}

#[test]
fn classic_loader_and_foreign_callback_round_trip() -> Result<(), Failure> {
  // Test: both projections of a load and its typed callback go through the independent oracle.
  // Justification: installation order, policy use, declaration order and erasure all affect the contract.
  let widget = Widget::function("Widget")?;
  let label = Global::<Text, Page>::value("widgetLabel")?;
  let module = Script::iife(KIND, STYLE, |b| {
    let ready = b.void_arrow(|b| {
      let label = b.foreign_read(&label)?;
      let result = b.foreign_call(&widget, &label)?;
      b.constant("result", &result)?;
      Ok(())
    })?;
    b.load_script::<Source>(&ready)
  })?;
  let port = typewright::adapters::chromium_scripting::ChromiumScripting;
  let (ts, js) = crate::corpus_environment::emit_for_environment(
    "foreign_script",
    &module,
    Env::Page,
    &port,
    crate::corpus_typed::emit_typed,
  )?;
  let js_text = r#"(function () {
  const typewright$scriptPolicy = (globalThis).trustedTypes?.createPolicy('typewright-script-url', { createScriptURL: (url) => {
    if (['https://scripts.example/v1/sdk.js'].includes(url)) {
      return url;
    }
    throw 'Undeclared script URL';
  } });
  {
    const typewright$script = document.createElement('script');
    typewright$script.addEventListener('load', () => {
      const result = Widget(widgetLabel);
    });
    typewright$script.src = typewright$scriptPolicy === undefined ? 'https://scripts.example/v1/sdk.js' : typewright$scriptPolicy.createScriptURL('https://scripts.example/v1/sdk.js');
    document.documentElement.appendChild(typewright$script);
  }
})();
"#;
  assert_eq!(std::fs::read_to_string(js)?, js_text);
  let ts_text = js_text.replace("(globalThis)", "(globalThis as { trustedTypes?: { createPolicy: (name: string, rules: { createScriptURL: (url: string) => string }) => { createScriptURL: (url: string) => string } } })")
    .replace("(url) =>", "(url: string): string =>").replace("() =>", "(): void =>");
  assert_eq!(
    std::fs::read_to_string(ts)?,
    format!(
      "declare var widgetLabel: string;\ndeclare var Widget: (arg: string) => number;\n{ts_text}"
    )
  );
  Ok(())
}

#[test]
fn module_augmentations_handle_empty_and_import_only_bodies() -> Result<(), Failure> {
  // Test: two declarations in one module block survive empty and import-only TS projections.
  // Justification: the printer must place augmentations correctly even with no following runtime item.
  for imported in [false, true] {
    let items = if imported {
      vec![
        typewright::domain::ts_module::module_item::ModuleItem::Import {
          specifier: "controls".to_owned(),
          clause: typewright::domain::ts_module::import_clause::ImportClause::SideEffect,
        },
      ]
    } else {
      vec![]
    };
    let mut module = Module::module(STYLE, items);
    for name in ["widgetReady", "widgetActive", "widgetReady"] {
      module.declare_foreign(&Decl::new(name, Type::Boolean, &[Env::Page])?)?;
    }
    let artifact = typewright::domain::compile_native::compile_native(&module);
    let decls = "declare global {\n  var widgetReady: boolean;\n  var widgetActive: boolean;\n}\n";
    let (prefix, suffix) = if imported {
      ("import 'controls';\n", "")
    } else {
      ("", "export {};\n")
    };
    assert_eq!(artifact.ts(), format!("{prefix}{decls}{suffix}"));
    assert_eq!(artifact.js(), format!("{prefix}{suffix}"));
    crate::corpus::emit(
      if imported {
        "foreign_import_only"
      } else {
        "foreign_empty"
      },
      &module,
    )?;
  }
  Ok(())
}

#[test]
fn a_foreign_read_needs_its_declaration_at_the_execution_site() -> Result<(), Failure> {
  // Test: absent, mismatched, shadowed, and crossed reads are checked where they execute.
  // Justification: an ambient annotation cannot grant a value to a different module or isolated world.
  let name = Ident::new("Widget")?;
  let read = Expr::ForeignGlobal(name.clone());
  let declaration = Decl::new("Widget", Type::String, &[Env::ContentScript, Env::Page])?;
  let audit = |module: &Module, env| {
    typewright::domain::environment::audit::audit(
      module,
      env,
      &typewright::adapters::chromium_scripting::ChromiumScripting,
    )
  };
  for expr in [read.clone(), Expr::ident(name.clone())] {
    let mut module = Module::iife(KIND, STYLE, vec![Stmt::Expression(expr)]);
    if matches!(&module.body()[0], Stmt::Expression(Expr::ForeignGlobal(_))) {
      assert!(audit(&module, Env::Page).is_err());
    }
    module.declare_foreign(&declaration)?;
    assert_eq!(
      Env::ALL.map(|env| audit(&module, env).is_ok()),
      [true, true, false, false]
    );
    assert!(
      module
        .declare_foreign(&Decl::new("Widget", Type::Number, &[Env::Page])?)
        .is_err()
    );
    assert!(
      module
        .declare_foreign(&Decl::new("Widget", Type::String, &[Env::Worker])?)
        .is_err()
    );
  }
  let mut crossed = Module::iife(
    KIND,
    STYLE,
    vec![Stmt::Expression(Expr::crossing(Env::Page, read.clone()))],
  );
  crossed.declare_foreign(&declaration)?;
  assert!(audit(&crossed, Env::ServiceWorker).is_ok());
  let mut shadowed = Module::iife(
    KIND,
    STYLE,
    vec![
      Stmt::Const {
        binding: typewright::domain::ts_module::binding::Binding::untyped(name),
        init: Expr::number(1.0),
      },
      Stmt::Expression(read),
    ],
  );
  shadowed.declare_foreign(&declaration)?;
  assert!(audit(&shadowed, Env::Page).is_err());
  Ok(())
}

#[test]
fn contracts_preserve_names_types_and_scope() -> Result<(), Failure> {
  // Test: reject existing names, conflicting declarations and capture; declare a function marker. A read in a place
  // the contract was not declared for does not compile (`tests/ui/typed/foreign_read_in_another_place.rs`).
  // Justification: a typed handle must always read the host value of the very type it advertises.
  for name in [
    "",
    "no-name",
    "class",
    "arguments",
    "eval",
    "__proto__",
    "typewright$html",
    "typewright$scriptPolicy",
    "publish",
    "trustedTypes",
    "document",
    "postMessage",
    "innerWidth",
    "atob",
    "importScripts",
    "Function",
    "Set",
    "Array",
    "Window",
    "HTMLScriptElement",
    "RequestInit",
  ] {
    assert!(Global::<Text, Page>::value(name).is_err(), "{name}");
  }
  type Spelled = typewright::rust::fn0::Fn0<Number>;
  assert!(Global::<Spelled, Page>::value("Widget").is_ok());
  assert!(Global::<typewright::rust::fn1::Fn1<Text, Spelled>, Page>::function("Widget").is_ok());
  assert!(Global::<typewright::rust::fn1::Fn1<Spelled, Text>, Page>::function("Widget").is_ok());
  let widget = Widget::function("Widget")?;
  for first in [false, true] {
    assert!(
      Script::iife(KIND, STYLE, |b| {
        if first {
          b.foreign_read(&widget)?;
        }
        b.constant("Widget", &b.number(1.0))?;
        b.foreign_read(&widget)?;
        Ok(())
      })
      .is_err()
    );
  }
  let conflicting = Global::<Number, Page>::value("Widget")?;
  assert!(
    Script::iife(KIND, STYLE, |b| {
      b.foreign_read(&widget)?;
      b.foreign_read(&conflicting)?;
      Ok(())
    })
    .is_err()
  );
  Ok(())
}

#[test]
fn both_identifier_constructors_protect_sink_bindings() -> Result<(), Failure> {
  // Test: both name doors refuse the generated bindings.
  // Justification: a consumer binding must never capture the policy or element.
  for reserved in ["typewright$script", "typewright$scriptPolicy"] {
    assert!(Ident::new(reserved).is_err());
    assert!(typewright::domain::js_literal::unicode_ident::UnicodeIdent::new(reserved).is_err());
  }
  Ok(())
}

#[test]
fn raw_member_reads_of_a_declared_global_are_audited_only_on_the_global_object()
-> Result<(), Failure> {
  // Test: normal and optional reads see the contract on globalThis and self, while locals keep their own properties.
  // Justification: spelling a global as a property must not grant it in another realm.
  let decl = Decl::new("Widget", Type::String, &[Env::Page])?;
  for root in ["globalThis", "self", "local"] {
    for link in [Expr::member, Expr::optional_member] {
      let mut module = Module::iife(
        KIND,
        STYLE,
        vec![Stmt::Expression(link(
          Expr::ident(Ident::new(root)?),
          typewright::domain::ts_module::member_name::MemberName::new("Widget")?,
        ))],
      );
      module.declare_foreign(&decl)?;
      for env in [Env::Page, Env::Worker] {
        assert_eq!(
          typewright::domain::environment::audit::audit(
            &module,
            env,
            &typewright::adapters::chromium_scripting::ChromiumScripting
          )
          .is_ok(),
          root == "local" || env == Env::Page
        );
      }
    }
  }
  Ok(())
}

#[test]
fn each_source_is_listed_once() -> Result<(), Failure> {
  // Test: two loads of one source share a policy and a second source stays distinct. (An invalid URL does not
  // compile: `tests/ui/typed/script_url_relative.rs`.)
  // Justification: the runtime policy must authorize exactly the declared constants, including repeated uses.
  struct Other;
  typewright::script_url! {
    impl ScriptUrl for Other {
      const URL = "https://other.example/asset.js";
    }
  }
  let module = Script::iife(KIND, STYLE, |b| {
    let ready = b.void_arrow(|_| Ok(()))?;
    b.load_script::<Source>(&ready)?;
    b.load_script::<Other>(&ready)?;
    b.load_script::<Source>(&ready)
  })?;
  let artifact = typewright::domain::compile_native::compile_native(&module);
  assert_eq!(artifact.js().matches("?.createPolicy(").count(), 1);
  assert!(artifact.js().contains(
    "['https://scripts.example/v1/sdk.js', 'https://other.example/asset.js'].includes(url)"
  ));
  assert_eq!(artifact.js().matches(".appendChild(").count(), 3);
  Ok(())
}

#[test]
fn a_marked_read_digests_as_the_declared_bare_value() -> Result<(), Failure> {
  // Test: pin the complete model digest with and without declarations.
  // Justification: the independent parser resolves both a marked read and an ordinary read to the same bare identifier.
  let name = Ident::new("Widget")?;
  let mut module = Module::iife(
    KIND,
    STYLE,
    vec![Stmt::Expression(Expr::ForeignGlobal(name))],
  );
  module.declare_foreign(&Decl::new("Widget", Type::String, &[Env::Page])?)?;
  assert_eq!(
    crate::corpus::digest::digest(&module, true),
    "(program (declare var (bind Widget (ty string))) (iife (expr (name Widget))))"
  );
  assert_eq!(
    crate::corpus::digest::digest(&module, false),
    "(program (iife (expr (name Widget))))"
  );
  let mut empty = Module::module(STYLE, vec![]);
  empty.declare_foreign(&Decl::new("Widget", Type::Number, &[Env::Page])?)?;
  assert_eq!(
    crate::corpus::digest::digest(&empty, true),
    "(program (declare global (var (bind Widget (ty number)))))"
  );
  assert_eq!(crate::corpus::digest::digest(&empty, false), "(program)");
  Ok(())
}

#[test]
fn a_foreign_call_and_a_loader_keep_their_captured_reads() -> Result<(), Failure> {
  // Test: an argument and a ready callback that escaped a closed frame both fail when used.
  // Justification: crossing the host boundary must not drop the typed scope's reference checks.
  let widget = Widget::function("Widget")?;
  for loading in [false, true] {
    let refused = Script::iife(KIND, STYLE, |b| {
      let mut escaped = None;
      b.if_(&b.boolean(true), |b| {
        let text = b.constant("inner", &b.string("value"))?;
        let callback = b.void_arrow(|b| {
          let call = b.foreign_call(&widget, &text)?;
          b.run(&call)
        })?;
        escaped = Some((text, callback));
        Ok(())
      })?;
      let (value, callback) = escaped.unwrap();
      if loading {
        b.load_script::<Source>(&callback)
      } else {
        let call = b.foreign_call(&widget, &value)?;
        b.run(&call)
      }
    });
    assert!(matches!(
      refused,
      Err(typewright::error::build_error::BuildError::OutOfScope { .. })
    ));
  }
  Ok(())
}

#[test]
fn the_four_typed_places_read_only_their_own_contracts() -> Result<(), Failure> {
  // Test: allow exactly one of the four builders per contract, including the two isolated worlds: each builder
  // reads the contract declared for its place, whose declaration lists that place alone. The other three builders'
  // reads of it do not compile (`tests/ui/typed/foreign_read_in_another_place.rs`).
  // Justification: a page and its extension content script have a shared DOM and different globals.
  let page = Global::<Text, Page>::value("Widget")?;
  let content_script =
    Global::<Text, typewright::rust::in_content_script::InContentScript>::value("Widget")?;
  let service_worker =
    Global::<Text, typewright::rust::in_service_worker::InServiceWorker>::value("Widget")?;
  let worker = Global::<Text, typewright::rust::in_worker::InWorker>::value("Widget")?;
  let visits = [
    Script::iife(KIND, STYLE, |b| b.foreign_read(&page).map(drop))?,
    Script::content_script_iife(KIND, STYLE, |b| b.foreign_read(&content_script).map(drop))?,
    Script::service_worker_iife(KIND, STYLE, |b| b.foreign_read(&service_worker).map(drop))?,
    Script::worker_iife(KIND, STYLE, |b| b.foreign_read(&worker).map(drop))?,
  ];
  for (visit, env) in visits.iter().zip(Env::ALL) {
    let [declaration] = visit.foreign_globals() else {
      panic!(
        "one declaration in the {env} script: {:?}",
        visit.foreign_globals()
      );
    };
    assert_eq!(
      Env::ALL.map(|place| declaration.available_in(place)),
      Env::ALL.map(|place| place == env)
    );
  }
  Ok(())
}

#[test]
fn foreign_annotations_are_checked_in_the_place_that_reads_them() -> Result<(), Failure> {
  // Test: the consumer lists the worker but supplies a page-only annotation.
  // Justification: admitting a value does not make its DOM-only type available to a worker.
  assert!(matches!(
    Global::<
      typewright::rust::html_video_element::HtmlVideoElement,
      (
        Page,
        typewright::rust::in_content_script::InContentScript,
        typewright::rust::in_service_worker::InServiceWorker,
        typewright::rust::in_worker::InWorker,
      ),
    >::value("Widget"),
    Err(typewright::error::build_error::BuildError::ForeignAnnotation { .. })
  ));
  let decl = Decl::new(
    "Widget",
    Type::Dom(typewright::domain::ts_module::dom_interface::DomInterface::HtmlElement),
    &Env::ALL,
  )?;
  let mut module = Module::iife(
    KIND,
    STYLE,
    vec![Stmt::Expression(Expr::ForeignGlobal(decl.name().clone()))],
  );
  module.declare_foreign(&decl)?;
  assert!(
    typewright::domain::environment::audit::audit(
      &module,
      Env::Worker,
      &typewright::adapters::chromium_scripting::ChromiumScripting
    )
    .is_err()
  );
  Ok(())
}

#[test]
fn html_and_script_url_policies_share_a_module_with_a_foreign_callback() -> Result<(), Failure> {
  // Test: exercise the two policies and the foreign function in one exported module and emit it for the oracle.
  // Justification: a page may install its external SDK and render HTML in the same script.
  let widget = Widget::function("Widget")?;
  let typed = Script::iife(KIND, STYLE, |b| {
    let ready = b.void_arrow(|b| {
      let call = b.foreign_call(&widget, &b.string("ready"))?;
      b.run(&call)
    })?;
    b.load_script::<Source>(&ready)
  })?;
  let mut run = typed.body().to_vec();
  run.push(Stmt::HtmlSink(
    typewright::domain::ts_module::html_sink::HtmlSinkWrite::InnerHtml {
      target: Expr::member(
        Expr::ident(Ident::new("document")?),
        typewright::domain::ts_module::member_name::MemberName::new("body")?,
      ),
      html: typewright::domain::ts_module::html_sink::TrustedHtml::constant("<p>ready</p>")?,
    },
  ));
  let mut module = Module::module(
    STYLE,
    vec![
      typewright::domain::ts_module::module_item::ModuleItem::ExportDefault(Expr::boolean(true)),
      typewright::domain::ts_module::module_item::ModuleItem::Run(run),
    ],
  );
  for decl in typed.foreign_globals() {
    module.declare_foreign(decl)?;
  }
  let artifact = typewright::domain::compile_native::compile_native(&module);
  assert_eq!(artifact.ts().matches("declare global {").count(), 1);
  assert!(
    artifact
      .ts()
      .contains(" | undefined;\n  var Widget: (arg: string) => number;\n}")
  );
  assert!(!artifact.js().contains("declare global"));
  for text in [artifact.js(), artifact.ts()] {
    assert!(text.contains("createPolicy('typewright',"));
    assert!(text.contains("createPolicy('typewright-script-url',"));
  }
  crate::corpus::emit("foreign_mixed_policies", &module)?;
  Ok(())
}

#[test]
fn a_pinned_digest_sets_integrity_and_cors_before_the_source() -> Result<(), Failure> {
  // Test: a source with a SHA-384 digest prints `integrity` and `crossOrigin = 'anonymous'` after the listener and
  // before `src`, in both projections, and the pair goes through the oracle; a source without one prints neither.
  // Justification: a browser checks the digest only when both are set before the fetch, which `src` starts; a
  // cross-origin digest needs CORS. The fixture digest is the SHA-384 of `typewright fixture script\n`.
  struct Pinned;
  typewright::script_url! {
    impl ScriptUrl for Pinned {
      const URL = "https://scripts.example/v1/pinned.js";
      const INTEGRITY = "sha384-xMqDcgxKoz1fxkY03Uz9sBbCgslnQiJhtwpo+tziappGOBe8eZYNkZAqMu07/+Lu";
    }
  }
  let module = Script::iife(KIND, STYLE, |b| {
    let ready = b.void_arrow(|_| Ok(()))?;
    b.load_script::<Pinned>(&ready)
  })?;
  let port = typewright::adapters::chromium_scripting::ChromiumScripting;
  let (ts, js) = crate::corpus_environment::emit_for_environment(
    "foreign_script_integrity",
    &module,
    Env::Page,
    &port,
    crate::corpus_typed::emit_typed,
  )?;
  let js_text = r#"(function () {
  const typewright$scriptPolicy = (globalThis).trustedTypes?.createPolicy('typewright-script-url', { createScriptURL: (url) => {
    if (['https://scripts.example/v1/pinned.js'].includes(url)) {
      return url;
    }
    throw 'Undeclared script URL';
  } });
  {
    const typewright$script = document.createElement('script');
    typewright$script.addEventListener('load', () => {});
    typewright$script.integrity = 'sha384-xMqDcgxKoz1fxkY03Uz9sBbCgslnQiJhtwpo+tziappGOBe8eZYNkZAqMu07/+Lu';
    typewright$script.crossOrigin = 'anonymous';
    typewright$script.src = typewright$scriptPolicy === undefined ? 'https://scripts.example/v1/pinned.js' : typewright$scriptPolicy.createScriptURL('https://scripts.example/v1/pinned.js');
    document.documentElement.appendChild(typewright$script);
  }
})();
"#;
  assert_eq!(std::fs::read_to_string(js)?, js_text);
  let ts_text = js_text.replace("(globalThis)", "(globalThis as { trustedTypes?: { createPolicy: (name: string, rules: { createScriptURL: (url: string) => string }) => { createScriptURL: (url: string) => string } } })")
    .replace("(url) =>", "(url: string): string =>").replace("() =>", "(): void =>");
  assert_eq!(std::fs::read_to_string(ts)?, ts_text);
  let plain = Script::iife(KIND, STYLE, |b| {
    let ready = b.void_arrow(|_| Ok(()))?;
    b.load_script::<Source>(&ready)
  })?;
  let plain = typewright::domain::compile_native::compile_native(&plain);
  assert!(!plain.js().contains("integrity") && !plain.js().contains("crossOrigin"));
  Ok(())
}

#[test]
fn foreign_calls_print_the_declared_parameters_and_results() -> Result<(), Failure> {
  // Test: nest the zero-, two- and three-argument calls and audit the printed pair for its page.
  // Justification: each result feeds a typed position and the oracle sees the exact parameter order and erasure.
  type Bool = typewright::rust::ts_boolean::TsBoolean;
  type Void = typewright::rust::ts_void::TsVoid;
  let start = Global::<typewright::rust::fn0::Fn0<Number>, Page>::function0("widgetStart")?;
  let check =
    Global::<typewright::rust::fn2::Fn2<Text, Number, Bool>, Page>::function2("widgetCheck")?;
  let setup =
    Global::<typewright::rust::fn3::Fn3<Number, Bool, Text, Void>, Page>::function3("widgetSetup")?;
  let module = Script::iife(KIND, STYLE, |b| {
    let start = b.foreign_call0(&start)?;
    let size = b.constant("size", &start)?;
    let ready = b.foreign_call2(&check, &b.string("ready"), &size)?;
    let setup = b.foreign_call3(&setup, &size, &ready, &b.string("install"))?;
    b.run(&setup)
  })?;
  let port = typewright::adapters::chromium_scripting::ChromiumScripting;
  let (ts, js) = crate::corpus_environment::emit_for_environment(
    "foreign_arities",
    &module,
    Env::Page,
    &port,
    crate::corpus_typed::emit_typed,
  )?;
  let body = "(function () {\n  const size = widgetStart();\n  widgetSetup(size, widgetCheck('ready', size), 'install');\n})();\n";
  assert_eq!(std::fs::read_to_string(js)?, body);
  assert_eq!(
    std::fs::read_to_string(ts)?,
    format!(
      "declare var widgetStart: () => number;\ndeclare var widgetCheck: (a: string, b: number) => boolean;\ndeclare var widgetSetup: (a: number, b: boolean, c: string) => void;\n{body}"
    )
  );
  Ok(())
}

#[test]
fn each_foreign_argument_keeps_its_own_reads() -> Result<(), Failure> {
  // Test: let one closed binding reach each argument position while the other arguments are literals.
  // Justification: a call that drops just one argument's reads would admit a use outside its lexical scope.
  let pair =
    Global::<typewright::rust::fn2::Fn2<Number, Number, Number>, Page>::function2("widgetPair")?;
  let triple =
    Global::<typewright::rust::fn3::Fn3<Number, Number, Number, Number>, Page>::function3(
      "widgetTriple",
    )?;
  for arity in [2, 3] {
    for closed in 0..arity {
      let refused = Script::iife(KIND, STYLE, |b| {
        let mut escaped = None;
        b.if_(&b.boolean(true), |b| {
          escaped = Some(b.constant("local", &b.number(1.0))?);
          Ok(())
        })?;
        let local = escaped.unwrap();
        let literal = b.number(0.0);
        let arg = |pos| if pos == closed { &*local } else { &literal };
        let call = if arity == 2 {
          b.foreign_call2(&pair, arg(0), arg(1))?
        } else {
          b.foreign_call3(&triple, arg(0), arg(1), arg(2))?
        };
        b.run(&call)
      });
      assert!(
        matches!(refused, Err(typewright::error::build_error::BuildError::OutOfScope { ident }) if ident == "local")
      );
    }
  }
  Ok(())
}

#[test]
fn foreign_signatures_check_types_in_every_advertised_environment() {
  // Test: place a page-only type in the result or a later parameter and include a worker in the contract.
  // Justification: a function available in several environments must have a usable signature in all of them.
  type Video = typewright::rust::html_video_element::HtmlVideoElement;
  type PageAndWorker = (Page, typewright::rust::in_worker::InWorker);
  for result in [
    Global::<typewright::rust::fn0::Fn0<Video>, PageAndWorker>::function0("Widget").map(drop),
    Global::<typewright::rust::fn2::Fn2<Text, Video, Number>, PageAndWorker>::function2("Widget")
      .map(drop),
    Global::<typewright::rust::fn3::Fn3<Text, Number, Video, Number>, PageAndWorker>::function3(
      "Widget",
    )
    .map(drop),
  ] {
    assert!(matches!(
      result,
      Err(typewright::error::build_error::BuildError::ForeignAnnotation { .. })
    ));
  }
}

#[test]
fn dropping_a_loader_arrow_leaves_the_script_empty() -> Result<(), Failure> {
  // Test: discard a successfully built arrow whose body requests a load.
  // Justification: building an unused function must not create a policy when the script runs.
  let empty = Script::iife(KIND, STYLE, |_| Ok(()))?;
  let discarded = Script::iife(KIND, STYLE, |b| {
    let ready = b.void_arrow(|_| Ok(()))?;
    let unused = b.void_arrow(|inner| inner.load_script::<Source>(&ready))?;
    drop(unused);
    Ok(())
  })?;
  assert_eq!(
    typewright::domain::compile_native::compile_native(&discarded).js(),
    typewright::domain::compile_native::compile_native(&empty).js(),
  );
  crate::corpus_typed::emit_typed("discarded_loader", &discarded)?;
  Ok(())
}

#[test]
fn the_policy_uses_only_committed_loads_in_body_order() -> Result<(), Failure> {
  // Test: build arrows in one order and commit them in another after discarding and refusing nested loads.
  // Justification: the policy must admit each emitted source once, even when callbacks are reused.
  struct Other;
  typewright::script_url! {
    impl ScriptUrl for Other {
      const URL = "https://other.example/asset.js";
    }
  }
  struct Unused;
  typewright::script_url! {
    impl ScriptUrl for Unused {
      const URL = "https://unused.example/asset.js";
    }
  }

  let module = Script::iife(KIND, STYLE, |b| {
    let ready = b.void_arrow(|_| Ok(()))?;
    let later = b.void_arrow(|inner| inner.load_script::<Source>(&ready))?;
    drop(b.void_arrow(|inner| inner.load_script::<Unused>(&ready))?);
    let failed = b.if_(&b.boolean(true), |inner| {
      inner.load_script::<Unused>(&ready)?;
      inner.constant("document", &inner.boolean(true))?;
      Ok(())
    });
    assert!(matches!(
      failed,
      Err(typewright::error::build_error::BuildError::Redeclared { .. })
    ));
    let first = b.void_arrow(|inner| inner.load_script::<Other>(&ready))?;
    b.if_(&b.boolean(true), |inner| inner.run(&first.call0()))?;
    b.load_script::<Other>(&later)?;
    Ok(())
  })?;
  let (ts, js) = crate::corpus_typed::emit_typed("committed_loaders", &module)?;
  for path in [ts, js] {
    let code = std::fs::read_to_string(path)?;
    assert!(code.contains(
      "['https://other.example/asset.js', 'https://scripts.example/v1/sdk.js'].includes(url)"
    ));
    assert!(!code.contains("unused.example"));
    assert_eq!(code.matches("?.createPolicy(").count(), 1);
    assert_eq!(code.matches(".appendChild(").count(), 3);
  }
  Ok(())
}

#[test]
fn a_run_local_does_not_shadow_a_foreign_export() -> Result<(), Failure> {
  // Test: an IIFE binds its own Widget, then a module export reads the host's Widget.
  // Justification: the printed IIFE ends before the export and its bindings are private.
  type Item = typewright::domain::ts_module::module_item::ModuleItem;
  let name = Ident::new("Widget")?;
  let mut module = Module::module(
    STYLE,
    vec![
      Item::Run(vec![Stmt::Const {
        binding: typewright::domain::ts_module::binding::Binding::untyped(name.clone()),
        init: Expr::number(1.0),
      }]),
      Item::ExportDefault(Expr::ForeignGlobal(name)),
    ],
  );
  module.declare_foreign(&Decl::new("Widget", Type::String, &[Env::Page])?)?;
  assert_eq!(
    typewright::domain::environment::audit::audit(
      &module,
      Env::Page,
      &typewright::adapters::chromium_scripting::ChromiumScripting
    ),
    Ok(()),
  );
  Ok(())
}

#[test]
fn a_constructor_parameter_binds_its_super_argument() -> Result<(), Failure> {
  // Test: a derived class passes its own string parameter to Error's constructor.
  // Justification: the parameter is available before super executes in every environment.
  let name = Ident::new("process")?;
  let class = typewright::domain::ts_module::class_decl::ClassDecl::new(
    Ident::new("LocalError")?,
    Some(Expr::ident(Ident::new("Error")?)),
    vec![],
    Some(
      typewright::domain::ts_module::class_constructor::ClassConstructor {
        params: vec![typewright::domain::ts_module::binding::Binding::typed(
          name.clone(),
          Type::String,
        )],
        super_args: Some(vec![Expr::ident(name)]),
        body: vec![],
      },
    ),
    vec![],
  )?;
  let module = Module::iife(KIND, STYLE, vec![Stmt::Class(class)]);
  for env in Env::ALL {
    assert_eq!(
      typewright::domain::environment::audit::audit(
        &module,
        env,
        &typewright::adapters::chromium_scripting::ChromiumScripting
      ),
      Ok(())
    );
  }
  Ok(())
}

#[test]
fn a_worker_checks_even_an_unused_printed_foreign_type() -> Result<(), Failure> {
  // Test: an empty worker program carries a declaration whose annotation requires the DOM.
  // Justification: the TypeScript printer emits the annotation even when the body has no reads.
  let mut module = Module::module(STYLE, vec![]);
  module.declare_foreign(&Decl::new(
    "WidgetNode",
    Type::Dom(typewright::domain::ts_module::dom_interface::DomInterface::Element),
    &[Env::Page],
  )?)?;
  let audit = typewright::domain::environment::audit::audit(
    &module,
    Env::Worker,
    &typewright::adapters::chromium_scripting::ChromiumScripting,
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  assert!(
    audit.is_err() || !artifact.ts().contains("WidgetNode: Element"),
    "{audit:?}\n{}",
    artifact.ts()
  );
  Ok(())
}

#[test]
fn a_contract_for_several_places_is_read_in_each_of_them() -> Result<(), Failure> {
  // Test: a contract declared for the page and a worker is read by both builders, and one declared for all four
  // places, named in another order, by all four; each declaration lists exactly the places its type names. A read
  // by a builder whose place the type does not name does not compile
  // (`tests/ui/typed/foreign_call_in_another_place.rs`).
  // Justification: a tuple of places is one contract in each of them, so every place it names must read it and
  // print it declared, whichever position the place has in the tuple.
  type Worker = typewright::rust::in_worker::InWorker;
  type Every = (
    Worker,
    typewright::rust::in_service_worker::InServiceWorker,
    typewright::rust::in_content_script::InContentScript,
    Page,
  );
  let both = Global::<Text, (Page, Worker)>::value("Widget")?;
  let every = Global::<Text, Every>::value("Widget")?;
  let reads = [
    Script::iife(KIND, STYLE, |b| b.foreign_read(&both).map(drop))?,
    Script::worker_iife(KIND, STYLE, |b| b.foreign_read(&both).map(drop))?,
    Script::iife(KIND, STYLE, |b| b.foreign_read(&every).map(drop))?,
    Script::content_script_iife(KIND, STYLE, |b| b.foreign_read(&every).map(drop))?,
    Script::service_worker_iife(KIND, STYLE, |b| b.foreign_read(&every).map(drop))?,
    Script::worker_iife(KIND, STYLE, |b| b.foreign_read(&every).map(drop))?,
  ];
  let expected = [
    [true, false, false, true],
    [true, false, false, true],
    [true; 4],
    [true; 4],
    [true; 4],
    [true; 4],
  ];
  for (read, places) in reads.iter().zip(expected) {
    let [declaration] = read.foreign_globals() else {
      panic!("one declaration: {:?}", read.foreign_globals());
    };
    assert_eq!(
      Env::ALL.map(|place| declaration.available_in(place)),
      places
    );
  }
  Ok(())
}
