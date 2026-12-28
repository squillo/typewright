//! ts-rs's shared declarations, imported: the printed program, the agreement check's refusals, and the bindings
//! rules, through the public API.
//!
//! Revision History
//! - 2026-12-09T03:31:51Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): NEW.
//! - 2026-12-12T17:01:55Z @AI(typewright-v1 0.2.0 Phase A, on the owner's ruling "Close all four as 0.2.0 (Recommended)"): `shared_load`'s test also has ts-rs export its bindings beside the corpus pair (`corpus_imports`), where the strict TypeScript check resolves `./bindings/SharedItem` and `./bindings/SharedPage`; no expected value changed.
//! - 2026-12-22T03:48:16Z @AI(typewright-v1 0.2.0 Phase C TsRs, on the owner's ruling "Everywhere, bytes kept (Recommended)"): `shared_decode` gives the bindings to each `then_decode_shared` call, and `module_iife` takes none; `a_shared_decode_needs_a_module_script_and_a_checked_root`, whose `NoBindings` half has no failing case left, is `a_classic_script_aliases_a_shared_type_and_a_root_is_checked`, a positive test that a classic script prints the alias, its checked-root half as it was; `decode_wire`, `a_shared_decode_aliases_its_type_in_every_place_and_kind`, `one_name_shared_from_two_roots_in_one_script_is_refused` and `shared_load_classic_aliases_its_declarations_and_prints_the_module_otherwise`, appended last, the last writing the classic corpus pair `typed_shared_load.classic` with ts-rs's bindings beside it; no other expected value changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// The error a build fails with.
type Failure = std::boxed::Box<dyn std::error::Error>;

/// `shared_load()`'s TypeScript, the approved pin.
#[cfg(all(feature = "dom-net", feature = "dom-html", feature = "dom-ui-events"))]
const SHARED_LOAD_TS: &str = r#"import type { SharedItem } from './bindings/SharedItem';
import type { SharedPage } from './bindings/SharedPage';
(function () {
  const typewright$fail = (at: string) => {
    throw new TypeError(at);
  };
  const typewright$elements = (value: readonly unknown[]): readonly unknown[] => value;
  const typewright$decode$SharedItem = (value: unknown): SharedItem => typeof value === 'object' && value !== null && !Array.isArray(value) ? { name: typewright$decode$string(Object.prototype.hasOwnProperty.call(value, 'name') && 'name' in value ? value.name : undefined, 'SharedItem.name') } : typewright$fail('SharedItem');
  const typewright$decode$SharedPage = (value: unknown): SharedPage => typeof value === 'object' && value !== null && !Array.isArray(value) ? { items: typewright$decode$list$SharedItem(Object.prototype.hasOwnProperty.call(value, 'items') && 'items' in value ? value.items : undefined, 'SharedPage.items'), totalCount: typewright$decode$u64(Object.prototype.hasOwnProperty.call(value, 'totalCount') && 'totalCount' in value ? value.totalCount : undefined, 'SharedPage.totalCount') } : typewright$fail('SharedPage');
  const typewright$decode$list$SharedItem = (value: unknown, at: string): SharedItem[] => Array.isArray(value) ? typewright$elements(value).map((item: unknown): SharedItem => typewright$decode$SharedItem(item)) : typewright$fail(at);
  const typewright$decode$string = (value: unknown, at: string): string => typeof value === 'string' ? value : typewright$fail(at);
  const typewright$decode$u64 = (value: unknown, at: string): number => typeof value === 'number' && Number.isSafeInteger(value) && value >= 0 ? value : typewright$fail(at);
  const more = document.getElementById('more');
  if (more === null) {
    return;
  }
  const list = document.getElementById('results');
  if (!(list instanceof HTMLUListElement)) {
    return;
  }
  const note = document.getElementById('note');
  if (!(note instanceof HTMLParagraphElement)) {
    return;
  }
  more.addEventListener('click', (event: PointerEvent): void => {
    note.textContent = 'Loading';
    fetch('/v1/shared').then((response: Response): Promise< unknown> => response.ok ? response.json() : Promise.reject(response.status)).then(typewright$decode$SharedPage).then((body: SharedPage): void => {
      for (const item of body.items) {
        const entry = document.createElement('li');
        entry.textContent = item.name;
        list.appendChild(entry);
      }
      note.textContent = String(body.totalCount);
    }).catch((): void => {
      note.textContent = 'Refused';
    });
  }, false);
})();
"#;

