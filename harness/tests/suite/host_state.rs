//! The host state through the one Boa harness: Web Storage, cookies, location, and the navigations recorded.
//!
//! Every script is a `TsModule` the generator printed (built from the model by the helpers in `common`);
//! nothing here is hand-written JavaScript. Each behaviour is read back two ways where it can be: as a value
//! the script stored in a global, and as the host state the OUTCOME reports (the env as the run left it, in
//! the core's `settled()` form, and the effects it recorded). The refusals are asserted by what they say:
//! each unbound API must fail with a message naming it, never be ignored.
//!
//! Revision History
//! - 2026-10-24T04:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:10:00Z @AI(typewright-v1 P1): moved into the one `suite` test binary (one Boa link instead of twelve); `mod common;` and the `extern crate` markers live in `suite/main.rs` and `common::` paths are `crate::common::`. No test and no expected value changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

// The harness's dependencies are used by the library; the house marker keeps
// `unused_crate_dependencies` quiet for this test target.

type Failure = crate::common::Failure;
type Expr = crate::common::Expr;
type Stmt = crate::common::Stmt;
type Outcome = typewright::domain::vectors::session_outcome::SessionOutcome;

/// `object.property = value;` as a statement.
fn assign(object: &str, property: &str, value: Expr) -> Result<Stmt, Failure> {
  Ok(Stmt::Expression(Expr::assign(
    typewright::domain::ts_module::reference::Reference::member(
      crate::common::name(object)?,
      typewright::domain::ts_module::member_name::MemberName::new(property)?,
    ),
    value,
  )))
}

/// `globalThis.<global> = <area>.getItem(<key>);`
fn read_item(global: &str, area: &str, key: &str) -> Result<Stmt, Failure> {
  crate::common::set_global(
    global,
    crate::common::call(
      crate::common::name(area)?,
      "getItem",
      std::vec![crate::common::text(key)],
    )?,
  )
}

/// Runs `session`, which must succeed.
fn outcome_of(
  session: &typewright::domain::vectors::script_session::ScriptSession,
) -> Result<Outcome, Failure> {
  Ok(typewright_boa::run_session::run_session(session)?)
}

/// The JSON a read found.
fn json_at(outcome: &Outcome, index: usize) -> Result<serde_json::Value, Failure> {
  match &outcome.values[index].value {
    typewright::domain::vectors::read_value::ReadValue::Json(value) => Ok(value.clone()),
    typewright::domain::vectors::read_value::ReadValue::Undefined => Err(Failure::from(
      std::format!("`{}` read as undefined", outcome.values[index].path),
    )),
  }
}

/// The message a script's failure carries, which must be a `ScriptFailed` at the artifact stage.
fn failure_message(body: Vec<Stmt>) -> Result<String, Failure> {
  match crate::common::failure_of(body)? {
    typewright_boa::harness_error::HarnessError::ScriptFailed { stage, message } => {
      std::assert_eq!(stage, "artifact");
      Ok(message)
    }
    other => Err(Failure::from(std::format!(
      "expected ScriptFailed, got {other:?}"
    ))),
  }
}

/// The `(key, value)` pairs of a settled storage area.
fn pairs(seed: &typewright::domain::vectors::host::storage_seed::StorageSeed) -> Vec<(&str, &str)> {
  seed
    .entries
    .iter()
    .map(|entry| (entry.key.as_str(), entry.value.as_str()))
    .collect()
}

// ---- Web Storage ---------------------------------------------------------------------------------------

#[test]
fn storage_stores_reads_and_removes_strings() -> Result<(), Failure> {
  // Test: set two keys, read one, remove the other and read it, and count what is left.
  // Justification: the basic contract of `setItem`, `getItem`, `removeItem` and `length`, including that a
  // removed or never-set key reads `null` and not `undefined` or `''`.
  let values = crate::common::values(
    std::vec![
      crate::common::call_method(
        "localStorage",
        "setItem",
        std::vec![crate::common::text("a"), crate::common::text("1")]
      )?,
      crate::common::call_method(
        "localStorage",
        "setItem",
        std::vec![crate::common::text("b"), crate::common::text("2")]
      )?,
      read_item("got_a", "localStorage", "a")?,
      crate::common::call_method(
        "localStorage",
        "removeItem",
        std::vec![crate::common::text("b")]
      )?,
      read_item("got_b", "localStorage", "b")?,
      read_item("got_none", "localStorage", "never")?,
      crate::common::set_global(
        "count",
        crate::common::dot(crate::common::name("localStorage")?, "length")?
      )?,
    ],
    &["got_a", "got_b", "got_none", "count"],
  )?;
  std::assert_eq!(
    values,
    [
      serde_json::json!("1"),
      serde_json::Value::Null,
      serde_json::Value::Null,
      serde_json::json!(1)
    ]
  );
  Ok(())
}

