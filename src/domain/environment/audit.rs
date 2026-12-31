//! `audit`: whether a finished program can run in the environment it is built for (TW-10 E2).
//!
//! The audit walks a `TsModule` in source order and answers with the FIRST `EnvironmentRefusal`, or `Ok`. It
//! judges by ROOT AND CHAIN (the owner's ruling "Root and chain", 2026-11-20):
//!
//! - a FREE name, one the program does not bind, whose spelling the capability table (`capability_members`)
//!   files under a capability the environment lacks, is refused (`Global`): `document` in a service worker;
//! - along a chain of member reads rooted at a free name the table knows, each member spelling is judged the
//!   same way (`Member`): `chrome.scripting` needs ExtensionScripting, and `globalThis.document` needs the DOM.
//!   The global object's own names root a chain: `globalThis` and `self` in every environment, `window` only
//!   where there is a DOM, so in a worker `self.document` is refused as a `Member` and `window` as a `Global`.
//!   `frames`, `parent` and `opener`, which name a window's frames, the window that holds it and the window that
//!   opened it, are the DOM's as `window` is, so each roots a chain only where there is a DOM, and in a worker
//!   `parent.document` and `typeof opener` are refused as a `Global`; `top` was one already, as the table holds its
//!   spelling as a rectangle's edge.
//!   A string or a position key keeps the chain; a chain ends at a call, a computed key, or any other
//!   expression. A member read on anything else is never judged, so `response.body` stays legal wherever
//!   `response` came from;
//! - where the environment has no DOM, a DOM interface (`Expr::DomClass`, `TsType::Dom`, `TsType::NodeListOf`, `TsType::DomOf`,
//!   `TsType::Lib`) is refused (`HostType`), and so is an HTML sink write (`HtmlSink`). An interface or a lib type
//!   that lib.webworker.d.ts declares too (`Response`, `Request`, `Blob`, `Event`) is read, as a worker has it
//!   (the owner's ruling "Admit in_worker names"; `Vocabulary::interface_in_worker` and `lib_type_in_worker`). That
//!   is lib.webworker's truth for every worker, as `tsc` checks a worker against it: `XMLHttpRequest` is read in a
//!   service worker too. A `NodeListOf` is always refused there: lib.webworker declares no `NodeListOf`.
//!
//! The module may be in any vocabulary: the name a refusal gives an interface, and the element a sink write
//! writes through (audited as any expression), are the vocabulary's answers (`Vocabulary::interface_text`,
//! `node_interface_text`, `sink_target`).
//!
//! Every printed foreign declaration needs a type available in the output environment.
//! A marked foreign read requires its module's declaration, including in a crossing's destination.
//! The audit checks its annotation and its declared environments. A bare free name or a direct
//! global-object property matching a declaration observes the same environment restriction.
//! The low-level model still permits unclassified, unmarked names.
//!
//! Scope: a name declared anywhere in an enclosing block or function is bound there (the temporal dead zone is
//! not the audit's concern), so `const document = 1; document` reads the program's own `document`. Imports and a
//! module's exported declarations bind at module scope.
//!
//! CROSSINGS (the owner's rulings "Typed crossing marker" and "Stmt marker too"): `Expr::Crossing` and
//! `Stmt::CrossingFunction` mark code that runs in another environment, such as the function an extension's
//! service worker hands to `executeScript`. A crossing is allowed only where the crossing port names a host call
//! that hands code from the current environment to the marked one (`Crossing` otherwise), and what it marks is
//! audited against the marked environment in a FRESH scope: the browser serializes the function and runs it
//! there, so it does not close over the names around it. A crossing function's own name is bound where it is
//! declared, as any declaration's is. Which host call does the handing is the vendor's business, so it is asked
//! of the port (`ports::crossing_port`), never spelled here.
//!
//! NOT JUDGED: a member read through a computed key on a host global, a member read on a window that a call
//! returns or the program's own value holds (`open(url)`, `frame.contentWindow`), and what a value is at run time.
//!
//! Revision History
//! - 2026-11-20T05:03:01Z @AI(typewright-v1 TW-10 E2, the capability audit, on the owner's rulings "Root and chain", "Typed crossing marker", "Stmt marker too" and "Port + two adapters"): NEW, with its tests.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `audit` and its walk take a module in any vocabulary, `V` inferred from the module; an interface is named by `Vocabulary::interface_text` and `node_interface_text`, and a sink's target is `Vocabulary::sink_target`'s; no answer changes.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-21T01:12:27Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): a `TsType::Lib` name is judged by `host_type`, as a `TsType::Dom` one is: refused where the environment has no DOM, read where it has one.
//! - 2026-11-25T23:18:07Z @AI(typewright-v1 TW-7 step (e), on the owner's ruling "Admit in_worker names"): where there is no DOM, a DOM interface or a lib type that lib.webworker.d.ts declares too (`Vocabulary::interface_in_worker`, `lib_type_in_worker`) is read, not refused; a `NodeListOf` still is; `host_type` takes the answer as a parameter, appended last. A test, appended last.
//! - 2026-11-26T13:31:07Z @AI(typewright-v1 TW-7 arrays, on the owner's ruling "New `TsReadonlyArray<T>`"): `TsType::ReadonlyArrayOf` is judged by its element, as `ArrayOf` is; a test, appended last.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-8, on the owner's ruling "One reductive landing first"): `self` (GlobalScope) and `window` (Dom) are names the capability table holds, so each roots a chain as `globalThis` does: `self.document` is refused in a worker, `window` too, and `window.chrome.scripting` in a content script. No code here changes; the module doc says so, and a test, appended last.
//! - 2026-11-27T21:59:08Z @AI(typewright-v1 security landing SEC-8, on the owner's ruling "Add all three"): `frames`, `parent` and `opener` (Dom) are names the capability table holds, so each roots a chain where there is a DOM and is refused as a `Global` where there is none, as `window` is: `parent.document` and `typeof opener` are refused in a worker, and `opener.chrome.scripting` in a content script. No code here changes; the module doc says so and names what is still not judged, and a test, appended last.
//! - 2026-11-27T23:05:48Z @AI(typewright-v1, the arrays ruling name in rustdoc): docs only: `TsReadonlyArray<T>` is in backticks wherever a doc comment names it, as in the ruling name "New `TsReadonlyArray<T>`", since rustdoc reads a bare `<T>` as an unclosed HTML tag and step 5 of verify.sh denies that warning; no other word changed.
//! - 2026-11-28T17:33:07Z @AI(typewright-v1 iteration landing I1, on the owner's ruling "Expression body when it can"): `Expr::ValueArrow` is read as the arrow `{ return value; }` it means (its arm appended last); a test, appended last.
//! - 2026-11-28T20:39:28Z @AI(typewright-v1 iteration landing I4, on the owner's ruling "Replace with a match"): audit the subject, tests and separately scoped arm bodies in order.
//! - 2026-11-28T21:04:25Z @AI(typewright-v1 TW-11 L8, on the owner's ruling "Object spread, Nested rest, Class static blocks, Run-time computed key"): audit all object operands and each class static block in its own scope.
//! - 2026-11-28T21:05:19Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Support consumer-declared globals and constant script URLs.
//! - 2026-11-28T22:15:43Z @AI(typewright-v1 TW-11 typed async, on the owner's ruling "Expression body when it can"): read the expression-bodied async arrow.
//! - 2026-11-28T22:33:37Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): use checked names for loop items and catch parameters.
//! - 2026-11-29T00:23:23Z @AI(typewright-v1 retiring Switch, on the owner's ruling "Retire it now (Recommended)"): the `Switch` arms of the declaration walk and the statement audit are deleted; a `Match` arm is audited as one scoped block per case.
//! - 2026-11-29T00:44:33Z @AI(typewright-v1 TW-10 E2, on the owner's ruling "Refuse in every env (Recommended)"): a free Node.js global the program does not declare (`NodeGlobal`) and an import or type import of a Node.js built-in module (`NodeModule`) are refused in every environment; two tests appended last.
//! - 2026-11-29T17:31:42Z @AI(typewright-v1 environment audit, on the owner's ruling "Refuse in every env (Recommended)"): check printed ambient types and respect module IIFE and constructor scopes.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): audit collection heads in worker programs.
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-05T01:48:55Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `Expr::DynamicImport`, its arm appended last: a constant path naming a Node.js built-in is `NodeModule`, and an extension URL is audited as its `chrome.runtime.getURL` chain, so it is refused where there is no extension runtime; tests, appended last.
//! - 2026-12-05T21:49:13Z @AI(typewright-v1 19-char-class, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): the `Expr::Regex` arm, appended last: a closed-class literal reads nothing.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T02:53:19Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): `TsType::Qualified` is judged as `Named` is: a name the program's reader declares (an ambient namespace's type), erased from the JavaScript, needs no capability.
//! - 2026-12-08T14:29:17Z @AI(founder-invite lane, run-time dynamic import): the `Expr::DynamicImportComputed` arm, appended last: the specifier is audited as the expression it is, and one that is a string literal naming a Node.js built-in is `NodeModule`; a test, appended last.
//! - 2026-12-12T16:45:17Z @AI(typewright-v1 G24-G26, for the PRD-824-EXT STC lead): `TsType::Never` needs no capability (G24); `TsType::FunctionWithRest` is judged by its parameters, its rest's element and its result, as `FunctionOf` is by its parameters and result (G25); a test, appended last.
//! - 2026-12-22T03:36:29Z @AI(typewright-v1 0.2.0 Phase C TsRs, on the owner's ruling "Everywhere, bytes kept (Recommended)"): `TsType::Import`, appended last, needs no capability: it names a type another module exports and is erased from the JavaScript, as `Named` is.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `TsType::TypeofGlobalThis` needs no capability, and `TsType::TypeofClass` is judged as the class's `Dom` type is, by its interface (a class a worker lacks is refused there); a test, appended last.
//! - 2026-12-31T03:17:17Z @AI(typewright-v1 0.2.0 Phase D step (b), the optional index the web i18n store asked for (ICONS ask 2), under TW-11's optional chaining): an optional index is judged as the index it reads (a quoted or position key keeps a host-rooted chain, a computed key is itself read); a test, appended LAST.

/// The first reason `module` cannot run in `environment`, in source order, or `Ok`. `port` answers which
/// crossings a host call makes; the consumer's composition root chooses it.
///
/// ```
/// let module = typewright::domain::ts_module::module::TsModule::iife(
///   typewright::domain::artifact::script_kind::ScriptKind::Classic,
///   typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
///   std::vec![typewright::domain::ts_module::stmt::Stmt::Expression(
///     typewright::domain::ts_module::expr::Expr::ident(
///       typewright::domain::js_literal::js_ident::JsIdent::new("document")?,
///     ),
///   )],
/// );
/// let worker = typewright::domain::environment::target_environment::Environment::ServiceWorker;
/// let port = typewright::adapters::chromium_scripting::ChromiumScripting;
/// std::assert!(typewright::domain::environment::audit::audit(&module, worker, &port).is_err());
/// let page = typewright::domain::environment::target_environment::Environment::Page;
/// std::assert!(typewright::domain::environment::audit::audit(&module, page, &port).is_ok());
/// # std::result::Result::<(), std::boxed::Box<dyn std::error::Error>>::Ok(())
/// ```
pub fn audit<
  V: crate::domain::ts_module::vocabulary::Vocabulary,
  P: crate::ports::crossing_port::CrossingPort + ?Sized,
>(
  module: &crate::domain::ts_module::module::TsModule<V>,
  environment: crate::domain::environment::target_environment::Environment,
  port: &P,
) -> std::result::Result<(), crate::domain::environment::environment_refusal::EnvironmentRefusal> {
  let context = super::audit_context::AuditContext {
    crossings: port,
    declarations: module.foreign_globals(),
  };
  let annotations = || {
    context
      .declarations
      .iter()
      .try_for_each(|decl| ty(decl.ty(), environment))
  };
  let mut bound = std::vec::Vec::new();
  let std::option::Option::Some(items) = module.items() else {
    annotations()?;
    return block(module.body(), environment, &context, &mut bound);
  };
  for item in items {
    item_names(item, &mut bound);
  }
  // The printer places the ambient declarations immediately after the leading imports.
  let mut items = items.iter().peekable();
  while let Some(import) = items.next_if(|item| {
    matches!(
      item,
      crate::domain::ts_module::module_item::ModuleItem::Import { .. }
        | crate::domain::ts_module::module_item::ModuleItem::ImportType { .. }
    )
  }) {
    module_item(import, environment, &context, &mut bound)?;
  }
  annotations()?;
  items.try_for_each(|item| module_item(item, environment, &context, &mut bound))
}

/// The refusal type, named once.
type Refusal = crate::domain::environment::environment_refusal::EnvironmentRefusal;
/// The environment type, named once.
type Environment = crate::domain::environment::target_environment::Environment;
/// The audit's answer for one part.
type Audited = std::result::Result<(), Refusal>;