/// `shared_load()`'s JavaScript, the approved pin.
#[cfg(all(feature = "dom-net", feature = "dom-html", feature = "dom-ui-events"))]
const SHARED_LOAD_JS: &str = r#"(function () {
  const typewright$fail = (at) => {
    throw new TypeError(at);
  };
  const typewright$elements = (value) => value;
  const typewright$decode$SharedItem = (value) => typeof value === 'object' && value !== null && !Array.isArray(value) ? { name: typewright$decode$string(Object.prototype.hasOwnProperty.call(value, 'name') && 'name' in value ? value.name : undefined, 'SharedItem.name') } : typewright$fail('SharedItem');
  const typewright$decode$SharedPage = (value) => typeof value === 'object' && value !== null && !Array.isArray(value) ? { items: typewright$decode$list$SharedItem(Object.prototype.hasOwnProperty.call(value, 'items') && 'items' in value ? value.items : undefined, 'SharedPage.items'), totalCount: typewright$decode$u64(Object.prototype.hasOwnProperty.call(value, 'totalCount') && 'totalCount' in value ? value.totalCount : undefined, 'SharedPage.totalCount') } : typewright$fail('SharedPage');
  const typewright$decode$list$SharedItem = (value, at) => Array.isArray(value) ? typewright$elements(value).map((item) => typewright$decode$SharedItem(item)) : typewright$fail(at);
  const typewright$decode$string = (value, at) => typeof value === 'string' ? value : typewright$fail(at);
  const typewright$decode$u64 = (value, at) => typeof value === 'number' && Number.isSafeInteger(value) && value >= 0 ? value : typewright$fail(at);
  const more = document.getElementById('more');
  if (more === null) {
    return;
  }
  const list = document.getElementById('results');
  if (!(list instanceof HTMLUListElement)) {
    return;
  }
  const note = document.getElementById('note');
  if (!(note instanceof HTMLParagraphElement)) {
    return;
  }
  more.addEventListener('click', (event) => {
    note.textContent = 'Loading';
    fetch('/v1/shared').then((response) => response.ok ? response.json() : Promise.reject(response.status)).then(typewright$decode$SharedPage).then((body) => {
      for (const item of body.items) {
        const entry = document.createElement('li');
        entry.textContent = item.name;
        list.appendChild(entry);
      }
      note.textContent = String(body.totalCount);
    }).catch(() => {
      note.textContent = 'Refused';
    });
  }, false);
})();
export {};
"#;

/// The file ts-rs exports for `SharedPage` under the example's configuration.
const SHARED_PAGE_BINDING: &str = r#"// This file was generated by [ts-rs](https://github.com/Aleph-Alpha/ts-rs). Do not edit this file manually.
import type { SharedItem } from "./SharedItem";

/**
 * A page of shared items and the total count: ts-rs declares it, and the serde trace checks it on the wire.
 */
export type SharedPage = { items: Array<SharedItem>, totalCount: number, };
"#;

/// The file ts-rs exports for `SharedItem`.
const SHARED_ITEM_BINDING: &str = r#"// This file was generated by [ts-rs](https://github.com/Aleph-Alpha/ts-rs). Do not edit this file manually.

/**
 * One entry of a shared page: ts-rs declares it, and the serde trace checks it on the wire.
 */
export type SharedItem = { name: string, };
"#;

