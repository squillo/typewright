//! The ONE round-trip helper of the suite's example and end-to-end modules: build a vector, accept a list
//! of vectors, check the two printed projections of a module, and the small read-row, kickoff and host-seed
//! builders that both modules share.
//!
//! `vector` builds a `RoundTripVector` whose expected side starts as the EMPTY outcome of the session's own
//! starting host (`SessionOutcome::empty(<env>.settled())`), so a test then sets only the fields it expects
//! (`values`, `host`, `effects`, `console`, `refusals`). `run_vector` does not settle the expected side
//! (`harness/src/run_vector.rs`), which is why the start is `settled()`: a seed with a repeated key or an
//! unsorted jar would otherwise differ from what an executor reports. Seed `session.host.env` BEFORE calling
//! `vector`.
//!
//! `accept` runs every vector TWICE (equal verdicts is the determinism check, N_BOOK Code Generation
//! :535-537) and aggregates EVERY failure into one message, as `vectors.rs` `accept_all` does, so one run
//! reports how many cases a change broke.
//!
//! `printed` compiles a module twice and checks the erasure invariant without pinning any printed byte: byte
//! pins are the root crate's `tests/*.rs`, and pinning here would multiply expected values.
//!
//! The semantics of `vector` and `accept` mirror `vectors.rs` (`vector` and `accept_all`), which stays
//! byte-identical; converging it onto this helper is a filed follow-up (DOCS-LANDING-PLAN R-a).
//!
//! `session_of` assembles the session a vector runs from a page prelude, the module under test, the kickoffs
//! and the paths to read, the way `vectors.rs`'s own `vector` does; it returns the session BEFORE the vector
//! is built, so a test can seed `session.host.env` (storage, cookies) and `session.host.fetch` first.
//!
//! The small builders below `printed` are the ones `examples_tour` and `end_to_end` each used to carry
//! privately (many of them twice, under two names); they live here once, and each says which of the two
//! modules uses it. READ ROWS: `found` and `missing` (a row of an outcome's reads) and `expecting` (a vector
//! that expects those rows). KICKOFFS: `click_at` and `advance`. HOST SEEDS: `storage_entry`,
//! `storage_seed`, `cookie_jar` and `local_storage_env`. Also `clock_stamp` (the text a stored virtual time
//! reads as) and `source_of` (a printed module as the script source a session loads). The kickoffs and the
//! vector builders that name a page's own globals (`probe`, `change`, `toggle`) live with the pages, in
//! `example_pages`.
//!
//! Revision History
//! - 2026-11-05T14:31:00Z @AI(typewright-v1 D0): NEW. `vector`, `accept`, `printed`.
//! - 2026-11-05T14:35:00Z @AI(typewright-v1 D0): `session_of` added (the orchestrator granted a fourth public fn).
//! - 2026-11-05T15:40:31Z @AI(typewright-v1 D0): de-duplication (wave 5). `found`, `missing`, `expecting`, `click_at`, `advance`, `clock_stamp`, `source_of`, `storage_entry`, `storage_seed`, `cookie_jar` and `local_storage_env` added from the private copies of `examples_tour` and `end_to_end`; `session_of` reads its paths through the one `read_path` and loads its module through `source_of`; no existing signature or behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

type Failure = crate::common::Failure;

type Stmt = crate::common::Stmt;

type Module = typewright::domain::ts_module::module::TsModule;

type Kickoff = typewright::domain::vectors::kickoff::Kickoff;

type Session = typewright::domain::vectors::script_session::ScriptSession;

type Vector = typewright::domain::vectors::round_trip_vector::RoundTripVector;

type Artifact = typewright::domain::artifact::script_artifact::ScriptArtifact;

type GlobalPath = typewright::domain::vectors::global_path::GlobalPath;

type Source = typewright::domain::vectors::script_source::ScriptSource;

type HostEnv = typewright::domain::vectors::host::host_env::HostEnv;

type ReadRow = typewright::domain::vectors::read_row::ReadRow;

type ReadValue = typewright::domain::vectors::read_value::ReadValue;

