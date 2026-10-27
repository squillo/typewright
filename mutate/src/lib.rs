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
//! WHAT IS NEW IN SUBSTANCE is `classify_judge`. The bash tool called every non-zero exit after a successful
//! compile a KILL; a test process that aborts also exits 101, so a crash read as the tests catching a bug. Here
//! a kill needs a failing test NAMED in the log; the rest is `Crashed`, a result that is neither a kill nor a
//! survivor: the gate could not measure that mutant.
//!
//! Plan: `PRDs/plans/PRD-875-EXT-TYPEWRIGHT-LANDING/P14-MUTATION-LEDGER-PLAN.md`. Canon: SQUILLO_BOOK ch15
//! §119, §235, §312, §320, §329, §401, and `docs/rules/gate-failure-domains.md` under §78.
//!
//! Revision History
//! - 2026-10-26T04:40:00Z @AI(PRD-875-EXT P14 phase 1): NEW.
//! - 2026-10-26T08:50:00Z @AI(PRD-875-EXT P14 phase 2): `applied_edit`, the journal, `run_command`, `run_mutant`, `verdict` and `decide_verdict`.
//! - 2026-10-26T12:10:00Z @AI(PRD-875-EXT P14 phase 2): `journal_entries_for`, the id-ordered reader split out of `journal_pending`.

pub mod applied_edit;
pub mod classify_judge;
pub mod classify_occurrence;
pub mod code_position;
pub mod command_run;
pub mod compile_failed;
pub mod crash_hint;
pub mod decide_verdict;
pub mod failing_tests;
pub mod fragment_check;
pub mod gate;
pub mod gates;
pub mod has_failed_result;
pub mod journal_entries_for;
pub mod journal_entry;
pub mod journal_pending;
pub mod journal_recover;
pub mod journal_remove;
pub mod journal_write;
pub mod judge_arguments;
pub mod judged;
pub mod kill_group;
pub mod lane;
pub mod list_error;
pub mod locate_nth;
pub mod mutant_context;
pub mod mutant_row;
pub mod mutate_error;
pub mod occurrence_count;
pub mod occurrences;
pub mod parse_list;
pub mod position;
pub mod read_list;
pub mod replace_nth;
pub mod run_command;
pub mod run_mutant;
pub mod tests_ran;
pub mod verdict;