#[test]
fn keys_and_values_are_coerced_to_strings() -> Result<(), Failure> {
  // Test: `setItem(1, true)` stores the string `'true'` under the string `'1'`, and a number value reads
  // back as a string.
  // Justification: Web Storage stores strings only; a host that kept the number would make `getItem('n') ===
  // '2'` false in the harness and true in a browser.
  let values = crate::common::values(
    std::vec![
      crate::common::call_method(
        "localStorage",
        "setItem",
        std::vec![Expr::number(1.0), Expr::boolean(true)]
      )?,
      crate::common::call_method(
        "localStorage",
        "setItem",
        std::vec![crate::common::text("n"), Expr::number(2.0)]
      )?,
      read_item("by_number", "localStorage", "1")?,
      crate::common::set_global(
        "kind",
        Expr::type_of(crate::common::call(
          crate::common::name("localStorage")?,
          "getItem",
          std::vec![crate::common::text("n")]
        )?)
      )?,
    ],
    &["by_number", "kind"],
  )?;
  std::assert_eq!(
    values,
    [serde_json::json!("true"), serde_json::json!("string")]
  );
  Ok(())
}

#[test]
fn a_missing_argument_throws_the_way_a_browsers_binding_does() -> Result<(), Failure> {
  // Test: `getItem()` fails the session with a TypeError saying one argument is required; it does not read
  // the key `'undefined'`.
  // Justification: WebIDL makes the key required. A host that coerced the missing argument would let a script
  // that forgot its key read and write a real entry called `undefined`.
  let message = failure_message(std::vec![crate::common::call_method(
    "localStorage",
    "getItem",
    std::vec![]
  )?])?;
  std::assert!(message.contains("1 argument required"), "{message}");
  let message = failure_message(std::vec![crate::common::call_method(
    "localStorage",
    "setItem",
    std::vec![crate::common::text("only-a-key")]
  )?])?;
  std::assert!(message.contains("2 arguments required"), "{message}");
  Ok(())
}

#[test]
fn keys_keep_insertion_order_and_an_overwrite_keeps_its_place() -> Result<(), Failure> {
  // Test: after setting a, b, c and then overwriting a, `key(0..)` lists a, b, c; `key(3)` and `key(-1)`
  // are `null`; and `a` holds the new value.
  // Justification: `key(n)` follows insertion order, and a key keeps its position when its value changes.
  // `-1` converts to 4294967295 (WebIDL `unsigned long`), which no area has.
  let mut body = std::vec![];
  for (key, value) in [("a", "1"), ("b", "2"), ("c", "3"), ("a", "9")] {
    body.push(crate::common::call_method(
      "localStorage",
      "setItem",
      std::vec![crate::common::text(key), crate::common::text(value)],
    )?);
  }
  let mut reads = std::vec![];
  for (global, index) in [
    ("k0", 0.0),
    ("k1", 1.0),
    ("k2", 2.0),
    ("k3", 3.0),
    ("kneg", -1.0),
  ] {
    body.push(crate::common::set_global(
      global,
      crate::common::call(
        crate::common::name("localStorage")?,
        "key",
        std::vec![Expr::number(index)],
      )?,
    )?);
    reads.push(global);
  }
  body.push(read_item("a_now", "localStorage", "a")?);
  reads.push("a_now");
  let values = crate::common::values(body, &reads)?;
  std::assert_eq!(
    values,
    [
      serde_json::json!("a"),
      serde_json::json!("b"),
      serde_json::json!("c"),
      serde_json::Value::Null,
      serde_json::Value::Null,
      serde_json::json!("9"),
    ]
  );
  Ok(())
}

