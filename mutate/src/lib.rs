//! typewright-mutate: the mutation-gate orchestrator for the typewright repository.
//!
//! A test suite that stays green on broken code proves nothing, so a gate breaks the code on purpose, one small
//! literal edit at a time (a MUTANT), and requires the tests to fail. This crate is the typed, tested home of
//! that tool, replacing `scripts/mutate.sh` and `scripts/mutate-all.sh`; the lists they read
//! (`scripts/mutants*.tsv`) keep their format.
//!
//! PHASE 1 is the PURE CORE: no cargo is run and no file is edited.
//! - lists: `MutantRow`, `parse_list`, `read_list`, `ListError`;
//! - one definition of "the nth occurrence": `occurrences` (and `occurrence_count`, `locate_nth`,
//!   `replace_nth` built on it);
//! - where an occurrence falls and whether a row is usable: `classify_occurrence`, `check_fragment`;
//! - the gate table: `GATES`;
//! - what one judge run amounted to: `classify_judge` and `Judged`.
//!
//! PHASE 2 adds the parts that touch the world, kept small and tested on a fixture crate:
//! - one file edit that cannot be left behind: `AppliedEdit` (restored and VERIFIED, `Drop`-safe) over a journal
//!   written before the edit and recovered at the next start (`journal_write`, `journal_pending` and its ordered
//!   reader `journal_entries_for`,
//!   `journal_recover`, `journal_remove`), which covers what no code in the process can (`kill -9`);
//! - one command run with its output in order and a time limit that ends the whole process group: `run_command`;
//! - one mutant, end to end: `run_mutant`, giving a `Verdict` (`decide_verdict`).
//!
//! PHASE 3 is the cache key and the ledger: the answer to "is this exact mutant, on this exact tree, already
//! known to be killed?" so that a resumed or repeated run does not pay for it twice. Every piece is pure unless it
//! says it touches the disk or a process:
//! - hashing: `sha256_hex` (`digest`, the one place), `Key` (a content address that is the only thing that
//!   becomes a path), `encode_fields` (the unambiguous byte layout under every key);
//! - what a verdict depends on: `path_files` (the one traversal of a tree, which refuses a symbolic link and skips
//!   a cargo build directory by its own marker), `tree_files` (a cargo root's package layout), `tree_hash`,
//!   `read_toolchain` / `toolchain_identity`, `ambient_environment`, `GateInputs`, `instrument_identity` (the
//!   orchestrator's own verdict-relevant source), `Gate.reads` and the scan that keeps it honest (`data_reads`,
//!   `include_target`);
//! - the keys: `gate_base` (once per gate) and `mutant_key` (the edit, not the label);
//! - the ledger: `kill_record` (the ONLY way a verdict becomes a record, and only a named kill does),
//!   `record_encode` / `record_decode` (strict, checksummed), `ledger_put` (one atomic rename, no lock) and
//!   `ledger_get` (believes a record only if it deserves it) behind `ledger_path`, `Lookup`;
//! - resume and reporting: `Partition`, `HitRate` (the measured hit rate the design book ch15 §235 requires),
//!   `changed_roots` (the torn-measurement guard, §320).
//!
//! WHAT IS NEW IN SUBSTANCE is `classify_judge`. The bash tool called every non-zero exit after a successful
//! compile a KILL; a test process that aborts also exits 101, so a crash read as the tests catching a bug. Here
//! a kill needs a failing test NAMED in the log; the rest is `Crashed`, a result that is neither a kill nor a
//! survivor: the gate could not measure that mutant.
//!
//! PHASE 5 is the mutation receipt: the tracked file `mutation-receipt.txt` that says every gate held on exactly one
//! tree, written by `receipt write` from the ledger and checked by `receipt verify` (in a fresh clone too):
//! - the format: `Receipt`, `GateEntry`, `JudgedBy`, `RowVerdict`, `receipt_shape`, `receipt_encode`,
//!   `receipt_decode`, `receipt_read`, `receipt_check`, `row_digest`;
//! - the two verbs: `receipt_write_command` and `receipt_verify_command`, over `receipt_build`, `receipt_put`,
//!   `receipt_verify`, `measure_receipt_facts`, `gate_facts_of`, `receipt_tree_moved`, `bash_summary`;
//! - a typed cause for every refusal: `ReceiptProblem` and `receipt_exit`.
//!
//! None of it is reachable from `run_gate`, `instrument_for` or `ambient_from_process`, so all 26 modules are on
//! `INSTRUMENT_EXCLUDED` (the identity moves once, by that edit).
//!
//! Plan: `PRDs/plans/typewright-v1-TYPEWRIGHT-LANDING/P14-MUTATION-LEDGER-PLAN.md` and, for phase 3,
//! `P14-PHASE3-KEY-AND-LEDGER-PLAN.md`. Canon: the design book ch15 §10, §107, §119, §235, §312, §320, §329, §401,
//! and `docs/rules/gate-failure-domains.md` under §78; N_BOOK `1. Getting Started/2. Workspaces.md` (content-addressed
//! caches).
//!
//! Revision History
//! - 2026-10-26T04:40:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-10-26T08:50:00Z @AI(typewright-v1 P14 phase 2): `applied_edit`, the journal, `run_command`, `run_mutant`, `verdict` and `decide_verdict`.
//! - 2026-10-26T12:10:00Z @AI(typewright-v1 P14 phase 2): `journal_entries_for`, the id-ordered reader split out of `journal_pending`.
//! - 2026-10-28T01:30:00Z @AI(typewright-v1 P14 phase 3): the cache key and the ledger (31 modules, see PHASE 3 above); one dependency added, `sha2`.
//! - 2026-11-06T20:00:51Z @AI(typewright-v1 P14 phase 5): the mutation receipt (26 modules, see PHASE 5 above); no dependency added.
//! - 2026-11-15T00:04:00Z @AI(typewright-v1 audit): `#![forbid(unsafe_code)]`, as the generator and the harness already carry.
//! - 2026-11-28T01:06:53Z @AI(typewright-v1 gate speed SPD-2, on the owner's ruling "dom-gen to lane A"): `dom_gen_root`, appended LAST.
//! - 2026-11-28T01:24:59Z @AI(typewright-v1 SPD-3, on the owner's ruling "Two-stage judge"): `staged_judge`, the judge's first stage then the full judge, appended last; no dependency added.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): `checkout_temp_dir`, the folder in the system temp dir for this checkout's unit-test scratch, appended last, test builds only.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T13:19:52Z @AI(typewright-v1 REFUSED verdict, on the owner's ruling "REFUSED verdict (Recommended)"): `refusal` and `decide_refusal`, the REFUSED verdict, appended LAST.
//! - 2026-12-07T16:36:49Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): `refusal_entry` and `refusal_record`, the evidence of a REFUSED row, appended LAST.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): `disk_files`, `file_kind`, `files_port`, `files_port_node` and `memory_files` (the one port and its two adapters) and the test-only `memory_fixture` appended LAST; `checkout_temp_dir` removed with its file, as no test makes a tree in the system temp dir.

