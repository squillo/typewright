//! The four environments through the one Boa harness (TW-10 E4): each world holds what its environment's profile
//! has and nothing else, and a name outside the profile is refused with the audit's own typed refusal.
//!
//! A session that names its environment runs through `run_environment_session`. A page's and a content script's
//! world is the one `run_session` has always built: the DOM and the whole host. A service worker's and a worker's
//! hold no DOM, no storage and no cookies, and keep the rest (`location`, the timers, `fetch`, `publish`). A script
//! that names a name the capability table files under a capability its environment lacks is refused at the stage it
//! ran (`HarnessError::OutsideProfile`) with the refusal `compile_for_environment` gives the same program, so a
//! program is refused for its environment before it is printed and when it runs, by one rule. A name the profile
//! has that the harness has not bound is still the engine's own failure.
//!
//! Every script is a `TsModule` the generator printed, built from the model by the helpers in `common`.
//!
//! Revision History
//! - 2026-11-20T14:27:01Z @AI(typewright-v1 TW-10 E4, the per-environment world and the typed run-time refusal): NEW.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

type Failure = crate::common::Failure;
type Stmt = crate::common::Stmt;
type Environment = typewright::domain::environment::target_environment::Environment;
type Capability = typewright::domain::environment::capability::Capability;
type Run = std::result::Result<
  typewright::domain::vectors::session_outcome::SessionOutcome,
  typewright_boa::harness_error::HarnessError,
>;

/// Runs `session` in `environment`.
fn run_in(
  environment: Environment,
  session: typewright::domain::vectors::script_session::ScriptSession,
) -> Run {
  typewright_boa::run_environment_session::run_environment_session(
    &typewright::domain::vectors::environment_session::EnvironmentSession {
      environment,
      session,
    },
  )
}

/// Runs `body`, then `kickoffs`, then reads `reads`, in `environment`.
fn run(
  environment: Environment,
  body: std::vec::Vec<Stmt>,
  kickoffs: std::vec::Vec<typewright::domain::vectors::kickoff::Kickoff>,
  reads: &[&str],
) -> std::result::Result<Run, Failure> {
  std::result::Result::Ok(run_in(
    environment,
    crate::common::session(body, kickoffs, reads)?,
  ))
}

/// `publish('<result>', typeof <name>)`.
fn type_of(result: &str, name: &str) -> std::result::Result<Stmt, Failure> {
  crate::common::keep(
    result,
    typewright::domain::ts_module::expr::Expr::type_of(crate::common::name(name)?),
  )
}

/// The refusal at `stage` for `name`, filed under `capability`, which `environment` lacks.
fn refused(
  stage: &str,
  environment: Environment,
  capability: Capability,
  name: &str,
) -> typewright_boa::harness_error::HarnessError {
  typewright_boa::harness_error::HarnessError::OutsideProfile {
    stage: std::string::String::from(stage),
    refusal: typewright::domain::environment::environment_refusal::EnvironmentRefusal::Global {
      environment,
      capability,
      name: std::string::String::from(name),
    },
  }
}

/// The JSON value of each read in `outcome`, in order; `undefined` is refused.
fn json_values(
  outcome: &typewright::domain::vectors::session_outcome::SessionOutcome,
) -> std::result::Result<std::vec::Vec<serde_json::Value>, Failure> {
  outcome
    .values
    .iter()
    .map(|row| match &row.value {
      typewright::domain::vectors::read_value::ReadValue::Json(value) => {
        std::result::Result::Ok(value.clone())
      }
      typewright::domain::vectors::read_value::ReadValue::Undefined => std::result::Result::Err(
        Failure::from(std::format!("`{}` read as undefined", row.path)),
      ),
    })
    .collect()
}