typewright::data_record! {
  /// A field ts-rs renames and serde does not.
  #[derive(serde::Deserialize, serde::Serialize, ts_rs::TS)]
  pub struct FieldRenamed { #[ts(rename = "count")] pub total: u32 }
}

typewright::data_record! {
  /// A field ts-rs makes optional, which serde writes as `null`.
  #[derive(serde::Deserialize, serde::Serialize, ts_rs::TS)]
  pub struct FieldOptional { #[ts(optional)] pub next: Option<u8> }
}

typewright::data_record! {
  /// A field whose type ts-rs is told is a string.
  #[derive(serde::Deserialize, serde::Serialize, ts_rs::TS)]
  pub struct FieldRetyped { #[ts(type = "string")] pub id: u32 }
}

typewright::data_record! {
  /// A type ts-rs names differently from serde.
  #[derive(serde::Deserialize, serde::Serialize, ts_rs::TS)]
  #[ts(rename = "WireDto")]
  pub struct TypeRenamed { pub id: u32 }
}

typewright::data_record! {
  /// A type ts-rs and serde both rename, the same way.
  #[derive(serde::Deserialize, serde::Serialize, ts_rs::TS)]
  #[serde(rename = "Wire")]
  #[serde(rename_all = "camelCase")]
  pub struct BothRenamed { pub wire_id: u32 }
}

/// A module script that decodes a rejected promise as `T` with `then_decode_shared`, twice, from the bindings at
/// `./bindings` under `config`.
fn shared_decode<T: typewright::rust::serde_trace::schema::Schema + ts_rs::TS>(
  config: ts_rs::Config,
) -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  let shared =
    typewright::rust::serde_trace::ts_rs_bindings::TsRsBindings::new("./bindings", config)?;
  typewright::rust::script::Script::module_iife(
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let input = b.reject::<typewright::rust::unknown::Unknown, _>(&b.string("fixture"))?;
      let decoded = input.then_decode_shared::<T>(b, &shared)?;
      let again = input.then_decode_shared::<T>(b, &shared)?;
      let handler = b
        .void_arrow1::<typewright::rust::serde_trace::data::Data<T>, _>("body", |_, _| {
          std::result::Result::Ok(())
        })?;
      let done = b.void_arrow(|_| std::result::Result::Ok(()))?;
      b.run(&decoded.then(&handler)?.catch(&done)?)?;
      b.run(&again.then(&handler)?.catch(&done)?)
    },
  )
}

/// The configuration of the example's bindings.
fn number_config() -> ts_rs::Config {
  ts_rs::Config::new().with_large_int("number")
}

/// `BuildError::TsRs(Disagrees { … })` for `rust` at `at`.
fn disagrees(
  rust: &str,
  at: &str,
  ts_rs: &str,
  serde: &str,
) -> typewright::error::build_error::BuildError {
  typewright::error::build_error::BuildError::TsRs(
    typewright::error::ts_rs_error::TsRsError::Disagrees {
      rust: std::string::String::from(rust),
      at: std::string::String::from(at),
      ts_rs: std::string::String::from(ts_rs),
      serde: std::string::String::from(serde),
    },
  )
}

/// Test: `shared_load` prints its approved TypeScript and JavaScript: two `import type`s from `./bindings`, no
/// `interface` of its own, and the decoders of the serde trace; its corpus pair is written and labelled.
/// Justification: the owner's ruling: ts-rs owns the declarations and typewright adds the run-time proof, so the
/// program imports the types and still prints the decoder; a byte that moved would be a change of either.
#[cfg(all(feature = "dom-net", feature = "dom-html", feature = "dom-ui-events"))]
#[test]
fn shared_load_imports_its_declarations_and_prints_its_pins() -> std::result::Result<(), Failure> {
  let module = typewright::examples::shared_load::shared_load()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), SHARED_LOAD_TS);
  std::assert_eq!(artifact.js(), SHARED_LOAD_JS);
  std::assert_eq!(module, typewright::examples::shared_load::shared_load()?);
  let (typescript, _) = crate::corpus_typed::emit_typed("typed_shared_load", module.module())?;
  // ts-rs's own files for the types the program imports from `./bindings`, exported under the example's
  // configuration into `bindings/` beside the program, where the strict TypeScript check resolves them.
  <typewright::examples::shared_page::SharedPage as ts_rs::TS>::export_all(
    &number_config().with_out_dir(crate::corpus_imports::imports_of(&typescript)?.join("bindings")),
  )?;
  std::result::Result::Ok(())
}

