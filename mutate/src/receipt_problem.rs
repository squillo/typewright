//! `ReceiptProblem`: every way a receipt can be unreadable, wrong, stale, or impossible to write, as a value.
//!
//! One variant per cause and no catch-all, because a cause with no name cannot be told apart from another one. Each
//! variant owns its exit code (`exit`, the way `GateExit::code` lives beside its enum) by one rule: exit 2 when the
//! receipt or an input cannot be read or used as itself; exit 1 when it parses and says something different from the
//! tree or from the gate table; exit 5 and exit 6 when the tree could not be measured at all (the design book ch15
//! §78), which is never a pass and never folded into 1; and `Measure` takes the exit of the error inside it (3 for a
//! failed restore, 2 for anything else). Messages name the cause and the gate, field or path they are about, and a
//! name that came from the receipt file is printed with `{:?}`, so a control character in it is escaped and never
//! reaches a terminal raw. A digest is a `String` of 64 hex digits because `Key` has no `Display`. No variant holds
//! more than four `String`s: `clippy::result_large_err` (128 bytes) fails `verify.sh` for a bigger one.
//!
//! Revision History
//! - 2026-11-06T19:42:55Z @AI(typewright-v1 P14 phase 5): NEW.
//! - 2026-11-06T20:10:20Z @AI(typewright-v1 P14 phase 5, orchestrator): the 48-character name cut had three homes (a private const in receipt_shape, receipt_decode and receipt_verify); it is now `ReceiptProblem::NAME_CUT` and `ReceiptProblem::cut`, ONE home.
//! - 2026-11-06T20:43:29Z @AI(typewright-v1 P14 phase 5, orchestrator): a test of `NAME_CUT` and `cut` themselves (they were pinned only through one caller); found when the mutation rows were written.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T16:34:42Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): `RefusalRecord` (write: no usable refusal record, exit 2) and `RefusalMismatch` (verify: the receipt's refusal lines and the tree's declarations differ, exit 1), appended last.
//! - 2026-12-07T21:28:23Z @AI(typewright-v1 receipt v2, on the owner's ruling "v2, test example to v3 (Recommended)"): the unknown-field message names receipt v2, and the unknown-version display example is now `v3`.