#[test]
fn clear_empties_the_area() -> Result<(), Failure> {
  // Test: after two sets and a `clear()`, `length` is 0 and a former key reads `null`.
  // Justification: `clear` removes every entry, not only one.
  let values = crate::common::values(
    std::vec![
      crate::common::call_method(
        "localStorage",
        "setItem",
        std::vec![crate::common::text("a"), crate::common::text("1")]
      )?,
      crate::common::call_method(
        "localStorage",
        "setItem",
        std::vec![crate::common::text("b"), crate::common::text("2")]
      )?,
      crate::common::call_method("localStorage", "clear", std::vec![])?,
      crate::common::set_global(
        "count",
        crate::common::dot(crate::common::name("localStorage")?, "length")?
      )?,
      read_item("gone", "localStorage", "a")?,
    ],
    &["count", "gone"],
  )?;
  std::assert_eq!(values, [serde_json::json!(0), serde_json::Value::Null]);
  Ok(())
}

#[test]
fn local_and_session_storage_are_separate_areas() -> Result<(), Failure> {
  // Test: a key set on localStorage is absent from sessionStorage, and each reports its own entries.
  // Justification: the two areas share an interface but not state; sharing the holder would make every
  // seam that uses one see the other's keys.
  let session = crate::common::session(
    std::vec![
      crate::common::call_method(
        "localStorage",
        "setItem",
        std::vec![crate::common::text("l"), crate::common::text("1")]
      )?,
      crate::common::call_method(
        "sessionStorage",
        "setItem",
        std::vec![crate::common::text("s"), crate::common::text("2")]
      )?,
      read_item("seen_in_session", "sessionStorage", "l")?,
    ],
    std::vec![],
    &["seen_in_session"],
  )?;
  let outcome = outcome_of(&session)?;
  std::assert_eq!(json_at(&outcome, 0)?, serde_json::Value::Null);
  std::assert_eq!(pairs(&outcome.host.local_storage), [("l", "1")]);
  std::assert_eq!(pairs(&outcome.host.session_storage), [("s", "2")]);
  Ok(())
}

#[test]
fn the_outcome_reports_storage_settled_by_key() -> Result<(), Failure> {
  // Test: keys set as b, a, b are reported as `a` then `b`, with b's LAST value.
  // Justification: the outcome host is in `settled()` form (one entry per key, last write, ascending key
  // order), which is what every executor reports and every vector's expected host is compared through.
  let mut body = std::vec![];
  for (key, value) in [("b", "1"), ("a", "2"), ("b", "3")] {
    body.push(crate::common::call_method(
      "localStorage",
      "setItem",
      std::vec![crate::common::text(key), crate::common::text(value)],
    )?);
  }
  let outcome = outcome_of(&crate::common::session(body, std::vec![], &[])?)?;
  std::assert_eq!(pairs(&outcome.host.local_storage), [("a", "2"), ("b", "3")]);
  Ok(())
}

#[test]
fn a_seeded_storage_is_readable_by_the_script_and_reported_back() -> Result<(), Failure> {
  // Test: a session seeded with `k = v` lets the script read it, and the outcome still holds it.
  // Justification: the seed is the state the run STARTS from; reporting it back unchanged when the script
  // only reads it is what makes the outcome a faithful account.
  let mut session = crate::common::session(
    std::vec![read_item("got", "localStorage", "k")?],
    std::vec![],
    &["got"],
  )?;
  session.host.env.local_storage.entries.push(
    typewright::domain::vectors::host::storage_entry::StorageEntry {
      key: String::from("k"),
      value: String::from("v"),
    },
  );
  let outcome = outcome_of(&session)?;
  std::assert_eq!(json_at(&outcome, 0)?, serde_json::json!("v"));
  std::assert_eq!(pairs(&outcome.host.local_storage), [("k", "v")]);
  Ok(())
}

#[test]
fn a_named_storage_property_is_refused_loudly() -> Result<(), Failure> {
  // Test: `localStorage.x = 1` fails the session with a message naming `x` and pointing at `setItem`.
  // Justification: in a browser that assignment IS `setItem`. This host binds the method API only, so an
  // assignment would otherwise create an ordinary property that is never stored or reported: a script that
  // appears to work and an outcome that disagrees with it.
  let message = failure_message(std::vec![assign("localStorage", "x", Expr::number(1.0))?])?;
  std::assert!(message.contains("named properties"), "{message}");
  std::assert!(message.contains("`x`"), "{message}");
  std::assert!(message.contains("setItem"), "{message}");
  Ok(())
}

