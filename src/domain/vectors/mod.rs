//! Round-trip vectors: the pure data every executor runs and every outcome it returns.
//!
//! A vector says, in Rust, what a session loads (`ScriptSession`), what the host starts as
//! (`host::HostFixture`), what to call and what to read back, and what Rust expects to come out
//! (`SessionOutcome`). The one Boa harness (`squillo_tsgen_boa`) executes it today; the real-browser
//! executors (QA-BROWSER: Chrome over CDP, WebKit) execute the SAME types without depending on the
//! Boa crate, which is why these types live in the core (dependencies point inward; PRD-875 plan
//! W0-A CORRECTED 2026-10-15). Data only: no I/O, no clock, and no map iteration whose order
//! reaches an output (plan D11; `json_member_order` is the one sorted walk of a JSON object).
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(PRD-875 W0-A): NEW. Session, outcome, vector and host data declared and filled.
//! - 2026-10-15T05:00:00Z @AI(PRD-875 W0-A review fix): `json_member_order` declared.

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