#[test]
fn each_environment_refuses_a_name_outside_its_profile_as_the_audit_refuses_it()
-> std::result::Result<(), Failure> {
  // Test: `chrome` in a page, a free `executeScript` in a content script, `document` in a service worker and
  // `document` and `chrome` in a worker each end the run in `OutsideProfile` at the `artifact` stage, naming the
  // environment, the capability the name is filed under and the name; and the refusal is exactly the one
  // `compile_for_environment` gives the same module.
  // Justification: a world holds nothing outside its profile, so each of these is the engine's `ReferenceError`;
  // read raw it would say only that a run failed, not that the program was written for another environment, and
  // the two guards would answer one program two ways.
  let cases = [
    (Environment::Page, "chrome", Capability::ExtensionRuntime),
    (
      Environment::ContentScript,
      "executeScript",
      Capability::ExtensionScripting,
    ),
    (Environment::ServiceWorker, "document", Capability::Dom),
    (Environment::Worker, "document", Capability::Dom),
    (Environment::Worker, "chrome", Capability::ExtensionRuntime),
  ];
  for (environment, name, capability) in cases {
    let body = std::vec![crate::common::run(crate::common::name(name)?)];
    let module = typewright::domain::ts_module::module::TsModule::iife(
      typewright::domain::artifact::script_kind::ScriptKind::Classic,
      typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
      body.clone(),
    );
    let audited = typewright::domain::compile_for_environment::compile_for_environment(
      &module,
      environment,
      &typewright::adapters::chromium_scripting::ChromiumScripting,
    );
    let refusal = match audited {
      std::result::Result::Err(refusal) => refusal,
      other => std::panic!("{environment}: the audit passed `{name}`: {other:?}"),
    };
    let expected = refused("artifact", environment, capability, name);
    std::assert_eq!(
      run(environment, body, std::vec![], &[])?,
      std::result::Result::Err(expected.clone()),
      "{environment}: `{name}`"
    );
    std::assert_eq!(
      expected,
      typewright_boa::harness_error::HarnessError::OutsideProfile {
        stage: std::string::String::from("artifact"),
        refusal,
      },
      "{environment}: `{name}`"
    );
  }
  std::result::Result::Ok(())
}

#[test]
fn a_refusal_names_the_stage_the_name_was_read_at() -> std::result::Result<(), Failure> {
  // Test: a service worker's script that publishes `go = () => { document; }` loads cleanly, and the kickoff that
  // calls `go` ends the run in `OutsideProfile` at `kickoff 0`.
  // Justification: a name is refused where the engine read it, as every other failure names its stage; a refusal
  // that always said `artifact` would send a reader to the wrong step.
  let body = std::vec![crate::common::set_global(
    "go",
    crate::common::thunk(std::vec![crate::common::run(crate::common::name(
      "document"
    )?)]),
  )?];
  let call = typewright::domain::vectors::kickoff::Kickoff::Call {
    path: crate::common::path("go")?,
    args: std::vec![],
  };
  std::assert_eq!(
    run(Environment::ServiceWorker, body, std::vec![call], &[])?,
    std::result::Result::Err(refused(
      "kickoff 0",
      Environment::ServiceWorker,
      Capability::Dom,
      "document"
    ))
  );
  std::result::Result::Ok(())
}

#[test]
fn a_world_holds_the_dom_and_the_windows_state_only_where_the_profile_has_the_dom()
-> std::result::Result<(), Failure> {
  // Test: in each environment the script publishes `typeof` of `document`, `window`, `HTMLElement`,
  // `localStorage`, `sessionStorage`, `setTimeout`, `fetch` and `location`. A page and a content script see the
  // DOM and both storage areas; a service worker and a worker see `undefined` for all five and keep the timers,
  // `fetch` and `location`; and a world without the DOM reports the env it started from.
  // Justification: the world is read from the profile, never decided by the harness, so a name outside it is not
  // installed at all (a browser's worker has none of the five) while everything the profile has stays bound.
  let names = [
    "document",
    "window",
    "HTMLElement",
    "localStorage",
    "sessionStorage",
    "setTimeout",
    "fetch",
    "location",
  ];
  let results: std::vec::Vec<std::string::String> = (0..names.len())
    .map(|index| std::format!("seen{index}"))
    .collect();
  let reads: std::vec::Vec<&str> = results.iter().map(std::string::String::as_str).collect();
  let with_dom = [
    "object", "object", "function", "object", "object", "function", "function", "object",
  ];
  let without = [
    "undefined",
    "undefined",
    "undefined",
    "undefined",
    "undefined",
    "function",
    "function",
    "object",
  ];
  for (environment, expected) in [
    (Environment::Page, with_dom),
    (Environment::ContentScript, with_dom),
    (Environment::ServiceWorker, without),
    (Environment::Worker, without),
  ] {
    let body = names
      .iter()
      .zip(&results)
      .map(|(name, result)| type_of(result, name))
      .collect::<std::result::Result<std::vec::Vec<_>, _>>()?;
    let session = crate::common::session(body, std::vec![], &reads)?;
    let started = session.host.env.clone();
    let outcome = match run_in(environment, session) {
      std::result::Result::Ok(outcome) => outcome,
      std::result::Result::Err(error) => std::panic!("{environment}: {error}"),
    };
    let seen = json_values(&outcome)?;
    std::assert_eq!(
      seen,
      expected.map(|kind| serde_json::json!(kind)),
      "{environment}"
    );
    std::assert_eq!(outcome.host, started.settled(), "{environment}");
  }
  std::result::Result::Ok(())
}