/// Test: ts-rs's own files for the example's types, exported under its configuration, are the approved text.
/// Justification: the strict TypeScript check of the printed program ran beside exactly these files; a ts-rs that
/// wrote other text would need that check again.
#[test]
fn ts_rs_writes_the_bindings_the_program_imports() -> std::result::Result<(), Failure> {
  let config = number_config();
  let page =
    <typewright::examples::shared_page::SharedPage as ts_rs::TS>::export_to_string(&config)?;
  let item =
    <typewright::examples::shared_item::SharedItem as ts_rs::TS>::export_to_string(&config)?;
  std::assert_eq!(page, SHARED_PAGE_BINDING);
  std::assert_eq!(item, SHARED_ITEM_BINDING);
  std::result::Result::Ok(())
}

/// Test: a field ts-rs renames, a field it makes optional, a field it retypes, a type it renames, and the example's
/// page under ts-rs's default large integer (`bigint`) are each refused with `BuildError::TsRs`, naming the place.
/// Justification: the owner's ruling: a ts-rs type that disagrees with the serde trace (field names, optionality,
/// element and number types) is a build error, so no program imports a ts-rs type that lies about the wire.
#[test]
fn a_ts_rs_type_that_disagrees_with_its_serde_trace_is_refused() {
  std::assert_eq!(
    shared_decode::<FieldRenamed>(number_config()).err(),
    std::option::Option::Some(disagrees(
      "FieldRenamed",
      "FieldRenamed.total",
      "{ count: number }",
      "{ total: number }"
    ))
  );
  std::assert_eq!(
    shared_decode::<FieldOptional>(number_config()).err(),
    std::option::Option::Some(disagrees(
      "FieldOptional",
      "FieldOptional.next",
      "{ next?: number }",
      "{ next: number | null }"
    ))
  );
  std::assert_eq!(
    shared_decode::<FieldRetyped>(number_config()).err(),
    std::option::Option::Some(disagrees(
      "FieldRetyped",
      "FieldRetyped.id",
      "string",
      "number"
    ))
  );
  std::assert_eq!(
    shared_decode::<TypeRenamed>(number_config()).err(),
    std::option::Option::Some(typewright::error::build_error::BuildError::TsRs(
      typewright::error::ts_rs_error::TsRsError::Missing {
        rust: std::string::String::from("TypeRenamed")
      }
    ))
  );
  std::assert_eq!(
    shared_decode::<typewright::examples::shared_page::SharedPage>(ts_rs::Config::new()).err(),
    std::option::Option::Some(disagrees(
      "SharedPage",
      "SharedPage.totalCount",
      "bigint",
      "number"
    ))
  );
}

/// Test: a type serde and ts-rs rename alike agrees and is imported under its wire name; the printed module, which
/// decodes it twice, imports it once from `./bindings/Wire` and declares no interface.
/// Justification: ts-rs reads serde's attributes (its `serde-compat`), so a serde rename is not a disagreement;
/// refusing it would refuse the integration's ordinary case.
#[test]
fn a_type_renamed_alike_by_both_is_imported_under_its_wire_name() -> std::result::Result<(), Failure>
{
  let module = shared_decode::<BothRenamed>(number_config())?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert!(
    artifact
      .ts()
      .starts_with("import type { Wire } from './bindings/Wire';\n(function () {\n"),
    "{}",
    artifact.ts()
  );
  std::assert_eq!(
    artifact.ts().matches("import type").count(),
    1,
    "{}",
    artifact.ts()
  );
  std::assert!(!artifact.ts().contains("interface"), "{}", artifact.ts());
  std::assert!(
    artifact
      .ts()
      .contains("const typewright$decode$Wire = (value: unknown): Wire =>"),
    "{}",
    artifact.ts()
  );
  std::assert!(!artifact.js().contains("import"), "{}", artifact.js());
  std::result::Result::Ok(())
}