#![forbid(unsafe_code)]

pub mod ambient_environment;
pub mod ambient_from_process;
pub mod applied_edit;
pub mod ascii_number;
pub mod baseline;
pub mod bash_evidence;
pub mod bash_summary;
pub mod changed_roots;
pub mod classify_judge;
pub mod classify_occurrence;
pub mod code_position;
pub mod command;
pub mod command_run;
pub mod compare_command;
pub mod compare_outputs;
pub mod comparison;
pub mod compile_failed;
pub mod crash_hint;
pub mod data_read;
pub mod data_reads;
pub mod decide_verdict;
pub mod difference;
pub mod digest;
pub mod dispatch;
pub mod encode_fields;
pub mod entry_name;
pub mod error_exit;
pub mod failing_tests;
pub mod fragment_check;
pub mod gate;
pub mod gate_base;
pub mod gate_counts;
pub mod gate_entry;
pub mod gate_event;
pub mod gate_exit;
pub mod gate_facts;
pub mod gate_facts_of;
pub mod gate_inputs;
pub mod gate_result;
pub mod gate_rows;
pub mod gate_run;
pub mod gates;
pub mod has_failed_result;
pub mod hex_lower;
pub mod hit_rate;
pub mod include_target;
pub mod instrument_excluded;
pub mod instrument_for;
pub mod instrument_identity;
pub mod journal_entries_for;
pub mod journal_entry;
pub mod journal_pending;
pub mod journal_recover;
pub mod journal_remove;
pub mod journal_write;
pub mod judge_arguments;
pub mod judged;
pub mod judged_by;
pub mod key;
pub mod kill_group;
pub mod kill_record;
pub mod killers_text;
pub mod lane;
pub mod ledger_get;
pub mod ledger_keys;
pub mod ledger_path;
pub mod ledger_put;
pub mod ledger_record;
pub mod ledger_remove;
pub mod list_error;
pub mod list_file_path;
pub mod locate_nth;
pub mod lookup;
pub mod measure_gate;
pub mod measure_receipt_facts;
pub mod measure_roots;
pub mod measured_gate;
pub mod mutant_context;
pub mod mutant_key;
pub mod mutant_row;
pub mod mutate_error;
pub mod normalized_lib;
pub mod occurrence_count;
pub mod occurrences;
pub mod options;
pub mod oracle_corpus;
pub mod parse_arguments;
pub mod parse_list;
pub mod partition;
pub mod path_files;
pub mod pending_command;
pub mod position;
pub mod preflight_problems;
pub mod process_alive;
pub mod prune_command;
pub mod prune_plan;
pub mod prune_reason;
pub mod read_list;
pub mod read_toolchain;
pub mod receipt;
pub mod receipt_build;
pub mod receipt_check;
pub mod receipt_decode;
pub mod receipt_encode;
pub mod receipt_exit;
pub mod receipt_facts;
pub mod receipt_gate_clear;
pub mod receipt_problem;
pub mod receipt_put;
pub mod receipt_read;
pub mod receipt_shape;
pub mod receipt_tree_moved;
pub mod receipt_verify;
pub mod receipt_verify_command;
pub mod receipt_write_command;
pub mod record_decode;
pub mod record_encode;
pub mod recover_command;
pub mod render_comparison;
pub mod render_event;
pub mod render_gate_list;
pub mod render_prune;
pub mod render_receipt_summary;
pub mod render_row;
pub mod render_run_summary;
pub mod render_summary;
pub mod replace_nth;
pub mod resolve_settings;
pub mod reverify_pick;
pub mod row_digest;
pub mod row_outcome;
pub mod row_step;
pub mod row_verdict;
pub mod run_command;
pub mod run_exit;
pub mod run_gate;
pub mod run_gates;
pub mod run_lane;
pub mod run_lock;
pub mod run_mutant;
pub mod run_one_gate;
pub mod run_row;
pub mod run_settings;
pub mod select_gates;
pub mod settings_for;
pub mod snapshot_tree;
pub mod tail_lines;
pub mod tests_ran;
pub mod toolchain_identity;
pub mod tree_files;
pub mod tree_hash;
pub mod unix_now;
pub mod verdict;
// Gate speed SPD-2, appended LAST: the `dom-gen` gate's data, the crate files its tests read.
pub mod dom_gen_root;
// Appended LAST (SPD-3, the owner's ruling "Two-stage judge"): a judge's first stage, then the full judge.
pub mod staged_judge;
// Appended LAST (the REFUSED verdict): a row's declared refusal, and the verdict of a row that declares one.
pub mod decide_refusal;
pub mod refusal;
// Appended LAST (the REFUSED record): the ledger record a refusal leaves, and the receipt line that names it.
pub mod refusal_entry;
pub mod refusal_record;
// Appended LAST (0.2.0 no scratch trees, the owner's ruling "Data in, port at the edge"): the one way the orchestrator
// touches files, its node in hexser's graph, what a path holds, and the two adapters (the disk and a tree in memory).
pub mod disk_files;
pub mod file_kind;
pub mod files_port;
pub mod files_port_node;
pub mod memory_files;
// Appended LAST (0.2.0 no scratch trees, the owner's ruling "Read fixtures + gate"): a tracked fixture read into
// memory at its own path, for the tests that run a process in it.
#[cfg(test)]
mod memory_fixture;