type StorageSeed = typewright::domain::vectors::host::storage_seed::StorageSeed;

type StorageEntry = typewright::domain::vectors::host::storage_entry::StorageEntry;

type CookieJar = typewright::domain::vectors::host::cookie_jar::CookieJar;

/// The global path of one read, given as its root name followed by its members. A path with no segment at
/// all is refused, because a path needs its root. The one place that rule is written: `session_of` and the
/// read rows (`found`, `missing`) both read their paths through it.
fn read_path(segments: &[&str]) -> std::result::Result<GlobalPath, Failure> {
  match segments.split_first() {
    std::option::Option::Some((root, members)) => crate::common::path_of(root, members),
    std::option::Option::None => std::result::Result::Err(Failure::from(
      "a read names at least its root: an empty path was given",
    )),
  }
}

/// A printed module as the script source a session loads: the module compiled by `compile_native`.
///
/// Used by `session_of` (the script under test) and by `end_to_end`, which loads further printed programs
/// as extra preludes of one page.
pub fn source_of(module: &Module) -> Source {
  Source::Generated(typewright::domain::compile_native::compile_native(module))
}

/// The session of a vector: `page` runs as the one prelude, `module` is the script under test, `kickoffs` run
/// in order, and each entry of `reads` is a global path given as its root name followed by its members. The
/// host starts empty at `https://example.test/`; seed `session.host.env` or `session.host.fetch` on the
/// returned session, then pass it to `vector`, which settles the expected host from the seeded env.
///
/// A read with no segment at all is refused, because a path needs its root. Example, reading
/// `state.textContent` after one dispatch:
///
/// ```text
/// let session = crate::common::round_trip::session_of(
///   crate::common::example_pages::autosave_page()?,
///   &module,
///   std::vec![crate::common::dispatch("change", DomEvent::plain_click())?],
///   &[&["state", "textContent"]],
/// )?;
/// ```
pub fn session_of(
  page: std::vec::Vec<Stmt>,
  module: &Module,
  kickoffs: std::vec::Vec<Kickoff>,
  reads: &[&[&str]],
) -> std::result::Result<Session, Failure> {
  let mut session = crate::common::session(std::vec![], kickoffs, &[])?;
  session.preludes = std::vec![crate::common::script(page)];
  session.artifact = source_of(module);
  session.reads = reads
    .iter()
    .map(|segments| read_path(segments))
    .collect::<std::result::Result<std::vec::Vec<_>, Failure>>()?;
  std::result::Result::Ok(session)
}

/// A vector named `name` over `session`, expecting the empty outcome of the session's starting host.
///
/// The expected side is `SessionOutcome::empty(session.host.env.settled())`: no reads, effects, imports,
/// console lines or refusals, and the host as the session starts it. A test sets the fields it expects on
/// `expected` afterwards, for example `vector.expected.values = rows;`.
pub fn vector(name: &str, session: Session) -> Vector {
  let expected =
    typewright::domain::vectors::session_outcome::SessionOutcome::empty(session.host.env.settled());
  Vector {
    name: std::string::String::from(name),
    session,
    expected,
  }
}

/// A vector named `name` over `session` that expects `rows` as its reads and the session's own starting
/// host, with no effect, console line or refusal; the caller sets any other field it expects. Seed the
/// session's host BEFORE calling this, so the expected host starts from the seeded one.
///
/// `vector` plus `vector.expected.values = rows`: used by the vector builders of `examples_tour` that expect
/// read rows, by the page vector builders of `example_pages`, and by `end_to_end`'s `vector_of`,
/// `shared_vector` and conditional matrix.
pub fn expecting(name: &str, session: Session, rows: std::vec::Vec<ReadRow>) -> Vector {
  let mut built = vector(name, session);
  built.expected.values = rows;
  built
}