/// The names `item` binds at module scope.
fn item_names<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  item: &crate::domain::ts_module::module_item::ModuleItem<V>,
  bound: &mut std::vec::Vec<std::string::String>,
) {
  match item {
    crate::domain::ts_module::module_item::ModuleItem::Import { clause, .. } => match clause {
      crate::domain::ts_module::import_clause::ImportClause::SideEffect => {}
      crate::domain::ts_module::import_clause::ImportClause::Named(names) => {
        bound.extend(
          names
            .iter()
            .map(|name| std::string::String::from(name.local().as_str())),
        );
      }
      crate::domain::ts_module::import_clause::ImportClause::Default(local)
      | crate::domain::ts_module::import_clause::ImportClause::Namespace(local) => {
        bound.push(std::string::String::from(local.as_str()));
      }
    },
    crate::domain::ts_module::module_item::ModuleItem::ExportConst { binding, .. }
    | crate::domain::ts_module::module_item::ModuleItem::ExportLet { binding, .. } => {
      bound.push(std::string::String::from(binding.name().as_str()));
    }
    crate::domain::ts_module::module_item::ModuleItem::ExportFunction(function) => {
      bound.push(std::string::String::from(function.name.as_str()));
    }
    crate::domain::ts_module::module_item::ModuleItem::ExportClass(class) => {
      bound.push(std::string::String::from(class.name().as_str()));
    }
    crate::domain::ts_module::module_item::ModuleItem::Comment(_)
    | crate::domain::ts_module::module_item::ModuleItem::ExportDefault(_)
    | crate::domain::ts_module::module_item::ModuleItem::ImportType { .. }
    | crate::domain::ts_module::module_item::ModuleItem::ExportInterface(_)
    | crate::domain::ts_module::module_item::ModuleItem::ExportTypeAlias(_)
    | crate::domain::ts_module::module_item::ModuleItem::Run(_) => {}
  }
}

/// One module item, its names already bound.
fn module_item<
  V: crate::domain::ts_module::vocabulary::Vocabulary,
  P: crate::ports::crossing_port::CrossingPort + ?Sized,
>(
  item: &crate::domain::ts_module::module_item::ModuleItem<V>,
  environment: Environment,
  port: &super::audit_context::AuditContext<'_, P>,
  bound: &mut std::vec::Vec<std::string::String>,
) -> Audited {
  match item {
    crate::domain::ts_module::module_item::ModuleItem::Import { specifier, .. }
    | crate::domain::ts_module::module_item::ModuleItem::ImportType { specifier, .. }
      if crate::domain::environment::node_surface::NodeSurface::module(specifier) =>
    {
      std::result::Result::Err(Refusal::NodeModule {
        environment,
        specifier: specifier.clone(),
      })
    }
    crate::domain::ts_module::module_item::ModuleItem::Import { .. }
    | crate::domain::ts_module::module_item::ModuleItem::ImportType { .. }
    | crate::domain::ts_module::module_item::ModuleItem::Comment(_) => std::result::Result::Ok(()),
    crate::domain::ts_module::module_item::ModuleItem::ExportConst { binding, init } => {
      binding_type(binding, environment)?;
      expr(init, environment, port, bound)
    }
    crate::domain::ts_module::module_item::ModuleItem::ExportLet { binding, init } => {
      binding_type(binding, environment)?;
      init
        .iter()
        .try_for_each(|value| expr(value, environment, port, bound))
    }
    crate::domain::ts_module::module_item::ModuleItem::Run(body) => {
      block(body, environment, port, bound)
    }
    crate::domain::ts_module::module_item::ModuleItem::ExportFunction(function) => {
      function_decl(function, environment, port, bound)
    }
    crate::domain::ts_module::module_item::ModuleItem::ExportDefault(value) => {
      expr(value, environment, port, bound)
    }
    crate::domain::ts_module::module_item::ModuleItem::ExportClass(class) => {
      class_decl(class, environment, port, bound)
    }
    crate::domain::ts_module::module_item::ModuleItem::ExportInterface(interface) => interface
      .members()
      .iter()
      .try_for_each(|member| ty(&member.ty, environment)),
    crate::domain::ts_module::module_item::ModuleItem::ExportTypeAlias(alias) => {
      ty(alias.aliased(), environment)
    }
  }
}

/// Binds this body's declarations before walking its leading super arguments and statements.
fn statements<
  V: crate::domain::ts_module::vocabulary::Vocabulary,
  P: crate::ports::crossing_port::CrossingPort + ?Sized,
>(
  stmts: &[crate::domain::ts_module::stmt::Stmt<V>],
  environment: Environment,
  port: &super::audit_context::AuditContext<'_, P>,
  bound: &mut std::vec::Vec<std::string::String>,
  super_args: &[crate::domain::ts_module::expr::Expr<V>],
) -> Audited {
  for one in stmts {
    match one {
      crate::domain::ts_module::stmt::Stmt::Const { binding, .. }
      | crate::domain::ts_module::stmt::Stmt::Let { binding, .. } => {
        bound.push(std::string::String::from(binding.name().as_str()));
      }
      crate::domain::ts_module::stmt::Stmt::Function(function)
      | crate::domain::ts_module::stmt::Stmt::CrossingFunction { function, .. } => {
        bound.push(std::string::String::from(function.name.as_str()));
      }
      crate::domain::ts_module::stmt::Stmt::Class(class) => {
        bound.push(std::string::String::from(class.name().as_str()));
      }
      crate::domain::ts_module::stmt::Stmt::ConstPattern { pattern, .. }
      | crate::domain::ts_module::stmt::Stmt::LetPattern { pattern, .. } => {
        pattern_names(pattern.pattern(), bound);
      }
      crate::domain::ts_module::stmt::Stmt::Expression(_)
      | crate::domain::ts_module::stmt::Stmt::If { .. }
      | crate::domain::ts_module::stmt::Stmt::Return(_)
      | crate::domain::ts_module::stmt::Stmt::Block(_)
      | crate::domain::ts_module::stmt::Stmt::HtmlSink(_)
      | crate::domain::ts_module::stmt::Stmt::LocalInterface(_)
      | crate::domain::ts_module::stmt::Stmt::LocalAlias(_)
      | crate::domain::ts_module::stmt::Stmt::Comment(_)
      | crate::domain::ts_module::stmt::Stmt::Throw(_)
      | crate::domain::ts_module::stmt::Stmt::Try { .. }
      | crate::domain::ts_module::stmt::Stmt::ForOf { .. }
      | crate::domain::ts_module::stmt::Stmt::While { .. }
      | crate::domain::ts_module::stmt::Stmt::Break
      | crate::domain::ts_module::stmt::Stmt::Continue
      | crate::domain::ts_module::stmt::Stmt::Match { .. } => {}
    }
  }
  for arg in super_args {
    expr(arg, environment, port, bound)?;
  }
  stmts
    .iter()
    .try_for_each(|one| stmt(one, environment, port, bound))
}

/// The names `pattern` binds.
fn pattern_names<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  pattern: &crate::domain::ts_module::pattern::Pattern<V>,
  bound: &mut std::vec::Vec<std::string::String>,
) {
  match pattern {
    crate::domain::ts_module::pattern::Pattern::Name(name) => {
      bound.push(std::string::String::from(name.as_str()));
    }
    crate::domain::ts_module::pattern::Pattern::Object { properties, rest } => {
      for property in properties {
        pattern_names(&property.value, bound);
      }
      bound.extend(
        rest
          .iter()
          .map(|name| std::string::String::from(name.as_str())),
      );
    }
    crate::domain::ts_module::pattern::Pattern::Array { elements, rest } => {
      for element in elements.iter().flatten() {
        pattern_names(&element.value, bound);
      }
      bound.extend(
        rest
          .iter()
          .map(|name| std::string::String::from(name.as_str())),
      );
    }
  }
}

/// The defaults a pattern holds, in source order.
fn pattern_defaults<
  V: crate::domain::ts_module::vocabulary::Vocabulary,
  P: crate::ports::crossing_port::CrossingPort + ?Sized,
>(
  pattern: &crate::domain::ts_module::pattern::Pattern<V>,
  environment: Environment,
  port: &super::audit_context::AuditContext<'_, P>,
  bound: &mut std::vec::Vec<std::string::String>,
) -> Audited {
  match pattern {
    crate::domain::ts_module::pattern::Pattern::Name(_) => std::result::Result::Ok(()),
    crate::domain::ts_module::pattern::Pattern::Object { properties, .. } => {
      properties.iter().try_for_each(|property| {
        pattern_defaults(&property.value, environment, port, bound)?;
        property
          .default
          .iter()
          .try_for_each(|value| expr(value, environment, port, bound))
      })
    }
    crate::domain::ts_module::pattern::Pattern::Array { elements, .. } => {
      elements.iter().flatten().try_for_each(|element| {
        pattern_defaults(&element.value, environment, port, bound)?;
        element
          .default
          .iter()
          .try_for_each(|value| expr(value, environment, port, bound))
      })
    }
  }
}

/// A block: its own declarations are bound while it is walked, and only then.
fn block<
  V: crate::domain::ts_module::vocabulary::Vocabulary,
  P: crate::ports::crossing_port::CrossingPort + ?Sized,
>(
  stmts: &[crate::domain::ts_module::stmt::Stmt<V>],
  environment: Environment,
  port: &super::audit_context::AuditContext<'_, P>,
  bound: &mut std::vec::Vec<std::string::String>,
) -> Audited {
  let outer = bound.len();
  let answer = statements(stmts, environment, port, bound, &[]);
  bound.truncate(outer);
  answer
}

/// A function's parameters and body, the parameters bound in it.
fn function_body<
  V: crate::domain::ts_module::vocabulary::Vocabulary,
  P: crate::ports::crossing_port::CrossingPort + ?Sized,
>(
  params: &[crate::domain::ts_module::binding::Binding<V>],
  returns: std::option::Option<&crate::domain::ts_module::types::TsType<V>>,
  body: &[crate::domain::ts_module::stmt::Stmt<V>],
  environment: Environment,
  port: &super::audit_context::AuditContext<'_, P>,
  bound: &mut std::vec::Vec<std::string::String>,
  super_args: &[crate::domain::ts_module::expr::Expr<V>],
) -> Audited {
  for param in params {
    binding_type(param, environment)?;
  }
  returns
    .iter()
    .try_for_each(|returned| ty(returned, environment))?;
  let outer = bound.len();
  bound.extend(
    params
      .iter()
      .map(|param| std::string::String::from(param.name().as_str())),
  );
  let answer = statements(body, environment, port, bound, super_args);
  bound.truncate(outer);
  answer
}

/// A function declaration.
fn function_decl<
  V: crate::domain::ts_module::vocabulary::Vocabulary,
  P: crate::ports::crossing_port::CrossingPort + ?Sized,
>(
  function: &crate::domain::ts_module::function_decl::FunctionDecl<V>,
  environment: Environment,
  port: &super::audit_context::AuditContext<'_, P>,
  bound: &mut std::vec::Vec<std::string::String>,
) -> Audited {
  function_body(
    &function.params,
    function.returns.as_ref(),
    &function.body,
    environment,
    port,
    bound,
    &[],
  )
}

/// A class declaration: what it extends, its fields, its constructor and its methods.
fn class_decl<
  V: crate::domain::ts_module::vocabulary::Vocabulary,
  P: crate::ports::crossing_port::CrossingPort + ?Sized,
>(
  class: &crate::domain::ts_module::class_decl::ClassDecl<V>,
  environment: Environment,
  port: &super::audit_context::AuditContext<'_, P>,
  bound: &mut std::vec::Vec<std::string::String>,
) -> Audited {
  class
    .extends()
    .iter()
    .try_for_each(|base| expr(base, environment, port, bound))?;
  for field in class.fields() {
    field
      .ty
      .iter()
      .try_for_each(|declared| ty(declared, environment))?;
    field
      .init
      .iter()
      .try_for_each(|value| expr(value, environment, port, bound))?;
  }
  if let std::option::Option::Some(constructor) = class.constructor() {
    function_body(
      &constructor.params,
      std::option::Option::None,
      &constructor.body,
      environment,
      port,
      bound,
      constructor.super_args.as_deref().unwrap_or_default(),
    )?;
  }
  class.methods().iter().try_for_each(|method| {
    function_body(
      &method.params,
      method.returns.as_ref(),
      &method.body,
      environment,
      port,
      bound,
      &[],
    )
  })?;
  class
    .static_blocks()
    .iter()
    .try_for_each(|body| block(body, environment, port, bound))
}

/// Whether the crossing port names a host call that hands code from `from` to `to`.
fn crossing<P: crate::ports::crossing_port::CrossingPort + ?Sized>(
  from: Environment,
  to: Environment,
  port: &super::audit_context::AuditContext<'_, P>,
) -> Audited {
  match port.crossings.hands(from, to) {
    std::option::Option::Some(_) => std::result::Result::Ok(()),
    std::option::Option::None => std::result::Result::Err(Refusal::Crossing { from, to }),
  }
}

