//! ES modules and stub modules through the one Boa harness.
//!
//! Every script is a `TsModule` the generator printed: the shared `es_module_pair` specimen, or a variant
//! built from the same `ModuleItem` forms. Nothing here is hand-written JavaScript. The programs that must
//! FAIL (an unparsable stub, a name the stub does not export, a throw) are built from states the model
//! represents but the language rejects (a duplicate `export const`, an import of a missing name, `null.x`),
//! so the failure paths are exercised by generated text too.
//!
//! Revision History
//! - 2026-10-23T19:50:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:10:00Z @AI(typewright-v1 P1): moved into the one `suite` test binary (one Boa link instead of twelve); `mod common;` and the `extern crate` markers live in `suite/main.rs` and `common::` paths are `crate::common::`. No test and no expected value changed.
//! - 2026-11-15T06:20:00Z @AI(typewright-v1 TW-11 L9): `a_default_export_is_read_by_a_default_import_and_through_the_namespace`.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-12-05T01:48:55Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): two tests, appended last: a CLASSIC script's dynamic import of a constant specifier is served its stub, and refused into its catch without one; an extension URL's import asks the loader for what `chrome.runtime.getURL` returned, and without `chrome` the catch runs.
//! - 2026-12-05T02:33:29Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): appended last: the extension popup example run against a stand-in `chrome` (`recorded`, `chrome_stand_in`), a typed `try_` whose attempt does not throw, so its catch does not run, and a parsed value decoded against a data model (`DecodedFrame`), refused into the catch when it does not match; their shared `reported`; the typed `Block::dynamic_import`, served its stub and rejected without one; and the extension page's JSON writes built from typed parts, a `__proto__` key an own property.
//! - 2026-12-05T09:37:26Z @AI(typewright-v1 16-module-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): appended last: the popup's module calls against a good shim stub, one missing an export and one whose export is not a function (`shim_stub`).
//! - 2026-12-05T14:59:41Z @AI(typewright-v1 18-hook-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): appended last: the popup's test hooks with no hook object (nothing happens, nothing throws) and with one (each of the five entries read and called).
//! - 2026-12-05T21:49:13Z @AI(typewright-v1 19-char-class, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): appended last: the site key over an ASCII origin, a non-ASCII one and an empty one.
//! - 2026-12-05T21:59:19Z @AI(typewright-v1 21-literal-guard, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): appended last: the verb dispatch over a listed verb, an unlisted one, one in another case and `__proto__`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-08T14:29:17Z @AI(founder-invite lane, run-time dynamic import): `dynamic_import_session` delegates to `import_session`, which takes the import call of either form, and its script's parts are `load_arrow` and `run_load` (the printed script is byte for byte what it was; no existing test or expected value changes); appended last: a specifier computed at run time from `base` is served by what it evaluates to and refused into the catch otherwise, one printed import run twice asks for what `base` holds at each call, a specifier holding a quote, a double quote and `</script>` reaches the loader exactly while the printed script holds only the encoded text, and a specifier that throws is caught before any module is requested.
//! - 2026-12-10T13:27:12Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): appended last: the calls of two to five arguments (G11), the negation (G12), a `chrome.runtime.Port` through an arrow and a map against the stand-in `chrome` (G14), and the toggle read by a computed key with its boolean guard over a true, a false, a missing, a non-boolean, a `__proto__` and a `constructor` read (G15, `toggle_values`).
//! - 2026-12-10T13:33:14Z @AI(typewright-v1 G16-G17 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): the stand-in `chrome` also has `storage.onChanged`, whose `addListener` calls the listener at once with a fixed change and the area `sync` (the popup calls no `onChanged`, so its test is unchanged); appended last: the typed storage-change listener of `tests/suite/typed_content_text.rs` run against it.
//! - 2026-12-22T02:29:01Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): the four `report` and `publish` globals name their place in their type (three `InPage`, the content script's `InContentScript`), and `function2` takes a name alone. No expected value changes (census mechanism D).
//! - 2026-12-24T18:00:35Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

// The crate's dependencies this target does not exercise; the house marker keeps
// `unused_crate_dependencies` quiet.

type Failure = crate::common::Failure;

type Outcome = typewright::domain::vectors::session_outcome::SessionOutcome;

/// A generated module as a script source.
fn source(
  module: &typewright::domain::ts_module::module::TsModule,
) -> typewright::domain::vectors::script_source::ScriptSource {
  typewright::domain::vectors::script_source::ScriptSource::Generated(
    typewright::domain::compile_native::compile_native(module),
  )
}

/// A stub declared for `specifier`.
fn stub(
  specifier: &str,
  module: &typewright::domain::ts_module::module::TsModule,
) -> typewright::domain::vectors::stub_module::StubModule {
  typewright::domain::vectors::stub_module::StubModule {
    specifier: std::string::String::from(specifier),
    source: source(module),
  }
}

/// A session whose script under test is the module `artifact`, with `stubs` declared and `reads` read back.
fn session_of(
  artifact: &typewright::domain::ts_module::module::TsModule,
  stubs: std::vec::Vec<typewright::domain::vectors::stub_module::StubModule>,
  reads: &[&str],
) -> std::result::Result<typewright::domain::vectors::script_session::ScriptSession, Failure> {
  let mut session = crate::common::session(std::vec![], std::vec![], reads)?;
  session.artifact = source(artifact);
  session.stub_modules = stubs;
  std::result::Result::Ok(session)
}

/// The shared specimen's consumer with both of its stubs declared.
fn consumer_with_both_stubs(
  reads: &[&str],
) -> std::result::Result<typewright::domain::vectors::script_session::ScriptSession, Failure> {
  session_of(
    &typewright::examples::es_module_pair::consumer()?,
    std::vec![
      stub(
        typewright::examples::es_module_pair::VALUES_SPECIFIER,
        &typewright::examples::es_module_pair::values()?
      ),
      stub(
        typewright::examples::es_module_pair::EFFECTS_SPECIFIER,
        &typewright::examples::es_module_pair::effects()?
      ),
    ],
    reads,
  )
}

/// The JSON a read found, or a failure naming the read.
fn json_at(outcome: &Outcome, index: usize) -> std::result::Result<serde_json::Value, Failure> {
  match &outcome.values[index].value {
    typewright::domain::vectors::read_value::ReadValue::Json(value) => {
      std::result::Result::Ok(value.clone())
    }
    typewright::domain::vectors::read_value::ReadValue::Undefined => {
      std::result::Result::Err(Failure::from(std::format!(
        "`{}` read as undefined",
        outcome.values[index].path
      )))
    }
  }
}

/// Whether a read found `undefined`.
fn is_undefined(outcome: &Outcome, index: usize) -> bool {
  std::matches!(
    outcome.values[index].value,
    typewright::domain::vectors::read_value::ReadValue::Undefined
  )
}

/// The error a session fails with.
fn failure(
  session: &typewright::domain::vectors::script_session::ScriptSession,
) -> std::result::Result<typewright_boa::harness_error::HarnessError, Failure> {
  match typewright_boa::run_session::run_session(session) {
    std::result::Result::Err(error) => std::result::Result::Ok(error),
    std::result::Result::Ok(outcome) => std::result::Result::Err(Failure::from(std::format!(
      "expected a failure, got {outcome:?}"
    ))),
  }
}

/// `export const name = 1;` as a module item.
fn export_one(
  name: &str,
) -> std::result::Result<typewright::domain::ts_module::module_item::ModuleItem, Failure> {
  std::result::Result::Ok(
    typewright::domain::ts_module::module_item::ModuleItem::ExportConst {
      binding: typewright::domain::ts_module::binding::Binding::untyped(crate::common::ident(
        name,
      )?),
      init: typewright::domain::ts_module::expr::Expr::number(1.0),
    },
  )
}

/// A module of `items`.
fn module_of(
  items: std::vec::Vec<typewright::domain::ts_module::module_item::ModuleItem>,
) -> typewright::domain::ts_module::module::TsModule {
  typewright::domain::ts_module::module::TsModule::module(
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    items,
  )
}

/// `import { names } from 'specifier'` where each name is taken under its own name.
fn import_names(
  specifier: &str,
  names: &[&str],
) -> std::result::Result<typewright::domain::ts_module::module_item::ModuleItem, Failure> {
  std::result::Result::Ok(
    typewright::domain::ts_module::module_item::ModuleItem::Import {
      specifier: std::string::String::from(specifier),
      clause: typewright::domain::ts_module::import_clause::ImportClause::Named(
        names
          .iter()
          .map(|name| {
            std::result::Result::Ok(typewright::domain::ts_module::import_name::ImportName::new(
              crate::common::ident(name)?,
              crate::common::ident(name)?,
            ))
          })
          .collect::<std::result::Result<std::vec::Vec<_>, Failure>>()?,
      ),
    },
  )
}

#[test]
fn a_module_takes_the_stubs_values_and_the_effect_stub_runs() -> std::result::Result<(), Failure> {
  // Test: the consumer reads `answer` and `label as title` from `./values.js`, loads `./effects.js`, and
  // publishes what it took; every request was served and none refused.
  // Justification: this is the whole contract in one run: the right stub answers the right specifier,
  // a renamed import binds under the new name, and a side-effect import runs the module.
  let outcome = typewright_boa::run_session::run_session(&consumer_with_both_stubs(&[
    "answer", "title", "effect",
  ])?)?;
  std::assert_eq!(json_at(&outcome, 0)?, serde_json::json!(42));
  std::assert_eq!(json_at(&outcome, 1)?, serde_json::json!("values"));
  std::assert_eq!(json_at(&outcome, 2)?, serde_json::json!("ran"));
  std::assert_eq!(
    outcome.requested_specifiers,
    std::vec!["./values.js", "./effects.js"]
  );
  std::assert!(outcome.refusals.is_empty(), "{:?}", outcome.refusals);
  std::result::Result::Ok(())
}