#[test]
fn a_storage_method_called_on_something_else_is_an_illegal_invocation() -> Result<(), Failure> {
  // Test: `Storage.prototype.getItem.call({}, 'a')` throws.
  // Justification: the methods are brand-checked through the holder, as a browser's are, so they cannot be
  // run against an arbitrary object and read a state that is not there.
  let getter = crate::common::dot(
    crate::common::dot(crate::common::name("Storage")?, "prototype")?,
    "getItem",
  )?;
  let message = failure_message(std::vec![crate::common::run(crate::common::call(
    getter,
    "call",
    std::vec![Expr::object(std::vec![])?, crate::common::text("a")],
  )?)])?;
  std::assert!(message.contains("Illegal invocation"), "{message}");
  Ok(())
}

#[test]
fn the_storage_objects_are_instances_of_storage() -> Result<(), Failure> {
  // Test: `localStorage instanceof Storage` and `sessionStorage instanceof Storage` are true.
  // Justification: the proxy that guards named properties must not hide the prototype chain; a script that
  // feature-detects by `instanceof` would otherwise conclude there is no storage.
  let values = crate::common::values(
    std::vec![
      crate::common::set_global(
        "l",
        crate::common::instance_of(crate::common::name("localStorage")?, "Storage")?
      )?,
      crate::common::set_global(
        "s",
        crate::common::instance_of(crate::common::name("sessionStorage")?, "Storage")?
      )?,
    ],
    &["l", "s"],
  )?;
  std::assert_eq!(values, [serde_json::json!(true), serde_json::json!(true)]);
  Ok(())
}

#[test]
fn reassigning_the_global_does_not_hide_the_real_storage_from_the_outcome() -> Result<(), Failure> {
  // Test: after `localStorage.setItem('k','v')` and `globalThis.localStorage = null`, the outcome still
  // reports `k = v`.
  // Justification: the global is writable, as in a browser; the outcome is read from the registry's own
  // reference, so a script cannot make its own writes invisible.
  let outcome = outcome_of(&crate::common::session(
    std::vec![
      crate::common::call_method(
        "localStorage",
        "setItem",
        std::vec![crate::common::text("k"), crate::common::text("v")]
      )?,
      assign("globalThis", "localStorage", Expr::null())?,
    ],
    std::vec![],
    &[],
  )?)?;
  std::assert_eq!(pairs(&outcome.host.local_storage), [("k", "v")]);
  Ok(())
}

// ---- cookies -------------------------------------------------------------------------------------------

/// `document.cookie = value;` as a statement.
fn set_cookie(value: &str) -> Result<Stmt, Failure> {
  assign("document", "cookie", crate::common::text(value))
}

/// `globalThis.<global> = document.cookie;`
fn read_cookie(global: &str) -> Result<Stmt, Failure> {
  crate::common::set_global(
    global,
    crate::common::dot(crate::common::name("document")?, "cookie")?,
  )
}

#[test]
fn cookies_are_set_read_and_replaced_in_place() -> Result<(), Failure> {
  // Test: set a=1, b=2, then a=9: `document.cookie` reads `a=9; b=2`.
  // Justification: a cookie of an existing name is replaced IN PLACE (it keeps its position, as a browser
  // keeps its creation time) and the string is `name=value` pairs joined by `; `.
  let values = crate::common::values(
    std::vec![
      set_cookie("a=1")?,
      set_cookie("b=2")?,
      set_cookie("a=9")?,
      read_cookie("jar")?
    ],
    &["jar"],
  )?;
  std::assert_eq!(values, [serde_json::json!("a=9; b=2")]);
  Ok(())
}

#[test]
fn max_age_zero_deletes_a_cookie() -> Result<(), Failure> {
  // Test: setting a cookie and then the same name with `Max-Age=0` leaves the jar empty, which reads `''`.
  // Justification: the deletion idiom, and an empty jar reads as the empty string so `document.cookie ||
  // ''` is `''`.
  let values = crate::common::values(
    std::vec![
      set_cookie("a=1")?,
      set_cookie("a=; Max-Age=0")?,
      read_cookie("jar")?
    ],
    &["jar"],
  )?;
  std::assert_eq!(values, [serde_json::json!("")]);
  Ok(())
}

#[test]
fn a_cookie_a_browser_would_not_store_is_ignored() -> Result<(), Failure> {
  // Test: an assignment with no `=` and one with an empty name change nothing.
  // Justification: a browser ignores them; the jar's own `Cookie::new` is the rule for "storable".
  let values = crate::common::values(
    std::vec![
      set_cookie("novalue")?,
      set_cookie("=x")?,
      read_cookie("jar")?
    ],
    &["jar"],
  )?;
  std::assert_eq!(values, [serde_json::json!("")]);
  Ok(())
}