/// A reason a receipt cannot be read, trusted, built or written.
#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
pub enum ReceiptProblem {
  /// No receipt file exists at `path`.
  #[error(
    "no receipt at {path}: run `typewright-mutate receipt write` once the ledger holds this tree's kills"
  )]
  Absent {
    /// The path that was looked at.
    path: std::string::String,
  },
  /// The receipt could not be read: a permission error, or a symbolic link, directory or other odd file.
  #[error("cannot read the receipt {path}: {reason}")]
  Unreadable {
    /// The path.
    path: std::string::String,
    /// Why.
    reason: std::string::String,
  },
  /// The receipt is larger than the limit.
  #[error(
    "the receipt is larger than {limit} bytes (read at least {found_at_least}): it is not a receipt"
  )]
  Oversize {
    /// The limit in bytes.
    limit: usize,
    /// How many bytes were found, at least.
    found_at_least: usize,
  },
  /// The receipt is not UTF-8.
  #[error("the receipt is not UTF-8 (valid up to byte {valid_up_to})")]
  NotUtf8 {
    /// The offset of the first byte that is not UTF-8.
    valid_up_to: usize,
  },
  /// The receipt holds a NUL byte.
  #[error("the receipt holds a NUL byte at offset {offset}")]
  Nul {
    /// The offset of the first NUL.
    offset: usize,
  },
  /// The receipt does not end with a line feed (this includes the empty file).
  #[error("the receipt does not end with a line break: it is cut short")]
  Truncated,
  /// The first line is not a receipt header at all.
  #[error("the first line is not `typewright-mutate receipt v<N>`: this is not a receipt")]
  BadHeader,
  /// The header names a format version this tool does not read.
  #[error(
    "receipt format v{found:?} is not known to this tool (it reads v1): update the tool or rewrite the receipt"
  )]
  UnknownVersion {
    /// The digits after `v`.
    found: std::string::String,
  },
  /// A line the format requires is missing or is not where the format puts it.
  #[error("line {line}: the field `{field}` is missing or not where the format puts it")]
  MissingField {
    /// The 1-based line.
    line: usize,
    /// The field's name.
    field: std::string::String,
  },
  /// A line or column the format does not have.
  #[error("line {line}: {name:?} is not a field of receipt v2")]
  UnknownField {
    /// The 1-based line.
    line: usize,
    /// What was found there, cut short.
    name: std::string::String,
  },
  /// A value is not in its exact form.
  #[error(
    "line {line}: the value of `{field}` is not in its exact form (64 lowercase hex, a canonical number, or a closed word)"
  )]
  BadValue {
    /// The 1-based line.
    line: usize,
    /// The field's name.
    field: std::string::String,
  },
  /// The check line does not match the receipt.
  #[error("the check line does not match the receipt: it was edited by hand or damaged")]
  BadCheck,
  /// A gate appears more than once.
  #[error("gate `{name}` appears more than once")]
  DuplicateGate {
    /// The gate's name.
    name: std::string::String,
  },
  /// A gate that is not in the gate table.
  #[error("gate {name:?} is not in this tool's gate table")]
  ExtraGate {
    /// The name, cut short.
    name: std::string::String,
  },
  /// A gate in the gate table that the receipt lacks.
  #[error("gate `{name}` is in the gate table but not in the receipt: the receipt predates it")]
  MissingGate {
    /// The gate's name.
    name: std::string::String,
  },
  /// The gates are in another order than the table's.
  #[error("gate {position}: the receipt has `{found}` where the table has `{expected}`")]
  WrongOrder {
    /// The 1-based position of the first difference.
    position: usize,
    /// The gate the receipt has there.
    found: std::string::String,
    /// The gate the table has there.
    expected: std::string::String,
  },
  /// A gate names another gate's list.
  #[error("gate `{gate}` names the list {found:?}; the table says `{expected}`")]
  WrongList {
    /// The gate.
    gate: std::string::String,
    /// The list the receipt names, cut short.
    found: std::string::String,
    /// The list the table names.
    expected: std::string::String,
  },
  /// A gate is judged by the wrong judge: only the orchestrator's own gate is bash-judged.
  #[error(
    "gate `{gate}` must be judged by {expected}: the receipt says otherwise (the design book ch15 §78)"
  )]
  WrongJudge {
    /// The gate.
    gate: std::string::String,
    /// The judge the table requires: `bash` or `runner`.
    expected: std::string::String,
  },
  /// A gate has no mutants.
  #[error("gate `{gate}` has no mutants: a gate that judged nothing has not passed")]
  EmptyGate {
    /// The gate.
    gate: std::string::String,
  },
  /// A gate's killed and expected counts do not add up to its rows.
  #[error(
    "gate `{gate}`: {rows} mutant(s) but killed {killed} plus expected {expected} is not {rows}: the gate did not hold"
  )]
  NotAllKilled {
    /// The gate.
    gate: std::string::String,
    /// How many rows.
    rows: usize,
    /// How many killed.
    killed: usize,
    /// How many expected to survive.
    expected: usize,
  },
  /// The orchestrator changed since the receipt was written.
  #[error(
    "the orchestrator changed since the receipt was written: receipt {receipt}, this tree {measured}"
  )]
  InstrumentMismatch {
    /// The key in the receipt.
    receipt: std::string::String,
    /// The key measured now.
    measured: std::string::String,
  },
  /// The toolchain differs from the one the receipt was written under.
  #[error(
    "the toolchain differs from the one the receipt was written under: receipt {receipt}, here {measured}"
  )]
  ToolchainMismatch {
    /// The key in the receipt.
    receipt: std::string::String,
    /// The key measured now.
    measured: std::string::String,
  },
  /// A gate's inputs changed.
  #[error(
    "gate `{gate}`: its inputs changed (judged source, data, flags or environment): receipt base {receipt}, here {measured}"
  )]
  BaseMismatch {
    /// The gate.
    gate: std::string::String,
    /// The base in the receipt.
    receipt: std::string::String,
    /// The base measured now.
    measured: std::string::String,
  },
  /// A gate's list changed.
  #[error(
    "gate `{gate}`: the mutant list changed since the receipt was written: receipt {receipt}, here {measured}"
  )]
  ListDigestMismatch {
    /// The gate.
    gate: std::string::String,
    /// The list digest in the receipt.
    receipt: std::string::String,
    /// The list digest measured now.
    measured: std::string::String,
  },
  /// A gate's row count, killed count or expected count differs from the list's.
  #[error("gate `{gate}`: {field} is {receipt} in the receipt and {measured} in the list")]
  RowCountMismatch {
    /// The gate.
    gate: std::string::String,
    /// Which count: `rows`, `killed` or `expected`.
    field: std::string::String,
    /// The count in the receipt.
    receipt: usize,
    /// The count in the list.
    measured: usize,
  },
  /// A gate's rows are not the ones the receipt committed to.
  #[error(
    "gate `{gate}`: the rows are not the ones the receipt committed to: receipt {receipt}, here {measured}"
  )]
  RowDigestMismatch {
    /// The gate.
    gate: std::string::String,
    /// The row digest in the receipt.
    receipt: std::string::String,
    /// The row digest measured now.
    measured: std::string::String,
  },
  /// The bash-judged gate's tree changed after the bash run.
  #[error(
    "gate `{gate}`: judged by the bash tool on a `mutate/` tree that has since changed: receipt {receipt}, here {measured}; rerun the bash gate, then `receipt write`"
  )]
  TreeStale {
    /// The gate.
    gate: std::string::String,
    /// The tree key in the receipt.
    receipt: std::string::String,
    /// The tree key measured now.
    measured: std::string::String,
  },
  /// A gate's list cannot be used.
  #[error("gate `{gate}`: cannot use the mutant list: {reason}")]
  ListUnreadable {
    /// The gate.
    gate: std::string::String,
    /// Why.
    reason: std::string::String,
  },
  /// A gate could not be measured.
  #[error("gate `{gate}`: could not measure: {error}")]
  Measure {
    /// The gate.
    gate: std::string::String,
    /// What failed.
    error: crate::mutate_error::MutateError,
  },
  /// The roots measured at the end differ from those measured at the start.
  #[error(
    "the tree changed while the receipt was being checked ({roots:?}): the check measured a tree that no longer exists"
  )]
  TreeMoved {
    /// The names of the roots whose hash differs.
    roots: std::vec::Vec<std::string::String>,
  },
  /// A mutation may be live, so nothing can be measured.
  #[error("a mutation may be live, so the tree cannot be checked: {lines:?}")]
  Pending {
    /// What is pending, one line each.
    lines: std::vec::Vec<std::string::String>,
  },
  /// A row with no note has no record of a kill in the ledger.
  #[error(
    "gate `{gate}`: no recorded kill for `{label}` (key {key}): it may have survived, not compiled, crashed or never run; the ledger does not say which"
  )]
  RecordMissing {
    /// The gate.
    gate: std::string::String,
    /// The row's label.
    label: std::string::String,
    /// The row's key.
    key: std::string::String,
  },
  /// A ledger record cannot be believed.
  #[error("gate `{gate}`: the record for `{label}` (key {key}) cannot be believed: {reason}")]
  RecordUnreadable {
    /// The gate.
    gate: std::string::String,
    /// The row's label.
    label: std::string::String,
    /// The row's key.
    key: std::string::String,
    /// Why.
    reason: std::string::String,
  },
  /// A record was made under another base than this gate's.
  #[error(
    "gate `{gate}`: the record for `{label}` was made under base {recorded}, not this gate's {measured}"
  )]
  RecordBaseMismatch {
    /// The gate.
    gate: std::string::String,
    /// The row's label.
    label: std::string::String,
    /// The base the record carries.
    recorded: std::string::String,
    /// The gate's base.
    measured: std::string::String,
  },
  /// The bash gate's output cannot be used as evidence.
  #[error("the bash gate's output cannot be used: {reason}")]
  BashSummary {
    /// Why.
    reason: std::string::String,
  },
  /// The bash gate's summary reports a mutant that did not die.
  #[error(
    "the bash gate did not hold: {survived} survived, {invalid} invalid, {not_applied} not applied"
  )]
  BashNotClean {
    /// How many survived.
    survived: usize,
    /// How many did not compile.
    invalid: usize,
    /// How many could not be applied.
    not_applied: usize,
  },
  /// The receipt could not be written (appended LAST: the design book ch15 §172).
  #[error("cannot write the receipt {path}: {reason}")]
  WriteFailed {
    /// The path.
    path: std::string::String,
    /// Why.
    reason: std::string::String,
  },
  /// A row declares a refusal and the ledger holds no refusal record that certifies it (appended LAST).
  #[error("gate `{gate}`: no usable refusal record for `{label}`: {reason}")]
  RefusalRecord {
    /// The gate.
    gate: std::string::String,
    /// The row's label.
    label: std::string::String,
    /// Why.
    reason: std::string::String,
  },
  /// The receipt's `refusal` lines and the tree's declared refusals differ (appended LAST).
  #[error("gate `{gate}`: the refusal of `{label}` does not match the receipt: {reason}")]
  RefusalMismatch {
    /// The gate.
    gate: std::string::String,
    /// The row's label.
    label: std::string::String,
    /// How.
    reason: std::string::String,
  },
}