#[test]
fn an_undeclared_specifier_is_refused_recorded_and_nothing_runs() -> std::result::Result<(), Failure>
{
  // Test: with only `./values.js` declared, the import of `./effects.js` is refused and recorded; the
  // session still returns an outcome, and no part of the module ran.
  // Justification: a refusal is part of what a vector must expect, never a pass, and a module whose graph
  // failed to load runs none of its code (the browser's behaviour), so its globals stay unset.
  let session = session_of(
    &typewright::examples::es_module_pair::consumer()?,
    std::vec![stub(
      typewright::examples::es_module_pair::VALUES_SPECIFIER,
      &typewright::examples::es_module_pair::values()?
    )],
    &["answer", "effect"],
  )?;
  let outcome = typewright_boa::run_session::run_session(&session)?;
  std::assert_eq!(
    outcome.refusals,
    std::vec![
      typewright::domain::vectors::refusal::Refusal::UnknownSpecifier {
        specifier: std::string::String::from("./effects.js")
      }
    ]
  );
  std::assert_eq!(
    outcome.requested_specifiers,
    std::vec!["./values.js", "./effects.js"]
  );
  std::assert!(is_undefined(&outcome, 0), "the consumer must not have run");
  std::assert!(
    is_undefined(&outcome, 1),
    "the effects stub must not have run"
  );
  std::result::Result::Ok(())
}

#[test]
fn with_no_stubs_every_import_is_refused_in_order() -> std::result::Result<(), Failure> {
  // Test: a module importing two specifiers with nothing declared records both refusals, in request order.
  // Justification: the refusal list is ordered ("in the order it happened"), and nothing may be served by
  // default: an empty stub set means an empty world.
  let session = session_of(
    &typewright::examples::es_module_pair::consumer()?,
    std::vec![],
    &["answer"],
  )?;
  let outcome = typewright_boa::run_session::run_session(&session)?;
  std::assert_eq!(
    outcome.refusals,
    std::vec![
      typewright::domain::vectors::refusal::Refusal::UnknownSpecifier {
        specifier: std::string::String::from("./values.js")
      },
      typewright::domain::vectors::refusal::Refusal::UnknownSpecifier {
        specifier: std::string::String::from("./effects.js")
      },
    ]
  );
  std::assert!(is_undefined(&outcome, 0));
  std::result::Result::Ok(())
}

