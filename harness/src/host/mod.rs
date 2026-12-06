//! The host state bound into Boa: Web Storage, cookies, location, `fetch`, and the effects they record.
//!
//! Everything lives in the engine heap, in non-enumerable own properties of ordinary objects (the same
//! idiom as `dom`): no Rust state is shared across the engine boundary and no lock exists. A session's
//! `HostEnv` seeds it before any script loads, and `read_host` reads it back as the run left it, in the
//! core's `settled()` form, so a vector asserts what a script stored by comparing two values.
//!
//! WHAT IS BOUND, by what the shipped seams use (the P1 census, typewright-v1): `localStorage` and
//! `sessionStorage` with `getItem`, `setItem`, `removeItem`, `clear`, `key` and `length`;
//! `document.cookie` read and write; `location`'s parts (`href`, `origin`, `protocol`, `host`,
//! `hostname`, `port`, `pathname`, `search`, `hash`) read from the session's location, and `assign`,
//! `replace` and an assignment to `href`, which are RECORDED as navigation effects and never performed.
//!
//! WHAT IS NOT, and fails loudly instead of being ignored: a named storage property (`localStorage.x =
//! 1`, which real browsers treat as `setItem`), an assignment to `location.hash`, `search` or `pathname`,
//! `location.reload`, and the cookie `Expires` attribute (use `Max-Age`). Storage has no quota.
//!
//! FETCH is answered from the session's scripted rows and never from a network. `fetch(input, init)` resolves
//! `input` against the document's location (`resolve_fetch_url`), normalizes `init.method` (`GET` when absent;
//! lower-case `post` is `POST`, but `patch` is NOT `PATCH`, as the Fetch standard has it), RECORDS the request
//! (method, resolved URL, string body) in the effect log, and asks the core's `FetchScript::answer` (the first
//! row whose method and URL match). A row becomes a `Response` with `ok`, `status`, `statusText` (`""`), `url`
//! (no fragment), `redirected` (false), `type` (`basic`), `bodyUsed`, `headers`, and `json()` / `text()` (a body
//! is read once). No row, a method outside the closed set, or a body that is not a string is a RECORDED REFUSAL
//! (`Refusal::UnscriptedFetch`, `UnknownFetchMethod`, `UnimplementedHostApi`) and the promise rejects with
//! `TypeError: Failed to fetch`; a missing argument, an unparseable URL, a GET/HEAD with a body and a second body
//! read are the script's own `TypeError`s, rejected and not refused. `fetch` never throws synchronously.
//!
//! FETCH, RESPONSE HEADERS (D3): a row may carry headers (`FetchRow::with_headers`); `headers.get` and `has`
//! answer from them without case, and a name that is not an HTTP token is a `TypeError`. NOT MODELLED: the
//! other `Headers` members (`forEach`, `entries`, `keys`, `values`, `append`, `set`, `delete`); the init keys
//! `headers`, `credentials` and `keepalive` (the shipped seams pass them, and none can change a scripted answer,
//! so they are accepted and IGNORED, and a request's headers are not recorded); `signal`, `mode`, `cache` and
//! `redirect` (likewise ignored); redirects; and `Response.clone()` / `blob()` / `arrayBuffer()` / `formData()` /
//! `body`, `new Response` / `new Headers` / `new Request`, which are absent, so a script that uses one fails.
//!
//! PUBLISH: `publish(name, value)` sets the global `name` to `value` (`install_publish`, `publish`,
//! `published_name`): the host capability a test script calls to hand a value back to the harness, installed
//! LAST. It is a TEST-HOST capability and is NEVER shipped: no page has such a global, so every executor that
//! runs a printed test script (the real-browser executors included) must realize a global of the core's
//! `PUBLISH_GLOBAL` name. A call with fewer than two arguments, a name that is not a string or not a `JsIdent`,
//! the name `__proto__`, and a write the engine refuses (`window`) are each a `TypeError` thrown to the script;
//! `publish` records no effect and no refusal.
//!
//! TRUSTED TYPES: a fixture whose document enforces them (`TrustedTypesHost::Enforcing`) gets `trustedTypes`, after
//! `publish` (`install_trusted_types`). Its `createPolicy` admits only the policy name the header lists, as often as
//! it is asked (`create_policy`). A policy's `createHTML` runs the policy's rule and mints a `TrustedHTML`, held by
//! identity in the registry (`policy_create_html`). `innerHTML` and `insertAdjacentHTML` take the minted text, and
//! refuse anything else with a `TypeError` before recording (`trusted_markup`). A host with no Trusted Types
//! installs none of it, and its sinks convert as before. NOT MODELLED: the factory's other members, the
//! script and script-URL types, a `default` policy, and `TrustedHTML`'s stringifier, none of which a printed program
//! calls.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): FETCH declared: `install_fetch`, `fetch`, `fetch_response`, `fetch_answer`, `resolve_fetch_url`, `read_fetch_init`, `record_fetch_request`, `record_refusal`, `read_refusals`, `to_promise`, and the `Response` / `Headers` pieces (`make_response`, `make_headers`, `response_getter`, `response_members`, `response_json`, `response_text`, `take_body`, `headers_get`, `headers_has`).
//! - 2026-10-24T23:58:00Z @AI(typewright-v1 P1): the FETCH paragraphs (what is bound and what is not).
//! - 2026-10-24T23:55:00Z @AI(typewright-v1 P1): `test_receivers` declared (tests only): the foreign receivers
//!   a brand-checked `Response` / `Headers` native must refuse.
//! - 2026-10-24T21:15:00Z @AI(typewright-v1 P1): `record_html_sink` declared: HTML sink writes are recorded in
//!   the effects log beside navigations (the bound sinks are `innerHTML` and `insertAdjacentHTML`).
//! - 2026-11-08T22:41:52Z @AI(typewright-v1 A2, lane H): PUBLISH declared (`install_publish`, `publish`, `published_name`): the test-host-only capability that sets a global, installed last, never shipped.
//! - 2026-11-09T15:47:49Z @AI(typewright-v1 /loop X3 pre-check): rustfmt reflow only (`cargo fmt` on the pinned stable 1.98.1, as verify.sh step 1 checks it); no token, string literal or expected value changed.
//! - 2026-11-15T16:10:00Z @AI(typewright-v1 D3): response headers are modelled; `header_pairs` declared.
//! - 2026-11-18T21:07:58Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "Per-script, closure-held"): TRUSTED TYPES declared (`install_trusted_types`, `create_policy`, `policy_create_html`, `trusted_markup`): the enforcing host's fake, installed only when the fixture asks for it.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

