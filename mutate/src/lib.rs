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
//! - resume and reporting: `Partition`, `HitRate` (the measured hit rate SQUILLO_BOOK ch15 §235 requires),
//!   `changed_roots` (the torn-measurement guard, §320).
//!
//! WHAT IS NEW IN SUBSTANCE is `classify_judge`. The bash tool called every non-zero exit after a successful
//! compile a KILL; a test process that aborts also exits 101, so a crash read as the tests catching a bug. Here
//! a kill needs a failing test NAMED in the log; the rest is `Crashed`, a result that is neither a kill nor a
//! survivor: the gate could not measure that mutant.
//!
//! Plan: `PRDs/plans/PRD-875-EXT-TYPEWRIGHT-LANDING/P14-MUTATION-LEDGER-PLAN.md` and, for phase 3,
//! `P14-PHASE3-KEY-AND-LEDGER-PLAN.md`. Canon: SQUILLO_BOOK ch15 §10, §107, §119, §235, §312, §320, §329, §401,
//! and `docs/rules/gate-failure-domains.md` under §78; N_BOOK `1. Getting Started/2. Workspaces.md` (content-addressed
//! caches).
//!
//! Revision History
//! - 2026-10-26T04:40:00Z @AI(PRD-875-EXT P14 phase 1): NEW.
//! - 2026-10-26T08:50:00Z @AI(PRD-875-EXT P14 phase 2): `applied_edit`, the journal, `run_command`, `run_mutant`, `verdict` and `decide_verdict`.
//! - 2026-10-26T12:10:00Z @AI(PRD-875-EXT P14 phase 2): `journal_entries_for`, the id-ordered reader split out of `journal_pending`.
//! - 2026-10-28T01:30:00Z @AI(PRD-875-EXT P14 phase 3): the cache key and the ledger (31 modules, see PHASE 3 above); one dependency added, `sha2`.

pub mod ambient_environment;
pub mod applied_edit;
pub mod changed_roots;
pub mod classify_judge;
pub mod classify_occurrence;
pub mod code_position;
pub mod command_run;
pub mod compile_failed;
pub mod crash_hint;
pub mod data_read;
pub mod data_reads;
pub mod decide_verdict;
pub mod digest;
pub mod encode_fields;
pub mod entry_name;
pub mod failing_tests;
pub mod fragment_check;
pub mod gate;
pub mod gate_base;
pub mod gate_inputs;
pub mod gates;
pub mod has_failed_result;
pub mod hex_lower;
pub mod hit_rate;
pub mod include_target;
pub mod instrument_excluded;
pub mod instrument_identity;
pub mod journal_entries_for;
pub mod journal_entry;
pub mod journal_pending;
pub mod journal_recover;
pub mod journal_remove;
pub mod journal_write;
pub mod judge_arguments;
pub mod judged;
pub mod key;
pub mod kill_group;
pub mod kill_record;
pub mod lane;
pub mod ledger_get;
pub mod ledger_path;
pub mod ledger_put;
pub mod ledger_record;
pub mod list_error;
pub mod locate_nth;
pub mod lookup;
pub mod mutant_context;
pub mod mutant_key;
pub mod mutant_row;
pub mod mutate_error;
pub mod normalized_lib;
pub mod occurrence_count;
pub mod occurrences;
pub mod parse_list;
pub mod partition;
pub mod path_files;
pub mod position;
pub mod read_list;
pub mod read_toolchain;
pub mod record_decode;
pub mod record_encode;
pub mod replace_nth;
pub mod run_command;
pub mod run_mutant;
pub mod tests_ran;
pub mod toolchain_identity;
pub mod tree_files;
pub mod tree_hash;
pub mod verdict;
