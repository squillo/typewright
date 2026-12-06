//! The host state a session seeds and returns: pure domain data every executor realizes.
//!
//! typewright-v1 plan W0-A (CORRECTED 2026-10-15, hexagonal: dependencies point inward). `HostEnv`,
//! `FetchScript`, `CookieJar`, `StorageSeed`, `EffectLog` and `HostEffect` are defined HERE, in the
//! core, so the Boa harness (`typewright_boa::host`, HOST-A and HOST-B) only BINDS them into
//! Boa, and the real-browser executors (QA-BROWSER: Chrome over CDP, WebKit) realize the same types
//! without depending on the Boa crate (the design book ch15 §527 "The shape"). The rules every
//! executor shares are pure functions here, so no executor carries its own: which fetch row answers
//! a request (`FetchScript::answer`, over the resolved URL `FetchRow` defines), how a request's
//! method is normalized (`FetchMethod::from_request`), what a storage key or a cookie name holds
//! after a seed (`StorageSeed::get`, `CookieJar::get`: last write wins, `last_by_key`), the one
//! comparable form of an area or a jar (`StorageSeed::settled`, `CookieJar::settled`:
//! `settled_by_key`), the one comparable form of a whole env (`HostEnv::settled`, which every
//! executor reports and every expected host is compared through), which URLs a vector may declare
//! (`has_scheme`: a fetch row's URL and the document location are absolute, checked by
//! `FetchRow::new` and `HostLocation::new`), and which cookies (`Cookie::new`: only those an
//! attribute-less `document.cookie` assignment stores unchanged).
//!
//! HOST-A and HOST-B append what their censused APIs need (a fixture DOM, request bodies, an
//! element target on a sink write) LAST-POSITION (ch15 §172); none of it is guessed here. The types
//! those widenings land on (`HostFixture`, `HostEnv`, `FetchRow`, `HostEffect::HtmlSinkWrite`) are
//! `#[non_exhaustive]` with constructors, so each widening changes its own file (its constructors,
//! and `HostEnv::settled` for `HostEnv`), never every vector
//! (docs/rules/widening-a-shared-shape.md); `FetchRow`, `HostLocation` and `Cookie` also keep their
//! fields private, so a value their constructor checked cannot be changed afterwards.
//!
//! Revision History
//! - 2026-10-15T02:30:00Z @AI(typewright-v1 W0-A): NEW. Fixture, environment, storage, cookies, location,
//!   fetch script and the effect log, declared and filled as data.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): the shared rules listed; the widening types
//!   are `#[non_exhaustive]` behind constructors.
//! - 2026-10-15T08:14:00Z @AI(typewright-v1 W0-A review fix, round 2): `has_scheme`, `last_by_key` and
//!   `settled_by_key` declared (shared by `FetchRow`/`HostLocation` and by `StorageSeed`/
//!   `CookieJar`); the shared-rules list names the cookie jar's `get`/`settled` and the URL check.
//! - 2026-10-15T08:45:00Z @AI(typewright-v1 W0-A review fix, round 3): the shared-rules list names
//!   `HostEnv::settled` (the one comparable form of a whole env) and `Cookie::new` (the replayable
//!   cookie check); `Cookie` keeps its fields private too.
//! - 2026-10-24T02:30:00Z @AI(typewright-v1 P1): `navigation_api` declared LAST (the closed set of ways a
//!   script asks the page to navigate), for `HostEffect::Navigation`.
//! - 2026-10-24T19:10:00Z @AI(typewright-v1 P1): `adjacent_position` declared LAST (the four places
//!   `insertAdjacentHTML` can insert), for the typed sink node, the host and `HostEffect::HtmlSinkWrite`.
//! - 2026-11-08T22:37:34Z @AI(typewright-v1 A2, lane C): `publish_global` declared LAST (the one spelling
//!   of the global a script calls to publish a value to the host), for the harness installer, the test
//!   helper and the oracle scan.
//! - 2026-11-12T17:27:30Z @AI(typewright-v1 TW-1 rung 6, the owner: "Yes, one full landing", 2026-11-12): the prose names the Boa harness's module by its own name, `typewright_boa::host` (it said `the predecessor Boa harness::host`, which is being removed); no code line changed.
//! - 2026-11-15T14:50:00Z @AI(typewright-v1 D3): `header_name` and `response_headers` declared, appended last.
//! - 2026-11-18T21:07:58Z @AI(typewright-v1 TW-11, Trusted Types): `trusted_types_host` declared (whether the document has Trusted Types and enforces them), appended last.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

pub mod cookie;
pub mod cookie_jar;
pub mod effect_log;
pub mod fetch_method;
pub mod fetch_row;
pub mod fetch_script;
pub mod has_scheme;
pub mod host_effect;
pub mod host_env;
pub mod host_fixture;
pub mod host_location;
pub mod html_sink_api;
pub mod last_by_key;
pub mod settled_by_key;
pub mod storage_entry;
pub mod storage_seed;

// typewright-v1 P1 (2026-10-24): the navigation effect's API set, appended LAST.
pub mod adjacent_position;
pub mod navigation_api;

// typewright-v1 A2 (2026-11-08): the spelling of the `publish` host capability, appended LAST.
pub mod publish_global;

// typewright-v1 D3 (2026-11-15): a scripted response's headers, appended LAST.
pub mod header_name;
pub mod response_headers;

// typewright-v1 TW-11 (2026-11-18): the Trusted Types host, appended LAST.
pub mod trusted_types_host;
