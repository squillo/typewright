//! Round-trip vectors: the pure data every executor runs and every outcome it returns.
//!
//! A vector says, in Rust, what a session loads (`ScriptSession`), what the host starts as
//! (`host::HostFixture`), what to call and what to read back, and what Rust expects to come out
//! (`SessionOutcome`). The one Boa harness (`typewright-boa`) executes it today; the real-browser
//! executors (QA-BROWSER: Chrome over CDP, WebKit) execute the SAME types without depending on the
//! Boa crate, which is why these types live in the core (dependencies point inward; typewright-v1 plan
//! W0-A CORRECTED 2026-10-15). Data only: no I/O, no clock, and no map iteration whose order
//! reaches an output (plan D11; `json_member_order` is the one sorted walk of a JSON object).
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(typewright-v1 W0-A): NEW. Session, outcome, vector and host data declared and filled.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): `json_member_order` declared.
//! - 2026-11-12T17:27:30Z @AI(typewright-v1 TW-1 rung 6, the owner: "Yes, one full landing", 2026-11-12): the prose names the one Boa harness by its own name, `typewright-boa` (it said `the predecessor Boa harness`, which is being removed); no code line changed.
//! - 2026-11-20T14:00:43Z @AI(typewright-v1 TW-10 E4, the sibling session shape): `environment_session` declared.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

pub mod console_level;
pub mod console_line;
pub mod dom_event;
pub mod global_path;
pub mod host;
pub mod json_member_order;
pub mod kickoff;
pub mod read_row;
pub mod read_value;
pub mod refusal;
pub mod round_trip_vector;
pub mod script_session;
pub mod script_source;
pub mod session_outcome;
pub mod stub_module;
// TW-10 E4: a session and the environment it runs in, the sibling of `ScriptSession`.
pub mod environment_session;