impl ReceiptProblem {
  /// The exit this problem gives: 1 the receipt contradicts the tree or the table, 2 an input cannot be read or
  /// used, 5 the tree moved, 6 a mutation may be live, and for `Measure` whatever the error inside it gives.
  pub fn exit(&self) -> crate::gate_exit::GateExit {
    match self {
      Self::ExtraGate { .. }
      | Self::MissingGate { .. }
      | Self::WrongOrder { .. }
      | Self::WrongList { .. }
      | Self::WrongJudge { .. }
      | Self::EmptyGate { .. }
      | Self::NotAllKilled { .. }
      | Self::InstrumentMismatch { .. }
      | Self::ToolchainMismatch { .. }
      | Self::BaseMismatch { .. }
      | Self::ListDigestMismatch { .. }
      | Self::RowCountMismatch { .. }
      | Self::RowDigestMismatch { .. }
      | Self::TreeStale { .. }
      | Self::BashNotClean { .. }
      | Self::RefusalMismatch { .. } => crate::gate_exit::GateExit::Failed,
      Self::Absent { .. }
      | Self::Unreadable { .. }
      | Self::Oversize { .. }
      | Self::NotUtf8 { .. }
      | Self::Nul { .. }
      | Self::Truncated
      | Self::BadHeader
      | Self::UnknownVersion { .. }
      | Self::MissingField { .. }
      | Self::UnknownField { .. }
      | Self::BadValue { .. }
      | Self::BadCheck
      | Self::DuplicateGate { .. }
      | Self::ListUnreadable { .. }
      | Self::RecordMissing { .. }
      | Self::RecordUnreadable { .. }
      | Self::RecordBaseMismatch { .. }
      | Self::BashSummary { .. }
      | Self::WriteFailed { .. }
      | Self::RefusalRecord { .. } => crate::gate_exit::GateExit::Refused,
      Self::TreeMoved { .. } => crate::gate_exit::GateExit::TreeChanged,
      Self::Pending { .. } => crate::gate_exit::GateExit::JournalPending,
      Self::Measure { error, .. } => crate::error_exit::error_exit(error),
    }
  }

