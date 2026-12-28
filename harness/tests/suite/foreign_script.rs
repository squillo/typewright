//! The runtime boundary of a consumer global and a constant external script.
//!
//! Revision History
//! - 2026-11-28T21:11:18Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): NEW. Execute the loader, its URL rule and a supplied global.
//! - 2026-11-29T01:02:50Z @AI(typewright-v1 CRIT-1 integrity, on the owner's ruling "Optional SHA-384 (Recommended)"): a test appended last: a pinned digest and CORS reach the attached script element.
//! - 2026-11-29T17:31:47Z @AI(typewright-v1 foreign function arity, on the owner's ruling "Fn0 to Fn3 (Recommended)"): Execute nullary and ternary foreign functions installed by the host.
//! - 2026-11-29T17:29:18Z @AI(typewright-v1 typed fixes, on the owner's ruling "Predicate takes T | undefined"): Port the review regression.
//! - 2026-12-03T20:33:56Z @AI(typewright-v1 G8, on the owner's ruling "Refuse an all-null array (Recommended)"): Check the numeric guard and array construction contract.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): both sources are declared with `script_url!`, the only implementation of the now sealed `ScriptUrl`; URLs, digest and expected values unchanged.
//! - 2026-12-22T02:29:01Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): every foreign global names its place, `InPage`, in its type (the `Global<T>` aliases fix it), and its constructor takes a name alone; the `page` lists are gone. No expected value changes (census mechanism D).
//! - 2026-12-24T18:00:35Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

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
typewright::script_url! {
  impl ScriptUrl for Source {
    const URL = "https://scripts.example/v1/sdk.js";
  }
}