/// One statement, the names of its block already bound.
fn stmt<
  V: crate::domain::ts_module::vocabulary::Vocabulary,
  P: crate::ports::crossing_port::CrossingPort + ?Sized,
>(
  one: &crate::domain::ts_module::stmt::Stmt<V>,
  environment: Environment,
  port: &super::audit_context::AuditContext<'_, P>,
  bound: &mut std::vec::Vec<std::string::String>,
) -> Audited {
  match one {
    crate::domain::ts_module::stmt::Stmt::Const { binding, init } => {
      binding_type(binding, environment)?;
      expr(init, environment, port, bound)
    }
    crate::domain::ts_module::stmt::Stmt::Let { binding, init } => {
      binding_type(binding, environment)?;
      init
        .iter()
        .try_for_each(|value| expr(value, environment, port, bound))
    }
    crate::domain::ts_module::stmt::Stmt::Expression(value)
    | crate::domain::ts_module::stmt::Stmt::Throw(value) => expr(value, environment, port, bound),
    crate::domain::ts_module::stmt::Stmt::If {
      test,
      consequent,
      alternate,
    } => {
      expr(test, environment, port, bound)?;
      block(consequent, environment, port, bound)?;
      alternate
        .iter()
        .try_for_each(|otherwise| block(otherwise, environment, port, bound))
    }
    crate::domain::ts_module::stmt::Stmt::Return(value) => value
      .iter()
      .try_for_each(|returned| expr(returned, environment, port, bound)),
    crate::domain::ts_module::stmt::Stmt::Block(stmts) => block(stmts, environment, port, bound),
    crate::domain::ts_module::stmt::Stmt::HtmlSink(sink) => {
      if !profile_has(
        environment,
        crate::domain::environment::capability::Capability::Dom,
      ) {
        return std::result::Result::Err(Refusal::HtmlSink { environment });
      }
      match V::sink_target(sink) {
        std::option::Option::Some(target) => expr(target, environment, port, bound),
        std::option::Option::None => std::result::Result::Ok(()),
      }
    }
    crate::domain::ts_module::stmt::Stmt::LocalInterface(_)
    | crate::domain::ts_module::stmt::Stmt::LocalAlias(_)
    | crate::domain::ts_module::stmt::Stmt::Comment(_)
    | crate::domain::ts_module::stmt::Stmt::Break
    | crate::domain::ts_module::stmt::Stmt::Continue => std::result::Result::Ok(()),
    crate::domain::ts_module::stmt::Stmt::Function(function) => {
      function_decl(function, environment, port, bound)
    }
    crate::domain::ts_module::stmt::Stmt::Try { block: tried, rest } => {
      block(tried, environment, port, bound)?;
      match rest {
        crate::domain::ts_module::try_rest::TryRest::Catch(clause) => {
          catch(clause, environment, port, bound)
        }
        crate::domain::ts_module::try_rest::TryRest::Finally(finally) => {
          block(finally, environment, port, bound)
        }
        crate::domain::ts_module::try_rest::TryRest::CatchFinally(clause, finally) => {
          catch(clause, environment, port, bound)?;
          block(finally, environment, port, bound)
        }
      }
    }
    crate::domain::ts_module::stmt::Stmt::ForOf {
      item,
      iterable,
      body,
    } => {
      expr(iterable, environment, port, bound)?;
      let outer = bound.len();
      bound.push(std::string::String::from(item.as_str()));
      let answer = block(body, environment, port, bound);
      bound.truncate(outer);
      answer
    }
    crate::domain::ts_module::stmt::Stmt::While { test, body } => {
      expr(test, environment, port, bound)?;
      block(body, environment, port, bound)
    }
    crate::domain::ts_module::stmt::Stmt::Match { subject, arms } => {
      expr(subject, environment, port, bound)?;
      for case in arms.cases() {
        expr(&case.test, environment, port, bound)?;
        block(&case.body, environment, port, bound)?;
      }
      if let Some(otherwise) = arms.otherwise() {
        block(otherwise, environment, port, bound)?;
      }
      std::result::Result::Ok(())
    }
    crate::domain::ts_module::stmt::Stmt::Class(class) => {
      class_decl(class, environment, port, bound)
    }
    crate::domain::ts_module::stmt::Stmt::ConstPattern {
      pattern,
      annotation,
      init,
    }
    | crate::domain::ts_module::stmt::Stmt::LetPattern {
      pattern,
      annotation,
      init,
    } => {
      pattern_defaults(pattern.pattern(), environment, port, bound)?;
      annotation
        .iter()
        .try_for_each(|declared| ty(declared, environment))?;
      expr(init, environment, port, bound)
    }
    crate::domain::ts_module::stmt::Stmt::CrossingFunction {
      environment: target,
      function,
    } => {
      crossing(environment, *target, port)?;
      function_decl(function, *target, port, &mut std::vec::Vec::new())
    }
  }
}

/// A `catch` clause: its parameter is bound in its body.
fn catch<
  V: crate::domain::ts_module::vocabulary::Vocabulary,
  P: crate::ports::crossing_port::CrossingPort + ?Sized,
>(
  clause: &crate::domain::ts_module::try_rest::CatchClause<V>,
  environment: Environment,
  port: &super::audit_context::AuditContext<'_, P>,
  bound: &mut std::vec::Vec<std::string::String>,
) -> Audited {
  let outer = bound.len();
  bound.extend(
    clause
      .param
      .iter()
      .map(|param| std::string::String::from(param.as_str())),
  );
  let answer = block(&clause.body, environment, port, bound);
  bound.truncate(outer);
  answer
}

/// One expression.
fn expr<
  V: crate::domain::ts_module::vocabulary::Vocabulary,
  P: crate::ports::crossing_port::CrossingPort + ?Sized,
>(
  value: &crate::domain::ts_module::expr::Expr<V>,
  environment: Environment,
  port: &super::audit_context::AuditContext<'_, P>,
  bound: &mut std::vec::Vec<std::string::String>,
) -> Audited {
  match value {
    crate::domain::ts_module::expr::Expr::Literal(_)
    | crate::domain::ts_module::expr::Expr::This => std::result::Result::Ok(()),
    crate::domain::ts_module::expr::Expr::Reference(_)
    | crate::domain::ts_module::expr::Expr::OptionalMember { .. }
    | crate::domain::ts_module::expr::Expr::OptionalIndex { .. } => {
      access(value, environment, port, bound).map(|_| ())
    }
    crate::domain::ts_module::expr::Expr::Call { callee, args }
    | crate::domain::ts_module::expr::Expr::Construct { callee, args }
    | crate::domain::ts_module::expr::Expr::OptionalCall { callee, args } => {
      expr(callee, environment, port, bound)?;
      arguments(args, environment, port, bound)
    }
    crate::domain::ts_module::expr::Expr::Array(args) => arguments(args, environment, port, bound),
    crate::domain::ts_module::expr::Expr::Arrow {
      params,
      returns,
      body,
    }
    | crate::domain::ts_module::expr::Expr::AsyncArrow {
      params,
      returns,
      body,
    } => function_body(
      params,
      returns.as_ref(),
      body,
      environment,
      port,
      bound,
      &[],
    ),
    crate::domain::ts_module::expr::Expr::Assign { target, value } => {
      reference(target, environment, port, bound)?;
      expr(value, environment, port, bound)
    }
    crate::domain::ts_module::expr::Expr::Unary { operand, .. }
    | crate::domain::ts_module::expr::Expr::Await(operand) => {
      expr(operand, environment, port, bound)
    }
    crate::domain::ts_module::expr::Expr::Binary { left, right, .. } => {
      expr(left, environment, port, bound)?;
      expr(right, environment, port, bound)
    }
    crate::domain::ts_module::expr::Expr::DomClass(interface) => host_type(
      environment,
      V::interface_text(interface),
      V::interface_in_worker(interface),
    ),
    crate::domain::ts_module::expr::Expr::Object(entries) => {
      entries.iter().try_for_each(|property| match property {
        crate::domain::ts_module::object_property::ObjectProperty::Named(entry) => {
          expr(entry.value(), environment, port, bound)
        }
        crate::domain::ts_module::object_property::ObjectProperty::Spread(source) => {
          expr(source, environment, port, bound)
        }
        crate::domain::ts_module::object_property::ObjectProperty::Computed { key, value } => {
          expr(key, environment, port, bound)?;
          expr(value, environment, port, bound)
        }
      })
    }
    crate::domain::ts_module::expr::Expr::Conditional {
      test,
      consequent,
      alternate,
    } => {
      expr(test, environment, port, bound)?;
      expr(consequent, environment, port, bound)?;
      expr(alternate, environment, port, bound)
    }
    crate::domain::ts_module::expr::Expr::Template { first, rest, .. } => {
      expr(first, environment, port, bound)?;
      rest
        .iter()
        .try_for_each(|(hole, _)| expr(hole, environment, port, bound))
    }
    crate::domain::ts_module::expr::Expr::As {
      value,
      ty: declared,
    } => {
      expr(value, environment, port, bound)?;
      ty(declared, environment)
    }
    crate::domain::ts_module::expr::Expr::Crossing {
      environment: target,
      value,
    } => {
      crossing(environment, *target, port)?;
      expr(value, *target, port, &mut std::vec::Vec::new())
    }
    // Read as the block `{ return value; }` it means, so its parameters bind and its types are read exactly as an
    // arrow's are.
    crate::domain::ts_module::expr::Expr::ValueArrow {
      params,
      returns,
      value,
    }
    | crate::domain::ts_module::expr::Expr::AsyncValueArrow {
      params,
      returns,
      value,
    } => function_body(
      params,
      returns.as_ref(),
      std::slice::from_ref(&crate::domain::ts_module::stmt::Stmt::Return(
        std::option::Option::Some((**value).clone()),
      )),
      environment,
      port,
      bound,
      &[],
    ),
    crate::domain::ts_module::expr::Expr::ForeignGlobal(name) => {
      if bound.iter().any(|local| local == name.as_str()) {
        return Err(Refusal::ForeignGlobal {
          environment,
          name: name.as_str().to_owned(),
        });
      }
      port.foreign(name.as_str(), environment)
    }
    // A constant path that names a Node.js built-in is refused as a static import of it is; an extension URL is
    // audited as the `chrome.runtime.getURL` call it prints.
    crate::domain::ts_module::expr::Expr::DynamicImport(specifier) => {
      if let std::option::Option::Some(path) = specifier.module_path()
        && crate::domain::environment::node_surface::NodeSurface::module(path)
      {
        return std::result::Result::Err(Refusal::NodeModule {
          environment,
          specifier: std::string::String::from(path),
        });
      }
      expr(&specifier.expr::<V>(), environment, port, bound)
    }
    // A regular-expression literal from a closed class reads no name and calls nothing.
    crate::domain::ts_module::expr::Expr::Regex(_) => std::result::Result::Ok(()),
    crate::domain::ts_module::expr::Expr::DynamicImportComputed(specifier) => {
      computed_import(specifier, environment, port, bound)
    }
  }
}

/// A run-time specifier, audited as the expression it is; one that is a string literal naming a Node.js built-in is
/// refused as a sealed path naming it is. What a computed string names is decided when the program runs, so the
/// audit cannot judge it.
fn computed_import<
  V: crate::domain::ts_module::vocabulary::Vocabulary,
  P: crate::ports::crossing_port::CrossingPort + ?Sized,
>(
  specifier: &crate::domain::ts_module::expr::Expr<V>,
  environment: Environment,
  port: &super::audit_context::AuditContext<'_, P>,
  bound: &mut std::vec::Vec<std::string::String>,
) -> Audited {
  if let crate::domain::ts_module::expr::Expr::Literal(
    crate::domain::ts_module::literal::Literal::String(path),
  ) = specifier
    && crate::domain::environment::node_surface::NodeSurface::module(path)
  {
    return std::result::Result::Err(Refusal::NodeModule {
      environment,
      specifier: path.clone(),
    });
  }
  expr(specifier, environment, port, bound)
}

/// Each argument's value, in order.
fn arguments<
  V: crate::domain::ts_module::vocabulary::Vocabulary,
  P: crate::ports::crossing_port::CrossingPort + ?Sized,
>(
  args: &[crate::domain::ts_module::argument::Argument<V>],
  environment: Environment,
  port: &super::audit_context::AuditContext<'_, P>,
  bound: &mut std::vec::Vec<std::string::String>,
) -> Audited {
  args.iter().try_for_each(|arg| match arg {
    crate::domain::ts_module::argument::Argument::Value(value)
    | crate::domain::ts_module::argument::Argument::Spread(value) => {
      expr(value, environment, port, bound)
    }
  })
}

/// A read or a write target; `true` when it is a chain rooted at a free name the capability table knows.
fn reference<
  V: crate::domain::ts_module::vocabulary::Vocabulary,
  P: crate::ports::crossing_port::CrossingPort + ?Sized,