/// Test: `then_decode_shared` in a classic IIFE aliases the type it takes from the bindings at the top of the IIFE
/// (`type Wire = import('./bindings/Wire').Wire;`), prints no `import type` and declares no interface, and its
/// JavaScript holds no import; and a bindings root with a `..` segment is refused before any script is built.
/// Justification: the owner's ruling "Everywhere, bytes kept (Recommended)": a shared decode is valid in every script,
/// and a classic script, which cannot import, names the shared type with an import type instead; and the owner's
/// ruling: the bindings path is validated, with no `..` escape.
#[test]
fn a_classic_script_aliases_a_shared_type_and_a_root_is_checked() -> std::result::Result<(), Failure>
{
  let shared = typewright::rust::serde_trace::ts_rs_bindings::TsRsBindings::new(
    "./bindings",
    number_config(),
  )?;
  let classic = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let input = b.reject::<typewright::rust::unknown::Unknown, _>(&b.string("fixture"))?;
      input
        .then_decode_shared::<BothRenamed>(b, &shared)
        .map(|_| ())
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(classic.module());
  std::assert!(
    artifact.ts().starts_with(
      "(function () {\n  type Wire = import('./bindings/Wire').Wire;\n  const typewright$fail = "
    ),
    "{}",
    artifact.ts()
  );
  std::assert_eq!(
    artifact.ts().matches("import").count(),
    1,
    "{}",
    artifact.ts()
  );
  std::assert!(!artifact.ts().contains("interface"), "{}", artifact.ts());
  std::assert!(!artifact.js().contains("import"), "{}", artifact.js());
  std::assert!(!artifact.js().contains("type Wire"), "{}", artifact.js());
  std::assert_eq!(
    artifact.kind(),
    typewright::domain::artifact::script_kind::ScriptKind::Classic
  );
  std::assert_eq!(
    typewright::rust::serde_trace::ts_rs_bindings::TsRsBindings::new(
      "../bindings",
      number_config()
    )
    .err(),
    std::option::Option::Some(typewright::error::build_error::BuildError::TsRs(
      typewright::error::ts_rs_error::TsRsError::Bindings {
        path: std::string::String::from("../bindings"),
        reason: "a `..` segment escapes the bindings",
      }
    ))
  );
  std::result::Result::Ok(())
}

/// Decodes a rejected promise as `BothRenamed` with `then_decode_shared`, taking its declaration from `shared`, in a
/// block at any place.
fn decode_wire<At: typewright::rust::place::Place>(
  b: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, At>,
  shared: &typewright::rust::serde_trace::ts_rs_bindings::TsRsBindings,
) -> std::result::Result<(), typewright::error::build_error::BuildError> {
  let input = b.reject::<typewright::rust::unknown::Unknown, _>(&b.string("fixture"))?;
  let decoded = input.then_decode_shared::<BothRenamed>(b, shared)?;
  let handler = b
    .void_arrow1::<typewright::rust::serde_trace::data::Data<BothRenamed>, _>("body", |_, _| {
      std::result::Result::Ok(())
    })?;
  let done = b.void_arrow(|_| std::result::Result::Ok(()))?;
  b.run(&decoded.then(&handler)?.catch(&done)?)
}

/// Test: a shared decode in a module-kind `Script::iife`, a content script, a service worker and a worker aliases its
/// type at the top of the IIFE from the bindings' specifier, prints no `import type` and declares no interface, and
/// its JavaScript holds no import.
/// Justification: the owner's ruling "Everywhere, bytes kept (Recommended)": the decode is valid in every script and
/// every place, and only `Script::module_iife` imports at its top level; a place without the DOM decodes as a page does,
/// since neither the decoder nor the alias reads the DOM.
#[test]
fn a_shared_decode_aliases_its_type_in_every_place_and_kind() -> std::result::Result<(), Failure> {
  let shared = typewright::rust::serde_trace::ts_rs_bindings::TsRsBindings::new(
    "./bindings",
    number_config(),
  )?;
  let style = typewright::domain::ts_module::print_style::PrintStyle::SingleQuote;
  let module = typewright::domain::artifact::script_kind::ScriptKind::Module;
  let classic = typewright::domain::artifact::script_kind::ScriptKind::Classic;
  let built = [
    typewright::rust::script::Script::iife(module, style, |b| decode_wire(b, &shared))?,
    typewright::rust::script::Script::content_script_iife(classic, style, |b| {
      decode_wire(b, &shared)
    })?,
    typewright::rust::script::Script::service_worker_iife(classic, style, |b| {
      decode_wire(b, &shared)
    })?,
    typewright::rust::script::Script::worker_iife(classic, style, |b| decode_wire(b, &shared))?,
  ];
  for script in built {
    let artifact = typewright::domain::compile_native::compile_native(script.module());
    std::assert!(
      artifact.ts().starts_with(
        "(function () {\n  type Wire = import('./bindings/Wire').Wire;\n  const typewright$fail = "
      ),
      "{}",
      artifact.ts()
    );
    std::assert!(!artifact.ts().contains("import type"), "{}", artifact.ts());
    std::assert!(!artifact.ts().contains("interface"), "{}", artifact.ts());
    std::assert!(!artifact.js().contains("import"), "{}", artifact.js());
  }
  std::result::Result::Ok(())
}