#[test]
fn a_name_the_profile_has_but_the_harness_has_not_bound_stays_the_engines_failure()
-> std::result::Result<(), Failure> {
  // Test: `chrome` in a content script (whose profile has the extension runtime, which this harness does not bind)
  // ends the run in a raw `ScriptFailed` at `artifact` naming `chrome`, not in `OutsideProfile`.
  // Justification: a refusal says the program was written for another environment; an API the profile has but the
  // harness has not bound is the harness's gap, and calling it a refusal would blame a correct program.
  match run(
    Environment::ContentScript,
    std::vec![crate::common::run(crate::common::name("chrome")?)],
    std::vec![],
    &[],
  )? {
    std::result::Result::Err(typewright_boa::harness_error::HarnessError::ScriptFailed {
      stage,
      message,
    }) => {
      std::assert_eq!(stage, "artifact");
      std::assert!(message.contains("chrome"), "{message}");
    }
    other => std::panic!("expected a raw ScriptFailed at artifact, got {other:?}"),
  }
  std::result::Result::Ok(())
}

#[test]
fn run_session_is_the_page_world_and_leaves_the_engines_failure_as_it_was()
-> std::result::Result<(), Failure> {
  // Test: a script that writes storage and a cookie, builds an element and publishes `typeof document` gives the
  // same outcome through `run_session` as through `run_environment_session` in a page and in a content script;
  // and `chrome`, refused in a page, is still a raw `ScriptFailed` through `run_session`.
  // Justification: a `ScriptSession` names no environment, so its door must run exactly as it ran before E4,
  // failures included; the page's world is that world, not a second one beside it.
  let mut body = crate::common::element("box", "div", &[])?;
  body.extend([
    crate::common::call_method(
      "localStorage",
      "setItem",
      std::vec![crate::common::text("k"), crate::common::text("v")],
    )?,
    crate::common::put(
      crate::common::name("document")?,
      "cookie",
      crate::common::text("a=1"),
    )?,
    crate::common::on_page("box")?,
    type_of("seen", "document")?,
  ]);
  let session = crate::common::session(body, std::vec![], &["seen"])?;
  let unnamed = typewright_boa::run_session::run_session(&session);
  std::assert!(unnamed.is_ok(), "{unnamed:?}");
  std::assert_eq!(run_in(Environment::Page, session.clone()), unnamed);
  std::assert_eq!(run_in(Environment::ContentScript, session), unnamed);
  let chrome = crate::common::session(
    std::vec![crate::common::run(crate::common::name("chrome")?)],
    std::vec![],
    &[],
  )?;
  match typewright_boa::run_session::run_session(&chrome) {
    std::result::Result::Err(typewright_boa::harness_error::HarnessError::ScriptFailed {
      stage,
      message,
    }) => {
      std::assert_eq!(stage, "artifact");
      std::assert!(message.contains("chrome"), "{message}");
    }
    other => std::panic!("expected a raw ScriptFailed through run_session, got {other:?}"),
  }
  std::result::Result::Ok(())
}

#[test]
fn a_world_without_a_window_refuses_a_session_seeded_with_stored_state_or_cookies()
-> std::result::Result<(), Failure> {
  // Test: a service worker's or a worker's session whose host starts with a `localStorage` entry, a
  // `sessionStorage` entry or a cookie is `Malformed`, naming the environment, before anything runs; the same
  // session in a page runs.
  // Justification: a worker's global scope has no storage and no cookies, so a vector that seeds them declares a
  // state its script can never reach; reporting it back unchanged would pass a vector that tested nothing.
  let entry = typewright::domain::vectors::host::storage_entry::StorageEntry {
    key: std::string::String::from("k"),
    value: std::string::String::from("v"),
  };
  let cookie = typewright::domain::vectors::host::cookie::Cookie::new("a", "1")?;
  let base = crate::common::session(std::vec![], std::vec![], &[])?;
  let mut local = base.clone();
  local.host.env.local_storage.entries.push(entry.clone());
  let mut session_area = base.clone();
  session_area.host.env.session_storage.entries.push(entry);
  let mut jar = base;
  jar.host.env.cookies.cookies.push(cookie);
  for seeded in [local, session_area, jar] {
    for environment in [Environment::ServiceWorker, Environment::Worker] {
      match run_in(environment, seeded.clone()) {
        std::result::Result::Err(typewright_boa::harness_error::HarnessError::Malformed {
          reason,
        }) => {
          std::assert!(reason.contains(environment.name()), "{reason}");
        }
        other => std::panic!("{environment}: expected Malformed, got {other:?}"),
      }
    }
    let page = run_in(Environment::Page, seeded);
    std::assert!(page.is_ok(), "{page:?}");
  }
  std::result::Result::Ok(())
}