/// The failure message of `vector`, or `None` when both of its runs are accepted.
///
/// The vector is run twice through `run_vector`; two different verdicts are reported as non-determinism,
/// and an agreed refusal or mismatch is reported once, with the full outcomes `run_vector` prints.
fn verdict(vector: &Vector) -> std::option::Option<std::string::String> {
  let name = &vector.name;
  let first = typewright_boa::run_vector::run_vector(vector);
  let second = typewright_boa::run_vector::run_vector(vector);
  if first != second {
    return std::option::Option::Some(std::format!(
      "vector `{name}`: two runs of one vector gave different verdicts (not deterministic)\n--- first run ---\n{first:#?}\n--- second run ---\n{second:#?}"
    ));
  }
  first.err().map(|failure| failure.to_string())
}

/// Runs every vector twice and reports ALL failures together; an empty list is itself a failure, because
/// accepting nothing proves nothing.
pub fn accept(vectors: std::vec::Vec<Vector>) -> std::result::Result<(), Failure> {
  if vectors.is_empty() {
    return std::result::Result::Err(Failure::from(
      "no vector was given: accepting an empty list proves nothing",
    ));
  }
  let count = vectors.len();
  let failures: std::vec::Vec<std::string::String> = vectors.iter().filter_map(verdict).collect();
  if failures.is_empty() {
    std::result::Result::Ok(())
  } else {
    std::result::Result::Err(Failure::from(std::format!(
      "{} of {count} vectors were not accepted:\n{}",
      failures.len(),
      failures.join("\n\n")
    )))
  }
}

/// `Ok` when the TypeScript text of `artifact` holds every spelling in `annotations` and the JavaScript text
/// is that TypeScript with the spellings removed. With no spelling listed, the two projections must be equal.
fn erasure(artifact: &Artifact, annotations: &[&str]) -> std::result::Result<(), Failure> {
  if annotations.is_empty() {
    return if artifact.ts() == artifact.js() {
      std::result::Result::Ok(())
    } else {
      std::result::Result::Err(Failure::from(
        "no annotation was listed, yet the TypeScript differs from the JavaScript",
      ))
    };
  }
  if artifact.ts() == artifact.js() {
    return std::result::Result::Err(Failure::from(
      "the TypeScript equals the JavaScript: nothing was erased",
    ));
  }
  let mut erased = std::string::String::from(artifact.ts());
  for annotation in annotations {
    if !artifact.ts().contains(*annotation) {
      return std::result::Result::Err(Failure::from(std::format!(
        "the TypeScript lacks the annotation spelling `{annotation}`"
      )));
    }
    erased = erased.replace(*annotation, "");
  }
  if erased == artifact.js() {
    std::result::Result::Ok(())
  } else {
    let javascript = artifact.js();
    std::result::Result::Err(Failure::from(std::format!(
      "the JavaScript is not the TypeScript with {annotations:?} removed\n--- TypeScript, erased ---\n{erased}\n--- JavaScript ---\n{javascript}"
    )))
  }
}

/// Compiles `module` twice and checks its two projections, pinning no printed byte; returns the artifact of
/// the first compile so a caller can scan its text.
///
/// Checks, in order: the two compiles are equal (deterministic printing); the TypeScript differs from the
/// JavaScript; each spelling in `annotations` (for example `": MouseEvent"` or `": void"`) occurs in the
/// TypeScript; and the JavaScript equals the TypeScript with every listed spelling removed. A module with
/// nothing to erase passes an empty `annotations`, and then the two projections must be EQUAL instead.
pub fn printed(
  module: &typewright::domain::ts_module::module::TsModule,
  annotations: &[&str],
) -> std::result::Result<Artifact, Failure> {
  let artifact = typewright::domain::compile_native::compile_native(module);
  if artifact != typewright::domain::compile_native::compile_native(module) {
    return std::result::Result::Err(Failure::from(
      "compiling the module twice printed different bytes",
    ));
  }
  erasure(&artifact, annotations)?;
  std::result::Result::Ok(artifact)
}

/// A read row for the global path `segments` (its root first) holding `value`.
fn row(segments: &[&str], value: ReadValue) -> std::result::Result<ReadRow, Failure> {
  std::result::Result::Ok(ReadRow {
    path: read_path(segments)?,
    value,
  })
}