>(
  target: &crate::domain::ts_module::reference::Reference<V>,
  environment: Environment,
  port: &super::audit_context::AuditContext<'_, P>,
  bound: &mut std::vec::Vec<std::string::String>,
) -> std::result::Result<bool, Refusal> {
  match target {
    crate::domain::ts_module::reference::Reference::Name(name) => {
      let spelled = name.as_str();
      if bound.iter().any(|own| own == spelled) {
        return std::result::Result::Ok(false);
      }
      if port.declaration(spelled).is_some() {
        port.foreign(spelled, environment)?;
        return Ok(false);
      }
      if crate::domain::environment::node_surface::NodeSurface::ambient(spelled) {
        return std::result::Result::Err(Refusal::NodeGlobal {
          environment,
          name: std::string::String::from(spelled),
        });
      }
      match crate::domain::environment::capability_members::capability_of(spelled) {
        std::option::Option::None => std::result::Result::Ok(false),
        std::option::Option::Some(capability) if profile_has(environment, capability) => {
          std::result::Result::Ok(true)
        }
        std::option::Option::Some(capability) => std::result::Result::Err(Refusal::Global {
          environment,
          capability,
          name: std::string::String::from(spelled),
        }),
      }
    }
    crate::domain::ts_module::reference::Reference::Member { object, property } => {
      let rooted = access(object, environment, port, bound)?;
      if rooted {
        if port.is_foreign_property(object, property.as_str()) {
          port.foreign(property.as_str(), environment)?;
          return Ok(false);
        }
        member(property.as_str(), environment)?;
      }
      std::result::Result::Ok(rooted)
    }
    crate::domain::ts_module::reference::Reference::Index { object, key } => {
      let rooted = access(object, environment, port, bound)?;
      match key.value() {
        // A string key is never a spelling the table holds (`IndexKey` refuses a key a `.` could spell), so
        // neither it nor a position is judged; both keep the chain.
        crate::domain::ts_module::index_key::IndexKeyValue::String(_)
        | crate::domain::ts_module::index_key::IndexKeyValue::Position(_) => {
          std::result::Result::Ok(rooted)
        }
        crate::domain::ts_module::index_key::IndexKeyValue::Computed(computed) => {
          expr(computed, environment, port, bound)?;
          std::result::Result::Ok(false)
        }
      }
    }
  }
}

/// An expression a member is read from; `true` when it is a chain rooted at a free name the table knows.
fn access<
  V: crate::domain::ts_module::vocabulary::Vocabulary,
  P: crate::ports::crossing_port::CrossingPort + ?Sized,
>(
  value: &crate::domain::ts_module::expr::Expr<V>,
  environment: Environment,
  port: &super::audit_context::AuditContext<'_, P>,
  bound: &mut std::vec::Vec<std::string::String>,
) -> std::result::Result<bool, Refusal> {
  match value {
    crate::domain::ts_module::expr::Expr::Reference(target) => {
      reference(target, environment, port, bound)
    }
    crate::domain::ts_module::expr::Expr::OptionalMember { object, property } => {
      let rooted = access(object, environment, port, bound)?;
      if rooted {
        if port.is_foreign_property(object, property.as_str()) {
          port.foreign(property.as_str(), environment)?;
          return Ok(false);
        }
        member(property.as_str(), environment)?;
      }
      std::result::Result::Ok(rooted)
    }
    // An optional index reads what its index would: a string or a position key keeps the chain, and a key computed
    // at run time is audited and ends it.
    crate::domain::ts_module::expr::Expr::OptionalIndex { object, key } => reference(
      &crate::domain::ts_module::reference::Reference::Index {
        object: object.clone(),
        key: key.clone(),
      },
      environment,
      port,
      bound,
    ),
    other => expr(other, environment, port, bound).map(|()| false),
  }
}

/// A member spelling read along a chain rooted at a host global.
fn member(spelled: &str, environment: Environment) -> Audited {
  match crate::domain::environment::capability_members::capability_of(spelled) {
    std::option::Option::Some(capability) if !profile_has(environment, capability) => {
      std::result::Result::Err(Refusal::Member {
        environment,
        capability,
        name: std::string::String::from(spelled),
      })
    }
    _ => std::result::Result::Ok(()),
  }
}

/// A binding's annotation, when it has one.
fn binding_type<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  binding: &crate::domain::ts_module::binding::Binding<V>,
  environment: Environment,
) -> Audited {
  binding
    .annotation()
    .iter()
    .try_for_each(|declared| ty(declared, environment))
}

/// One type: a DOM interface in it is refused where there is no DOM, unless a worker has it too.
pub(crate) fn ty<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  declared: &crate::domain::ts_module::types::TsType<V>,
  environment: Environment,
) -> Audited {
  match declared {
    crate::domain::ts_module::types::TsType::Dom(interface) => host_type(
      environment,
      V::interface_text(interface),
      V::interface_in_worker(interface),
    ),
    crate::domain::ts_module::types::TsType::Lib(lib) => host_type(
      environment,
      V::lib_type_text(lib),
      V::lib_type_in_worker(lib),
    ),
    crate::domain::ts_module::types::TsType::NodeListOf(node) => {
      host_type(environment, V::node_interface_text(node), false)
    }
    crate::domain::ts_module::types::TsType::Union(left, right) => {
      ty(left, environment)?;
      ty(right, environment)
    }
    crate::domain::ts_module::types::TsType::ArrayOf(inner)
    | crate::domain::ts_module::types::TsType::PromiseOf(inner)
    | crate::domain::ts_module::types::TsType::RecordOf(inner)
    | crate::domain::ts_module::types::TsType::ReadonlyArrayOf(inner) => ty(inner, environment),
    crate::domain::ts_module::types::TsType::FunctionOf { params, returns } => {
      params
        .iter()
        .try_for_each(|(_, param)| ty(param, environment))?;
      ty(returns, environment)
    }
    crate::domain::ts_module::types::TsType::ObjectOf(members) => members
      .iter()
      .try_for_each(|member| ty(&member.ty, environment)),
    crate::domain::ts_module::types::TsType::Generic(generic) => generic
      .arguments()
      .iter()
      .try_for_each(|argument| ty(argument, environment)),
    crate::domain::ts_module::types::TsType::Void
    | crate::domain::ts_module::types::TsType::Null
    | crate::domain::ts_module::types::TsType::String
    | crate::domain::ts_module::types::TsType::Number
    | crate::domain::ts_module::types::TsType::Boolean
    | crate::domain::ts_module::types::TsType::Undefined
    | crate::domain::ts_module::types::TsType::Unknown
    | crate::domain::ts_module::types::TsType::Any
    | crate::domain::ts_module::types::TsType::Named(_)
    | crate::domain::ts_module::types::TsType::Qualified(_)
    | crate::domain::ts_module::types::TsType::StringLiteral(_)
    | crate::domain::ts_module::types::TsType::BooleanLiteral(_) => std::result::Result::Ok(()),
    crate::domain::ts_module::types::TsType::DomOf(of) => {
      host_type(environment, V::lib_generic_text(of.name()), false)
    }
    crate::domain::ts_module::types::TsType::Never => std::result::Result::Ok(()),
    crate::domain::ts_module::types::TsType::FunctionWithRest {
      params,
      rest,
      returns,
    } => {
      params
        .iter()
        .try_for_each(|(_, param)| ty(param, environment))?;
      ty(&rest.1, environment)?;
      ty(returns, environment)
    }
    crate::domain::ts_module::types::TsType::Import { .. } => std::result::Result::Ok(()),
    crate::domain::ts_module::types::TsType::TypeofGlobalThis => std::result::Result::Ok(()),
    crate::domain::ts_module::types::TsType::TypeofClass(interface) => host_type(
      environment,
      V::interface_text(interface),
      V::interface_in_worker(interface),
    ),
  }
}

/// A DOM interface named where `environment` may or may not have the DOM: read where it has the DOM, or where
/// `in_worker` says lib.webworker.d.ts declares it too; refused otherwise.
fn host_type(environment: Environment, interface: &str, in_worker: bool) -> Audited {
  if in_worker
    || profile_has(
      environment,
      crate::domain::environment::capability::Capability::Dom,
    )
  {
    return std::result::Result::Ok(());
  }
  std::result::Result::Err(Refusal::HostType {
    environment,
    interface: std::string::String::from(interface),
  })
}

/// Whether `environment`'s profile has `capability`.
fn profile_has(
  environment: Environment,
  capability: crate::domain::environment::capability::Capability,
) -> bool {
  crate::domain::environment::environment_profile::EnvironmentProfile::of(environment)
    .has(capability)
}

#[cfg(test)]
mod tests {
  type Environment = crate::domain::environment::target_environment::Environment;
  type Capability = crate::domain::environment::capability::Capability;
  type Refusal = crate::domain::environment::environment_refusal::EnvironmentRefusal;
  type Expr = crate::domain::ts_module::expr::Expr;
  type Stmt = crate::domain::ts_module::stmt::Stmt;

  /// A checked identifier.
  fn name(spelled: &str) -> crate::domain::js_literal::js_ident::JsIdent {
    crate::domain::js_literal::js_ident::JsIdent::new(spelled)
      .expect("a test name is an identifier")
  }

  /// `spelled` as a name read.
  fn free(spelled: &str) -> Expr {
    Expr::ident(name(spelled))
  }

  /// `object.spelled`.
  fn member(object: Expr, spelled: &str) -> Expr {
    Expr::member(
      object,
      crate::domain::ts_module::member_name::MemberName::new(spelled)
        .expect("a test member is a name"),
    )
  }

  /// `const spelled = 1;`.
  fn constant(spelled: &str) -> Stmt {
    Stmt::Const {
      binding: crate::domain::ts_module::binding::Binding::untyped(name(spelled)),
      init: Expr::number(1.0),
    }
  }

  /// `function spelled(params) { body }`.
  fn function(
    spelled: &str,
    params: &[&str],
    body: std::vec::Vec<Stmt>,
  ) -> crate::domain::ts_module::function_decl::FunctionDecl {
    crate::domain::ts_module::function_decl::FunctionDecl::new(
      name(spelled),
      params
        .iter()
        .map(|param| crate::domain::ts_module::binding::Binding::untyped(name(param)))
        .collect(),
      std::option::Option::None,
      body,
    )
  }

