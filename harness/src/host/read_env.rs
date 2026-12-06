//! `read_env`: the host state as the run left it, in the core's `settled()` form.
//!
//! Both storage areas are read from the registry (not from the globals, which a script may have
//! reassigned), the cookies from the document's jar, and the location is the session's own: nothing in this
//! host can change it (a navigation is recorded, not performed). The result is `settled()`, so the outcome
//! is comparable with a vector's expected host: one entry per key, the last value written, in ascending key
//! order.
//!
//! Revision History
//! - 2026-10-24T03:45:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:01:21Z @AI(typewright-v1 TW-10 E4, the per-environment world): the document is a parameter, the world's own (it was looked up in the DOM's registry), so the host names no DOM module. A world without the DOM is not read here: it has no storage and no cookies.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The env the run left, given the one it started from and the world's `document`, which holds the cookie jar.
pub fn read_env(
  initial: &typewright::domain::vectors::host::host_env::HostEnv,
  document: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> std::result::Result<
  typewright::domain::vectors::host::host_env::HostEnv,
  crate::harness_error::HarnessError,
> {
  let described = |error: boa_engine::JsError, context: &mut boa_engine::Context| {
    crate::harness_error::HarnessError::Context {
      message: crate::describe_error::describe_error(&error, context),
    }
  };
  let mut env =
    typewright::domain::vectors::host::host_env::HostEnv::empty(initial.location.clone());
  for name in ["localStorage", "sessionStorage"] {
    let area =
      crate::host::registry::entry(name, context).map_err(|error| described(error, context))?;
    let holder =
      crate::host::storage_holder::storage_holder(&boa_engine::JsValue::from(area), context)
        .map_err(|error| described(error, context))?;
    let pairs = crate::host::read_entries::read_entries(&holder, context)
      .map_err(|error| described(error, context))?;
    let seed = typewright::domain::vectors::host::storage_seed::StorageSeed {
      entries: pairs
        .into_iter()
        .map(
          |(key, value)| typewright::domain::vectors::host::storage_entry::StorageEntry {
            key,
            value,
          },
        )
        .collect(),
    };
    if name == "localStorage" {
      env.local_storage = seed;
    } else {
      env.session_storage = seed;
    }
  }
  let pairs = crate::host::read_cookies::read_cookies(document, context)
    .map_err(|error| described(error, context))?;
  let mut jar = typewright::domain::vectors::host::cookie_jar::CookieJar::empty();
  for (name, value) in pairs {
    let cookie =
      typewright::domain::vectors::host::cookie::Cookie::new(&name, &value).map_err(|error| {
        crate::harness_error::HarnessError::Context {
          message: std::format!("the cookie jar holds a cookie the model refuses: {error}"),
        }
      })?;
    jar.cookies.push(cookie);
  }
  env.cookies = jar;
  std::result::Result::Ok(env.settled())
}