#[test]
fn an_expires_attribute_is_refused_not_silently_set() -> Result<(), Failure> {
  // Test: a cookie assignment with `Expires` fails the session with a message naming it.
  // Justification: ignoring `Expires` would STORE a cookie a browser deletes (the classic past-date idiom),
  // a silent divergence; `Max-Age` is the bound way to delete.
  let message = failure_message(std::vec![set_cookie(
    "a=1; Expires=Thu, 01 Jan 1970 00:00:00 GMT"
  )?])?;
  std::assert!(message.contains("Expires"), "{message}");
  Ok(())
}

#[test]
fn a_seeded_jar_is_readable_and_the_outcome_reports_it_settled() -> Result<(), Failure> {
  // Test: a jar seeded with b=2 then a=1 reads `b=2; a=1`; after a script sets c=3 the outcome lists the
  // cookies in ascending name order.
  // Justification: the script sees insertion order; the outcome is `settled()` (ascending name, last
  // write), the one comparable form.
  let mut session = crate::common::session(
    std::vec![read_cookie("jar")?, set_cookie("c=3")?],
    std::vec![],
    &["jar"],
  )?;
  for (name, value) in [("b", "2"), ("a", "1")] {
    session
      .host
      .env
      .cookies
      .cookies
      .push(typewright::domain::vectors::host::cookie::Cookie::new(
        name, value,
      )?);
  }
  let outcome = outcome_of(&session)?;
  std::assert_eq!(json_at(&outcome, 0)?, serde_json::json!("b=2; a=1"));
  let names: Vec<(&str, &str)> = outcome
    .host
    .cookies
    .cookies
    .iter()
    .map(|cookie| (cookie.name(), cookie.value()))
    .collect();
  std::assert_eq!(names, [("a", "1"), ("b", "2"), ("c", "3")]);
  Ok(())
}

// ---- location ------------------------------------------------------------------------------------------

/// A session with `href` as its location.
fn session_at(
  body: Vec<Stmt>,
  reads: &[&str],
  href: &str,
) -> Result<typewright::domain::vectors::script_session::ScriptSession, Failure> {
  let mut session = crate::common::session(body, std::vec![], reads)?;
  session.host.env.location =
    typewright::domain::vectors::host::host_location::HostLocation::new(href)?;
  Ok(session)
}

#[test]
fn location_parts_are_read_from_the_session_location() -> Result<(), Failure> {
  // Test: for `https://a.example:8443/p/q?x=1#top`, the script reads each part as the Location interface
  // spells it.
  // Justification: these are the members the shipped seams read (`pathname` 12 times, `href` 8, `origin` 4,
  // `search` 3, `hash` 1); the spellings are pinned in `location_part`'s unit tests, and this proves the
  // properties are wired to the session's location.
  let parts = [
    "href", "origin", "protocol", "host", "hostname", "port", "pathname", "search", "hash",
  ];
  let mut body = std::vec![];
  for part in parts {
    body.push(crate::common::set_global(
      part,
      crate::common::dot(crate::common::name("location")?, part)?,
    )?);
  }
  let session = session_at(body, &parts, "https://a.example:8443/p/q?x=1#top")?;
  let outcome = outcome_of(&session)?;
  let found: Vec<serde_json::Value> = (0..parts.len())
    .map(|index| json_at(&outcome, index))
    .collect::<Result<_, _>>()?;
  std::assert_eq!(
    found,
    [
      "https://a.example:8443/p/q?x=1#top",
      "https://a.example:8443",
      "https:",
      "a.example:8443",
      "a.example",
      "8443",
      "/p/q",
      "?x=1",
      "#top",
    ]
    .map(|text| serde_json::json!(text))
  );
  std::assert_eq!(
    outcome.host.location.href(),
    "https://a.example:8443/p/q?x=1#top"
  );
  Ok(())
}