  /// The audit of a classic script of `body` in `environment`, through the Chromium adapter.
  fn audited(body: std::vec::Vec<Stmt>, environment: Environment) -> super::Audited {
    super::audit(
      &crate::domain::ts_module::module::TsModule::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        body,
      ),
      environment,
      &crate::adapters::chromium_scripting::ChromiumScripting,
    )
  }

  /// The audit of the one expression statement `value`.
  fn read(value: Expr, environment: Environment) -> super::Audited {
    audited(std::vec![Stmt::Expression(value)], environment)
  }

  /// A `Global` refusal.
  fn global(environment: Environment, capability: Capability, spelled: &str) -> super::Audited {
    std::result::Result::Err(Refusal::Global {
      environment,
      capability,
      name: std::string::String::from(spelled),
    })
  }

  /// A `Member` refusal.
  fn refused_member(
    environment: Environment,
    capability: Capability,
    spelled: &str,
  ) -> super::Audited {
    std::result::Result::Err(Refusal::Member {
      environment,
      capability,
      name: std::string::String::from(spelled),
    })
  }

  /// A `HostType` refusal.
  fn host_type(environment: Environment, interface: &str) -> super::Audited {
    std::result::Result::Err(Refusal::HostType {
      environment,
      interface: std::string::String::from(interface),
    })
  }

  const OK: super::Audited = std::result::Result::Ok(());

  #[test]
  fn a_free_host_global_is_refused_outside_its_profile_and_read_inside_it() {
    // Test: `document.body` is refused in a service worker and a worker, naming `document` and the DOM, and is
    // read in a page and a content script; `chrome` is refused in a page and a worker and read in a content
    // script and a service worker; a name the table does not hold is read anywhere.
    // Justification: the free name is the first thing the browser resolves, so it is what the audit judges
    // first (the owner's ruling "Root and chain"); each of the four profiles is visited so a profile that lent a
    // capability it lacks is caught.
    let body = || member(free("document"), "body");
    std::assert_eq!(
      read(body(), Environment::ServiceWorker),
      global(Environment::ServiceWorker, Capability::Dom, "document")
    );
    std::assert_eq!(
      read(body(), Environment::Worker),
      global(Environment::Worker, Capability::Dom, "document")
    );
    std::assert_eq!(read(body(), Environment::Page), OK);
    std::assert_eq!(read(body(), Environment::ContentScript), OK);
    std::assert_eq!(
      read(free("chrome"), Environment::Page),
      global(Environment::Page, Capability::ExtensionRuntime, "chrome")
    );
    std::assert_eq!(
      read(free("browser"), Environment::Worker),
      global(Environment::Worker, Capability::ExtensionRuntime, "browser")
    );
    std::assert_eq!(read(free("chrome"), Environment::ContentScript), OK);
    std::assert_eq!(read(free("browser"), Environment::ServiceWorker), OK);
    std::assert_eq!(read(free("response"), Environment::Worker), OK);
  }

  #[test]
  fn a_member_is_judged_along_a_chain_rooted_at_a_host_global_and_nowhere_else() {
    // Test: in a content script `chrome.scripting` is refused as a member, and in a service worker
    // `chrome.scripting.executeScript()` is read; `globalThis.document`, `globalThis?.document` and
    // `globalThis[0].document` are refused in a service worker; `response.body`, `globalThis.fetch().body`
    // and `globalThis[key].document` are read there.
    // Justification: a host global's members are the host's, so a chain from one is judged spelling by
    // spelling; a member of anything else (a local, a call's result, a computed key's read) is the program's
    // own value and `body` on it is not the DOM's.
    let scripting = || member(free("chrome"), "scripting");
    std::assert_eq!(
      read(scripting(), Environment::ContentScript),
      refused_member(
        Environment::ContentScript,
        Capability::ExtensionScripting,
        "scripting"
      )
    );
    std::assert_eq!(
      read(
        Expr::call(member(scripting(), "executeScript"), std::vec::Vec::new()),
        Environment::ServiceWorker
      ),
      OK
    );
    let worker = Environment::ServiceWorker;
    let no_dom = refused_member(worker, Capability::Dom, "document");
    std::assert_eq!(read(member(free("globalThis"), "document"), worker), no_dom);
    std::assert_eq!(
      read(
        Expr::optional_member(
          free("globalThis"),
          crate::domain::ts_module::member_name::MemberName::new("document").expect("a member"),
        ),
        worker
      ),
      no_dom
    );
    let first = Expr::index(
      free("globalThis"),
      crate::domain::ts_module::index_key::IndexKey::position(0),
    );
    std::assert_eq!(read(member(first, "document"), worker), no_dom);
    std::assert_eq!(read(member(free("response"), "body"), worker), OK);
    let fetched = Expr::call(member(free("globalThis"), "fetch"), std::vec::Vec::new());
    std::assert_eq!(read(member(fetched, "body"), worker), OK);
    let computed = Expr::index(
      free("globalThis"),
      crate::domain::ts_module::index_key::IndexKey::computed(free("key")),
    );
    std::assert_eq!(read(member(computed, "document"), worker), OK);
    let keyed = Expr::index(
      free("globalThis"),
      crate::domain::ts_module::index_key::IndexKey::computed(free("document")),
    );
    std::assert_eq!(
      read(keyed, worker),
      global(worker, Capability::Dom, "document"),
      "a computed key is itself read"
    );
  }

  #[test]
  fn a_name_the_program_binds_is_its_own_where_it_is_bound_and_only_there() {
    // Test: in a service worker, `document` read after `const document = 1`, inside a function whose
    // parameter is `document`, in a `for (const document of ...)` body and in a `catch (document)` body is the
    // program's own; read after a block that bound it, or after a function that took it as a parameter, it is
    // the host's and refused. A module's imports bind at module scope.
    // Justification: a scope-blind audit would refuse `const document = 1; document` and admit the read after
    // a block, so each binding form is pinned both ways.
    let worker = Environment::ServiceWorker;
    let refused = global(worker, Capability::Dom, "document");
    let read_it = || Stmt::Expression(free("document"));
    std::assert_eq!(
      audited(std::vec![constant("document"), read_it()], worker),
      OK
    );
    std::assert_eq!(
      audited(std::vec![read_it(), constant("document")], worker),
      OK
    );
    std::assert_eq!(
      audited(
        std::vec![Stmt::Block(std::vec![constant("document")]), read_it()],
        worker
      ),
      refused
    );
    std::assert_eq!(
      audited(
        std::vec![Stmt::Function(function(
          "draw",
          &["document"],
          std::vec![read_it()]
        ))],
        worker
      ),
      OK
    );
    std::assert_eq!(
      audited(
        std::vec![
          Stmt::Function(function("draw", &["document"], std::vec::Vec::new())),
          read_it()
        ],
        worker
      ),
      refused
    );
    std::assert_eq!(
      audited(
        std::vec![Stmt::ForOf {
          item: name("document").into(),
          iterable: Expr::array(std::vec::Vec::new()),
          body: std::vec![read_it()],
        }],
        worker
      ),
      OK
    );
    std::assert_eq!(
      audited(
        std::vec![Stmt::Try {
          block: std::vec::Vec::new(),
          rest: crate::domain::ts_module::try_rest::TryRest::Catch(
            crate::domain::ts_module::try_rest::CatchClause {
              param: std::option::Option::Some(name("document").into()),
              body: std::vec![read_it()],
            }
          ),
        }],
        worker
      ),
      OK
    );
    let imported = crate::domain::ts_module::module::TsModule::module(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      std::vec![
        crate::domain::ts_module::module_item::ModuleItem::Run(std::vec![read_it()]),
        crate::domain::ts_module::module_item::ModuleItem::Import {
          specifier: std::string::String::from("./dom.js"),
          clause: crate::domain::ts_module::import_clause::ImportClause::Default(name("document")),
        },
      ],
    );
    let port = crate::adapters::chromium_scripting::ChromiumScripting;
    std::assert_eq!(super::audit(&imported, worker, &port), OK);
  }

  #[test]
  fn a_dom_interface_and_an_html_sink_write_are_refused_where_there_is_no_dom() {
    // Test: in a service worker an `instanceof Element` check, a binding typed `Element | null`, a
    // `NodeListOf<Element>` type and an `innerHTML` write are each refused, naming the interface or the sink;
    // in a page all four are read, and the sink's target is still audited there.
    // Justification: a DOM interface is a host global by another road (`Element` is undefined in a worker),
    // and a sink write needs a document to write into.
    let element = crate::domain::ts_module::dom_interface::DomInterface::Element;
    let typed = |ty: crate::domain::ts_module::types::TsType| Stmt::Let {
      binding: crate::domain::ts_module::binding::Binding::typed(name("found"), ty),
      init: std::option::Option::None,
    };
    let nodes = crate::domain::ts_module::types::TsType::node_list(
      crate::domain::ts_module::node_interface::NodeInterface::new(element).expect("a node"),
    );
    let sink = |target: Expr| {
      Stmt::HtmlSink(
        crate::domain::ts_module::html_sink::HtmlSinkWrite::InnerHtml {
          target,
          html: crate::domain::ts_module::html_sink::TrustedHtml::text("hi"),
        },
      )
    };
    let worker = Environment::ServiceWorker;
    std::assert_eq!(
      read(Expr::dom_class(element), worker),
      host_type(worker, "Element")
    );
    std::assert_eq!(
      audited(
        std::vec![typed(
          crate::domain::ts_module::types::TsType::Dom(element).or_null()
        )],
        worker
      ),
      host_type(worker, "Element")
    );
    std::assert_eq!(
      audited(std::vec![typed(nodes.clone())], worker),
      host_type(worker, "Element")
    );
    std::assert_eq!(
      audited(std::vec![sink(free("panel"))], worker),
      std::result::Result::Err(Refusal::HtmlSink {
        environment: worker
      })
    );
    let page = Environment::Page;
    std::assert_eq!(read(Expr::dom_class(element), page), OK);
    std::assert_eq!(
      audited(
        std::vec![typed(crate::domain::ts_module::types::TsType::Dom(element))],
        page
      ),
      OK
    );
    std::assert_eq!(audited(std::vec![typed(nodes)], page), OK);
    std::assert_eq!(
      audited(std::vec![sink(member(free("document"), "body"))], page),
      OK
    );
    std::assert_eq!(
      audited(std::vec![sink(free("chrome"))], page),
      global(page, Capability::ExtensionRuntime, "chrome")
    );
  }

  #[test]
  fn a_lib_class_and_a_lib_type_are_refused_where_there_is_no_dom() {
    // Test: in a service worker, `instanceof HTMLDivElement` (a `DomInterface::Lib` class) and a binding typed
    // `ParentNode` (a `TsType::Lib`) are refused, naming each; in a page both are read.
    // Justification: the generated names are DOM names like the hand ones, so a document-free environment refuses
    // them the same way; an arm that let `TsType::Lib` through would put a DOM type in a worker's script.
    let class = crate::domain::ts_module::dom_interface::DomInterface::Lib(
      crate::domain::ts_module::lib_class::LibClass::HtmlDivElement,
    );
    let parent = Stmt::Let {
      binding: crate::domain::ts_module::binding::Binding::typed(
        name("found"),
        crate::domain::ts_module::types::TsType::Lib(
          crate::domain::ts_module::lib_type::LibType::ParentNode,
        ),
      ),
      init: std::option::Option::None,
    };
    let worker = Environment::ServiceWorker;
    std::assert_eq!(
      read(Expr::dom_class(class), worker),
      host_type(worker, "HTMLDivElement")
    );
    std::assert_eq!(
      audited(std::vec![parent.clone()], worker),
      host_type(worker, "ParentNode")
    );
    let page = Environment::Page;
    std::assert_eq!(read(Expr::dom_class(class), page), OK);
    std::assert_eq!(audited(std::vec![parent], page), OK);
  }

  #[test]
  fn a_crossing_is_allowed_only_where_the_port_hands_code_and_is_audited_where_it_lands() {
    // Test: from a service worker, a crossing to a page holding `document.body` is allowed by both adapters;
    // a crossing to a content script holding `chrome.scripting` is refused as the content script's member; a
    // crossing from a page to a page, or from a service worker to a worker, is refused as a crossing; and a
    // name the worker binds is free again inside the crossing.
    // Justification: `executeScript` serializes the function and runs it in the tab, so its body is judged
    // there, without the worker's scope; a crossing no host call makes would launder DOM code into a worker.
    let worker = Environment::ServiceWorker;
    let page = Environment::Page;
    let to_page = std::vec![Stmt::Expression(Expr::crossing(
      page,
      member(free("document"), "body")
    ))];
    std::assert_eq!(audited(to_page.clone(), worker), OK);
    std::assert_eq!(
      super::audit(
        &crate::domain::ts_module::module::TsModule::iife(
          crate::domain::artifact::script_kind::ScriptKind::Classic,
          crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
          to_page,
        ),
        worker,
        &crate::adapters::web_extension_scripting::WebExtensionScripting,
      ),
      OK
    );
    std::assert_eq!(
      read(
        Expr::crossing(
          Environment::ContentScript,
          member(free("chrome"), "scripting")
        ),
        worker
      ),
      refused_member(
        Environment::ContentScript,
        Capability::ExtensionScripting,
        "scripting"
      )
    );
    std::assert_eq!(
      read(Expr::crossing(page, free("x")), page),
      std::result::Result::Err(Refusal::Crossing {
        from: page,
        to: page
      })
    );
    std::assert_eq!(
      read(Expr::crossing(Environment::Worker, free("x")), worker),
      std::result::Result::Err(Refusal::Crossing {
        from: worker,
        to: Environment::Worker
      })
    );
    std::assert_eq!(
      audited(
        std::vec![
          constant("chrome"),
          Stmt::Expression(Expr::crossing(page, free("chrome")))
        ],
        worker
      ),
      global(page, Capability::ExtensionRuntime, "chrome")
    );
  }

  #[test]
  fn a_crossing_function_is_bound_where_it_is_declared_and_its_body_is_audited_where_it_lands() {
    // Test: in a service worker, a crossing function into a page whose body reads `document.body` is allowed;
    // its name is bound for the worker (one named `document` makes `document` the program's own); its
    // parameters are bound in its body; a name the worker binds is free in its body; from a page it is refused
    // as a crossing.
    // Justification: ext_core declares `function overlay() {...}` and hands `overlay` to `executeScript`, so
    // the declaration is the crossing (the owner's ruling "Stmt marker too").
    let worker = Environment::ServiceWorker;
    let page = Environment::Page;
    let crossing = |params: &[&str], body: std::vec::Vec<Stmt>| Stmt::CrossingFunction {
      environment: page,
      function: function("overlay", params, body),
    };
    let reads_body = || std::vec![Stmt::Expression(member(free("document"), "body"))];
    std::assert_eq!(
      audited(
        std::vec![
          Stmt::Expression(free("overlay")),
          crossing(&[], reads_body())
        ],
        worker
      ),
      OK
    );
    std::assert_eq!(
      audited(
        std::vec![crossing(
          &["chrome"],
          std::vec![Stmt::Expression(free("chrome"))]
        )],
        worker
      ),
      OK
    );
    std::assert_eq!(
      audited(
        std::vec![
          constant("chrome"),
          crossing(&[], std::vec![Stmt::Expression(free("chrome"))])
        ],
        worker
      ),
      global(page, Capability::ExtensionRuntime, "chrome")
    );
    std::assert_eq!(
      audited(
        std::vec![
          Stmt::Expression(free("document")),
          Stmt::CrossingFunction {
            environment: page,
            function: function("document", &[], std::vec::Vec::new()),
          }
        ],
        worker
      ),
      OK
    );
    std::assert_eq!(
      audited(std::vec![crossing(&[], reads_body())], page),
      std::result::Result::Err(Refusal::Crossing {
        from: page,
        to: page
      })
    );
  }

  #[test]
  fn the_first_refusal_in_source_order_is_the_answer() {
    // Test: a service worker script that checks `instanceof Element` and then reads `document` is refused for
    // the interface; with the two statements swapped, for the global.
    // Justification: the refusal names the first thing to fix, and a walk out of source order would name a
    // later one.
    let worker = Environment::ServiceWorker;
    let check = || {
      Stmt::Expression(Expr::dom_class(
        crate::domain::ts_module::dom_interface::DomInterface::Element,
      ))
    };
    let global_read = || Stmt::Expression(free("document"));
    std::assert_eq!(
      audited(std::vec![check(), global_read()], worker),
      host_type(worker, "Element")
    );
    std::assert_eq!(
      audited(std::vec![global_read(), check()], worker),
      global(worker, Capability::Dom, "document")
    );
  }

  #[test]
  fn an_interface_or_type_a_worker_has_is_read_where_there_is_no_dom() {
    // Test: in a service worker and in a worker, `instanceof Request` (a `Lib` class lib.webworker declares),
    // `instanceof Event` and a binding typed `Response | null` (hand interfaces it declares) and a binding typed
    // `RequestInit` (a `Lib` type it declares) are read; beside them `instanceof HTMLDivElement`, a binding typed
    // `ParentNode`, and a `NodeListOf<Element>` are still refused, naming each.
    // Justification: the owner's ruling "Admit in_worker names": a worker has the names lib.webworker.d.ts declares and
    // no other DOM name, so the audit reads exactly those; an arm that ignored the answer would refuse a worker's own
    // `Response`, and one that admitted every name would let a page-only class into a worker's script.
    let class = |class| {
      Expr::dom_class(crate::domain::ts_module::dom_interface::DomInterface::Lib(
        class,
      ))
    };
    let typed = |ty| Stmt::Let {
      binding: crate::domain::ts_module::binding::Binding::typed(name("found"), ty),
      init: std::option::Option::None,
    };
    let response = typed(
      crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::Response,
      )
      .or_null(),
    );
    let init = typed(crate::domain::ts_module::types::TsType::Lib(
      crate::domain::ts_module::lib_type::LibType::RequestInit,
    ));
    let parent = typed(crate::domain::ts_module::types::TsType::Lib(
      crate::domain::ts_module::lib_type::LibType::ParentNode,
    ));
    let nodes = typed(crate::domain::ts_module::types::TsType::NodeListOf(
      crate::domain::ts_module::node_interface::NodeInterface::new(
        crate::domain::ts_module::dom_interface::DomInterface::Element,
      )
      .expect("an element is a node"),
    ));
    for worker in [Environment::ServiceWorker, Environment::Worker] {
      std::assert_eq!(
        read(
          class(crate::domain::ts_module::lib_class::LibClass::Request),
          worker
        ),
        OK
      );
      std::assert_eq!(
        read(
          Expr::dom_class(crate::domain::ts_module::dom_interface::DomInterface::Event),
          worker
        ),
        OK
      );
      std::assert_eq!(audited(std::vec![response.clone()], worker), OK);
      std::assert_eq!(audited(std::vec![init.clone()], worker), OK);
      std::assert_eq!(
        read(
          class(crate::domain::ts_module::lib_class::LibClass::HtmlDivElement),
          worker
        ),
        host_type(worker, "HTMLDivElement")
      );
      std::assert_eq!(
        audited(std::vec![parent.clone()], worker),
        host_type(worker, "ParentNode")
      );
      std::assert_eq!(
        audited(std::vec![nodes.clone()], worker),
        host_type(worker, "Element")
      );
    }
  }

  #[test]
  fn a_readonly_array_is_judged_by_its_element() {
    // Test: in a service worker and a worker, a binding typed `readonly ParentNode[]` is refused naming `ParentNode`, as
    // `ParentNode[]` is, and one typed `readonly Response[]` is read; in a page both are read.
    // Justification: a readonly array holds the host type of its element, so an audit that read past it would let a
    // page-only type into a worker's script under `readonly`.
    let typed = |ty| Stmt::Let {
      binding: crate::domain::ts_module::binding::Binding::typed(name("found"), ty),
      init: std::option::Option::None,
    };
    let parent = crate::domain::ts_module::types::TsType::Lib(
      crate::domain::ts_module::lib_type::LibType::ParentNode,
    );
    let response = crate::domain::ts_module::types::TsType::Dom(
      crate::domain::ts_module::dom_interface::DomInterface::Response,
    );
    let readonly_parent = typed(crate::domain::ts_module::types::TsType::readonly_array(
      parent.clone(),
    ));
    let mutable_parent = typed(crate::domain::ts_module::types::TsType::array(parent));
    let readonly_response = typed(crate::domain::ts_module::types::TsType::readonly_array(
      response,
    ));
    for worker in [Environment::ServiceWorker, Environment::Worker] {
      std::assert_eq!(
        audited(std::vec![readonly_parent.clone()], worker),
        host_type(worker, "ParentNode")
      );
      std::assert_eq!(
        audited(std::vec![mutable_parent.clone()], worker),
        host_type(worker, "ParentNode")
      );
      std::assert_eq!(audited(std::vec![readonly_response.clone()], worker), OK);
    }
    std::assert_eq!(audited(std::vec![readonly_parent], Environment::Page), OK);
    std::assert_eq!(audited(std::vec![readonly_response], Environment::Page), OK);
  }

  #[test]
  fn self_roots_a_chain_everywhere_and_window_only_where_there_is_a_dom() {
    // Test: in a service worker and a worker, `self.document` and `self.document.body` are refused as a member
    // naming the DOM, `window` and `window.document` as a global naming the DOM, and `globalThis.window` as a
    // member; in a page and a content script `self.document` and `window.document` are read; `self.fetch()` and
    // `self.location.origin` are read in all four; `self.chrome.scripting` is refused as a member in a content
    // script and read in a service worker; `window.chrome` is refused as a member in a page, and
    // `window.chrome.scripting` in a content script; after `const self = 1`, `self.document` is the program's own.
    // Justification: `self` names the global object in every environment and `window` only where there is a DOM,
    // so each roots a chain as `globalThis` does (the owner's rulings "Root and chain" and "One reductive landing
    // first"); unrooted, `self.document` passed in a service worker and `window.chrome.scripting` in a content
    // script, and a table that filed `self` with the DOM would refuse a worker's own `self.fetch()`.
    let through_self = |spelled: &str| member(free("self"), spelled);
    let content = Environment::ContentScript;
    let scripting = refused_member(content, Capability::ExtensionScripting, "scripting");
    for worker in [Environment::ServiceWorker, Environment::Worker] {
      let no_dom = refused_member(worker, Capability::Dom, "document");
      std::assert_eq!(read(through_self("document"), worker), no_dom);
      std::assert_eq!(
        read(member(through_self("document"), "body"), worker),
        no_dom
      );
      let no_window = global(worker, Capability::Dom, "window");
      std::assert_eq!(read(free("window"), worker), no_window);
      std::assert_eq!(read(member(free("window"), "document"), worker), no_window);
      std::assert_eq!(
        read(member(free("globalThis"), "window"), worker),
        refused_member(worker, Capability::Dom, "window")
      );
    }
    for page in [Environment::Page, content] {
      std::assert_eq!(read(through_self("document"), page), OK);
      std::assert_eq!(read(member(free("window"), "document"), page), OK);
    }
    for environment in Environment::ALL {
      let fetched = Expr::call(through_self("fetch"), std::vec::Vec::new());
      std::assert_eq!(read(fetched, environment), OK, "{environment}");
      let origin = member(through_self("location"), "origin");
      std::assert_eq!(read(origin, environment), OK, "{environment}");
    }
    let self_scripting = || member(through_self("chrome"), "scripting");
    std::assert_eq!(read(self_scripting(), content), scripting);
    std::assert_eq!(read(self_scripting(), Environment::ServiceWorker), OK);
    let window_chrome = || member(free("window"), "chrome");
    std::assert_eq!(
      read(window_chrome(), Environment::Page),
      refused_member(Environment::Page, Capability::ExtensionRuntime, "chrome")
    );
    std::assert_eq!(
      read(member(window_chrome(), "scripting"), content),
      scripting
    );
    std::assert_eq!(
      audited(
        std::vec![constant("self"), Stmt::Expression(through_self("document"))],
        Environment::ServiceWorker
      ),
      OK
    );
  }

  #[test]
  fn frames_parent_and_opener_root_a_chain_only_where_there_is_a_dom() {
    // Test: in a service worker and a worker, `frames`, `parent` and `opener` are each refused as a global naming
    // the DOM when read, under `typeof` and through `.document`, and so are `frames[0].document` and `top.document`,
    // while `self.parent` and `globalThis.opener` are refused as a member; after `const parent = 1`,
    // `parent.document` is the program's own there. In a page and a content script `frames[0].document`,
    // `parent.document` and `opener.document` are read; `parent.chrome` and `frames[0].chrome` are refused as a
    // member in a page, and `opener.chrome.scripting` in a content script.
    // Justification: each of the three names a window, which only a place with a DOM has (lib.webworker.d.ts
    // declares none of them), so each roots a chain as `window` does (the owner's rulings "Root and chain" and "Add all
    // three"); unrooted, `parent.document` passed in a worker and `opener.chrome.scripting` in a content script.
    let content = Environment::ContentScript;
    let first_frame = || {
      Expr::index(
        free("frames"),
        crate::domain::ts_module::index_key::IndexKey::position(0),
      )
    };
    for worker in [Environment::ServiceWorker, Environment::Worker] {
      for window in ["frames", "parent", "opener"] {
        let no_window = global(worker, Capability::Dom, window);
        std::assert_eq!(read(free(window), worker), no_window, "{window}");
        std::assert_eq!(
          read(Expr::type_of(free(window)), worker),
          no_window,
          "{window}"
        );
        std::assert_eq!(
          read(member(free(window), "document"), worker),
          no_window,
          "{window}"
        );
      }
      std::assert_eq!(
        read(member(first_frame(), "document"), worker),
        global(worker, Capability::Dom, "frames")
      );
      std::assert_eq!(
        read(member(free("top"), "document"), worker),
        global(worker, Capability::Dom, "top")
      );
      std::assert_eq!(
        read(member(free("self"), "parent"), worker),
        refused_member(worker, Capability::Dom, "parent")
      );
      std::assert_eq!(
        read(member(free("globalThis"), "opener"), worker),
        refused_member(worker, Capability::Dom, "opener")
      );
      let own_parent = Stmt::Expression(member(free("parent"), "document"));
      std::assert_eq!(
        audited(std::vec![constant("parent"), own_parent], worker),
        OK
      );
    }
    for page in [Environment::Page, content] {
      std::assert_eq!(read(member(first_frame(), "document"), page), OK, "{page}");
      std::assert_eq!(read(member(free("parent"), "document"), page), OK, "{page}");
      std::assert_eq!(read(member(free("opener"), "document"), page), OK, "{page}");
    }
    let page = Environment::Page;
    let no_runtime = refused_member(page, Capability::ExtensionRuntime, "chrome");
    std::assert_eq!(read(member(free("parent"), "chrome"), page), no_runtime);
    std::assert_eq!(read(member(first_frame(), "chrome"), page), no_runtime);
    let opener_scripting = member(member(free("opener"), "chrome"), "scripting");
    std::assert_eq!(
      read(opener_scripting, content),
      refused_member(content, Capability::ExtensionScripting, "scripting")
    );
  }

  #[test]
  fn a_value_arrow_binds_its_parameters_and_reads_its_value_as_an_arrow_does() {
    // Test: in a service worker, `(document) => document` reads its own parameter (allowed), `() => document`
    // reads the host's `document` (refused), and the parameter is gone after the arrow: `x((document) =>
    // document); document;` is refused.
    // Justification: the arm reads the value as the block `{ return value; }`; an arm that skipped the value
    // would admit the host read, and one that bound nothing would refuse the parameter, so both ways are pinned.
    let worker = Environment::ServiceWorker;
    let refused = global(worker, Capability::Dom, "document");
    let param = crate::domain::ts_module::binding::Binding::untyped(name("document"));
    let own = Expr::value_arrow(
      std::vec![param.clone()],
      std::option::Option::None,
      free("document"),
    );
    std::assert_eq!(
      audited(std::vec![Stmt::Expression(own.clone())], worker),
      OK
    );
    let host = Expr::value_arrow(
      std::vec::Vec::new(),
      std::option::Option::None,
      free("document"),
    );
    std::assert_eq!(audited(std::vec![Stmt::Expression(host)], worker), refused);
    std::assert_eq!(
      audited(
        std::vec![Stmt::Expression(own), Stmt::Expression(free("document"))],
        worker
      ),
      refused
    );
  }

  #[test]
  fn a_match_checks_each_test_in_the_outer_scope_and_each_body_in_its_own() {
    // Test: arm locals shadow host names only in that body. Check the first refusal in source order.
    // Justification: a local in one case cannot excuse a forbidden global read in a label, sibling or fallback.
    let case = |test, body| crate::domain::ts_module::switch_case::SwitchCase { test, body };
    let choice = |subject, cases, otherwise| Stmt::Match {
      subject,
      arms: crate::domain::ts_module::match_arms::MatchArms::new(cases, otherwise),
    };
    let local = || {
      case(
        Expr::string("one"),
        std::vec![constant("document"), Stmt::Expression(free("document"))],
      )
    };
    let worker = Environment::Worker;
    let refused = global(worker, Capability::Dom, "document");
    std::assert_eq!(
      audited(
        std::vec![choice(Expr::string("mode"), std::vec![local()], None)],
        worker
      ),
      OK
    );
    for stmt in [
      choice(
        free("document"),
        std::vec![case(free("chrome"), std::vec![])],
        None,
      ),
      choice(
        Expr::string("mode"),
        std::vec![case(free("document"), std::vec![constant("document")])],
        None,
      ),
      choice(
        Expr::string("mode"),
        std::vec![
          local(),
          case(
            Expr::string("two"),
            std::vec![Stmt::Expression(free("document"))]
          )
        ],
        None,
      ),
      choice(
        Expr::string("mode"),
        std::vec![local()],
        Some(std::vec![Stmt::Expression(free("document"))]),
      ),
    ] {
      std::assert_eq!(audited(std::vec![stmt], worker), refused);
    }
    std::assert_eq!(
      audited(
        std::vec![
          choice(
            Expr::string("mode"),
            std::vec![],
            Some(std::vec![constant("document")])
          ),
          Stmt::Expression(free("document"))
        ],
        worker
      ),
      refused
    );
  }

  #[test]
  fn object_operands_and_each_static_block_are_audited_in_scope() {
    // Test: a worker refuses document in each object operand and outside the block that binds it.
    // Justification: each operand runs, and static blocks have separate lexical scopes.
    type Property = crate::domain::ts_module::object_property::ObjectProperty;
    let worker = Environment::Worker;
    let refused = global(worker, Capability::Dom, "document");
    for property in [
      Property::named("x", free("document"), 0).unwrap(),
      Property::Spread(free("document")),
      Property::Computed {
        key: free("document"),
        value: free("window"),
      },
      Property::Computed {
        key: Expr::string("x"),
        value: free("document"),
      },
    ] {
      std::assert_eq!(read(Expr::Object(std::vec![property]), worker), refused);
    }
    let class = crate::domain::ts_module::class_decl::ClassDecl::new(
      name("C"),
      None,
      std::vec![],
      None,
      std::vec![],
    )
    .unwrap()
    .with_static_block(std::vec![
      constant("document"),
      Stmt::Expression(free("document"))
    ]);
    std::assert_eq!(audited(std::vec![Stmt::Class(class.clone())], worker), OK);
    let later = class.with_static_block(std::vec![Stmt::Expression(free("document"))]);
    std::assert_eq!(audited(std::vec![Stmt::Class(later)], worker), refused);
  }

  #[test]
  fn async_value_arrows_bind_parameters_and_audit_the_result() {
    // Test: a worker can read its own parameter named document, and refuses a free host document.
    // Justification: async changes the returned value, while the environment and lexical scope still apply.
    let worker = Environment::ServiceWorker;
    let bound = Expr::async_value_arrow(
      vec![crate::domain::ts_module::binding::Binding::untyped(name(
        "document",
      ))],
      None,
      free("document"),
    );
    let host = Expr::async_value_arrow(vec![], None, free("document"));
    std::assert_eq!(audited(vec![Stmt::Expression(bound)], worker), OK);
    std::assert_eq!(
      audited(vec![Stmt::Expression(host)], worker),
      global(worker, Capability::Dom, "document")
    );
  }

  #[test]
  fn a_free_node_global_is_refused_in_every_environment_unless_the_program_declares_it() {
    // Test: in each of the four environments, a free `process` read and a `require('x')` call are refused as
    // Node.js globals; a `const process`, a parameter `require`, and an import binding `module` from a module
    // that is not a built-in are the program's own, and `config.process` is a member, never judged.
    // Justification: no browser environment defines them, so the free read fails when it runs; a declared name
    // shadows the global, and a member of that spelling is ordinary DOM (`GPUProgrammableStage.module`).
    let node = |environment, spelled: &str| {
      std::result::Result::Err(Refusal::NodeGlobal {
        environment,
        name: std::string::String::from(spelled),
      })
    };
    let required = Expr::call(free("require"), std::vec![Expr::string("x")]);
    for environment in Environment::ALL {
      std::assert_eq!(
        read(free("process"), environment),
        node(environment, "process")
      );
      std::assert_eq!(
        read(required.clone(), environment),
        node(environment, "require")
      );
      std::assert_eq!(
        audited(
          std::vec![constant("process"), Stmt::Expression(free("process"))],
          environment
        ),
        OK
      );
      std::assert_eq!(
        audited(
          std::vec![Stmt::Function(function(
            "load",
            &["require"],
            std::vec![Stmt::Expression(required.clone())],
          ))],
          environment
        ),
        OK
      );
      std::assert_eq!(read(member(free("config"), "process"), environment), OK);
      let imported = crate::domain::ts_module::module::TsModule::module(
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        std::vec![
          crate::domain::ts_module::module_item::ModuleItem::Import {
            specifier: std::string::String::from("./loader.js"),
            clause: crate::domain::ts_module::import_clause::ImportClause::Default(name("module")),
          },
          crate::domain::ts_module::module_item::ModuleItem::Run(std::vec![Stmt::Expression(
            free("module")
          )]),
        ],
      );
      let port = crate::adapters::chromium_scripting::ChromiumScripting;
      std::assert_eq!(super::audit(&imported, environment, &port), OK);
    }
  }

  #[test]
  fn an_import_of_a_node_built_in_is_refused_and_a_browser_module_is_not() {
    // Test: `import 'node:fs'`, `import x from 'fs/promises'` and `import type {} from 'node:buffer'` are each
    // refused in each environment; `import './fs.js'` is read. A refused import before a refused read is the
    // first refusal.
    // Justification: a browser cannot load a Node.js built-in, and a type import from one names types only
    // Node.js declares; the audit answers with the first refusal in source order.
    let import = |specifier: &str| crate::domain::ts_module::module_item::ModuleItem::Import {
      specifier: std::string::String::from(specifier),
      clause: crate::domain::ts_module::import_clause::ImportClause::SideEffect,
    };
    let imported = |items| {
      crate::domain::ts_module::module::TsModule::module(
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        items,
      )
    };
    let port = crate::adapters::chromium_scripting::ChromiumScripting;
    for environment in Environment::ALL {
      let refused = |specifier: &str| {
        std::result::Result::Err(Refusal::NodeModule {
          environment,
          specifier: std::string::String::from(specifier),
        })
      };
      std::assert_eq!(
        super::audit(&imported(std::vec![import("node:fs")]), environment, &port),
        refused("node:fs")
      );
      let default = crate::domain::ts_module::module_item::ModuleItem::Import {
        specifier: std::string::String::from("fs/promises"),
        clause: crate::domain::ts_module::import_clause::ImportClause::Default(name("files")),
      };
      std::assert_eq!(
        super::audit(&imported(std::vec![default]), environment, &port),
        refused("fs/promises")
      );
      let types = crate::domain::ts_module::module_item::ModuleItem::ImportType {
        specifier: std::string::String::from("node:buffer"),
        names: std::vec::Vec::new(),
      };
      std::assert_eq!(
        super::audit(&imported(std::vec![types]), environment, &port),
        refused("node:buffer")
      );
      std::assert_eq!(
        super::audit(&imported(std::vec![import("./fs.js")]), environment, &port),
        OK
      );
      let both = std::vec![
        import("node:path"),
        crate::domain::ts_module::module_item::ModuleItem::Run(std::vec![Stmt::Expression(free(
          "process"
        ))]),
      ];
      std::assert_eq!(
        super::audit(&imported(both), environment, &port),
        refused("node:path")
      );
    }
  }

  #[test]
  fn printed_foreign_types_are_checked_between_the_leading_imports_and_the_body() {
    // Test: the second annotation needs the DOM. Only a leading import can be refused first.
    // Justification: each refusal identifies the first unavailable name in the TypeScript projection.
    type Item = crate::domain::ts_module::module_item::ModuleItem;
    type Module = crate::domain::ts_module::module::TsModule;
    type Decl = crate::domain::ts_module::decl::ForeignDecl;
    type Ty = crate::domain::ts_module::types::TsType;
    let worker = Environment::Worker;
    let style = crate::domain::ts_module::print_style::PrintStyle::SingleQuote;
    let port = crate::adapters::chromium_scripting::ChromiumScripting;
    let check = |mut module: Module| {
      let ty = Ty::Dom(crate::domain::ts_module::dom_interface::DomInterface::Element);
      module
        .declare_foreign(&Decl::new("WidgetText", Ty::String, &[Environment::Page]).unwrap())
        .unwrap();
      module
        .declare_foreign(&Decl::new("WidgetNode", ty, &[Environment::Page]).unwrap())
        .unwrap();
      super::audit(&module, worker, &port)
    };
    let host = host_type(worker, "Element");
    let run = Item::Run(vec![Stmt::Expression(free("process"))]);
    let import = Item::Import {
      specifier: "node:fs".into(),
      clause: crate::domain::ts_module::import_clause::ImportClause::SideEffect,
    };
    let type_import = Item::ImportType {
      specifier: "node:fs".into(),
      names: vec![],
    };
    let classic = Module::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      style,
      vec![Stmt::Expression(free("process"))],
    );
    std::assert_eq!(check(classic), host);
    for import in [import, type_import] {
      std::assert_eq!(
        check(Module::module(style, vec![run.clone(), import.clone()])),
        host
      );
      std::assert_eq!(
        check(Module::module(
          style,
          vec![
            Item::Import {
              specifier: "./local.js".into(),
              clause: crate::domain::ts_module::import_clause::ImportClause::SideEffect,
            },
            import,
            run.clone(),
          ]
        )),
        Err(Refusal::NodeModule {
          environment: worker,
          specifier: "node:fs".into()
        })
      );
    }
  }

  #[test]
  fn a_run_binds_a_node_spelling_only_inside_its_own_iife() {
    // Test: a run reads its own process, then a sibling run reads the free name.
    // Justification: each run prints a separate function with its own declarations.
    type Item = crate::domain::ts_module::module_item::ModuleItem;
    let check = |items| {
      super::audit(
        &crate::domain::ts_module::module::TsModule::module(
          crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
          items,
        ),
        Environment::Page,
        &crate::adapters::chromium_scripting::ChromiumScripting,
      )
    };
    let read = Stmt::Expression(free("process"));
    let scoped = Item::Run(vec![constant("process"), read.clone()]);
    std::assert_eq!(check(vec![scoped.clone()]), OK);
    std::assert_eq!(
      check(vec![scoped, Item::Run(vec![read])]),
      Err(Refusal::NodeGlobal {
        environment: Environment::Page,
        name: "process".into()
      })
    );
  }

  #[test]
  fn constructor_annotations_super_arguments_and_statements_are_audited_in_order() {
    // Test: a forbidden parameter type precedes a free name in super, which precedes a free name in the body.
    // Justification: parameter scope must preserve the first refusal even when several parts need host names.
    type Ty = crate::domain::ts_module::types::TsType;
    let check = |ty, second_arg| {
      let ctor = crate::domain::ts_module::class_constructor::ClassConstructor {
        params: vec![crate::domain::ts_module::binding::Binding::typed(
          name("process"),
          ty,
        )],
        super_args: Some(vec![free("process"), second_arg]),
        body: vec![
          Stmt::Function(function("module", &[], vec![])),
          Stmt::Expression(free("Buffer")),
        ],
      };
      let class = crate::domain::ts_module::class_decl::ClassDecl::new(
        name("LocalError"),
        Some(free("Error")),
        vec![],
        Some(ctor),
        vec![],
      )
      .unwrap();
      audited(vec![Stmt::Class(class)], Environment::Worker)
    };
    let node = |name: &str| {
      Err(Refusal::NodeGlobal {
        environment: Environment::Worker,
        name: name.into(),
      })
    };
    let element = Ty::Dom(crate::domain::ts_module::dom_interface::DomInterface::Element);
    std::assert_eq!(
      check(element, free("require")),
      host_type(Environment::Worker, "Element")
    );
    std::assert_eq!(check(Ty::String, free("require")), node("require"));
    std::assert_eq!(check(Ty::String, free("module")), node("Buffer"));
  }

  #[test]
  fn a_foreign_annotation_must_also_exist_at_a_crossed_read() {
    // Test: the page can print Element, but the destination worker cannot use that contract.
    // Justification: checking the output library alone would miss a refusal inside serialized code.
    struct ToWorker;
    impl crate::ports::crossing_port::CrossingPort for ToWorker {
      fn hands(&self, from: Environment, to: Environment) -> Option<&'static [&'static str]> {
        (from == Environment::Page && to == Environment::Worker).then_some(&["postMessage"])
      }
    }
    let ty = crate::domain::ts_module::types::TsType::Dom(
      crate::domain::ts_module::dom_interface::DomInterface::Element,
    );
    let decl =
      crate::domain::ts_module::decl::ForeignDecl::new("WidgetNode", ty, &[Environment::Worker])
        .unwrap();
    let mut module = crate::domain::ts_module::module::TsModule::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      vec![Stmt::Expression(Expr::crossing(
        Environment::Worker,
        Expr::ForeignGlobal(decl.name().clone()),
      ))],
    );
    module.declare_foreign(&decl).unwrap();
    std::assert_eq!(
      super::audit(&module, Environment::Page, &ToWorker),
      host_type(Environment::Worker, "Element")
    );
  }

  #[test]
  fn a_collection_requires_the_dom_by_its_generic_name() {
    // Test: read both heads on a page and in each worker profile.
    // Justification: the checked head is the first unavailable host type in this annotation.
    type Ty = crate::domain::ts_module::types::TsType;
    type Head = crate::domain::ts_module::lib_generic::LibGeneric;
    type Class = crate::domain::ts_module::dom_interface::DomInterface;
    type Lib = crate::domain::ts_module::lib_type::LibType;
    for (head, element) in [
      (Head::NodeListOf, Ty::Lib(Lib::ChildNode)),
      (Head::HtmlCollectionOf, Ty::Dom(Class::HtmlElement)),
    ] {
      let ty = Ty::dom_of(head, vec![element]).expect("valid collection");
      let stmt = Stmt::Let {
        binding: crate::domain::ts_module::binding::Binding::typed(name("collection"), ty),
        init: None,
      };
      for worker in [Environment::Worker, Environment::ServiceWorker] {
        assert_eq!(
          audited(vec![stmt.clone()], worker),
          host_type(worker, head.text())
        );
      }
      assert_eq!(audited(vec![stmt], Environment::Page), OK);
    }
  }

  #[test]
  fn a_dynamic_import_is_audited_by_its_specifier() {
    // Test: in each of the four environments, the import of the constant `./a.js` is `Ok` and of `node:fs` is
    // `NodeModule`; the import of an extension URL is `Ok` where there is an extension runtime (a content script,
    // a service worker) and refuses its `chrome` as a `Global` where there is none (a page, a worker).
    // Justification: a dynamic import must not load a Node.js built-in a static import may not, and the
    // `chrome.runtime.getURL` the URL prints is read where it runs, so it is judged as that chain.
    struct Local;
    impl crate::domain::ts_module::static_path::StaticPath for Local {
      const PATH: &'static str = "./a.js";
    }
    struct Builtin;
    impl crate::domain::ts_module::static_path::StaticPath for Builtin {
      const PATH: &'static str = "node:fs";
    }
    type Specifier = crate::domain::ts_module::import_specifier::ImportSpecifier;
    let url = || {
      Expr::dynamic_import(Specifier::extension_url(
        crate::domain::ts_module::extension_url::ExtensionUrl::get_url::<Local>(),
      ))
    };
    for environment in Environment::ALL {
      std::assert_eq!(
        read(
          Expr::dynamic_import(Specifier::literal::<Local>()),
          environment
        ),
        OK
      );
      std::assert_eq!(
        read(
          Expr::dynamic_import(Specifier::literal::<Builtin>()),
          environment
        ),
        std::result::Result::Err(Refusal::NodeModule {
          environment,
          specifier: std::string::String::from("node:fs"),
        })
      );
      let runtime = std::matches!(
        environment,
        Environment::ContentScript | Environment::ServiceWorker
      );
      std::assert_eq!(
        read(url(), environment),
        if runtime {
          OK
        } else {
          global(environment, Capability::ExtensionRuntime, "chrome")
        },
        "{environment}"
      );
    }
  }

  #[test]
  fn the_extension_page_names_are_judged_along_a_chrome_chain() {
    // Test: `chrome.storage.local.get` and `chrome.runtime.getURL` are `Ok` in a content script;
    // `chrome.permissions.request` is refused there at `permissions` (ExtensionScripting) and `Ok` in a service
    // worker; `chrome.scripting.registerContentScripts` is refused in a content script at `scripting`; and
    // `Math.random` is `Ok` in a worker.
    // Justification: the names are filed where their API exists, and the audit refuses by that filing, so a
    // permissions call in a content script, where `chrome.permissions` is undefined, never passes.
    let chain = |root: &str, members: &[&str]| {
      members
        .iter()
        .fold(free(root), |object, spelled| member(object, spelled))
    };
    let content = Environment::ContentScript;
    std::assert_eq!(
      read(chain("chrome", &["storage", "local", "get"]), content),
      OK
    );
    std::assert_eq!(read(chain("chrome", &["runtime", "getURL"]), content), OK);
    let request = chain("chrome", &["permissions", "request"]);
    std::assert_eq!(
      read(request.clone(), content),
      refused_member(content, Capability::ExtensionScripting, "permissions")
    );
    std::assert_eq!(read(request, Environment::ServiceWorker), OK);
    std::assert_eq!(
      read(
        chain("chrome", &["scripting", "registerContentScripts"]),
        content
      ),
      refused_member(content, Capability::ExtensionScripting, "scripting")
    );
    std::assert_eq!(read(chain("Math", &["random"]), Environment::Worker), OK);
  }

  #[test]
  fn a_computed_dynamic_import_is_audited_as_its_specifier_expression() {
    // Test: in each of the four environments, the import of the run-time specifier `'./a.js'` is `Ok` and of
    // `'node:fs'` is `NodeModule`; the import of the specifier `chrome.runtime.getURL('a.js')` is `Ok` where there is
    // an extension runtime (a content script, a service worker) and refuses its `chrome` as a `Global` where there is
    // none (a page, a worker), as the sealed extension URL's import is.
    // Justification: a run-time specifier must not load a Node.js built-in a sealed one may not when it is spelled
    // as a literal, and every name it reads is read where the program runs, so it is judged as that expression.
    let import = Expr::dynamic_import_computed;
    let get_url = || {
      Expr::call(
        member(member(free("chrome"), "runtime"), "getURL"),
        std::vec![Expr::string("a.js")],
      )
    };
    for environment in Environment::ALL {
      std::assert_eq!(read(import(Expr::string("./a.js")), environment), OK);
      std::assert_eq!(
        read(import(Expr::string("node:fs")), environment),
        std::result::Result::Err(Refusal::NodeModule {
          environment,
          specifier: std::string::String::from("node:fs"),
        })
      );
      let runtime = std::matches!(
        environment,
        Environment::ContentScript | Environment::ServiceWorker
      );
      std::assert_eq!(
        read(import(get_url()), environment),
        if runtime {
          OK
        } else {
          global(environment, Capability::ExtensionRuntime, "chrome")
        },
        "{environment}"
      );
    }
  }

  #[test]
  fn a_function_with_a_rest_is_judged_by_each_parameter_its_rest_element_and_its_result() {
    // Test: in a service worker and a worker, a binding typed `never` is read, and one typed a function with a rest is
    // refused naming `ParentNode` when `ParentNode` is a parameter, the rest's element or the result, and read when
    // all three are `never`; in a page each is read.
    // Justification: a function type with a rest holds host types in three places, so an audit that skipped any of
    // them would let a page-only type into a worker's script behind `...`; `never` names no host type.
    type Ty = crate::domain::ts_module::types::TsType;
    let typed = |ty| Stmt::Let {
      binding: crate::domain::ts_module::binding::Binding::typed(name("found"), ty),
      init: std::option::Option::None,
    };
    let parent = || Ty::Lib(crate::domain::ts_module::lib_type::LibType::ParentNode);
    let shaped = |param: Ty, element: Ty, returns: Ty| {
      typed(Ty::function_with_rest(
        std::vec![(name("first"), param)],
        (name("args"), element),
        returns,
      ))
    };
    let refused = [
      shaped(parent(), Ty::Never, Ty::Never),
      shaped(Ty::Never, parent(), Ty::Never),
      shaped(Ty::Never, Ty::Never, parent()),
    ];
    let read = [typed(Ty::Never), shaped(Ty::Never, Ty::Never, Ty::Never)];
    for worker in [Environment::ServiceWorker, Environment::Worker] {
      for one in &refused {
        std::assert_eq!(
          audited(std::vec![one.clone()], worker),
          host_type(worker, "ParentNode"),
          "{one:?}"
        );
      }
      for one in &read {
        std::assert_eq!(audited(std::vec![one.clone()], worker), OK, "{one:?}");
      }
    }
    for one in refused.iter().chain(read.iter()) {
      std::assert_eq!(
        audited(std::vec![one.clone()], Environment::Page),
        OK,
        "{one:?}"
      );
    }
  }

  #[test]
  fn an_import_type_is_read_in_every_environment() {
    // Test: a binding typed `import('./bindings/Page').Page` is read in each of the four environments.
    // Justification: an import type names what another module exports and is erased from the JavaScript, so it needs
    // no capability; a shared decode aliases its types with one in a worker's script as in a page's.
    let page = Stmt::Let {
      binding: crate::domain::ts_module::binding::Binding::typed(
        name("found"),
        crate::domain::ts_module::types::TsType::Import {
          specifier: std::string::String::from("./bindings/Page"),
          name: name("Page"),
        },
      ),
      init: std::option::Option::None,
    };
    for environment in Environment::ALL {
      std::assert_eq!(
        audited(std::vec![page.clone()], environment),
        OK,
        "{environment}"
      );
    }
  }

  #[test]
  fn a_type_query_is_judged_by_the_class_it_names() {
    // Test: a binding typed `typeof globalThis` is read in a service worker, a worker and a page; one typed
    // `typeof HTMLDivElement` is refused in a service worker naming `HTMLDivElement` and read in a page; one typed
    // `typeof Event` is read in a service worker, since a worker has that class.
    // Justification: `typeof C` names the class `C` exactly as its `instanceof` read does, so it needs what the class
    // needs; `globalThis` is every environment's, so its query needs nothing.
    type Ty = crate::domain::ts_module::types::TsType;
    let typed = |ty| Stmt::Let {
      binding: crate::domain::ts_module::binding::Binding::typed(name("found"), ty),
      init: std::option::Option::None,
    };
    let div = typed(Ty::TypeofClass(
      crate::domain::ts_module::dom_interface::DomInterface::Lib(
        crate::domain::ts_module::lib_class::LibClass::HtmlDivElement,
      ),
    ));
    let event = typed(Ty::TypeofClass(
      crate::domain::ts_module::dom_interface::DomInterface::Event,
    ));
    let worker = Environment::ServiceWorker;
    for environment in [worker, Environment::Worker, Environment::Page] {
      std::assert_eq!(
        audited(std::vec![typed(Ty::TypeofGlobalThis)], environment),
        OK
      );
    }
    std::assert_eq!(
      audited(std::vec![div.clone()], worker),
      host_type(worker, "HTMLDivElement")
    );
    std::assert_eq!(audited(std::vec![div], Environment::Page), OK);
    std::assert_eq!(audited(std::vec![event], worker), OK);
  }

  #[test]
  fn an_optional_index_is_judged_as_the_index_it_reads() {
    // Test: in a service worker `globalThis?.[0].document` and `globalThis?.['b-c'].document` are refused, as their
    // plain indexes are; `globalThis?.[key].document` is read; and `globalThis?.[document]` reads `document` itself,
    // which is refused.
    // Justification: a string or a position key keeps a chain rooted at a host global, so the member after it is the
    // host's; a key computed at run time ends the chain and is itself read.
    let worker = Environment::ServiceWorker;
    let no_dom = refused_member(worker, Capability::Dom, "document");
    let at = |key| Expr::optional_index(free("globalThis"), key);
    let position = at(crate::domain::ts_module::index_key::IndexKey::position(0));
    std::assert_eq!(read(member(position, "document"), worker), no_dom);
    let quoted = at(crate::domain::ts_module::index_key::IndexKey::string("b-c").expect("a key"));
    std::assert_eq!(read(member(quoted, "document"), worker), no_dom);
    let computed = at(crate::domain::ts_module::index_key::IndexKey::computed(
      free("key"),
    ));
    std::assert_eq!(read(member(computed, "document"), worker), OK);
    let keyed = at(crate::domain::ts_module::index_key::IndexKey::computed(
      free("document"),
    ));
    std::assert_eq!(
      read(keyed, worker),
      global(worker, Capability::Dom, "document"),
      "a computed key is itself read"
    );
  }
}
