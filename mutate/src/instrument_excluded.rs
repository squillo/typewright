//! `INSTRUMENT_EXCLUDED`: the orchestrator modules that cannot change a verdict, so editing one leaves cached kills valid.
//!
//! The list is SHORT ON PURPOSE and errs one way. A module is included in the instrument's identity by default
//! (a new module is covered the moment it exists), and is left out only if it is listed here. Only a module whose
//! work is rendering can be listed: anything that decides what is served from the ledger, what is recorded, how a
//! run is classified or which mutants run changes a verdict's meaning, so it must stay in. A test
//! (`tests/parity_instrument.rs`) fails if any included module refers to a listed one, which is how a listed
//! module that has acquired a job is found.
//!
//! Scott's ruling D3 (2026-10-27): all of `mutate/src` except an explicit leaf list.
//!
//! Revision History
//! - 2026-10-27T23:55:00Z @AI(PRD-875-EXT P14 phase 3): NEW.

/// Module names (file stems under `src/`) that are not part of the instrument's identity.
pub const INSTRUMENT_EXCLUDED: [&str; 1] = ["hit_rate"];