#[test]
fn document_location_is_the_global_location() -> Result<(), Failure> {
  // Test: `document.location === location`, and `location.toString()` is the href.
  // Justification: both spellings are used; they must be one object.
  let values = crate::common::values(
    std::vec![
      crate::common::set_global(
        "same",
        crate::common::same(
          crate::common::dot(crate::common::name("document")?, "location")?,
          crate::common::name("location")?
        ),
      )?,
      crate::common::set_global(
        "text",
        crate::common::call(crate::common::name("location")?, "toString", std::vec![])?
      )?,
    ],
    &["same", "text"],
  )?;
  std::assert_eq!(
    values,
    [
      serde_json::json!(true),
      serde_json::json!("https://example.test/")
    ]
  );
  Ok(())
}

#[test]
fn assign_replace_and_href_set_are_recorded_and_never_performed() -> Result<(), Failure> {
  // Test: `location.assign('/next')`, `location.replace('https://b.example/x')` and `location.href =
  // 'rel?y=1'` each add a navigation effect with the URL RESOLVED against the session location, in order,
  // through their own API; afterwards `location.href` is unchanged.
  // Justification: a navigation is what a vector asserts on, so it must be recorded exactly and in order;
  // and it must not be performed, because the document the run was started on stays where it is.
  let session = crate::common::session(
    std::vec![
      crate::common::call_method(
        "location",
        "assign",
        std::vec![crate::common::text("/next")]
      )?,
      crate::common::call_method(
        "location",
        "replace",
        std::vec![crate::common::text("https://b.example/x")]
      )?,
      assign("location", "href", crate::common::text("rel?y=1"))?,
      crate::common::set_global(
        "after",
        crate::common::dot(crate::common::name("location")?, "href")?
      )?,
    ],
    std::vec![],
    &["after"],
  )?;
  let outcome = outcome_of(&session)?;
  std::assert_eq!(
    json_at(&outcome, 0)?,
    serde_json::json!("https://example.test/")
  );
  type Api = typewright::domain::vectors::host::navigation_api::NavigationApi;
  std::assert_eq!(
    outcome.effects.effects,
    std::vec![
      typewright::domain::vectors::host::host_effect::HostEffect::navigation(
        Api::Assign,
        "https://example.test/next"
      ),
      typewright::domain::vectors::host::host_effect::HostEffect::navigation(
        Api::Replace,
        "https://b.example/x"
      ),
      typewright::domain::vectors::host::host_effect::HostEffect::navigation(
        Api::HrefSet,
        "https://example.test/rel?y=1"
      ),
    ]
  );
  Ok(())
}

#[test]
fn assigning_other_location_parts_is_refused_loudly() -> Result<(), Failure> {
  // Test: assigning `location.hash`, `search` or `pathname` fails the session with a message naming the
  // part.
  // Justification: each is a navigation this host does not model; ignoring it would leave a script
  // believing the page moved.
  for part in ["hash", "search", "pathname"] {
    let message = failure_message(std::vec![assign(
      "location",
      part,
      crate::common::text("x")
    )?])?;
    std::assert!(
      message.contains(&std::format!("location.{part}")),
      "{message}"
    );
    std::assert!(message.contains("not bound"), "{message}");
  }
  Ok(())
}

#[test]
fn an_invalid_navigation_target_throws_and_records_nothing() -> Result<(), Failure> {
  // Test: `location.assign('http://')` (no host) fails the session naming the API.
  // Justification: an invalid URL throws in a browser; recording it would put an effect in the outcome that
  // no browser would have produced.
  let message = failure_message(std::vec![crate::common::call_method(
    "location",
    "assign",
    std::vec![crate::common::text("http://")]
  )?])?;
  std::assert!(message.contains("location.assign"), "{message}");
  std::assert!(message.contains("invalid"), "{message}");
  Ok(())
}

#[test]
fn a_session_whose_location_is_not_a_url_is_malformed() -> Result<(), Failure> {
  // Test: a location with a scheme but no host (`https://`) is `Malformed`, naming it, before anything runs.
  // Justification: the core only checks that a location HAS a scheme; every part and every navigation is
  // computed from it, so a location that does not parse is a vector error reported up front.
  let session = session_at(std::vec![], &[], "https://")?;
  match typewright_boa::run_session::run_session(&session) {
    Err(typewright_boa::harness_error::HarnessError::Malformed { reason }) => {
      std::assert!(reason.contains("https://"), "{reason}");
    }
    other => std::panic!("expected Malformed, got {other:?}"),
  }
  Ok(())
}

