//! ES modules and stub modules through the one Boa harness.
//!
//! Every script is a `TsModule` the generator printed: the shared `es_module_pair` specimen, or a variant
//! built from the same `ModuleItem` forms. Nothing here is hand-written JavaScript. The programs that must
//! FAIL (an unparsable stub, a name the stub does not export, a throw) are built from states the model
//! represents but the language rejects (a duplicate `export const`, an import of a missing name, `null.x`),
//! so the failure paths are exercised by generated text too.
//!
//! Revision History
//! - 2026-10-23T19:50:00Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-10-24T23:10:00Z @AI(PRD-875-EXT P1): moved into the one `suite` test binary (one Boa link instead of twelve); `mod common;` and the `extern crate` markers live in `suite/main.rs` and `common::` paths are `crate::common::`. No test and no expected value changed.
//! - 2026-11-15T06:20:00Z @AI(PRD-875-EXT TW-11 L9): `a_default_export_is_read_by_a_default_import_and_through_the_namespace`.
//! - 2026-11-20T19:26:22Z @AI(PRD-875-EXT TW-9, on Scott's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).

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