/// Test: two shared decodes in one script that take `Wire` from two bindings roots are refused with
/// `BuildError::Data`, naming the type and both specifiers, in a classic script and in a module script alike.
/// Justification: a name is declared once per script; taken from two specifiers, it would be two types under one name,
/// and only one of them would be what the second decoder proves.
#[test]
fn one_name_shared_from_two_roots_in_one_script_is_refused() -> std::result::Result<(), Failure> {
  let here = typewright::rust::serde_trace::ts_rs_bindings::TsRsBindings::new(
    "./bindings",
    number_config(),
  )?;
  let there =
    typewright::rust::serde_trace::ts_rs_bindings::TsRsBindings::new("./other", number_config())?;
  let expected = std::option::Option::Some(typewright::error::build_error::BuildError::Data {
    rust: std::string::String::from("Wire"),
    reason: std::string::String::from(r#"imported from both "./bindings/Wire" and "./other/Wire""#),
  });
  let classic = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      decode_wire(b, &here)?;
      decode_wire(b, &there)
    },
  );
  std::assert_eq!(classic.err(), expected);
  let module = typewright::rust::script::Script::module_iife(
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      decode_wire(b, &here)?;
      decode_wire(b, &there)
    },
  );
  std::assert_eq!(module.err(), expected);
  std::result::Result::Ok(())
}

/// Test: `shared_load_classic` prints `shared_load`'s TypeScript with its two `import type`s turned into two aliases
/// at the top of the IIFE, in name order and from the same specifiers, and `shared_load`'s JavaScript less its last
/// `export {};`; its corpus pair is written and labelled, with ts-rs's bindings exported beside it.
/// Justification: the owner's ruling "Everywhere, bytes kept (Recommended)": one program prints the same statements in
/// either script, and only where its shared types are declared differs; the strict TypeScript check resolves the
/// aliases' import types against the bindings beside the pair, so an alias that named a missing file or export would
/// fail it.
#[cfg(all(feature = "dom-net", feature = "dom-html", feature = "dom-ui-events"))]
#[test]
fn shared_load_classic_aliases_its_declarations_and_prints_the_module_otherwise()
-> std::result::Result<(), Failure> {
  let module = typewright::examples::shared_load_classic::shared_load_classic()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  let imports = "import type { SharedItem } from './bindings/SharedItem';\nimport type { SharedPage } from './bindings/SharedPage';\n(function () {\n";
  let aliases = "(function () {\n  type SharedItem = import('./bindings/SharedItem').SharedItem;\n  type SharedPage = import('./bindings/SharedPage').SharedPage;\n";
  let rest = SHARED_LOAD_TS
    .strip_prefix(imports)
    .ok_or("the module pin starts with its two imports")?;
  std::assert_eq!(artifact.ts(), [aliases, rest].concat());
  std::assert_eq!(
    std::option::Option::Some(artifact.js()),
    SHARED_LOAD_JS.strip_suffix("export {};\n")
  );
  std::assert_eq!(
    artifact.kind(),
    typewright::domain::artifact::script_kind::ScriptKind::Classic
  );
  std::assert_eq!(
    module,
    typewright::examples::shared_load_classic::shared_load_classic()?
  );
  let (typescript, _) = crate::corpus_typed::emit_typed("typed_shared_load", module.module())?;
  <typewright::examples::shared_page::SharedPage as ts_rs::TS>::export_all(
    &number_config().with_out_dir(crate::corpus_imports::imports_of(&typescript)?.join("bindings")),
  )?;
  std::result::Result::Ok(())
}