pub mod advance_time;
pub mod clear_timer;
pub mod cookie_assignment;
pub mod cookie_get;
pub mod cookie_set;
pub mod create_policy;
pub mod create_timer;
pub mod fetch;
pub mod fetch_answer;
pub mod fetch_response;
pub mod header_pairs;
pub mod headers_get;
pub mod headers_has;
pub mod install_cookies;
pub mod install_fetch;
pub mod install_host;
pub mod install_location;
pub mod install_publish;
pub mod install_storage;
pub mod install_timers;
pub mod install_trusted_types;
pub mod location_assign;
pub mod location_part;
pub mod location_replace;
pub mod location_to_string;
pub mod location_url;
pub mod make_headers;
pub mod make_response;
pub mod make_storage;
pub mod navigate;
pub mod next_counter;
pub mod next_due;
pub mod part_getter;
pub mod part_setter;
pub mod policy_create_html;
pub mod publish;
pub mod published_name;
pub mod read_cookies;
pub mod read_effects;
pub mod read_entries;
pub mod read_env;
pub mod read_fetch_init;
pub mod read_refusals;
pub mod read_timers;
pub mod record_fetch_request;
pub mod record_html_sink;
pub mod record_navigation;
pub mod record_refusal;
pub mod registry;
pub mod required_string;
pub mod resolve_fetch_url;
pub mod response_getter;
pub mod response_json;
pub mod response_members;
pub mod response_text;
pub mod set_interval;
pub mod set_timeout;
pub mod storage_clear;
pub mod storage_get_item;
pub mod storage_guard;
pub mod storage_holder;
pub mod storage_key;
pub mod storage_length;
pub mod storage_remove_item;
pub mod storage_set_item;
pub mod take_body;
#[cfg(test)]
pub(crate) mod test_receivers;
pub mod timer;
pub mod to_promise;
pub mod trusted_markup;
pub mod type_error;
pub mod write_cookies;
pub mod write_entries;
pub mod write_timers;