fn program() -> Result<Module, Failure> {
  type F = typewright::rust::fn1::Fn1<
    typewright::rust::ts_string::TsString,
    typewright::rust::ts_void::TsVoid,
  >;
  let global = typewright::rust::foreign_global::ForeignGlobal::<
    F,
    typewright::rust::in_page::InPage,
  >::function("Widget")?;
  Ok(
    typewright::rust::script::Script::iife(KIND, STYLE, |b| {
      let call = b.foreign_call(&global, &b.string("before load"))?;
      b.run(&call)?;
      let ready = b.void_arrow(|b| {
        let call = b.foreign_call(&global, &b.string("loaded"))?;
        b.run(&call)
      })?;
      b.load_script::<Source>(&ready)
    })?
    .module()
    .clone(),
  )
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

#[test]
fn a_pinned_digest_reaches_the_attached_script_with_cors() -> Result<(), Failure> {
  // Test: the attached element holds the digest as `integrity`, `'anonymous'` as `crossOrigin`, and the URL as `src`.
  // Justification: Boa runs the printed statements against its DOM. It fetches nothing, so a browser's refusal of
  // other bytes is not exercised here; the suite's byte pins and the oracle prove the statement order.
  struct Pinned;
  typewright::script_url! {
    impl ScriptUrl for Pinned {
      const URL = "https://scripts.example/v1/pinned.js";
      const INTEGRITY = "sha384-xMqDcgxKoz1fxkY03Uz9sBbCgslnQiJhtwpo+tziappGOBe8eZYNkZAqMu07/+Lu";
    }
  }
  let program = typewright::rust::script::Script::iife(KIND, STYLE, |b| {
    let ready = b.void_arrow(|_| Ok(()))?;
    b.load_script::<Pinned>(&ready)
  })?;
  let script = || {
    crate::common::call(
      crate::common::name("document")?,
      "querySelector",
      vec![Expr::string("script")],
    )
  };
  let read = |global: &str, property: &str| -> Result<Stmt, Failure> {
    crate::common::set_global(global, crate::common::dot(script()?, property)?)
  };
  let prelude = Module::iife(
    KIND,
    STYLE,
    vec![crate::common::set_global(
      "probe",
      crate::common::thunk(vec![
        read("integrity", "integrity")?,
        read("crossOrigin", "crossOrigin")?,
        read("source", "src")?,
      ]),
    )?],
  );
  let session = Session::module(program.module())
    .prelude(&prelude)
    .kickoff(crate::common::example_pages::probe_kickoff()?)
    .reads(&["integrity", "crossOrigin", "source"]);
  assert_eq!(
    typewright_boa::kit::read_values::read_values(&session.build()?)?,
    vec![
      serde_json::json!(<Pinned as typewright::rust::script_url::ScriptUrl>::INTEGRITY),
      serde_json::json!("anonymous"),
      serde_json::json!(<Pinned as typewright::rust::script_url::ScriptUrl>::URL),
    ]
  );
  Ok(())
}

#[test]
fn a_nullary_host_result_reaches_the_middle_of_a_ternary_call() -> Result<(), Failure> {
  // Test: the host returns a number from widgetStart and records the arguments received by widgetSetup.
  // Justification: Boa observes both the result crossing back into the script and the order of the three values.
  type Global<T> =
    typewright::rust::foreign_global::ForeignGlobal<T, typewright::rust::in_page::InPage>;
  type Number = typewright::rust::ts_number::TsNumber;
  type Setup = typewright::rust::fn3::Fn3<
    typewright::rust::ts_string::TsString,
    Number,
    typewright::rust::ts_boolean::TsBoolean,
    typewright::rust::ts_void::TsVoid,
  >;
  type Ty = typewright::domain::ts_module::types::TsType;
  let start = Global::<typewright::rust::fn0::Fn0<Number>>::function0("widgetStart")?;
  let setup = Global::<Setup>::function3("widgetSetup")?;
  let script = typewright::rust::script::Script::iife(KIND, STYLE, |b| {
    let size = b.foreign_call0(&start)?;
    let call = b.foreign_call3(&setup, &b.string("ready"), &size, &b.boolean(true))?;
    b.run(&call)
  })?;
  let param = |name, ty| -> Result<_, Failure> {
    Ok(typewright::domain::ts_module::binding::Binding::typed(
      crate::common::ident(name)?,
      ty,
    ))
  };
  let host = Module::iife(
    KIND,
    STYLE,
    vec![
      crate::common::set_global(
        "widgetStart",
        Expr::value_arrow(vec![], Some(Ty::Number), Expr::number(17.0)),
      )?,
      crate::common::set_global(
        "widgetSetup",
        Expr::arrow(
          vec![
            param("label", Ty::String)?,
            param("size", Ty::Number)?,
            param("ready", Ty::Boolean)?,
          ],
          Some(Ty::Void),
          vec![crate::common::set_global(
            "observed",
            Expr::array(vec![
              crate::common::name("label")?,
              crate::common::name("size")?,
              crate::common::name("ready")?,
            ]),
          )?],
        ),
      )?,
    ],
  );
  let session = Session::module(script.module())
    .prelude(&host)
    .read("observed")
    .build()?;
  assert_eq!(
    typewright_boa::kit::read_values::read_values(&session)?,
    vec![serde_json::json!(["ready", 17, true])]
  );
  Ok(())
}

#[test]
fn find_calls_its_non_null_predicate_only_for_present_rows() -> Result<(), Failure> {
  // Test: the host supplies a two-slot array with a hole followed by the row [7].
  // Justification: a predicate typed to receive a row must be able to call an array method on it.
  type N = typewright::rust::ts_number::TsNumber;
  type Row = typewright::rust::ts_array::TsArray<N>;
  type Rows = typewright::rust::ts_array::TsArray<Row>;
  type Global<T> =
    typewright::rust::foreign_global::ForeignGlobal<T, typewright::rust::in_page::InPage>;
  let rows = Global::<Rows>::value("sampleRows")?;
  let output = Global::<typewright::rust::ts_array::TsArray<Row>>::value("chosenRows")?;
  let program = typewright::rust::script::Script::iife(KIND, STYLE, |b| {
    let data = b.foreign_read(&rows)?;
    let chosen = b.foreign_read(&output)?;
    let select =
      b.arrow1::<typewright::rust::or_undefined::OrUndefined<Row>, _, _>("row", |inner, row| {
        // A void arrow can return at the hole. Its caller still returns a boolean.
        let matches = inner.constant("matches", &inner.array(&inner.boolean(false), &[])?)?;
        let check = inner.void_arrow(|check| {
          let row = check.guard_defined(row)?;
          let seven =
            check.arrow1::<N, _, _>("value", |b, value| Ok(value.strict_eq(&b.number(7.0))))?;
          check.run(&matches.push(&row.some(&seven)?)?)
        })?;
        inner.run(&check.call0())?;
        let yes = inner
          .arrow1::<typewright::rust::ts_boolean::TsBoolean, _, _>("matched", |_, matched| {
            Ok((**matched).clone())
          })?;
        matches.some(&yes)
      })?;
    let hit = b.constant("hit", &data.find(&select)?)?;
    let hit = b.guard_defined(&hit)?;
    b.run(&chosen.push(&hit)?)
  })?;
  let setup = Module::iife(
    KIND,
    STYLE,
    vec![
      crate::common::set_global(
        "sampleRows",
        Expr::construct(crate::common::name("Array")?, vec![Expr::number(1.0)]),
      )?,
      Stmt::Expression(crate::common::call(
        crate::common::name("sampleRows")?,
        "push",
        vec![Expr::array(vec![Expr::number(7.0)])],
      )?),
      crate::common::set_global("chosenRows", Expr::array(vec![]))?,
    ],
  );
  let session = Session::module(program.module())
    .prelude(&setup)
    .read("chosenRows");
  assert_eq!(
    typewright_boa::kit::read_values::read_values(&session.build()?)?,
    vec![serde_json::json!([[7]])]
  );
  Ok(())
}
