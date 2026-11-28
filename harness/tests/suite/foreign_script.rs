//! The runtime boundary of a consumer global and a constant external script.
//!
//! Revision History
//! - 2026-11-28T21:11:18Z @AI(PRD-875-EXT CRIT-1, on Scott's ruling "we NEVER hardcord a vendor into typewright"): NEW. Execute the loader, its URL rule and a supplied global.

type Failure = Box<dyn std::error::Error>;
type Expr = typewright::domain::ts_module::expr::Expr;
type Stmt = typewright::domain::ts_module::stmt::Stmt;
type Module = typewright::domain::ts_module::module::TsModule;
type Session = typewright_boa::kit::session_builder::SessionBuilder;
type Kickoff = typewright::domain::vectors::kickoff::Kickoff;
const KIND: typewright::domain::artifact::script_kind::ScriptKind =
  typewright::domain::artifact::script_kind::ScriptKind::Classic;
const STYLE: typewright::domain::ts_module::print_style::PrintStyle =
  typewright::domain::ts_module::print_style::PrintStyle::SingleQuote;

struct Source;
impl typewright::rust::script_url::ScriptUrl for Source {
  const URL: &'static str = "https://scripts.example/v1/sdk.js";
}

fn program() -> Result<Module, Failure> {
  type F = typewright::rust::fn1::Fn1<
    typewright::rust::ts_string::TsString,
    typewright::rust::ts_void::TsVoid,
  >;
  let global = typewright::rust::foreign_global::ForeignGlobal::<F>::function(
    "Widget",
    &[typewright::domain::environment::target_environment::Environment::Page],
  )?;
  Ok(typewright::rust::script::Script::iife(KIND, STYLE, |b| {
    let call = b.foreign_call(&global, &b.string("before load"))?;
    b.run(&call)?;
    let ready = b.void_arrow(|b| {
      let call = b.foreign_call(&global, &b.string("loaded"))?;
      b.run(&call)
    })?;
    b.load_script::<Source>(&ready)
  })?)
}

fn fixture(factory: bool) -> Result<Module, Failure> {
  let name = crate::common::name;
  let dot = crate::common::dot;
  let param = |name| -> Result<_, Failure> {
    Ok(typewright::domain::ts_module::binding::Binding::untyped(
      crate::common::ident(name)?,
    ))
  };
  let widget = Expr::arrow(
    vec![param("value")?],
    None,
    vec![crate::common::set_global("observed", name("value")?)?],
  );
  let script = crate::common::call(
    name("document")?,
    "querySelector",
    vec![Expr::string("script")],
  )?;
  let mut setup = vec![
    crate::common::set_global("Widget", widget)?,
    crate::common::set_global(
      "probe",
      crate::common::thunk(vec![crate::common::set_global(
        "source",
        dot(script, "src")?,
      )?]),
    )?,
  ];
  if factory {
    // A test double returns a distinguishable object so the read proves which value reached src.
    let rule = dot(name("rules")?, "createScriptURL")?;
    let wrap = Expr::value_arrow(
      vec![param("input")?],
      None,
      Expr::object(vec![(
        "checked",
        Expr::call(rule.clone(), vec![name("input")?]),
      )])?,
    );
    let create = Expr::arrow(
      vec![param("policyName")?, param("rules")?],
      None,
      vec![
        crate::common::set_global("requestedPolicy", name("policyName")?)?,
        crate::common::set_global("checkSource", rule)?,
        Stmt::Return(Some(Expr::object(vec![("createScriptURL", wrap)])?)),
      ],
    );
    setup.push(crate::common::set_global(
      "trustedTypes",
      Expr::object(vec![("createPolicy", create)])?,
    )?);
  }
  Ok(Module::iife(KIND, STYLE, setup))
}

#[test]
fn the_attached_script_holds_the_constant_or_the_policy_result() -> Result<(), Failure> {
  // Test: a preinstalled foreign function receives its argument, and the attached node holds the policy result or literal.
  // Justification: Boa can inspect the live DOM and execute the policy rule while a browser supplies the actual network load.
  let url = <Source as typewright::rust::script_url::ScriptUrl>::URL;
  for factory in [false, true] {
    let session = Session::module(&program()?)
      .prelude(&fixture(factory)?)
      .kickoff(crate::common::example_pages::probe_kickoff()?)
      .reads(&["observed", "source"]);
    let (session, expected) = if factory {
      (
        session.read("requestedPolicy"),
        vec![
          serde_json::json!("before load"),
          serde_json::json!({"checked":url}),
          serde_json::json!("typewright-script-url"),
        ],
      )
    } else {
      (
        session,
        vec![serde_json::json!("before load"), serde_json::json!(url)],
      )
    };
    assert_eq!(
      typewright_boa::kit::read_values::read_values(&session.build()?)?,
      expected
    );
  }
  let refused = Session::module(&program()?)
    .prelude(&fixture(true)?)
    .kickoff(Kickoff::Call {
      path: crate::common::path("checkSource")?,
      args: vec![serde_json::json!("https://elsewhere.example/other.js")],
    })
    .build()?;
  assert!(
    typewright_boa::kit::refusal_of::refusal_of(&refused)?
      .to_string()
      .contains("Undeclared script URL")
  );
  Ok(())
}

#[test]
fn a_csp_policy_refusal_stops_the_loader() -> Result<(), Failure> {
  // Test: the host's HTML-only CSP refuses the script-URL policy and the failure reaches the caller.
  // Justification: a denied policy must never downgrade to a plain-string assignment.
  let host = typewright::domain::vectors::host::host_fixture::HostFixture::empty(
    typewright::domain::vectors::host::host_location::HostLocation::new(
      typewright_boa::kit::session_builder::DEFAULT_LOCATION,
    )?,
  )
  .with_trusted_types(
    typewright::domain::vectors::host::trusted_types_host::TrustedTypesHost::Enforcing,
  );
  let session = Session::module(&program()?)
    .prelude(&fixture(false)?)
    .host(host)
    .build()?;
  let error = typewright_boa::kit::refusal_of::refusal_of(&session)?;
  assert!(
    error
      .to_string()
      .contains("the policy \"typewright-script-url\" is disallowed"),
    "{error}"
  );
  Ok(())
}