#[test]
fn a_host_session_run_twice_gives_equal_outcomes() -> Result<(), Failure> {
  // Test: a session that touches storage, cookies and location gives two equal outcomes.
  // Justification: determinism (N_BOOK Code Generation :535-537): the host state adds nothing that varies.
  let build = || -> Result<_, Failure> {
    crate::common::session(
      std::vec![
        crate::common::call_method(
          "localStorage",
          "setItem",
          std::vec![crate::common::text("k"), crate::common::text("v")]
        )?,
        set_cookie("c=1")?,
        crate::common::call_method("location", "assign", std::vec![crate::common::text("/x")])?,
      ],
      std::vec![],
      &[],
    )
  };
  std::assert_eq!(outcome_of(&build()?)?, outcome_of(&build()?)?);
  Ok(())
}

#[test]
fn a_seed_with_a_repeated_key_keeps_the_last_value_in_the_first_position() -> Result<(), Failure> {
  // Test: a storage seeded a=1, b=2, a=3 holds a=3, b=2, and `key(0)` is still `a`.
  // Justification: a seed follows `setItem`'s rule (the last value wins and the key keeps the position of
  // its first write), the same rule the core's `settled()` form uses; a host that kept the first value would
  // run a script against a state the vector did not describe.
  let mut session = crate::common::session(
    std::vec![
      read_item("a_now", "localStorage", "a")?,
      crate::common::set_global(
        "first",
        crate::common::call(
          crate::common::name("localStorage")?,
          "key",
          std::vec![Expr::number(0.0)]
        )?,
      )?,
    ],
    std::vec![],
    &["a_now", "first"],
  )?;
  for (key, value) in [("a", "1"), ("b", "2"), ("a", "3")] {
    session.host.env.local_storage.entries.push(
      typewright::domain::vectors::host::storage_entry::StorageEntry {
        key: String::from(key),
        value: String::from(value),
      },
    );
  }
  let outcome = outcome_of(&session)?;
  std::assert_eq!(json_at(&outcome, 0)?, serde_json::json!("3"));
  std::assert_eq!(json_at(&outcome, 1)?, serde_json::json!("a"));
  std::assert_eq!(pairs(&outcome.host.local_storage), [("a", "3"), ("b", "2")]);
  Ok(())
}

#[test]
fn object_define_property_is_no_way_round_the_storage_guard() -> Result<(), Failure> {
  // Test: `Object.defineProperty(localStorage, 'x', { value: 1 })` fails the session like an assignment.
  // Justification: the guard refuses named properties so that nothing a script appears to store is missing
  // from the outcome; defining one through `defineProperty` must not be a back door.
  let descriptor = Expr::object(std::vec![("value", Expr::number(1.0))])?;
  let message = failure_message(std::vec![crate::common::call_method(
    "Object",
    "defineProperty",
    std::vec![
      crate::common::name("localStorage")?,
      crate::common::text("x"),
      descriptor
    ],
  )?])?;
  std::assert!(message.contains("named properties"), "{message}");
  Ok(())
}

#[test]
fn a_seeded_jar_with_a_repeated_name_keeps_the_last_value() -> Result<(), Failure> {
  // Test: a jar seeded a=1, a=2 reads `a=2`.
  // Justification: the same rule as the setter: a cookie of an existing name is replaced.
  let mut session = crate::common::session(std::vec![read_cookie("jar")?], std::vec![], &["jar"])?;
  for value in ["1", "2"] {
    session
      .host
      .env
      .cookies
      .cookies
      .push(typewright::domain::vectors::host::cookie::Cookie::new(
        "a", value,
      )?);
  }
  let outcome = outcome_of(&session)?;
  std::assert_eq!(json_at(&outcome, 0)?, serde_json::json!("a=2"));
  Ok(())
}

#[test]
fn a_script_cannot_replace_the_host_registry() -> Result<(), Failure> {
  // Test: after `globalThis.__typewright_host = null`, a navigation is still recorded.
  // Justification: the registry is a non-writable global, so an assignment to it (silently ignored in a
  // classic script) must not take the host's effects log with it; a writable registry would turn the next
  // `location.assign` into an error.
  let outcome = outcome_of(&crate::common::session(
    std::vec![
      assign("globalThis", "__typewright_host", Expr::null())?,
      crate::common::call_method("location", "assign", std::vec![crate::common::text("/x")])?,
    ],
    std::vec![],
    &[],
  )?)?;
  std::assert_eq!(outcome.effects.effects.len(), 1);
  Ok(())
}