/// A read row that found the JSON `value` at the global path `segments` (its root first).
///
/// Used by `examples_tour` (the rows every vector expects) and by `end_to_end` (the rows of its declared
/// reads, of the conditional matrix and of the reload chains).
pub fn found(segments: &[&str], value: serde_json::Value) -> std::result::Result<ReadRow, Failure> {
  row(segments, ReadValue::Json(value))
}

/// A read row for a path that resolves to `undefined`.
///
/// Used by `examples_tour`'s second `unmute` vector (`film.muted` on a page whose film is a `div`).
pub fn missing(segments: &[&str]) -> std::result::Result<ReadRow, Failure> {
  row(segments, ReadValue::Undefined)
}

/// A kickoff that dispatches a plain primary-button click at the global `target`.
///
/// Used by `examples_tour` (the `unmute` click at the document, the clicks of the consent, theme,
/// disclosure and load-more vectors through `example_pages::clicks_then_probe`, the autosave steps) and by
/// `end_to_end` (the click-handler scenarios, the `preventDefault` pair and the reload chains).
pub fn click_at(target: &str) -> std::result::Result<Kickoff, Failure> {
  crate::common::dispatch(
    target,
    typewright::domain::vectors::dom_event::DomEvent::plain_click(),
  )
}

/// A kickoff that advances virtual time by `millis` milliseconds.
///
/// Used by the autosave vectors of `examples_tour` and by the reload chains of `end_to_end`.
pub fn advance(millis: u64) -> Kickoff {
  Kickoff::AdvanceTime { millis }
}

/// The text `String(Date.now())` stores when the virtual clock stands `after` milliseconds past its start:
/// the harness's own start constant plus `after`, so no clock value is copied from a run.
///
/// Used by the autosave vectors of `examples_tour` and by the saved-draft reload chain of `end_to_end`.
pub fn clock_stamp(after: u64) -> std::string::String {
  (typewright_boa::limits::CLOCK_START_MILLIS + after).to_string()
}

/// One key and value of a storage area.
///
/// Used by `end_to_end` (the entry a first session is expected to leave) and by `storage_seed`.
pub fn storage_entry(key: &str, value: &str) -> StorageEntry {
  StorageEntry {
    key: std::string::String::from(key),
    value: std::string::String::from(value),
  }
}

/// A storage area holding `entries`, in the order given. A list of distinct keys in ascending order is
/// already in settled form, which is the form an expected host is compared in.
///
/// Used by `examples_tour` (the expected local storage of its theme and autosave vectors, and the wrong
/// expectation of the negative control) and by `local_storage_env`.
pub fn storage_seed(entries: &[(&str, &str)]) -> StorageSeed {
  StorageSeed {
    entries: entries
      .iter()
      .map(|(key, value)| storage_entry(key, value))
      .collect(),
  }
}

/// A cookie jar holding `cookies`, in the order given. A list of distinct names in ascending order is
/// already in settled form.
///
/// Used by the `consent_banner` vectors of `examples_tour` (the seeded jar and the expected jar).
pub fn cookie_jar(cookies: &[(&str, &str)]) -> std::result::Result<CookieJar, Failure> {
  let mut built = std::vec::Vec::new();
  for (name, value) in cookies {
    built.push(typewright::domain::vectors::host::cookie::Cookie::new(
      name, value,
    )?);
  }
  std::result::Result::Ok(CookieJar { cookies: built })
}

/// The host a session starts from when it is the default document with `entries` in `localStorage`: the
/// session's own starting host (`https://example.test/`, no cookies, empty session storage) and nothing
/// else changed. Pass it as the start of a vector builder of `example_pages`.
///
/// Used by the theme and autosave vectors of `examples_tour` that start from a saved value.
pub fn local_storage_env(entries: &[(&str, &str)]) -> std::result::Result<HostEnv, Failure> {
  let mut env = crate::common::session(std::vec![], std::vec![], &[])?
    .host
    .env
    .clone();
  env.local_storage = storage_seed(entries);
  std::result::Result::Ok(env)
}