#[test]
fn a_specifier_matches_exactly_as_written_and_never_by_path() -> std::result::Result<(), Failure> {
  // Test: a stub declared as `values.js` does not answer `./values.js`.
  // Justification: the core's contract is "the specifier exactly as the importing script writes it"; a
  // loader that normalized paths would serve a module the script never named.
  let session = session_of(
    &typewright::examples::es_module_pair::consumer()?,
    std::vec![
      stub(
        "values.js",
        &typewright::examples::es_module_pair::values()?
      ),
      stub(
        "./effects.js",
        &typewright::examples::es_module_pair::effects()?
      ),
    ],
    &["answer"],
  )?;
  let outcome = typewright_boa::run_session::run_session(&session)?;
  std::assert_eq!(
    outcome.refusals,
    std::vec![
      typewright::domain::vectors::refusal::Refusal::UnknownSpecifier {
        specifier: std::string::String::from("./values.js")
      }
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_stub_nothing_imports_is_never_run_or_requested() -> std::result::Result<(), Failure> {
  // Test: a declared stub that no module imports does not execute and is not in the request list.
  // Justification: a browser fetches only what is imported; running every declared stub would make a
  // vector's observed effects depend on what it merely declared.
  let spare = module_of(std::vec![
    typewright::domain::ts_module::module_item::ModuleItem::Run(std::vec![
      crate::common::set_global(
        "spare",
        typewright::domain::ts_module::expr::Expr::boolean(true)
      )?
    ])
  ]);
  let mut session = consumer_with_both_stubs(&["answer", "spare"])?;
  session.stub_modules.push(stub("./spare.js", &spare));
  let outcome = typewright_boa::run_session::run_session(&session)?;
  std::assert_eq!(json_at(&outcome, 0)?, serde_json::json!(42));
  std::assert!(
    is_undefined(&outcome, 1),
    "the spare stub must not have run"
  );
  std::assert_eq!(
    outcome.requested_specifiers,
    std::vec!["./values.js", "./effects.js"]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_stubs_exports_are_not_globals() -> std::result::Result<(), Failure> {
  // Test: `label`, exported by `./values.js` and imported only as `title`, is not a global.
  // Justification: a module has its own scope; leaking a stub's top-level names to the global object would
  // make an unrelated script see them, which a browser never does.
  let outcome = typewright_boa::run_session::run_session(&consumer_with_both_stubs(&["label"])?)?;
  std::assert!(
    is_undefined(&outcome, 0),
    "label must not leak to the global object"
  );
  std::result::Result::Ok(())
}

#[test]
fn a_stub_that_is_a_classic_script_is_malformed() -> std::result::Result<(), Failure> {
  // Test: a stub whose kind is Classic is `Malformed`, naming its specifier, and nothing is loaded.
  // Justification: a stub is loaded as an ES module; loading a classic stub under the module grammar
  // would silently change what the script means, so the vector is reported wrong instead.
  let classic = typewright::domain::vectors::stub_module::StubModule {
    specifier: std::string::String::from("./values.js"),
    source: crate::common::script(std::vec![]),
  };
  let mut session = consumer_with_both_stubs(&[])?;
  session.stub_modules = std::vec![classic];
  match failure(&session)? {
    typewright_boa::harness_error::HarnessError::Malformed { reason } => {
      std::assert!(reason.contains("./values.js"), "{reason}");
    }
    other => std::panic!("expected Malformed, got {other:?}"),
  }
  std::result::Result::Ok(())
}

#[test]
fn two_stubs_for_one_specifier_are_malformed() -> std::result::Result<(), Failure> {
  // Test: declaring `./values.js` twice is `Malformed`, naming the specifier.
  // Justification: with two answers the served module would depend on declaration order, which no
  // resolver does; the vector is wrong and says so.
  let mut session = consumer_with_both_stubs(&[])?;
  session.stub_modules.push(stub(
    "./values.js",
    &typewright::examples::es_module_pair::values()?,
  ));
  match failure(&session)? {
    typewright_boa::harness_error::HarnessError::Malformed { reason } => {
      std::assert!(reason.contains("./values.js"), "{reason}");
    }
    other => std::panic!("expected Malformed, got {other:?}"),
  }
  std::result::Result::Ok(())
}

#[test]
fn a_stub_that_does_not_parse_fails_as_that_stub() -> std::result::Result<(), Failure> {
  // Test: a stub with a duplicate `export const` (a state the model represents and the language rejects
  // as an early SyntaxError) fails the session at stage `stub ./values.js`.
  // Justification: the failure must name the stub that is broken, not surface as an obscure error in
  // whichever module imported it.
  let broken = module_of(std::vec![export_one("a")?, export_one("a")?]);
  let mut session = consumer_with_both_stubs(&[])?;
  session.stub_modules = std::vec![stub("./values.js", &broken)];
  match failure(&session)? {
    typewright_boa::harness_error::HarnessError::ScriptFailed { stage, .. } => {
      std::assert_eq!(stage, "stub ./values.js");
    }
    other => std::panic!("expected ScriptFailed, got {other:?}"),
  }
  std::result::Result::Ok(())
}

#[test]
fn an_artifact_that_does_not_parse_fails_at_the_artifact_stage() -> std::result::Result<(), Failure>
{
  // Test: a module under test with a duplicate export fails at stage `artifact`.
  // Justification: the script under test and a stub fail under different stage names, so a vector's
  // author can tell which one is broken.
  let broken = module_of(std::vec![export_one("a")?, export_one("a")?]);
  let session = session_of(&broken, std::vec![], &[])?;
  match failure(&session)? {
    typewright_boa::harness_error::HarnessError::ScriptFailed { stage, .. } => {
      std::assert_eq!(stage, "artifact");
    }
    other => std::panic!("expected ScriptFailed, got {other:?}"),
  }
  std::result::Result::Ok(())
}

#[test]
fn importing_a_name_the_stub_does_not_export_fails_the_session() -> std::result::Result<(), Failure>
{
  // Test: importing `missing` from a served stub that does not export it fails at stage `artifact`, with
  // no refusal recorded.
  // Justification: the specifier WAS served, so this is not a refusal; it is a link error in the script
  // under test and must fail loudly, not be mistaken for a refused import and returned as an outcome.
  let importer = module_of(std::vec![import_names(
    typewright::examples::es_module_pair::VALUES_SPECIFIER,
    &["missing"]
  )?]);
  let session = session_of(
    &importer,
    std::vec![stub(
      typewright::examples::es_module_pair::VALUES_SPECIFIER,
      &typewright::examples::es_module_pair::values()?
    )],
    &[],
  )?;
  match failure(&session)? {
    typewright_boa::harness_error::HarnessError::ScriptFailed { stage, message } => {
      std::assert_eq!(stage, "artifact");
      std::assert!(message.contains("missing"), "{message}");
    }
    other => std::panic!("expected ScriptFailed, got {other:?}"),
  }
  std::result::Result::Ok(())
}

#[test]
fn a_module_that_throws_fails_the_session_and_is_not_swallowed() -> std::result::Result<(), Failure>
{
  // Test: a module whose body reads a member of `null` fails at stage `artifact` with the TypeError.
  // Justification: a rejected module is only forgiven when the loader refused a specifier; a plain throw
  // must still fail, or every runtime error in a module would be reported as a quiet outcome.
  let thrower = module_of(std::vec![
    typewright::domain::ts_module::module_item::ModuleItem::Run(std::vec![crate::common::run(
      crate::common::dot(typewright::domain::ts_module::expr::Expr::null(), "x")?
    )])
  ]);
  let session = session_of(&thrower, std::vec![], &[])?;
  match failure(&session)? {
    typewright_boa::harness_error::HarnessError::ScriptFailed { stage, message } => {
      std::assert_eq!(stage, "artifact");
      std::assert!(message.contains("TypeError"), "{message}");
    }
    other => std::panic!("expected ScriptFailed, got {other:?}"),
  }
  std::result::Result::Ok(())
}

#[test]
fn an_import_never_reaches_the_file_system() -> std::result::Result<(), Failure> {
  // Test: a module importing `./Cargo.toml`, a file that exists in the working directory of this test,
  // is refused as an unknown specifier, exactly like any other undeclared one.
  // Justification: Boa's default loader reads files relative to the working directory; a run that could
  // do so would depend on where it ran and could read the host. The loader every context carries serves
  // only declared stubs.
  let importer = module_of(std::vec![
    typewright::domain::ts_module::module_item::ModuleItem::Import {
      specifier: std::string::String::from("./Cargo.toml"),
      clause: typewright::domain::ts_module::import_clause::ImportClause::SideEffect,
    }
  ]);
  std::assert!(
    std::path::Path::new("Cargo.toml").exists(),
    "the fixture file must exist for this test to mean anything"
  );
  let outcome =
    typewright_boa::run_session::run_session(&session_of(&importer, std::vec![], &[])?)?;
  std::assert_eq!(
    outcome.refusals,
    std::vec![
      typewright::domain::vectors::refusal::Refusal::UnknownSpecifier {
        specifier: std::string::String::from("./Cargo.toml")
      }
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_module_session_run_twice_gives_equal_outcomes() -> std::result::Result<(), Failure> {
  // Test: two runs of one module session are equal.
  // Justification: determinism (N_BOOK Code Generation :535-537): module loading must not introduce
  // anything that varies between runs.
  let reads = ["answer", "title", "effect"];
  let first = typewright_boa::run_session::run_session(&consumer_with_both_stubs(&reads)?)?;
  let second = typewright_boa::run_session::run_session(&consumer_with_both_stubs(&reads)?)?;
  std::assert_eq!(first, second);
  std::result::Result::Ok(())
}

#[test]
fn a_default_export_is_read_by_a_default_import_and_through_the_namespace()
-> std::result::Result<(), Failure> {
  // Test: a stub that says `export default { answer: 42 };` and `export const extra = 7;` is imported twice,
  // once as its default and once as its namespace; the consumer publishes `config.answer`, `all.extra` and
  // `all.default.answer`, and reads 42, 7 and 42.
  // Justification: the three new forms are printed keywords and punctuation. A default import that printed as
  // a named one would bind `undefined`; a namespace that printed as a default would have no `extra`.
  type Item = typewright::domain::ts_module::module_item::ModuleItem;
  type Clause = typewright::domain::ts_module::import_clause::ImportClause;
  let style = typewright::domain::ts_module::print_style::PrintStyle::SingleQuote;
  let provider = typewright::domain::ts_module::module::TsModule::module(
    style,
    std::vec![
      Item::ExportDefault(crate::common::Expr::object(std::vec![(
        "answer",
        crate::common::Expr::number(42.0)
      )])?),
      Item::ExportConst {
        binding: typewright::domain::ts_module::binding::Binding::untyped(crate::common::ident(
          "extra"
        )?),
        init: crate::common::Expr::number(7.0),
      },
    ],
  );
  let import = |clause: Clause| Item::Import {
    specifier: std::string::String::from("./config"),
    clause,
  };
  let all_default = crate::common::dot(crate::common::name("all")?, "default")?;
  let consumer = typewright::domain::ts_module::module::TsModule::module(
    style,
    std::vec![
      import(Clause::Default(crate::common::ident("config")?)),
      import(Clause::Namespace(crate::common::ident("all")?)),
      Item::Run(std::vec![
        crate::common::set_global(
          "from_default",
          crate::common::dot(crate::common::name("config")?, "answer")?
        )?,
        crate::common::set_global(
          "from_namespace",
          crate::common::dot(crate::common::name("all")?, "extra")?
        )?,
        crate::common::set_global(
          "default_in_namespace",
          crate::common::dot(all_default, "answer")?
        )?,
      ]),
    ],
  );
  let session = session_of(
    &consumer,
    std::vec![stub("./config", &provider)],
    &["from_default", "from_namespace", "default_in_namespace"],
  )?;
  let outcome = typewright_boa::run_session::run_session(&session)?;
  for (index, expected) in [42, 7, 42].into_iter().enumerate() {
    std::assert_eq!(
      json_at(&outcome, index)?,
      serde_json::json!(expected),
      "read {index}"
    );
  }
  std::result::Result::Ok(())
}

/// The path of the `./values.js` stub inside a pretend extension package, a compile-time constant.
struct ValuesFile;

impl typewright::domain::ts_module::static_path::StaticPath for ValuesFile {
  const PATH: &'static str = "values.js";
}

/// The literal specifier of the `./values.js` stub, a compile-time constant.
struct ValuesSpecifier;

impl typewright::domain::ts_module::static_path::StaticPath for ValuesSpecifier {
  const PATH: &'static str = typewright::examples::es_module_pair::VALUES_SPECIFIER;
}

/// A classic script whose async arrow runs `try { const ns = await import(specifier); publish('answer',
/// Reflect.get(ns, 'answer')) } catch { publish('answer', 'caught') }`, after `prelude`.
fn dynamic_import_session(
  prelude: std::vec::Vec<typewright::domain::ts_module::stmt::Stmt>,
  specifier: typewright::domain::ts_module::import_specifier::ImportSpecifier,
  stubs: std::vec::Vec<typewright::domain::vectors::stub_module::StubModule>,
) -> std::result::Result<typewright::domain::vectors::script_session::ScriptSession, Failure> {
  import_session(
    prelude,
    crate::common::Expr::dynamic_import(specifier),
    stubs,
  )
}

/// The script of `dynamic_import_session`, awaiting `import_call`, a dynamic import of either form.
fn import_session(
  prelude: std::vec::Vec<typewright::domain::ts_module::stmt::Stmt>,
  import_call: typewright::domain::ts_module::expr::Expr,
  stubs: std::vec::Vec<typewright::domain::vectors::stub_module::StubModule>,
) -> std::result::Result<typewright::domain::vectors::script_session::ScriptSession, Failure> {
  let mut body = prelude;
  body.push(crate::common::bind("load", load_arrow(import_call)?)?);
  body.push(run_load()?);
  let mut session = crate::common::session(body, std::vec![], &["answer"])?;
  session.stub_modules = stubs;
  std::result::Result::Ok(session)
}

/// `load();` as a statement.
fn run_load() -> std::result::Result<typewright::domain::ts_module::stmt::Stmt, Failure> {
  std::result::Result::Ok(crate::common::run(crate::common::Expr::call(
    crate::common::name("load")?,
    std::vec![],
  )))
}

/// `async () => { try { const ns = await import_call; publish('answer', Reflect.get(ns, 'answer')) } catch {
/// publish('answer', 'caught') } }`.
fn load_arrow(
  import_call: typewright::domain::ts_module::expr::Expr,
) -> std::result::Result<typewright::domain::ts_module::expr::Expr, Failure> {
  let loaded = crate::common::Expr::await_of(import_call);
  let tried = std::vec![
    crate::common::bind("ns", loaded)?,
    crate::common::set_global(
      "answer",
      crate::common::call(
        crate::common::name("Reflect")?,
        "get",
        std::vec![crate::common::name("ns")?, crate::common::text("answer")],
      )?,
    )?,
  ];
  let caught = typewright::domain::ts_module::try_rest::CatchClause {
    param: std::option::Option::None,
    body: std::vec![crate::common::set_global(
      "answer",
      crate::common::text("caught")
    )?],
  };
  std::result::Result::Ok(crate::common::Expr::async_arrow(
    std::vec![],
    std::option::Option::None,
    std::vec![crate::common::Stmt::Try {
      block: tried,
      rest: typewright::domain::ts_module::try_rest::TryRest::Catch(caught),
    }],
  ))
}

#[test]
fn a_classic_script_imports_a_constant_specifier_and_a_refused_one_is_caught()
-> std::result::Result<(), Failure> {
  // Test: a CLASSIC script's dynamic import of the constant `./values.js` is served the stub and publishes its
  // `answer`, 42; with no stub declared, the same import is refused and recorded, its promise rejects, and the
  // surrounding try/catch publishes `caught`, so the session ends normally.
  // Justification: `import()` is the one way a classic script loads a module and stays a script, and a consumer
  // degrades on a failed load; a printed `import` that did not parse, did not reach the loader with the constant
  // specifier, or rejected past the catch would show here.
  let served = typewright_boa::run_session::run_session(&dynamic_import_session(
    std::vec![],
    typewright::domain::ts_module::import_specifier::ImportSpecifier::literal::<ValuesSpecifier>(),
    std::vec![stub(
      typewright::examples::es_module_pair::VALUES_SPECIFIER,
      &typewright::examples::es_module_pair::values()?
    )],
  )?)?;
  std::assert_eq!(json_at(&served, 0)?, serde_json::json!(42));
  std::assert_eq!(served.requested_specifiers, std::vec!["./values.js"]);
  std::assert!(served.refusals.is_empty(), "{:?}", served.refusals);
  let refused = typewright_boa::run_session::run_session(&dynamic_import_session(
    std::vec![],
    typewright::domain::ts_module::import_specifier::ImportSpecifier::literal::<ValuesSpecifier>(),
    std::vec![],
  )?)?;
  std::assert_eq!(json_at(&refused, 0)?, serde_json::json!("caught"));
  std::assert_eq!(
    refused.refusals,
    std::vec![
      typewright::domain::vectors::refusal::Refusal::UnknownSpecifier {
        specifier: std::string::String::from("./values.js")
      }
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn an_extension_url_import_reads_get_url_and_without_chrome_it_is_caught()
-> std::result::Result<(), Failure> {
  // Test: with a stand-in `chrome.runtime.getURL` that prefixes `./` published first, the import of the
  // extension URL of `values.js` asks the loader for `./values.js` and publishes 42; with no `chrome` at all, the
  // read of `chrome` throws inside the try, nothing is requested, and the catch publishes `caught`.
  // Justification: the specifier is printed as the `getURL` call with the constant path, so the loader sees
  // exactly what `getURL` returned for it; Boa has no extension runtime, so the stand-in is the test's, and the
  // second run shows the degrade path a page without the extension API takes.
  let get_url = crate::common::Expr::value_arrow(
    std::vec![typewright::domain::ts_module::binding::Binding::untyped(
      crate::common::ident("path")?
    )],
    std::option::Option::None,
    crate::common::Expr::binary(
      typewright::domain::ts_module::binary_op::BinaryOp::Add,
      crate::common::text("./"),
      crate::common::name("path")?,
    ),
  );
  let chrome = crate::common::Expr::object(std::vec![(
    "runtime",
    crate::common::Expr::object(std::vec![("getURL", get_url)])?,
  )])?;
  let url = || {
    typewright::domain::ts_module::import_specifier::ImportSpecifier::extension_url(
      typewright::domain::ts_module::extension_url::ExtensionUrl::get_url::<ValuesFile>(),
    )
  };
  let served = typewright_boa::run_session::run_session(&dynamic_import_session(
    std::vec![crate::common::set_global("chrome", chrome)?],
    url(),
    std::vec![stub(
      typewright::examples::es_module_pair::VALUES_SPECIFIER,
      &typewright::examples::es_module_pair::values()?
    )],
  )?)?;
  std::assert_eq!(json_at(&served, 0)?, serde_json::json!(42));
  std::assert_eq!(served.requested_specifiers, std::vec!["./values.js"]);
  let absent = typewright_boa::run_session::run_session(&dynamic_import_session(
    std::vec![],
    url(),
    std::vec![],
  )?)?;
  std::assert_eq!(json_at(&absent, 0)?, serde_json::json!("caught"));
  std::assert!(absent.requested_specifiers.is_empty());
  std::result::Result::Ok(())
}

/// `(name) => { publish(key, JSON.stringify(name)); return Promise.resolve(true); }`: a stand-in extension call that
/// publishes its argument as JSON text under `key` and resolves to `true`.
fn recorded(key: &str) -> std::result::Result<typewright::domain::ts_module::expr::Expr, Failure> {
  let text = crate::common::call(
    crate::common::name("JSON")?,
    "stringify",
    std::vec![crate::common::name("given")?],
  )?;
  let resolved = crate::common::call(
    crate::common::name("Promise")?,
    "resolve",
    std::vec![crate::common::Expr::boolean(true)],
  )?;
  std::result::Result::Ok(crate::common::Expr::arrow(
    std::vec![typewright::domain::ts_module::binding::Binding::untyped(
      crate::common::ident("given")?
    )],
    std::option::Option::None,
    std::vec![
      crate::common::set_global(key, text)?,
      crate::common::Stmt::Return(std::option::Option::Some(resolved)),
    ],
  ))
}

/// A stand-in `chrome`: `runtime` (a URL under `chrome-extension://id/`, a manifest named `popup`, a port that
/// delivers `{ hello: name }`, disconnects at once and publishes what it is sent, no last error), `storage.local`,
/// `permissions` and `scripting` calls that each publish their argument (`recorded`), and `storage.onChanged`, whose
/// `addListener` calls the listener at once with `{ grant: { oldValue: false, newValue: true }, gone: { oldValue: [1] } }`
/// and the area `sync`.
fn chrome_stand_in() -> std::result::Result<typewright::domain::ts_module::expr::Expr, Failure> {
  type Expr = typewright::domain::ts_module::expr::Expr;
  let one =
    |name: &str| -> std::result::Result<typewright::domain::ts_module::binding::Binding, Failure> {
      std::result::Result::Ok(typewright::domain::ts_module::binding::Binding::untyped(
        crate::common::ident(name)?,
      ))
    };
  let get_url = Expr::value_arrow(
    std::vec![one("path")?],
    std::option::Option::None,
    Expr::binary(
      typewright::domain::ts_module::binary_op::BinaryOp::Add,
      crate::common::text("chrome-extension://id/"),
      crate::common::name("path")?,
    ),
  );
  let manifest = Expr::value_arrow(
    std::vec![],
    std::option::Option::None,
    Expr::object(std::vec![("name", crate::common::text("popup"))])?,
  );
  let deliver = Expr::value_arrow(
    std::vec![one("listener")?],
    std::option::Option::None,
    Expr::call(
      crate::common::name("listener")?,
      std::vec![Expr::object(std::vec![(
        "hello",
        crate::common::dot(crate::common::name("info")?, "name")?
      )])?],
    ),
  );
  let hang_up = Expr::value_arrow(
    std::vec![one("listener")?],
    std::option::Option::None,
    Expr::call(crate::common::name("listener")?, std::vec![]),
  );
  let port = Expr::object(std::vec![
    (
      "onMessage",
      Expr::object(std::vec![("addListener", deliver)])?
    ),
    (
      "onDisconnect",
      Expr::object(std::vec![("addListener", hang_up)])?
    ),
    ("postMessage", recorded("posted")?),
  ])?;
  let connect = Expr::value_arrow(std::vec![one("info")?], std::option::Option::None, port);
  let runtime = Expr::object(std::vec![
    ("getURL", get_url),
    ("getManifest", manifest),
    ("connect", connect),
    ("lastError", Expr::undefined()),
  ])?;
  let local = Expr::object(std::vec![
    ("get", recorded("got")?),
    ("set", recorded("stored")?),
    ("remove", recorded("removed")?),
  ])?;
  let permissions = Expr::object(std::vec![
    ("request", recorded("requested")?),
    ("contains", recorded("contains")?),
    ("remove", recorded("revoked")?),
  ])?;
  let scripting = Expr::object(std::vec![
    ("registerContentScripts", recorded("registered")?),
    ("unregisterContentScripts", recorded("unregistered")?),
  ])?;
  let changed = Expr::object(std::vec![
    (
      "grant",
      Expr::object(std::vec![
        ("oldValue", Expr::boolean(false)),
        ("newValue", Expr::boolean(true)),
      ])?,
    ),
    (
      "gone",
      Expr::object(std::vec![(
        "oldValue",
        Expr::array(std::vec![Expr::number(1.0)])
      )])?,
    ),
  ])?;
  let on_changed = Expr::value_arrow(
    std::vec![one("listener")?],
    std::option::Option::None,
    Expr::call(
      crate::common::name("listener")?,
      std::vec![changed, crate::common::text("sync")],
    ),
  );
  std::result::Result::Ok(Expr::object(std::vec![
    ("runtime", runtime),
    (
      "storage",
      Expr::object(std::vec![
        ("local", local),
        (
          "onChanged",
          Expr::object(std::vec![("addListener", on_changed)])?
        ),
      ])?,
    ),
    ("permissions", permissions),
    ("scripting", scripting),
  ])?)
}

#[test]
fn the_extension_popup_runs_each_typed_builder_against_a_stand_in_chrome()
-> std::result::Result<(), Failure> {
  // Test: the extension popup example, run after a stand-in `chrome` and a `report` that publishes, reports what
  // each typed builder computed: the malformed JSON is caught, the frame's row and list are read, the set holds
  // and deletes its origin, the string edits and the base-16 text are exact, the roll is in [0, 1), the
  // extension URL, the port's message, disconnect and post, the storage, permission and content-script calls each
  // reached the stand-in with their JSON, the permission promise resolved, and no last error is seen.
  // Justification: these are the builders' behaviours in an engine, each read back by name; a builder that
  // printed another member or argument would publish another value or none.
  let program = typewright::examples::extension_popup::program()?;
  let report = crate::common::Expr::value_arrow(
    std::vec![
      typewright::domain::ts_module::binding::Binding::untyped(crate::common::ident("key")?),
      typewright::domain::ts_module::binding::Binding::untyped(crate::common::ident("text")?),
    ],
    std::option::Option::None,
    crate::common::Expr::call(
      crate::common::name(typewright::domain::vectors::host::publish_global::PUBLISH_GLOBAL)?,
      std::vec![crate::common::name("key")?, crate::common::name("text")?],
    ),
  );
  let mut body = std::vec![
    crate::common::set_global("chrome", chrome_stand_in()?)?,
    crate::common::set_global("report", report)?,
  ];
  body.extend(program.module().body().iter().cloned());
  let keys = [
    "broken",
    "row",
    "count",
    "held",
    "deleted",
    "replaced",
    "sliced",
    "hex",
    "roll",
    "url",
    "message",
    "disconnected",
    "posted",
    "got",
    "stored",
    "removed",
    "granted",
    "contains",
    "requested",
    "revoked",
    "registered",
    "unregistered",
    "failed",
  ];
  let values = crate::common::values(body, &keys)?;
  let origins = serde_json::json!("{\"origins\":[\"https://a.test/*\"]}");
  std::assert_eq!(values[0], serde_json::json!("caught"));
  std::assert_eq!(values[1], serde_json::json!("{\"a\":1}"));
  std::assert_eq!(values[2], serde_json::json!("2"));
  std::assert_eq!(values[3], serde_json::json!("yes"));
  std::assert_eq!(values[4], serde_json::json!("true"));
  std::assert_eq!(values[5], serde_json::json!("stc-a$&test"));
  std::assert_eq!(values[6], serde_json::json!("a.test"));
  std::assert_eq!(values[7], serde_json::json!("ff"));
  let roll: f64 = values[8].as_str().unwrap_or("x").parse()?;
  std::assert!((0.0..1.0).contains(&roll), "{roll}");
  std::assert_eq!(
    values[9],
    serde_json::json!("chrome-extension://id/wasm/shim.js")
  );
  std::assert_eq!(values[10], serde_json::json!("{\"hello\":\"popup\"}"));
  std::assert_eq!(values[11], serde_json::json!("yes"));
  std::assert_eq!(values[12], serde_json::json!("{\"name\":\"popup\"}"));
  std::assert_eq!(values[13], serde_json::json!("[\"grant\"]"));
  std::assert_eq!(
    values[14],
    serde_json::json!("{\"row\":{\"a\":1},\"actions\":[1,2]}")
  );
  std::assert_eq!(values[15], serde_json::json!("[\"grant\"]"));
  std::assert_eq!(values[16], serde_json::json!("true"));
  std::assert_eq!(values[17], origins);
  std::assert_eq!(values[18], origins);
  std::assert_eq!(values[19], origins);
  std::assert_eq!(values[20], serde_json::json!("{\"a\":1}"));
  std::assert_eq!(values[21], serde_json::json!("{\"ids\":[\"stc-a\"]}"));
  std::assert_eq!(values[22], serde_json::json!("no"));
  std::result::Result::Ok(())
}

#[test]
fn a_typed_try_whose_attempt_does_not_throw_skips_its_catch() -> std::result::Result<(), Failure> {
  // Test: a typed `try_` whose attempt publishes `ran` as `attempt` and does not throw, and whose catch would publish
  // it as `catch`, leaves `ran` as `attempt`.
  // Justification: the catch is a recovery, not a `finally`: printed as anything that ran it after a quiet attempt,
  // the second write would win.
  let publish = typewright::rust::foreign_global::ForeignGlobal::<
    typewright::rust::fn2::Fn2<
      typewright::rust::ts_string::TsString,
      typewright::rust::ts_string::TsString,
      typewright::rust::ts_void::TsVoid,
    >,
    typewright::rust::in_page::InPage,
  >::function2("report")?;
  let program = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    |b| {
      b.try_(
        |t| {
          let key = t.string("ran");
          let value = t.string("attempt");
          let call = t.foreign_call2(&publish, &key, &value)?;
          t.run(&call)
        },
        |c| {
          let key = c.string("ran");
          let value = c.string("catch");
          let call = c.foreign_call2(&publish, &key, &value)?;
          c.run(&call)
        },
      )
    },
  )?;
  let values = crate::common::values(reported(program.module())?, &["ran"])?;
  std::assert_eq!(values, std::vec![serde_json::json!("attempt")]);
  std::result::Result::Ok(())
}

typewright::data_record! {
  /// The data model the decoder door checks a parsed value against.
  #[derive(serde::Deserialize,serde::Serialize)]
  pub struct DecodedFrame { pub rows: Vec<String> }
}

#[test]
fn a_parsed_value_that_matches_its_data_model_decodes_and_one_that_does_not_is_caught()
-> std::result::Result<(), Failure> {
  // Test: `{"rows":["a"]}` parsed and decoded as `DecodedFrame` is stringified back unchanged; `{"rows":1}` makes the
  // generated decoder throw, and the typed catch publishes `refused`.
  // Justification: the decoder door is the only way from parsed JSON to a data model, so it must accept exactly the
  // values of the model and refuse the rest before any field is read.
  let publish = typewright::rust::foreign_global::ForeignGlobal::<
    typewright::rust::fn2::Fn2<
      typewright::rust::ts_string::TsString,
      typewright::rust::ts_string::TsString,
      typewright::rust::ts_void::TsVoid,
    >,
    typewright::rust::in_page::InPage,
  >::function2("report")?;
  let program = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    |b| {
      for (key, raw) in [("good", "{\"rows\":[\"a\"]}"), ("bad", "{\"rows\":1}")] {
        b.try_(
          |t| {
            let raw = t.string(raw);
            let parsed = t.json_parse(&raw)?;
            let frame = parsed.decode::<DecodedFrame>(t)?;
            let text = t.json_stringify(&frame)?;
            let key = t.string(key);
            let call = t.foreign_call2(&publish, &key, &text)?;
            t.run(&call)
          },
          |c| {
            let key = c.string(key);
            let refused = c.string("refused");
            let call = c.foreign_call2(&publish, &key, &refused)?;
            c.run(&call)
          },
        )?;
      }
      std::result::Result::Ok(())
    },
  )?;
  let values = crate::common::values(reported(program.module())?, &["good", "bad"])?;
  std::assert_eq!(
    values,
    std::vec![
      serde_json::json!("{\"rows\":[\"a\"]}"),
      serde_json::json!("refused")
    ]
  );
  std::result::Result::Ok(())
}

/// The program's body after a `report(key, text)` that publishes `text` under `key`.
fn reported(
  program: &typewright::domain::ts_module::module::TsModule,
) -> std::result::Result<std::vec::Vec<crate::common::Stmt>, Failure> {
  let report = crate::common::Expr::value_arrow(
    std::vec![
      typewright::domain::ts_module::binding::Binding::untyped(crate::common::ident("key")?),
      typewright::domain::ts_module::binding::Binding::untyped(crate::common::ident("text")?),
    ],
    std::option::Option::None,
    crate::common::Expr::call(
      crate::common::name(typewright::domain::vectors::host::publish_global::PUBLISH_GLOBAL)?,
      std::vec![crate::common::name("key")?, crate::common::name("text")?],
    ),
  );
  let mut body = std::vec![crate::common::set_global("report", report)?];
  body.extend(program.body().iter().cloned());
  std::result::Result::Ok(body)
}

#[test]
fn the_typed_dynamic_import_is_served_its_stub_and_rejects_without_one()
-> std::result::Result<(), Failure> {
  // Test: a classic script built with `Block::dynamic_import` of the constant `./values.js` reports `loaded` from its
  // fulfilment handler when the stub is declared, and `refused` from its rejection handler when it is not.
  // Justification: the typed builder is the consumer's door to `import()`; its promise must settle as the loader
  // does, so a refused load reaches the program's own handler rather than escaping.
  let report = typewright::rust::foreign_global::ForeignGlobal::<
    typewright::rust::fn2::Fn2<
      typewright::rust::ts_string::TsString,
      typewright::rust::ts_string::TsString,
      typewright::rust::ts_void::TsVoid,
    >,
    typewright::rust::in_page::InPage,
  >::function2("report")?;
  let program = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    |b| {
      let loading =
        b.dynamic_import(
          typewright::domain::ts_module::import_specifier::ImportSpecifier::literal::<
            ValuesSpecifier,
          >(),
        )?;
      let loaded = b.void_arrow1::<typewright::rust::unknown::Unknown, _>("module", |b, _| {
        let key = b.string("load");
        let text = b.string("loaded");
        let call = b.foreign_call2(&report, &key, &text)?;
        b.run(&call)
      })?;
      let refused = b.void_arrow(|b| {
        let key = b.string("load");
        let text = b.string("refused");
        let call = b.foreign_call2(&report, &key, &text)?;
        b.run(&call)
      })?;
      b.run(&loading.then(&loaded)?.catch(&refused)?)
    },
  )?;
  let mut served = crate::common::session(reported(program.module())?, std::vec![], &["load"])?;
  served.stub_modules = std::vec![stub(
    typewright::examples::es_module_pair::VALUES_SPECIFIER,
    &typewright::examples::es_module_pair::values()?
  )];
  let served = typewright_boa::run_session::run_session(&served)?;
  std::assert_eq!(json_at(&served, 0)?, serde_json::json!("loaded"));
  let refused = crate::common::session(reported(program.module())?, std::vec![], &["load"])?;
  let refused = typewright_boa::run_session::run_session(&refused)?;
  std::assert_eq!(json_at(&refused, 0)?, serde_json::json!("refused"));
  std::result::Result::Ok(())
}

#[test]
fn the_extension_storage_writes_json_built_from_typed_parts_and_a_proto_key_stays_a_property()
-> std::result::Result<(), Failure> {
  // Test: run after a stand-in `chrome` and a `report` that publishes, the extension storage example reports the
  // toggle under its computed key, the activation record under its own, `{"__proto__":true}`, every listed key
  // denied, the content script record, and the number 42; the stand-in saw one permission request carrying the
  // origins and `debugger`.
  // Justification: a computed key defines an own property, so `__proto__` is stringified as a key; had the literal
  // set the prototype, `JSON.stringify` would give `{}`. Each other value is read back as the JSON the consumer
  // stores.
  let program = typewright::examples::extension_storage::program()?;
  let mut body = std::vec![crate::common::set_global("chrome", chrome_stand_in()?)?];
  body.extend(reported(program.module())?);
  let keys = [
    "toggle",
    "activation",
    "proto",
    "denied",
    "scripts",
    "limit",
    "requested",
  ];
  let values = crate::common::values(body, &keys)?;
  std::assert_eq!(
    values[0],
    serde_json::json!("{\"toggle:https://a.test\":true}")
  );
  std::assert_eq!(
    values[1],
    serde_json::json!(
      "{\"page_activation:https://a.test\":{\"workflow_id\":\"wf-1\",\"expires_at_ms\":1700,\"write_class\":\"drive\"}}"
    )
  );
  std::assert_eq!(values[2], serde_json::json!("{\"__proto__\":true}"));
  std::assert_eq!(values[3], serde_json::json!("{\"a\":false,\"b\":false}"));
  std::assert_eq!(
    values[4],
    serde_json::json!(
      "[{\"id\":\"stc-a\",\"matches\":[\"https://a.test/*\"],\"js\":[\"content.js\"],\"runAt\":\"document_idle\"}]"
    )
  );
  std::assert_eq!(values[5], serde_json::json!("42"));
  std::assert_eq!(
    values[6],
    serde_json::json!("{\"origins\":[\"https://a.test/*\"],\"permissions\":[\"debugger\"]}")
  );
  std::result::Result::Ok(())
}

/// The shim stub: `default` returns a resolved promise, and each string export joins its arguments; `row` is left out when `row` is
/// `None`, and is the number 1 when it is `Some(false)`.
fn shim_stub(
  row: std::option::Option<bool>,
) -> std::result::Result<typewright::domain::ts_module::module::TsModule, Failure> {
  type Expr = typewright::domain::ts_module::expr::Expr;
  type Item = typewright::domain::ts_module::module_item::ModuleItem;
  let param =
    |name: &str| -> std::result::Result<typewright::domain::ts_module::binding::Binding, Failure> {
      std::result::Result::Ok(typewright::domain::ts_module::binding::Binding::untyped(
        crate::common::ident(name)?,
      ))
    };
  let join = |parts: std::vec::Vec<Expr>| {
    parts
      .into_iter()
      .reduce(|left, right| {
        Expr::binary(
          typewright::domain::ts_module::binary_op::BinaryOp::Add,
          Expr::binary(
            typewright::domain::ts_module::binary_op::BinaryOp::Add,
            left,
            Expr::string("|"),
          ),
          right,
        )
      })
      .unwrap_or(Expr::string(""))
  };
  let export = |name: &str, init: Expr| -> std::result::Result<Item, Failure> {
    std::result::Result::Ok(Item::ExportConst {
      binding: typewright::domain::ts_module::binding::Binding::untyped(crate::common::ident(
        name,
      )?),
      init,
    })
  };
  let mut items = std::vec![
    Item::ExportDefault(Expr::value_arrow(
      std::vec![param("url")?],
      std::option::Option::None,
      crate::common::call(
        crate::common::name("Promise")?,
        "resolve",
        std::vec![crate::common::name("url")?]
      )?,
    )),
    export(
      "version",
      Expr::value_arrow(std::vec![], std::option::Option::None, Expr::string("1.0"))
    )?,
  ];
  for (name, prefix) in [
    ("origin_key", "key:"),
    ("site_label", "label:"),
    ("site_title", "title:"),
  ] {
    items.push(export(
      name,
      Expr::value_arrow(
        std::vec![param("a")?],
        std::option::Option::None,
        Expr::binary(
          typewright::domain::ts_module::binary_op::BinaryOp::Add,
          Expr::string(prefix),
          crate::common::name("a")?,
        ),
      ),
    )?);
  }
  let three = |name: &str| -> std::result::Result<Item, Failure> {
    export(
      name,
      Expr::value_arrow(
        std::vec![param("a")?, param("b")?, param("c")?],
        std::option::Option::None,
        join(std::vec![
          crate::common::name("a")?,
          crate::common::name("b")?,
          crate::common::name("c")?
        ]),
      ),
    )
  };
  items.push(three("summarize")?);
  items.push(three("compose")?);
  match row {
    std::option::Option::Some(true) => items.push(three("row")?),
    std::option::Option::Some(false) => items.push(export("row", Expr::number(1.0))?),
    std::option::Option::None => {}
  }
  std::result::Result::Ok(typewright::domain::ts_module::module::TsModule::module(
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    items,
  ))
}

/// The popup's module calls run with `stub` served as `./wasm/shim.js`, reading `keys`.
fn module_session(
  stub_module: typewright::domain::ts_module::module::TsModule,
  keys: &[&str],
) -> std::result::Result<Outcome, Failure> {
  let program = typewright::examples::extension_popup::module_calls()?;
  let mut session = crate::common::session(reported(program.module())?, std::vec![], keys)?;
  session.stub_modules = std::vec![stub("./wasm/shim.js", &stub_module)];
  std::result::Result::Ok(typewright_boa::run_session::run_session(&session)?)
}

#[test]
fn the_popup_module_calls_go_through_a_shim_that_keeps_its_contract()
-> std::result::Result<(), Failure> {
  // Test: with a shim stub exporting every function the contract lists, `default` is awaited and each export is
  // called with its arguments: the version, the three one-argument labels, the two three-argument joins, and `row`
  // with a string and with `null`; nothing reports `refused`.
  // Justification: the narrowed namespace must call the module's own functions with the declared arguments in order,
  // and a `string | null` parameter must pass `null` through, not a sentinel.
  let keys = [
    "version", "key", "label", "title", "summary", "composed", "row", "bare",
  ];
  let outcome = module_session(shim_stub(std::option::Option::Some(true))?, &keys)?;
  let expected = [
    "1.0",
    "key:https://a.test",
    "label:https://a.test",
    "title:https://a.test",
    "https://a.test|on|wf-1",
    "wf-1|https://a.test|on",
    "https://a.test|wf-1|on",
    "https://a.test|null|on",
  ];
  for (index, want) in expected.iter().enumerate() {
    std::assert_eq!(
      json_at(&outcome, index)?,
      serde_json::json!(want),
      "{}",
      keys[index]
    );
  }
  std::assert!(outcome.refusals.is_empty(), "{:?}", outcome.refusals);
  std::result::Result::Ok(())
}

#[test]
fn a_shim_missing_an_export_or_exporting_a_non_function_is_refused_into_the_catch()
-> std::result::Result<(), Failure> {
  // Test: a shim stub without `row`, and one whose `row` is the number 1, each make the contract check throw, so the
  // catch reports `refused` and no export is called.
  // Justification: the namespace is narrowed only when every listed export is a function; a check that passed a
  // missing or non-function export would call it, and the call would throw after earlier calls had run.
  for row in [std::option::Option::None, std::option::Option::Some(false)] {
    let outcome = module_session(shim_stub(row)?, &["module", "version"])?;
    std::assert_eq!(
      json_at(&outcome, 0)?,
      serde_json::json!("refused"),
      "{row:?}"
    );
    std::assert!(
      std::matches!(
        outcome.values[1].value,
        typewright::domain::vectors::read_value::ReadValue::Undefined
      ),
      "{row:?}"
    );
  }
  std::result::Result::Ok(())
}

#[test]
fn the_popup_hooks_write_nothing_without_a_hook_object_and_answer_through_one()
-> std::result::Result<(), Failure> {
  // Test: with no `__STC_TEST_HOOK__`, and with one that is a string, the program runs to its end and reports nothing;
  // with an object, the harness reads each of the five entries and calls it: the two grant entries and `onReady`
  // report what they were given, `describeSite` returns `site:` and the origin, and `onRow` joins its three
  // arguments.
  // Justification: the hooks are opt-in: an absent or non-object hook must be a quiet no-op, never a throw; a
  // present one must receive exactly the typed functions, under their names.
  let program = typewright::examples::extension_popup::hook_exports()?;
  for absent in [
    std::option::Option::None,
    std::option::Option::Some(crate::common::text("off")),
  ] {
    let mut body = std::vec::Vec::new();
    if let std::option::Option::Some(value) = absent.clone() {
      body.push(crate::common::set_global("__STC_TEST_HOOK__", value)?);
    }
    body.extend(reported(program.module())?);
    body.push(crate::common::set_global(
      "finished",
      crate::common::text("yes"),
    )?);
    body.push(crate::common::set_global(
      "readType",
      typewright::domain::ts_module::expr::Expr::type_of(crate::common::dot(
        crate::common::name("globalThis")?,
        "ready",
      )?),
    )?);
    let values = crate::common::values(body, &["finished", "readType"])?;
    std::assert_eq!(
      values,
      std::vec![serde_json::json!("yes"), serde_json::json!("undefined")],
      "{absent:?}"
    );
  }
  let hook = || crate::common::name("__STC_TEST_HOOK__");
  let entry = |name: &str, args: std::vec::Vec<typewright::domain::ts_module::expr::Expr>| {
    crate::common::call(hook()?, name, args)
  };
  let mut body = std::vec![crate::common::set_global(
    "__STC_TEST_HOOK__",
    typewright::domain::ts_module::expr::Expr::object(std::vec::Vec::new())?
  )?];
  body.extend(reported(program.module())?);
  body.push(crate::common::run(entry(
    "onGrantGranted",
    std::vec![crate::common::text("https://a.test")],
  )?));
  body.push(crate::common::run(entry(
    "onGrantDenied",
    std::vec![crate::common::text("https://b.test")],
  )?));
  body.push(crate::common::run(entry("onReady", std::vec::Vec::new())?));
  body.push(crate::common::set_global(
    "described",
    entry(
      "describeSite",
      std::vec![crate::common::text("https://a.test")],
    )?,
  )?);
  body.push(crate::common::run(entry(
    "onRow",
    std::vec![
      crate::common::text("https://a.test"),
      crate::common::text("wf-1"),
      crate::common::text("on")
    ],
  )?));
  let values = crate::common::values(body, &["granted", "denied", "ready", "described", "row"])?;
  std::assert_eq!(
    values,
    std::vec![
      serde_json::json!("https://a.test"),
      serde_json::json!("https://b.test"),
      serde_json::json!("yes"),
      serde_json::json!("site:https://a.test"),
      serde_json::json!("https://a.test|wf-1|on"),
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn the_site_key_replaces_each_code_unit_outside_ascii_letters_and_digits_with_a_dash()
-> std::result::Result<(), Failure> {
  // Test: `https://a.b:8080` gives `stc-non-catalog-https---a-b-8080`; `é😀` (one code unit, then two) gives three
  // dashes; the empty origin gives the prefix alone.
  // Justification: the id is stored in users' profiles, so every code unit outside `a-zA-Z0-9` must become exactly
  // one `-`, and the replacement must stay literal.
  let program = typewright::examples::extension_popup::site_key()?;
  for (origin, key) in [
    ("https://a.b:8080", "stc-non-catalog-https---a-b-8080"),
    ("\u{e9}\u{1f600}", "stc-non-catalog----"),
    ("", "stc-non-catalog-"),
  ] {
    let mut body = std::vec![crate::common::set_global(
      "siteOrigin",
      crate::common::text(origin)
    )?];
    body.extend(reported(program.module())?);
    let values = crate::common::values(body, &["key"])?;
    std::assert_eq!(values, std::vec![serde_json::json!(key)], "{origin:?}");
  }
  std::result::Result::Ok(())
}

#[test]
fn the_verb_dispatch_runs_a_listed_verb_and_returns_on_any_other_string()
-> std::result::Result<(), Failure> {
  // Test: `toggle` reaches its arm and reports `toggled`; `Toggle`, `jump` and `__proto__` each return at the guard,
  // so nothing is reported: the `verb` set before the run is still `unset`, and nothing threw.
  // Justification: the guard is the only door from a run-time string to the literal set; a string of another case,
  // an unlisted one, or a prototype key must never reach an arm.
  let program = typewright::examples::extension_popup::verb_dispatch()?;
  let mut body = std::vec![crate::common::set_global(
    "requestedVerb",
    crate::common::text("toggle")
  )?];
  body.extend(reported(program.module())?);
  std::assert_eq!(
    crate::common::values(body, &["verb"])?,
    std::vec![serde_json::json!("toggled")]
  );
  for refused in ["Toggle", "jump", "__proto__"] {
    let mut body = std::vec![
      crate::common::set_global("requestedVerb", crate::common::text(refused))?,
      crate::common::set_global("verb", crate::common::text("unset"))?,
    ];
    body.extend(reported(program.module())?);
    let values = crate::common::values(body, &["verb"])?;
    std::assert_eq!(values, std::vec![serde_json::json!("unset")], "{refused}");
  }
  std::result::Result::Ok(())
}

/// `base + tail`: a specifier the script computes, when it runs, from the global `base`.
fn joined_specifier(
  tail: &str,
) -> std::result::Result<typewright::domain::ts_module::expr::Expr, Failure> {
  std::result::Result::Ok(crate::common::Expr::binary(
    typewright::domain::ts_module::binary_op::BinaryOp::Add,
    crate::common::name("base")?,
    crate::common::text(tail),
  ))
}

/// A session that publishes `base` first, then awaits the import of `base + tail`.
fn computed_import_session(
  base: &str,
  tail: &str,
  stubs: std::vec::Vec<typewright::domain::vectors::stub_module::StubModule>,
) -> std::result::Result<typewright::domain::vectors::script_session::ScriptSession, Failure> {
  import_session(
    std::vec![crate::common::set_global(
      "base",
      crate::common::text(base)
    )?],
    crate::common::Expr::dynamic_import_computed(joined_specifier(tail)?),
    stubs,
  )
}

/// The `./values.js` stub, declared for `specifier`.
fn values_stub_at(
  specifier: &str,
) -> std::result::Result<typewright::domain::vectors::stub_module::StubModule, Failure> {
  std::result::Result::Ok(stub(
    specifier,
    &typewright::examples::es_module_pair::values()?,
  ))
}

/// The JavaScript of the script a session runs, which the generator printed.
fn printed_js(
  session: &typewright::domain::vectors::script_session::ScriptSession,
) -> std::result::Result<std::string::String, Failure> {
  match &session.artifact {
    typewright::domain::vectors::script_source::ScriptSource::Generated(artifact) => {
      std::result::Result::Ok(std::string::String::from(artifact.js()))
    }
    typewright::domain::vectors::script_source::ScriptSource::Legacy { .. } => {
      std::result::Result::Err(Failure::from("the script under test is not generated"))
    }
  }
}

#[test]
fn a_computed_specifier_is_served_by_what_it_evaluates_to_and_refused_into_the_catch_otherwise()
-> std::result::Result<(), Failure> {
  // Test: with `base` published as `./`, the import of `base + 'values.js'` asks the loader for `./values.js`, is
  // served the stub and publishes its `answer`, 42, though the printed script never spells `./values.js`; with
  // `base` published as `./elsewhere/` and the same stub declared, the same import asks for `./elsewhere/values.js`,
  // is refused and recorded, its promise rejects, and the catch publishes `caught`.
  // Justification: the specifier is an expression the program evaluates when it runs, so the loader must see the
  // string it evaluated to, never a constant the printer wrote; a consumer degrades on a failed load, so a
  // rejection that escaped the catch would fail the session.
  let specifier = typewright::examples::es_module_pair::VALUES_SPECIFIER;
  let served_session =
    computed_import_session("./", "values.js", std::vec![values_stub_at(specifier)?])?;
  std::assert!(!printed_js(&served_session)?.contains(specifier));
  let served = typewright_boa::run_session::run_session(&served_session)?;
  std::assert_eq!(json_at(&served, 0)?, serde_json::json!(42));
  std::assert_eq!(served.requested_specifiers, std::vec![specifier]);
  std::assert!(served.refusals.is_empty(), "{:?}", served.refusals);
  let refused = typewright_boa::run_session::run_session(&computed_import_session(
    "./elsewhere/",
    "values.js",
    std::vec![values_stub_at(specifier)?],
  )?)?;
  std::assert_eq!(json_at(&refused, 0)?, serde_json::json!("caught"));
  std::assert_eq!(
    refused.requested_specifiers,
    std::vec!["./elsewhere/values.js"]
  );
  std::assert_eq!(
    refused.refusals,
    std::vec![
      typewright::domain::vectors::refusal::Refusal::UnknownSpecifier {
        specifier: std::string::String::from("./elsewhere/values.js")
      }
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn one_computed_import_run_twice_asks_for_what_its_specifier_holds_each_time()
-> std::result::Result<(), Failure> {
  // Test: one script publishes `base` as `./`, calls `load()`, publishes `base` as `./elsewhere/` and calls `load()`
  // again; the one printed import of `base + 'values.js'` asks the loader for `./values.js` and then for
  // `./elsewhere/values.js`, in that order, and only the second is refused.
  // Justification: the same expression, evaluated twice in one program, must reach the loader with the value it
  // holds at each call; a specifier fixed when the program was printed, or read once, would ask twice for one path.
  let body = std::vec![
    crate::common::set_global("base", crate::common::text("./"))?,
    crate::common::bind(
      "load",
      load_arrow(crate::common::Expr::dynamic_import_computed(
        joined_specifier("values.js")?
      ))?,
    )?,
    run_load()?,
    crate::common::set_global("base", crate::common::text("./elsewhere/"))?,
    run_load()?,
  ];
  let mut session = crate::common::session(body, std::vec![], &["answer"])?;
  session.stub_modules = std::vec![values_stub_at(
    typewright::examples::es_module_pair::VALUES_SPECIFIER
  )?];
  let outcome = typewright_boa::run_session::run_session(&session)?;
  std::assert_eq!(
    outcome.requested_specifiers,
    std::vec!["./values.js", "./elsewhere/values.js"]
  );
  std::assert_eq!(
    outcome.refusals,
    std::vec![
      typewright::domain::vectors::refusal::Refusal::UnknownSpecifier {
        specifier: std::string::String::from("./elsewhere/values.js")
      }
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_computed_specifier_holding_quotes_and_a_script_close_reaches_the_loader_as_written()
-> std::result::Result<(), Failure> {
  // Test: the import of `base + 'it\'s "q" </script>.js'`, `base` published as `./`, asks the loader for exactly
  // `./it's "q" </script>.js` and is served the stub declared for it (42); the printed script holds the text only
  // as the one encoder writes it (`it\'s`, `\u003c/script>`), never a raw `</script`.
  // Justification: a string in a run-time specifier reaches the output through the one encoder like every string,
  // so it can neither end the literal nor close an enclosing script element, and it must still evaluate to exactly
  // the text the model holds, or the loader would ask for another module.
  let tail = "it's \"q\" </script>.js";
  let specifier = std::format!("./{tail}");
  let session = computed_import_session("./", tail, std::vec![values_stub_at(&specifier)?])?;
  let js = printed_js(&session)?;
  std::assert!(!js.contains("</script"), "{js}");
  std::assert!(js.contains("'it\\'s \"q\" \\u003c/script>.js'"), "{js}");
  let outcome = typewright_boa::run_session::run_session(&session)?;
  std::assert_eq!(json_at(&outcome, 0)?, serde_json::json!(42));
  std::assert_eq!(outcome.requested_specifiers, std::vec![specifier]);
  std::assert!(outcome.refusals.is_empty(), "{:?}", outcome.refusals);
  std::result::Result::Ok(())
}

#[test]
fn a_computed_specifier_that_throws_is_caught_before_any_module_is_asked_for()
-> std::result::Result<(), Failure> {
  // Test: with no `base` published, evaluating `base + 'values.js'` throws inside the try, the catch publishes
  // `caught`, and the loader is asked for nothing, though a stub for `./values.js` is declared.
  // Justification: the specifier is evaluated when the import runs, before any module is requested, so a failure
  // to compute it is the program's own error, caught where the program catches it, and never a request.
  let outcome = typewright_boa::run_session::run_session(&import_session(
    std::vec![],
    crate::common::Expr::dynamic_import_computed(joined_specifier("values.js")?),
    std::vec![values_stub_at(
      typewright::examples::es_module_pair::VALUES_SPECIFIER
    )?],
  )?)?;
  std::assert_eq!(json_at(&outcome, 0)?, serde_json::json!("caught"));
  std::assert!(outcome.requested_specifiers.is_empty());
  std::result::Result::Ok(())
}

#[test]
fn calls_of_two_to_five_arguments_reach_each_parameter_in_order() -> std::result::Result<(), Failure>
{
  // Test: `examples::fn_calls`, run after a `report` that publishes, reports `ab` from the joining arrow of two
  // strings called with `'a'` and `'b'`, and `xyz`, `wxyz` and `vwxyz` from the arrows of three, four and five strings
  // that report their arguments joined in order.
  // Justification: each letter can reach only the parameter in its own place, so an argument dropped, repeated or
  // moved, or a two-argument result not given back, would report another text.
  let values = crate::common::values(
    reported(typewright::examples::fn_calls::program()?.module())?,
    &["two", "three", "four", "five"],
  )?;
  std::assert_eq!(
    values,
    std::vec![
      serde_json::json!("ab"),
      serde_json::json!("xyz"),
      serde_json::json!("wxyz"),
      serde_json::json!("vwxyz")
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_negation_runs_as_the_other_boolean_of_its_whole_operand() -> std::result::Result<(), Failure> {
  // Test: `examples::negation`, with `yes` true and `no` false, reports `!yes` as `false`, `!(yes && no)` as `true`,
  // `!(no || yes)` as `false` and `!!no` as `false`.
  // Justification: the values are the language's: a group dropped from `!(yes && no)` would run `!yes && no`, `false`,
  // and from `!(no || yes)` would run `!no || yes`, `true`, so the engine shows the group was kept.
  let values = crate::common::values(
    reported(typewright::examples::negation::program()?.module())?,
    &["plain", "both", "either", "twice"],
  )?;
  std::assert_eq!(
    values,
    std::vec![
      serde_json::json!("false"),
      serde_json::json!("true"),
      serde_json::json!("false"),
      serde_json::json!("false")
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_runtime_port_passes_through_an_arrow_and_a_map_to_its_post() -> std::result::Result<(), Failure>
{
  // Test: `examples::port_map`, run after the stand-in `chrome`, hands the port it opens to an arrow that keeps it in a
  // map, reads it back and posts `'ready'`: the stand-in port records `"ready"` as posted.
  // Justification: the post reaches the stand-in only if the very port `connect` gave went through the arrow's
  // parameter into the map and back out under the same key.
  let mut body = std::vec![crate::common::set_global("chrome", chrome_stand_in()?)?];
  body.extend(
    typewright::examples::port_map::program()?
      .module()
      .body()
      .iter()
      .cloned(),
  );
  let values = crate::common::values(body, &["posted"])?;
  std::assert_eq!(values, std::vec![serde_json::json!("\"ready\"")]);
  std::result::Result::Ok(())
}

/// `examples::toggle_read` of the key `prefix + origin`, run after a stand-in `chrome` whose `storage.local.get`
/// resolves to `JSON.parse(stored)`, a `report` that publishes, and `seen` and `enabled` published as `unset`: what it
/// reports under `seen` and `enabled`, in that order.
fn toggle_values(
  prefix: &str,
  origin: &str,
  stored: &str,
) -> std::result::Result<std::vec::Vec<serde_json::Value>, Failure> {
  type Expr = typewright::domain::ts_module::expr::Expr;
  let parsed = crate::common::call(
    crate::common::name("JSON")?,
    "parse",
    std::vec![crate::common::text(stored)],
  )?;
  let resolved = crate::common::call(
    crate::common::name("Promise")?,
    "resolve",
    std::vec![parsed],
  )?;
  let get = Expr::value_arrow(
    std::vec![typewright::domain::ts_module::binding::Binding::untyped(
      crate::common::ident("keys")?
    )],
    std::option::Option::None,
    resolved,
  );
  let local = Expr::object(std::vec![("get", get)])?;
  let chrome = Expr::object(std::vec![(
    "storage",
    Expr::object(std::vec![("local", local)])?
  )])?;
  let mut body = std::vec![
    crate::common::set_global("chrome", chrome)?,
    crate::common::set_global("seen", crate::common::text("unset"))?,
    crate::common::set_global("enabled", crate::common::text("unset"))?,
  ];
  body.extend(reported(
    typewright::examples::toggle_read::program(prefix, origin)?.module(),
  )?);
  crate::common::values(body, &["seen", "enabled"])
}

#[test]
fn a_toggle_read_by_a_computed_key_reports_a_stored_boolean_and_returns_on_anything_else()
-> std::result::Result<(), Failure> {
  // Test: the toggle at `stc.toggle.https://a.test` stored `true` reports `true` and stored `false` reports `false`;
  // a missing key reads `null`, a stored string `"true"` reads as that string, and the key `__proto__` (`'__pro' +
  // 'to__'`) and the key `constructor` each read `null`; each of those four returns early, leaving `enabled` unset.
  // Justification: the key is computed at run time, so only the own-property test stands between it and the stored
  // object's prototype: without it `__proto__` would read `Object.prototype` (`{}`) and `constructor` the `Object`
  // function (which `JSON.stringify` cannot write); and only a boolean may pass the guard, `"true"` included as text.
  let toggle = "{\"stc.toggle.https://a.test\": true}";
  for (label, prefix, origin, stored, seen, enabled) in [
    (
      "true",
      "stc.toggle.",
      "https://a.test",
      toggle,
      "true",
      "true",
    ),
    (
      "false",
      "stc.toggle.",
      "https://a.test",
      "{\"stc.toggle.https://a.test\": false}",
      "false",
      "false",
    ),
    (
      "missing",
      "stc.toggle.",
      "https://b.test",
      toggle,
      "null",
      "unset",
    ),
    (
      "not a boolean",
      "stc.toggle.",
      "https://a.test",
      "{\"stc.toggle.https://a.test\": \"true\"}",
      "\"true\"",
      "unset",
    ),
    ("__proto__", "__pro", "to__", toggle, "null", "unset"),
    ("constructor", "constru", "ctor", toggle, "null", "unset"),
  ] {
    std::assert_eq!(
      toggle_values(prefix, origin, stored)?,
      std::vec![serde_json::json!(seen), serde_json::json!(enabled)],
      "{label}"
    );
  }
  std::result::Result::Ok(())
}

#[test]
fn the_typed_storage_change_listener_gets_the_changes_as_json_and_the_area_from_the_stand_in_chrome()
-> std::result::Result<(), Failure> {
  // Test: the storage program of `tests/suite/typed_content_text.rs`, built here through the same typed-layer calls
  // and pinned to the same JavaScript, run after the stand-in `chrome` and a `report` that publishes, reports the
  // changes the stand-in delivers as the JSON text `{"grant":{"oldValue":false,"newValue":true},"gone":{"oldValue":[1]}}`
  // and the area as `sync`.
  // Justification: the listener is registered on `chrome.storage.onChanged` and gets the changes first and the area
  // second; a door that registered on another event, swapped the two parameters or dropped the listener would report
  // something else or nothing; and the changes are JSON data, so `JSON.stringify` gives them back whole, a key whose
  // old or new value is absent without that member.
  let report = typewright::rust::foreign_global::ForeignGlobal::<
    typewright::rust::fn2::Fn2<
      typewright::rust::ts_string::TsString,
      typewright::rust::ts_string::TsString,
      typewright::rust::ts_void::TsVoid,
    >,
    typewright::rust::in_content_script::InContentScript,
  >::function2("report")?;
  let program = typewright::rust::script::Script::content_script_iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let listener = b.void_arrow2::<
        typewright::rust::json_value::JsonValue,
        typewright::rust::ts_string::TsString,
        _,
      >(["changes", "area"], |b, changes, area| {
        let text = b.json_stringify(changes)?;
        let key = b.string("changes");
        let call = b.foreign_call2(&report, &key, &text)?;
        b.run(&call)?;
        let key = b.string("area");
        let call = b.foreign_call2(&report, &key, area)?;
        b.run(&call)
      })?;
      let call = b.storage_on_changed(&listener)?;
      b.run(&call)
    },
  )?;
  std::assert_eq!(
    typewright::domain::compile_native::compile_native(program.module()).js(),
    "(function () {\n  chrome.storage.onChanged.addListener((changes, area) => {\n    report('changes', JSON.stringify(changes));\n    report('area', area);\n  });\n})();\n"
  );
  let mut body = std::vec![crate::common::set_global("chrome", chrome_stand_in()?)?];
  body.extend(reported(program.module())?);
  let values = crate::common::values(body, &["changes", "area"])?;
  std::assert_eq!(
    values,
    std::vec![
      serde_json::json!(
        "{\"grant\":{\"oldValue\":false,\"newValue\":true},\"gone\":{\"oldValue\":[1]}}"
      ),
      serde_json::json!("sync"),
    ]
  );
  std::result::Result::Ok(())
}
