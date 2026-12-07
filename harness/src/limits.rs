//! The runtime limits and the clock every session starts with.
//!
//! A script that never ends must fail the session, not hang the gate: each limit is a number a failing
//! run can report. The values are generous for generated seam code (a handful of listeners) and small
//! enough that a runaway fails in well under a second.
//!
//! Revision History
//! - 2026-10-23T15:00:30Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T05:00:00Z @AI(typewright-v1 P1): `TIMER_FIRING_LIMIT`, the bound on one `AdvanceTime`.
//! - 2026-10-25T08:20:00Z @AI(typewright-v1 P1): `TIMER_FIRING_LIMIT` 10,000 to 1,000 (the owner's ruling, on a card).
//!   The preamble's "a runaway fails in well under a second" was a claim nobody had measured; for this limit it
//!   was false (a runaway that creates timers ran for over two hours), and is now true of 1,000.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T13:32:28Z @AI(typewright-v1 REFUSED verdict lane, on the owner's ruling "1,000 (Recommended)"): `LOOP_ITERATION_LIMIT` 1,000,000 to 1,000.
//!   A37 (attributes) made the accessible checkbox's fresh-id loop a runaway whose cost grows quadratically, so at
//!   1,000,000 it hung the judge past its limit; at 1,000 the harness suite passes and the runaway fails fast.

/// The most iterations any one loop may run before Boa raises its runtime-limit error.
pub const LOOP_ITERATION_LIMIT: u64 = 1_000;

/// The deepest call recursion before Boa raises its runtime-limit error.
pub const RECURSION_LIMIT: usize = 256;

/// The deepest value stack before Boa raises its runtime-limit error.
pub const STACK_SIZE_LIMIT: usize = 4096;

/// The virtual clock's fixed start, in milliseconds since the epoch: 2026-01-01T00:00:00Z. A session
/// observes the same time on every run, on every machine.
pub const CLOCK_START_MILLIS: u64 = 1_767_225_600_000;

/// The most timer callbacks one `AdvanceTime` may run before the session fails. An interval with a short
/// period over a long span is otherwise an unbounded loop in virtual time; the limit turns it into an error
/// that names itself. 1,000, the value the plan named (typewright-v1 plan D8), re-pinned from 10,000 after a
/// measurement: every firing rereads and rewrites the whole timer table, so a runaway whose callback also
/// creates a timer (the mutation gate's `M25`) costs the SQUARE of this number, and at 10,000 it ran for
/// over two hours without finishing. The largest span any legitimate vector advances fires about a hundred.
pub const TIMER_FIRING_LIMIT: usize = 1_000;
