//! `INSTRUMENT_EXCLUDED`: the orchestrator modules that cannot change a verdict, so editing one leaves cached kills valid.
//!
//! The orchestrator's identity (`instrument_identity`) is a hash of its source, because a cached kill is only as good
//! as the code that decided it. Hashing ALL of it would discard every cached kill whenever a flag, a message or a
//! command was added, including a bootstrap that cost hours. the owner's ruling D3 (2026-10-27): hash all of `src/`
//! EXCEPT an explicit list of modules that cannot affect a verdict, with a test that proves the list is safe.
//!
//! WHAT "CANNOT AFFECT A VERDICT" MEANS HERE. A cached fact is "this edit, on this tree, under this judge, is killed
//! by these tests". The code that decides it is everything REACHABLE (outside test code) from the three entry points
//! that produce or consume it: `run_gate` (what is served, run and recorded), `instrument_for` (the identity
//! itself) and `ambient_from_process` (an input of the key). Everything else is the SHELL around that: the command
//! line, the rendering of lines, the lanes and the lock, the corpus snapshot, the journal tools, `prune`,
//! `compare`. The shell is excluded. Two facts make that safe: the core reports through typed events
//! (`GateEvent`) and builds no text, so no rendering code is part of a decision; and what the shell hands the core
//! (the gate table, the options) reaches the key BY VALUE (flags, roots, data and environment are hashed), so a
//! change to it changes the key itself.
//!
//! THE GUARD (`tests/parity_instrument.rs`) computes the reachable set from those three entry points and FAILS if any
//! module on this list is in it. The list may be shorter than the shell (a module left off is conservatively
//! included), never longer. A new module is part of the identity from the moment it exists. KNOWN LIMITS: the scan
//! follows `crate::name::` paths in non-test code, so a verdict decided by a module reached some other way would
//! not be seen; and a NEW entry point that decides records outside `run_gate` would have to be added to the seeds in
//! the test. `resolve_settings` is on the list because it only wires the identity and environment into the
//! settings; a unit test pins that wiring instead.
//!
//! Revision History
//! - 2026-10-27T23:55:00Z @AI(typewright-v1 P14 phase 3): NEW (one module, `hit_rate`).
//! - 2026-10-28T15:40:00Z @AI(typewright-v1 P14 phase 4): the shell, 47 modules, computed as everything unreachable from the three entry points; the guard now computes reachability instead of searching for references.
//! - 2026-11-06T20:01:08Z @AI(typewright-v1 P14 phase 5): +26 modules (the mutation receipt, see lib.rs PHASE 5): none is reachable from `run_gate`, `instrument_for` or `ambient_from_process`, which the guard proves; the identity moves once by this edit.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Module names (file stems under `src/`) that are not part of the instrument's identity.
pub const INSTRUMENT_EXCLUDED: [&str; 73] = [
  "command",
  "compare_command",
  "compare_outputs",
  "comparison",
  "data_read",
  "data_reads",
  "difference",
  "dispatch",
  "error_exit",
  "gate_result",
  "gates",
  "hit_rate",
  "include_target",
  "journal_entries_for",
  "journal_entry",
  "journal_pending",
  "journal_recover",
  "killers_text",
  "ledger_keys",
  "main",
  "options",
  "oracle_corpus",
  "parse_arguments",
  "pending_command",
  "preflight_problems",
  "process_alive",
  "prune_command",
  "prune_plan",
  "prune_reason",
  "recover_command",
  "render_comparison",
  "render_event",
  "render_gate_list",
  "render_prune",
  "render_row",
  "render_run_summary",
  "render_summary",
  "resolve_settings",
  "run_exit",
  "run_gates",
  "run_lane",
  "run_lock",
  "run_one_gate",
  "select_gates",
  "settings_for",
  "snapshot_tree",
  "unix_now",
  "bash_evidence",
  "bash_summary",
  "gate_entry",
  "gate_facts",
  "gate_facts_of",
  "judged_by",
  "measure_receipt_facts",
  "receipt",
  "receipt_build",
  "receipt_check",
  "receipt_decode",
  "receipt_encode",
  "receipt_exit",
  "receipt_facts",
  "receipt_gate_clear",
  "receipt_problem",
  "receipt_put",
  "receipt_read",
  "receipt_shape",
  "receipt_tree_moved",
  "receipt_verify",
  "receipt_verify_command",
  "receipt_write_command",
  "render_receipt_summary",
  "row_digest",
  "row_verdict",
];