  /// How many characters of a name that came from a file a problem may carry: a hostile receipt is never echoed
  /// whole.
  pub const NAME_CUT: usize = 48;

  /// `text` cut to `NAME_CUT` characters (characters, not bytes): the one place a name read from a file is made
  /// short enough to put in a problem.
  pub fn cut(text: &str) -> std::string::String {
    text.chars().take(Self::NAME_CUT).collect()
  }
}

#[cfg(test)]
mod tests {
  type Problem = super::ReceiptProblem;
  type Error = crate::mutate_error::MutateError;
  /// The exit code the table gives a problem, the problem, and phrases its message must hold.
  type Case = (i32, Problem, std::vec::Vec<&'static str>);

  fn t(value: &str) -> std::string::String {
    value.to_string()
  }

  fn case(code: i32, problem: Problem, phrases: &[&'static str]) -> Case {
    (code, problem, phrases.to_vec())
  }

  fn read_cases() -> std::vec::Vec<Case> {
    let mut cases = read_cases_head();
    cases.extend(read_cases_tail());
    cases
  }

  fn read_cases_head() -> std::vec::Vec<Case> {
    std::vec![
      case(
        2,
        Problem::Absent {
          path: t("/r/mutation-receipt.txt")
        },
        &[
          "no receipt at",
          "/r/mutation-receipt.txt",
          "receipt write",
          "this tree's kills"
        ]
      ),
      case(
        2,
        Problem::Unreadable {
          path: t("/r/p"),
          reason: t("permission denied")
        },
        &["cannot read the receipt", "/r/p", "permission denied"]
      ),
      case(
        2,
        Problem::Oversize {
          limit: 65_536,
          found_at_least: 70_001
        },
        &["larger than 65536 bytes", "at least 70001"]
      ),
    ]
  }

  fn read_cases_tail() -> std::vec::Vec<Case> {
    std::vec![
      case(
        2,
        Problem::NotUtf8 { valid_up_to: 12 },
        &["not UTF-8", "byte 12"]
      ),
      case(2, Problem::Nul { offset: 34 }, &["NUL byte", "offset 34"]),
      case(
        2,
        Problem::Truncated,
        &["does not end with a line break", "cut short"]
      ),
      case(
        2,
        Problem::BadHeader,
        &[
          "first line is not",
          "typewright-mutate receipt v<N>",
          "not a receipt"
        ]
      ),
      case(
        2,
        Problem::UnknownVersion { found: t("3") },
        &["v\"3\"", "not known to this tool", "update the tool"]
      ),
    ]
  }

  fn decode_cases() -> std::vec::Vec<Case> {
    std::vec![
      case(
        2,
        Problem::MissingField {
          line: 7,
          field: t("check")
        },
        &["line 7", "`check`", "missing"]
      ),
      case(
        2,
        Problem::UnknownField {
          line: 9,
          name: t("gatex")
        },
        &["line 9", "\"gatex\"", "not a field of receipt v2"]
      ),
      case(
        2,
        Problem::BadValue {
          line: 5,
          field: t("rows")
        },
        &["line 5", "`rows`", "exact form", "closed word"]
      ),
      case(
        2,
        Problem::BadCheck,
        &["check line", "edited by hand or damaged"]
      ),
    ]
  }

  fn shape_cases() -> std::vec::Vec<Case> {
    std::vec![
      case(
        2,
        Problem::DuplicateGate { name: t("digest") },
        &["`digest`", "more than once"]
      ),
      case(
        1,
        Problem::ExtraGate { name: t("foo") },
        &["\"foo\"", "not in this tool's gate table"]
      ),
      case(
        1,
        Problem::MissingGate { name: t("sink") },
        &["`sink`", "not in the receipt", "predates it"]
      ),
      case(
        1,
        Problem::WrongOrder {
          position: 2,
          found: t("sink"),
          expected: t("digest")
        },
        &["gate 2", "has `sink`", "table has `digest`"]
      ),
      case(
        1,
        Problem::WrongList {
          gate: t("digest"),
          found: t("mutants-sink.tsv"),
          expected: t("mutants-digest.tsv")
        },
        &["`digest`", "\"mutants-sink.tsv\"", "`mutants-digest.tsv`"]
      ),
    ]
  }

  fn count_cases() -> std::vec::Vec<Case> {
    std::vec![
      case(
        1,
        Problem::WrongJudge {
          gate: t("mutate"),
          expected: t("bash")
        },
        &["`mutate`", "must be judged by bash", "otherwise"]
      ),
      case(
        1,
        Problem::EmptyGate { gate: t("tree") },
        &["`tree`", "has no mutants", "has not passed"]
      ),
      case(
        1,
        Problem::NotAllKilled {
          gate: t("host"),
          rows: 10,
          killed: 7,
          expected: 2
        },
        &[
          "`host`",
          "10 mutant(s)",
          "killed 7",
          "expected 2",
          "did not hold"
        ]
      ),
    ]
  }

  fn changed_cases() -> std::vec::Vec<Case> {
    std::vec![
      case(
        1,
        Problem::InstrumentMismatch {
          receipt: t("RRR"),
          measured: t("MMM")
        },
        &["orchestrator changed", "receipt RRR", "this tree MMM"]
      ),
      case(
        1,
        Problem::ToolchainMismatch {
          receipt: t("RRR"),
          measured: t("MMM")
        },
        &["toolchain differs", "receipt RRR", "here MMM"]
      ),
      case(
        1,
        Problem::BaseMismatch {
          gate: t("sink"),
          receipt: t("RRR"),
          measured: t("MMM")
        },
        &["`sink`", "inputs changed", "receipt base RRR", "here MMM"]
      ),
      case(
        1,
        Problem::ListDigestMismatch {
          gate: t("sink"),
          receipt: t("RRR"),
          measured: t("MMM")
        },
        &["`sink`", "mutant list changed", "receipt RRR", "here MMM"]
      ),
    ]
  }

  fn differs_cases() -> std::vec::Vec<Case> {
    let mut cases = differs_cases_head();
    cases.extend(differs_cases_tail());
    cases
  }

  fn differs_cases_head() -> std::vec::Vec<Case> {
    std::vec![
      case(
        1,
        Problem::RowCountMismatch {
          gate: t("sink"),
          field: t("killed"),
          receipt: 5,
          measured: 6
        },
        &["`sink`", "killed is 5 in the receipt and 6 in the list"]
      ),
      case(
        1,
        Problem::RowDigestMismatch {
          gate: t("sink"),
          receipt: t("RRR"),
          measured: t("MMM")
        },
        &[
          "`sink`",
          "not the ones the receipt committed to",
          "receipt RRR",
          "here MMM"
        ]
      ),
    ]
  }

  fn differs_cases_tail() -> std::vec::Vec<Case> {
    std::vec![
      case(
        1,
        Problem::TreeStale {
          gate: t("mutate"),
          receipt: t("RRR"),
          measured: t("MMM")
        },
        &[
          "`mutate`",
          "bash tool",
          "`mutate/` tree",
          "has since changed",
          "receipt RRR",
          "here MMM",
          "`receipt write`"
        ]
      ),
      case(
        2,
        Problem::ListUnreadable {
          gate: t("tree"),
          reason: t("not UTF-8")
        },
        &["`tree`", "cannot use the mutant list", "not UTF-8"]
      ),
    ]
  }

  fn measure_cases() -> std::vec::Vec<Case> {
    std::vec![
      case(
        2,
        Problem::Measure {
          gate: t("oracle"),
          error: Error::Refused {
            path: t("fixture"),
            reason: t("symbolic link")
          }
        },
        &["`oracle`", "could not measure", "fixture", "symbolic link"]
      ),
      case(
        5,
        Problem::TreeMoved {
          roots: std::vec![t("mutate")]
        },
        &[
          "changed while the receipt was being checked",
          "[\"mutate\"]"
        ]
      ),
      case(
        6,
        Problem::Pending {
          lines: std::vec![t("PENDING x")]
        },
        &["a mutation may be live", "[\"PENDING x\"]"]
      ),
      case(
        2,
        Problem::BashSummary {
          reason: t("no summary line")
        },
        &["bash gate's output cannot be used", "no summary line"]
      ),
    ]
  }

  fn record_cases() -> std::vec::Vec<Case> {
    let mut cases = record_cases_head();
    cases.extend(record_cases_tail());
    cases
  }

  fn record_cases_head() -> std::vec::Vec<Case> {
    std::vec![
      case(
        2,
        Problem::RecordMissing {
          gate: t("host"),
          label: t("H01-x"),
          key: t("KEY")
        },
        &[
          "`host`",
          "`H01-x`",
          "key KEY",
          "no recorded kill",
          "does not say which"
        ]
      ),
      case(
        2,
        Problem::RecordUnreadable {
          gate: t("host"),
          label: t("H01-x"),
          key: t("KEY"),
          reason: t("bad check")
        },
        &[
          "`host`",
          "`H01-x`",
          "key KEY",
          "cannot be believed",
          "bad check"
        ]
      ),
    ]
  }

  fn record_cases_tail() -> std::vec::Vec<Case> {
    std::vec![
      case(
        2,
        Problem::RecordBaseMismatch {
          gate: t("host"),
          label: t("H01-x"),
          recorded: t("REC"),
          measured: t("MEAS")
        },
        &["`host`", "`H01-x`", "base REC", "not this gate's MEAS"]
      ),
      case(
        1,
        Problem::BashNotClean {
          survived: 1,
          invalid: 2,
          not_applied: 3
        },
        &["1 survived", "2 invalid", "3 not applied"]
      ),
      case(
        2,
        Problem::WriteFailed {
          path: t("/r/mutation-receipt.txt"),
          reason: t("disk full")
        },
        &[
          "cannot write the receipt",
          "/r/mutation-receipt.txt",
          "disk full"
        ]
      ),
    ]
  }

  /// One value of every variant, with the exit the table gives it and phrases its message must hold.
  fn every_case() -> std::vec::Vec<Case> {
    [
      read_cases(),
      decode_cases(),
      shape_cases(),
      count_cases(),
      changed_cases(),
      differs_cases(),
      measure_cases(),
      record_cases(),
    ]
    .concat()
  }

  fn variant_name(problem: &Problem) -> std::string::String {
    std::format!("{problem:?}")
      .split(|character: char| !character.is_ascii_alphanumeric())
      .next()
      .unwrap_or_default()
      .to_string()
  }

  #[test]
  fn every_problem_has_the_exit_code_the_refusal_table_gives_it() {
    // Test: one value of each of the 37 variants gives the exit the refusal table names (the literals are in this
    // test, not read from the code); apart from `Measure`, which is tested on its own, 19 give 2, 15 give 1,
    // `TreeMoved` gives 5 and `Pending` gives 6; the 37 variant names are all different.
    // Justification: the exit code is what a script reads. 1 means the receipt contradicts the tree (a push is
    // wrong), 2 means an input is unusable, 5 and 6 mean nothing could be measured; moving a variant from one group
    // to another changes what a driver does about it.
    let cases = every_case();
    std::assert_eq!(cases.len(), 37);
    for (code, problem, _) in &cases {
      std::assert_eq!(problem.exit().code(), *code, "{problem:?}");
    }
    let fixed = |code: i32| {
      cases
        .iter()
        .filter(|(expected, problem, _)| {
          *expected == code && !std::matches!(problem, Problem::Measure { .. })
        })
        .count()
    };
    std::assert_eq!(fixed(2), 19);
    std::assert_eq!(fixed(1), 15);
    std::assert_eq!(fixed(5), 1);
    std::assert_eq!(fixed(6), 1);
    let names: std::collections::HashSet<std::string::String> = cases
      .iter()
      .map(|(_, problem, _)| variant_name(problem))
      .collect();
    std::assert_eq!(names.len(), 37);
  }

  #[test]
  fn a_measure_problem_takes_the_exit_of_the_error_inside_it() {
    // Test: a `Measure` holding `RestoreFailed` gives exit 3; one holding `Refused`, `Read`, `Write`, `Spawn` or
    // `Journal` gives exit 2.
    // Justification: a failed restore means a source file may still hold a mutation, which stops everything; a
    // `Measure` that always gave 2 would report that as a plain refusal, and one that always gave 3 would stop a
    // run for a missing list.
    let measure = |error| Problem::Measure {
      gate: t("oracle"),
      error,
    };
    std::assert_eq!(
      measure(Error::RestoreFailed {
        path: t("p"),
        reason: t("r")
      })
      .exit()
      .code(),
      3
    );
    for error in [
      Error::Refused {
        path: t("p"),
        reason: t("r"),
      },
      Error::Read {
        path: t("p"),
        reason: t("r"),
      },
      Error::Write {
        path: t("p"),
        reason: t("r"),
      },
      Error::Spawn {
        command: t("c"),
        reason: t("r"),
      },
      Error::Journal {
        path: t("p"),
        reason: t("r"),
      },
    ] {
      std::assert_eq!(measure(error.clone()).exit().code(), 2, "{error:?}");
    }
  }

  #[test]
  fn every_message_names_its_cause_and_the_gate_or_field_it_is_about() {
    // Test: for one value of each of the 37 variants, `to_string()` holds every phrase listed with it (the gate,
    // field, path or count it is about, and the cause words), is a single line, and no two variants print the same
    // text.
    // Justification: a message is the operator's only clue. A refusal that does not say which gate or which line it
    // is about, or that is a bare "red", sends them to read source; one that drops a field (swapped receipt and
    // measured values, a lost gate name) hides the cause.
    let cases = every_case();
    std::assert_eq!(cases.len(), 37);
    let mut seen = std::collections::HashSet::new();
    for (_, problem, phrases) in &cases {
      let message = problem.to_string();
      for phrase in phrases {
        std::assert!(message.contains(phrase), "{phrase:?} not in {message:?}");
      }
      std::assert!(!message.contains('\n'), "{message:?}");
      std::assert!(seen.insert(message.clone()), "{message:?} is not unique");
    }
  }

  #[test]
  fn a_hostile_name_is_printed_escaped_never_raw() {
    // Test: an `ExtraGate`, an `UnknownField`, a `WrongList` and an `UnknownVersion` carrying an ESC, a CR, an LF,
    // a TAB and a NUL print with no control character in the text and with the ESC spelled out as `\u{1b}`.
    // Justification: these four hold text that came out of the receipt file, which anyone can edit. Printed raw, an
    // escape sequence in it would rewrite the operator's terminal (hide the error, fake a line, set the title); the
    // `{:?}` in these messages is the defence.
    let hostile = "a\u{1b}[31m\r\n\t\0b";
    let problems = [
      Problem::ExtraGate { name: t(hostile) },
      Problem::UnknownField {
        line: 4,
        name: t(hostile),
      },
      Problem::WrongList {
        gate: t("digest"),
        found: t(hostile),
        expected: t("mutants-digest.tsv"),
      },
      Problem::UnknownVersion { found: t(hostile) },
    ];
    for problem in &problems {
      let message = problem.to_string();
      std::assert!(
        !message.chars().any(char::is_control),
        "{message:?} holds a control character"
      );
      std::assert!(message.contains("\\u{1b}"), "{message:?}");
    }
  }

  #[test]
  fn a_name_from_a_file_is_cut_to_forty_eight_characters_never_to_forty_eight_bytes() {
    // Test: `NAME_CUT` is 48; `cut` keeps an empty name and names of 47 and 48 characters whole, drops the last
    // character of one of 49, and cuts 49 two-byte characters to 48 CHARACTERS (96 bytes), so it never splits one.
    // Justification: `cut` is the one place a name read from a file is made short enough to put in a problem
    // (the shape check, the decoder and the verifier all call it); its limit and its way of counting are pinned
    // here and not only through one caller.
    std::assert_eq!(Problem::NAME_CUT, 48);
    std::assert_eq!(Problem::cut(""), "");
    std::assert_eq!(Problem::cut(&"x".repeat(47)), "x".repeat(47));
    std::assert_eq!(Problem::cut(&"x".repeat(48)), "x".repeat(48));
    std::assert_eq!(Problem::cut(&"x".repeat(49)), "x".repeat(48));
    let wide = Problem::cut(&"\u{e9}".repeat(49));
    std::assert_eq!(wide, "\u{e9}".repeat(48));
    std::assert_eq!(wide.len(), 96);
  }
  #[test]
  fn a_refusal_record_problem_is_a_refusal_and_a_refusal_mismatch_is_a_failure() {
    // Test: `RefusalRecord` exits 2 and names the gate, label and reason; `RefusalMismatch` exits 1 and names them.
    // Justification: a write that cannot certify a refusal is a refused input (as a missing kill record is); a receipt
    // whose refusal lines contradict the tree is a failed check (as a count mismatch is).
    let record = Problem::RefusalRecord {
      gate: t("printer"),
      label: t("X862"),
      reason: t("no record"),
    };
    let mismatch = Problem::RefusalMismatch {
      gate: t("printer"),
      label: t("X862"),
      reason: t("not named"),
    };
    std::assert_eq!((record.exit().code(), mismatch.exit().code()), (2, 1));
    for problem in [record, mismatch] {
      let text = problem.to_string();
      for phrase in ["printer", "X862"] {
        std::assert!(text.contains(phrase), "{text}");
      }
    }
  }
}
