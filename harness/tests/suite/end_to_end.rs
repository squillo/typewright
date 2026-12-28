//! End to end: a program the generator built and printed, run in the one Boa host, and observed whole.
//!
//! "End to end" means exactly this and no more. A program is BUILT through the model (the L0 kit
//! `typewright::examples::l0`, a shipped example, or the typed layer), PRINTED by `compile_native` into
//! both projections, RUN as its JavaScript projection in a fresh Boa context against a scripted host, and
//! OBSERVED: the values read back, the host state the run left (storage, cookies, location), the effects,
//! the console and the refusals. All of it happens in one process, on a virtual clock, with no network.
//! Each scenario here crosses at least two of those stages in a way no single-purpose module does.
//!
//! - S1, `a_functional_choice_evaluates_the_way_its_declared_meaning_says`: the conditional expression,
//!   in eight positions, is printed and then EVALUATED, and each result is compared with the value its
//!   meaning declares. No other test runs a conditional.
//! - S2, `a_typed_handler_and_a_model_script_share_one_page_without_colliding`: the typed `click_handler`
//!   is loaded TWICE and `typed_theme_toggle` once, onto one page (the test's name predates the retirement of
//!   the L0 `theme_toggle`; the second script is now the typed one). The two copies declare the same names, so only
//!   the house wrapper keeps them apart; the page also shows that each script still works after the others.
//! - S3, `a_refused_program_builds_nothing_and_its_one_edit_twin_runs`: a program the library refuses to
//!   build (a name declared twice, a `__proto__` key, a reserved word), each beside the program that
//!   differs by ONE edit and builds; and, at run time, a call the host does not have beside its twin.
//! - S5, `a_saved_draft_survives_a_simulated_reload_and_a_pending_one_does_not`: the host state one run
//!   LEFT (`outcome.host`) seeds a second session, which is a simulated reload.
//!
//! What is NOT covered. No real browser (rung R7 of the verification ladder is not run), no `tsc` (rung
//! R6 is not run), no independent `oxc` parse (the corpus pairs of the root crate and the oracle do
//! that), and nothing about accessibility. A green run proves a declared meaning on declared inputs, in
//! Boa, and nothing about a browser.
//!
//! Honest layers. The typewright-v1 claims "well typed by construction" and "zero `tsc` diagnostics" cover the
//! TYPED layer only. `click_handler` and the program of the name-declared-twice pair are typed-layer
//! programs, and so are `typed_theme_toggle` and `typed_autosave`, which replaced the retired L0 originals in
//! S2 and S5. Every other program here is an L0 program (the body model, built with the shared kit): it is
//! covered by the printer's own well-formedness and by what Boa observes, not by those two claims, and no
//! test here words it as type checked.
//!
//! Expected values. Every expected value is DECLARED in Rust from what the program means (a `match` or an
//! `if` on the inputs), never copied from a run. Two are DERIVED rather than declared outright, and are
//! marked where they occur: the time the autosave stores is `CLOCK_START_MILLIS` plus the virtual
//! milliseconds that passed (a timer callback sees the time it was due), and the failure of a call of a
//! method the host lacks is a `TypeError` (read from Boa's source, not captured). Scenarios S4 (autosave)
//! and S6 (load more) live in `examples_tour.rs` as the vectors of those two examples, as does the
//! negative control.
//!
//! Revision History
//! - 2026-11-05T14:55:25Z @AI(typewright-v1 D0): NEW. Scenarios S1, S2, S3 and S5.
//! - 2026-11-05T15:06:34Z @AI(typewright-v1 D0): the private `||` builder is the kit's `or`; no model operator is named in this file any more.
//! - 2026-11-05T15:40:31Z @AI(typewright-v1 D0): de-duplication (wave 5). The private `row`, `entry`, `advance`, `click`, `generated`, `burst`, `autosave_vector` and `theme_vector` are gone: the one `common::round_trip` (`found`, `storage_entry`, `advance`, `click_at`, `source_of`, `expecting`, `clock_stamp`) and `common::example_pages` (`autosave_burst`, `clicks_then_probe`, `autosave_vector`, `theme_vector`) serve this file and `examples_tour`; each reload chain builds its program once and passes it to the shared vector builders. No assertion, expected value, vector label, test name, kickoff or order of kickoffs changed.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-21T22:35:06Z @AI(typewright-v1, the release gate's format step): the one `guard_instance_of` line the typed layer's move left unformatted is in rustfmt's form, so `cargo fmt --check` passes in `harness/` (layout only; no assertion, expected value or test changes).
//! - 2026-12-04T04:13:16Z @AI(typewright-v1 tour retirement, on the owner's ruling "Approve, retire old later (Recommended)"): S2's shared page and S5's reload chains build `typed_theme_toggle` and `typed_autosave` in place of the retired L0 originals; no page, kickoff, vector label or expected value changes.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T18:00:35Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// Any test failure: a model refusal, a harness refusal, or a message of this module.
type Failure = crate::common::Failure;

/// The model's statement type.
type Stmt = crate::common::Stmt;

/// The model's expression type, as the L0 kit names it.
type Expr = typewright::examples::l0::Expr;

/// A program: the model of one script.
type Module = typewright::domain::ts_module::module::TsModule;

/// One step that drives a loaded session.
type Kickoff = typewright::domain::vectors::kickoff::Kickoff;

/// A DOM event a kickoff dispatches.
type Event = typewright::domain::vectors::dom_event::DomEvent;

/// What a session runs.
type Session = typewright::domain::vectors::script_session::ScriptSession;

/// A session with the outcome it must observe.
type Vector = typewright::domain::vectors::round_trip_vector::RoundTripVector;

/// The host state a run starts from or leaves.
type HostEnv = typewright::domain::vectors::host::host_env::HostEnv;

/// One read: a path and the value found there.
type Row = typewright::domain::vectors::read_row::ReadRow;

/// A JSON value, which is what a read reports.
type Json = serde_json::Value;

/// One declared read: the global path as its root and members, and the JSON the program must leave there.
type Read = (&'static [&'static str], Json);

// ---- Shared by the scenarios --------------------------------------------------------------------------

/// A declared read of the global path `path` (root first), expecting `value`.
fn read(path: &'static [&'static str], value: Json) -> Read {
  (path, value)
}

/// The paths of `reads`, in order, as `session_of` takes them.
fn segments(reads: &[Read]) -> std::vec::Vec<&'static [&'static str]> {
  reads.iter().map(|(path, _)| *path).collect()
}

/// The rows a session must read, from its declared reads, in the same order as `segments`.
fn rows(reads: &[Read]) -> std::result::Result<std::vec::Vec<Row>, Failure> {
  let mut built = std::vec::Vec::new();
  for (path, value) in reads {
    built.push(crate::common::round_trip::found(path, value.clone())?);
  }
  std::result::Result::Ok(built)
}

/// The three reads of the click-handler page's film: `muted`, `paused` and `currentTime`.
fn film_reads(muted: bool, paused: bool, time: i64) -> std::vec::Vec<Read> {
  std::vec![
    read(&["film", "muted"], serde_json::json!(muted)),
    read(&["film", "paused"], serde_json::json!(paused)),
    read(&["film", "currentTime"], serde_json::json!(time)),
  ]
}

/// The shipped typed click handler as a classic script.
fn click_handler_module() -> std::result::Result<Module, Failure> {
  std::result::Result::Ok(
    typewright::examples::click_handler::click_handler(
      typewright::domain::artifact::script_kind::ScriptKind::Classic,
    )?
    .module()
    .clone(),
  )
}

/// A vector of `module` on `page`: `kickoffs` run in order, `reads` are declared, and the host starts from
/// `env` when one is given (a reload), else empty. The env is seeded BEFORE the vector is made, so the
/// expected host is the settled form of the seed.
fn vector_of(
  name: &str,
  page: std::vec::Vec<Stmt>,
  module: &Module,
  env: std::option::Option<HostEnv>,
  kickoffs: std::vec::Vec<Kickoff>,
  reads: &[Read],
) -> std::result::Result<Vector, Failure> {
  let mut session =
    crate::common::round_trip::session_of(page, module, kickoffs, &segments(reads))?;
  if let std::option::Option::Some(env) = env {
    session.host.env = env;
  }
  std::result::Result::Ok(crate::common::round_trip::expecting(
    name,
    session,
    rows(reads)?,
  ))
}

/// `Ok` when `found` equals `declared`, else a message naming `what` and both values.
fn expect<T: PartialEq + std::fmt::Debug>(
  what: &str,
  found: T,
  declared: T,
) -> std::result::Result<(), Failure> {
  if found == declared {
    std::result::Result::Ok(())
  } else {
    std::result::Result::Err(Failure::from(std::format!(
      "{what}: declared {declared:#?}, found {found:#?}"
    )))
  }
}

/// `Ok` when every named check passed; otherwise ONE failure that lists every check that did not, so a run
/// says how many checks a change broke instead of stopping at the first.
fn report(
  checks: std::vec::Vec<(&str, std::result::Result<(), Failure>)>,
) -> std::result::Result<(), Failure> {
  let failures: std::vec::Vec<std::string::String> = checks
    .into_iter()
    .filter_map(|(name, result)| {
      result
        .err()
        .map(|failure| std::format!("{name}: {failure}"))
    })
    .collect();
  if failures.is_empty() {
    std::result::Result::Ok(())
  } else {
    std::result::Result::Err(Failure::from(std::format!(
      "{} checks were not met:\n{}",
      failures.len(),
      failures.join("\n\n")
    )))
  }
}

// ---- S1: the conditional matrix -----------------------------------------------------------------------

/// One row of the matrix: the global the program publishes, the conditional it publishes there, and the
/// value that conditional MEANS, declared here in Rust and never read off a run.
struct Case {
  /// The global the result is published under: the shape, then one letter per input.
  label: std::string::String,
  /// The conditional, composed with `Expr::conditional`.
  expr: Expr,
  /// What the expression means for this input.
  declared: Json,
}

/// `true` or `false` as a literal.
fn flag(value: bool) -> Expr {
  Expr::boolean(value)
}

/// A small whole number as a literal.
fn num(value: u8) -> Expr {
  Expr::number(f64::from(value))
}

/// One letter per flag: `t` for true, `f` for false. It spells the inputs of a case in its label.
fn letters(flags: &[bool]) -> std::string::String {
  flags
    .iter()
    .map(|value| if *value { 't' } else { 'f' })
    .collect()
}

/// Shape 1, `a ? 1 : b ? 2 : 3`: a chain that leans right. One case per `a` and `b` (4).
fn chain() -> std::vec::Vec<Case> {
  let mut cases = std::vec::Vec::new();
  for a in [true, false] {
    for b in [true, false] {
      let rest = Expr::conditional(flag(b), num(2), num(3));
      let declared = if a {
        1
      } else if b {
        2
      } else {
        3
      };
      cases.push(Case {
        label: std::format!("chain_{}", letters(&[a, b])),
        expr: Expr::conditional(flag(a), num(1), rest),
        declared: serde_json::json!(declared),
      });
    }
  }
  cases
}

/// Shape 2, `(a ? b : c) ? 1 : 2`: a conditional as the TEST of another. One case per `a`, `b` and `c` (8).
fn test_position() -> std::vec::Vec<Case> {
  let mut cases = std::vec::Vec::new();
  for a in [true, false] {
    for b in [true, false] {
      for c in [true, false] {
        let inner = Expr::conditional(flag(a), flag(b), flag(c));
        let chosen = if a { b } else { c };
        let declared = if chosen { 1 } else { 2 };
        cases.push(Case {
          label: std::format!("test_{}", letters(&[a, b, c])),
          expr: Expr::conditional(inner, num(1), num(2)),
          declared: serde_json::json!(declared),
        });
      }
    }
  }
  cases
}

/// Shape 3, `a ? (b ? 1 : 2) : 3`: a conditional as the CONSEQUENT. One case per `a` and `b` (4).
fn consequent() -> std::vec::Vec<Case> {
  let mut cases = std::vec::Vec::new();
  for a in [true, false] {
    for b in [true, false] {
      let inner = Expr::conditional(flag(b), num(1), num(2));
      let declared = if a { if b { 1 } else { 2 } } else { 3 };
      cases.push(Case {
        label: std::format!("consequent_{}", letters(&[a, b])),
        expr: Expr::conditional(flag(a), inner, num(3)),
        declared: serde_json::json!(declared),
      });
    }
  }
  cases
}

/// Shape 4, `(a ? 1 : 2) + 10`: a conditional as the LEFT operand of `+`. One case per `a` (2).
fn plus_left() -> std::vec::Vec<Case> {
  let mut cases = std::vec::Vec::new();
  for a in [true, false] {
    let pick = Expr::conditional(flag(a), num(1), num(2));
    let picked = if a { 1 } else { 2 };
    let declared = picked + 10;
    cases.push(Case {
      label: std::format!("plus_left_{}", letters(&[a])),
      expr: typewright::examples::l0::plus(pick, num(10)),
      declared: serde_json::json!(declared),
    });
  }
  cases
}

/// Shape 5, `10 + (a ? 1 : 2)`: a conditional as the RIGHT operand of `+`. One case per `a` (2).
fn plus_right() -> std::vec::Vec<Case> {
  let mut cases = std::vec::Vec::new();
  for a in [true, false] {
    let pick = Expr::conditional(flag(a), num(1), num(2));
    let picked = if a { 1 } else { 2 };
    let declared = 10 + picked;
    cases.push(Case {
      label: std::format!("plus_right_{}", letters(&[a])),
      expr: typewright::examples::l0::plus(num(10), pick),
      declared: serde_json::json!(declared),
    });
  }
  cases
}

/// Shape 6, `(a ? 'x' : 'yy').length`: a conditional as the OBJECT of a member read. One case per `a` (2).
fn member_object() -> std::result::Result<std::vec::Vec<Case>, Failure> {
  let mut cases = std::vec::Vec::new();
  for a in [true, false] {
    let pick = Expr::conditional(flag(a), Expr::string("x"), Expr::string("yy"));
    let chosen = if a { "x" } else { "yy" };
    cases.push(Case {
      label: std::format!("member_{}", letters(&[a])),
      expr: typewright::examples::l0::dot(pick, "length")?,
      declared: serde_json::json!(chosen.len()),
    });
  }
  std::result::Result::Ok(cases)
}

/// Shape 7, `n === 1 ? 'one' : 'other'`: a `===` comparison as the TEST. One case per `n` of 1 and 2 (2).
fn strict_equals_test() -> std::vec::Vec<Case> {
  let mut cases = std::vec::Vec::new();
  for n in [1_u8, 2_u8] {
    let same = typewright::examples::l0::eq(num(n), num(1));
    let declared = if n == 1 { "one" } else { "other" };
    cases.push(Case {
      label: std::format!("equals_{n}"),
      expr: Expr::conditional(same, Expr::string("one"), Expr::string("other")),
      declared: serde_json::json!(declared),
    });
  }
  cases
}

/// Shape 8, `a || b ? 1 : 2`: an `||` as the TEST. One case per `a` and `b` (4).
fn or_test() -> std::vec::Vec<Case> {
  let mut cases = std::vec::Vec::new();
  for a in [true, false] {
    for b in [true, false] {
      let declared = if a || b { 1 } else { 2 };
      cases.push(Case {
        label: std::format!("or_{}", letters(&[a, b])),
        expr: Expr::conditional(
          typewright::examples::l0::or(flag(a), flag(b)),
          num(1),
          num(2),
        ),
        declared: serde_json::json!(declared),
      });
    }
  }
  cases
}

/// Every case of the matrix: the eight shapes, each over every input listed on its function.
fn matrix() -> std::result::Result<std::vec::Vec<Case>, Failure> {
  let mut cases = chain();
  cases.extend(test_position());
  cases.extend(consequent());
  cases.extend(plus_left());
  cases.extend(plus_right());
  cases.extend(member_object()?);
  cases.extend(strict_equals_test());
  cases.extend(or_test());
  std::result::Result::Ok(cases)
}

/// The program: one statement per case, `globalThis.<label> = <expr>;`, so every result is published.
fn published(cases: &[Case]) -> std::result::Result<Module, Failure> {
  let mut body = std::vec::Vec::new();
  for case in cases {
    body.push(crate::common::set_global(&case.label, case.expr.clone())?);
  }
  std::result::Result::Ok(typewright::examples::l0::page(body))
}

/// The rows the matrix declares, one per case, in case order.
fn declared_rows(cases: &[Case]) -> std::result::Result<std::vec::Vec<Row>, Failure> {
  let mut built = std::vec::Vec::new();
  for case in cases {
    built.push(crate::common::round_trip::found(
      &[case.label.as_str()],
      case.declared.clone(),
    )?);
  }
  std::result::Result::Ok(built)
}

/// S1: the conditional expression, in eight positions, evaluated against its declared meaning.
#[test]
fn a_functional_choice_evaluates_the_way_its_declared_meaning_says()
-> std::result::Result<(), Failure> {
  // Test: eight shapes of the conditional expression (a right chain; a conditional as test, as
  // consequent, as the left and right operand of `+`, as the object of `.length`; a `===` test; an `||`
  // test), each over every input listed on its function, are built with `Expr::conditional`, printed,
  // run in ONE session that publishes one global per case, and each global is compared with the value
  // the shape's meaning declares.
  // Justification: the conditional was only ever parsed and digested, never evaluated. Every shape has an
  // input on which each WRONG grouping gives a different value (ungrouped, `a ? 1 : 2 + 10` is 1, not 11;
  // `10 + a ? 1 : 2` is 1, not 11; `a ? 'x' : 'yy'.length` is `'x'`, not 1; `a || (b ? 1 : 2)` is `true`,
  // not 1), so a printer that drops a grouping or crosses a branch makes a row differ.
  let cases = matrix()?;
  let module = published(&cases)?;
  let _printed = crate::common::round_trip::printed(&module, &[])?;
  let labels: std::vec::Vec<[&str; 1]> = cases.iter().map(|case| [case.label.as_str()]).collect();
  let reads: std::vec::Vec<&[&str]> = labels.iter().map(|label| label.as_slice()).collect();
  let session = crate::common::round_trip::session_of(
    std::vec::Vec::new(),
    &module,
    std::vec::Vec::new(),
    &reads,
  )?;
  let vector =
    crate::common::round_trip::expecting("the conditional matrix", session, declared_rows(&cases)?);
  crate::common::round_trip::accept(std::vec![vector])
}

// ---- S2: two scripts, one page ------------------------------------------------------------------------

/// The media box both S2 and S3 use, so no page is built twice: a `div` with `data-role` `media`
/// (published `media`) holding a `video` (published `film`), appended to the body.
fn media_box() -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  let mut page = crate::common::element("media", "div", &[("data-role", "media")])?;
  page.extend(crate::common::element("film", "video", &[])?);
  page.push(crate::common::nest("media", "film")?);
  page.push(crate::common::on_page("media")?);
  std::result::Result::Ok(page)
}

/// The page both scripts share: the media box with its video muted at 7 seconds, a trigger button holding
/// a label span, and the `theme_toggle` page (its button and its `probe`). The click part has NO `probe`
/// of its own: the global `probe` belongs to the theme page, and two pages that publish it must never
/// share a session.
fn shared_page() -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  let mut page = media_box()?;
  let button = [("data-role", "trigger")];
  page.extend(crate::common::element("trigger", "button", &button)?);
  page.extend(crate::common::element("label", "span", &[])?);
  page.push(crate::common::nest("trigger", "label")?);
  page.push(crate::common::on_page("trigger")?);
  let muted = Expr::boolean(true);
  page.push(crate::common::put(
    crate::common::name("film")?,
    "muted",
    muted,
  )?);
  let seven = Expr::number(7.0);
  let time = crate::common::put(crate::common::name("film")?, "currentTime", seven)?;
  page.push(time);
  page.extend(crate::common::example_pages::theme_toggle_page()?);
  std::result::Result::Ok(page)
}

/// The shared page's session. Loaded, in order: the page, `theme_toggle`, the click handler (first copy),
/// and, as the script under test, the click handler again (second copy).
fn shared_session(
  kickoffs: std::vec::Vec<Kickoff>,
  reads: &[Read],
) -> std::result::Result<Session, Failure> {
  let handler = click_handler_module()?;
  let toggle = typewright::examples::theme_toggle::typed_theme_toggle()?;
  let mut session =
    crate::common::round_trip::session_of(shared_page()?, &handler, kickoffs, &segments(reads))?;
  session
    .preludes
    .push(crate::common::round_trip::source_of(toggle.module()));
  session
    .preludes
    .push(crate::common::round_trip::source_of(&handler));
  std::result::Result::Ok(session)
}

/// A vector on the shared page: a click of `event` at `first`, then a plain click at the theme `toggle`,
/// then the theme page's `probe`. It expects the film as `film` says, the theme chosen dark and announced
/// (`"dark"`, `"true"`), and the one storage write that choice makes. Nothing else may be observed.
fn shared_vector(
  name: &str,
  first: &str,
  event: Event,
  film: std::vec::Vec<Read>,
) -> std::result::Result<Vector, Failure> {
  let mut reads = film;
  reads.push(read(&["theme"], serde_json::json!("dark")));
  reads.push(read(&["pressed"], serde_json::json!("true")));
  let kickoffs = std::vec![
    crate::common::dispatch(first, event)?,
    crate::common::round_trip::click_at("toggle")?,
    crate::common::example_pages::probe_kickoff()?,
  ];
  let mut vector =
    crate::common::round_trip::expecting(name, shared_session(kickoffs, &reads)?, rows(&reads)?);
  vector
    .expected
    .host
    .local_storage
    .entries
    .push(crate::common::round_trip::storage_entry("theme", "dark"));
  std::result::Result::Ok(vector)
}

/// Checks that the collision this scenario relies on is real: the click handler declares `TRIGGER` and
/// `MEDIA` itself, so two copies of it re-declare both names. If the example stopped declaring them, the
/// scenario would still pass and no longer prove anything.
fn collision_is_real() -> std::result::Result<(), Failure> {
  let artifact = typewright::domain::compile_native::compile_native(&click_handler_module()?);
  for declaration in ["const TRIGGER", "const MEDIA"] {
    if !artifact.js().contains(declaration) {
      return std::result::Result::Err(Failure::from(std::format!(
        "the click handler no longer declares `{declaration}`, so loading it twice no longer \
         re-declares a name and this scenario no longer proves isolation"
      )));
    }
  }
  std::result::Result::Ok(())
}

/// S2: the typed click handler loaded twice and `theme_toggle` once, on one page.
#[test]
fn a_typed_handler_and_a_model_script_share_one_page_without_colliding()
-> std::result::Result<(), Failure> {
  // Test: ONE page loads the typed click handler twice (same top-level names) and `theme_toggle` once.
  // A plain click at the label inside the trigger, and a click with the meta key at the trigger, each
  // followed by a click at the theme toggle: the film is unmuted and (plain only) restarted, whichever
  // copy of the handler saw it, and the theme is chosen dark, announced `aria-pressed` true, and saved.
  // Justification: the two copies declare the same `TRIGGER` and `MEDIA`. Only the house wrapper keeps
  // them out of the page's shared lexical scope; without it the second copy is a load SyntaxError. The
  // click at the label proves `closest` still walks up from a descendant; the meta click proves the early
  // return of one script does not stop the other script from working.
  collision_is_real()?;
  let meta = Event::MouseClick {
    button: 0,
    meta_key: true,
    ctrl_key: false,
    shift_key: false,
    alt_key: false,
  };
  crate::common::round_trip::accept(std::vec![
    shared_vector(
      "a plain click at the label, then at the toggle",
      "label",
      Event::plain_click(),
      film_reads(false, false, 0),
    )?,
    shared_vector(
      "a meta click at the trigger, then at the toggle",
      "trigger",
      meta,
      film_reads(false, true, 7),
    )?,
  ])
}

// ---- S3: a refused program and its one-edit twin ------------------------------------------------------

/// The page the typed program runs against: the media box, with its video set NOT muted.
fn media_page() -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  let mut page = media_box()?;
  let off = Expr::boolean(false);
  page.push(crate::common::put(
    crate::common::name("film")?,
    "muted",
    off,
  )?);
  std::result::Result::Ok(page)
}

/// A typed program that finds the media video, declares `found`, narrows it to a video and mutes it.
/// `declare_again` is the ONE edit: it declares `found` a second time, which the typed layer refuses.
fn media_muter(
  declare_again: bool,
) -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let selector = b.string("[data-role=\"media\"] video");
      let media = b.constant("MEDIA", &selector)?;
      let document = b.document();
      let looked_up = document.query_selector(&media)?;
      let found = b.constant("found", &looked_up)?;
      if declare_again {
        b.constant("found", &looked_up)?;
      }
      let film =
        b.guard_instance_of::<_, typewright::rust::html_video_element::HtmlVideoElement>(&found)?;
      let on = b.boolean(true);
      film.set_muted(b, &on)
    },
  )
}

/// The pair for a name declared twice: the refusal is exactly `Redeclared` for `found`; the program with
/// ONE declaration builds, and when it runs it mutes the film the page started unmuted.
fn redeclared_pair() -> std::result::Result<(), Failure> {
  let refused = media_muter(true).err();
  let declared = typewright::error::build_error::BuildError::Redeclared {
    ident: std::string::String::from("found"),
  };
  expect("the refusal", refused, std::option::Option::Some(declared))?;
  let twin = media_muter(false)?;
  let muted = [read(&["film", "muted"], serde_json::json!(true))];
  let vector = vector_of(
    "the twin mutes the film",
    media_page()?,
    twin.module(),
    std::option::Option::None,
    std::vec::Vec::new(),
    &muted,
  )?;
  crate::common::round_trip::accept(std::vec![vector])
}

/// The pair for a `__proto__` key: `settings` refuses entry 1 with `ProtoKey`, seen by downcasting the
/// boxed error; the twin, whose key is `proto`, builds and prints with equal projections.
fn proto_pair() -> std::result::Result<(), Failure> {
  let refused = typewright::examples::settings::settings(&[("theme", "dark"), ("__proto__", "x")]);
  let found = refused
    .as_ref()
    .err()
    .and_then(|boxed| boxed.downcast_ref::<typewright::error::print_error::PrintError>());
  let declared = typewright::error::print_error::PrintError::ProtoKey { entry: 1 };
  expect("the refusal", found, std::option::Option::Some(&declared))?;
  let twin = typewright::examples::settings::settings(&[("theme", "dark"), ("proto", "x")])?;
  let _printed = crate::common::round_trip::printed(&twin, &[])?;
  std::result::Result::Ok(())
}

/// `const <name> = 1;` as a whole program. Its one edit is the name.
fn constant_named(name: &str) -> typewright::examples::l0::Built {
  let constant =
    typewright::examples::l0::bind(name, std::option::Option::None, Expr::number(1.0))?;
  std::result::Result::Ok(typewright::examples::l0::page(std::vec![constant]))
}

/// The pair for a reserved word: the program that declares `class` is refused with `ReservedWord`, seen
/// by downcasting the boxed error; the program that declares `klass` builds and prints.
fn reserved_pair() -> std::result::Result<(), Failure> {
  let refused = constant_named("class");
  let found = refused
    .as_ref()
    .err()
    .and_then(|boxed| boxed.downcast_ref::<typewright::error::ident_error::IdentError>());
  let word = typewright::error::ident_error::IdentError::ReservedWord {
    ident: std::string::String::from("class"),
  };
  expect("the refusal", found, std::option::Option::Some(&word))?;
  let _printed = crate::common::round_trip::printed(&constant_named("klass")?, &[])?;
  std::result::Result::Ok(())
}

/// A click listener on the global `target`. With `prevent` it calls `event.preventDefault()`, which the
/// host does not provide. Without it, the listener sets the global `flag` instead: the ONE edit.
fn preventing(prevent: bool) -> typewright::examples::l0::Built {
  let reaction = if prevent {
    let event = typewright::examples::l0::id("event")?;
    typewright::examples::l0::run(typewright::examples::l0::call(
      event,
      "preventDefault",
      std::vec::Vec::new(),
    )?)
  } else {
    let global = typewright::examples::l0::id("globalThis")?;
    typewright::examples::l0::set(global, "flag", Expr::boolean(true))?
  };
  let listener = typewright::examples::l0::on_click(std::vec![reaction])?;
  let attach = typewright::examples::l0::run(typewright::examples::l0::call(
    typewright::examples::l0::id("target")?,
    "addEventListener",
    std::vec![Expr::string("click"), listener, Expr::boolean(false)],
  )?);
  std::result::Result::Ok(typewright::examples::l0::page(std::vec![attach]))
}

/// The page of the listener pair: one button, published as `target`.
fn click_target_page() -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  let mut page = crate::common::element("target", "button", &[])?;
  page.push(crate::common::on_page("target")?);
  std::result::Result::Ok(page)
}

/// Runs the session of the listener that calls `preventDefault` twice and requires the SAME failure both
/// times: a `ScriptFailed` at `kickoff 0` whose message is a `TypeError`. The message does not name the
/// member: Boa reports a call of a missing method as a TypeError that says the value is not a callable
/// function (read from `vm/opcode/call/mod.rs` of Boa 0.22, not captured from a run).
fn prevent_default_fails() -> std::result::Result<(), Failure> {
  let session = crate::common::round_trip::session_of(
    click_target_page()?,
    &preventing(true)?,
    std::vec![crate::common::round_trip::click_at("target")?],
    &[],
  )?;
  let first = typewright_boa::run_session::run_session(&session);
  let second = typewright_boa::run_session::run_session(&session);
  if first != second {
    return std::result::Result::Err(Failure::from(std::format!(
      "two runs of one session gave different results:\n{first:#?}\n{second:#?}"
    )));
  }
  match first {
    std::result::Result::Err(typewright_boa::harness_error::HarnessError::ScriptFailed {
      stage,
      message,
    }) if stage == "kickoff 0" && message.contains("TypeError") => std::result::Result::Ok(()),
    other => std::result::Result::Err(Failure::from(std::format!(
      "declared a ScriptFailed at `kickoff 0` carrying a TypeError, found {other:#?}"
    ))),
  }
}

/// The pair for an API the host does not have: the listener that calls `preventDefault` fails its
/// session; the listener that sets a flag instead runs and the flag reads `true`.
fn prevent_default_pair() -> std::result::Result<(), Failure> {
  prevent_default_fails()?;
  let flagged = [read(&["flag"], serde_json::json!(true))];
  let vector = vector_of(
    "the twin sets a flag instead",
    click_target_page()?,
    &preventing(false)?,
    std::option::Option::None,
    std::vec![crate::common::round_trip::click_at("target")?],
    &flagged,
  )?;
  crate::common::round_trip::accept(std::vec![vector])
}

/// S3: each refused program beside the program that differs by one edit and builds, or runs.
#[test]
fn a_refused_program_builds_nothing_and_its_one_edit_twin_runs() -> std::result::Result<(), Failure>
{
  // Test: four refused programs, each beside the program that differs by ONE edit. (1) A typed program
  // that declares `found` twice is refused as `Redeclared`; with one declaration it builds and, run on a
  // page, mutes the film. (2) `settings` with a `__proto__` key is refused as `ProtoKey` at entry 1; with
  // the key `proto` it builds. (3) A program that declares the name `class` is refused as `ReservedWord`;
  // with `klass` it builds. (4) A click listener that calls `preventDefault`, which the host does not
  // provide, fails its session at `kickoff 0`; the listener that sets a flag instead runs and reads true.
  // Justification: build refusals live in the root crate and run-time refusals in this suite, and nothing
  // paired either with the program one edit away. A refused program has no module, so nothing prints or
  // runs: that absence is the assertion. Each refusal is matched by its VARIANT (through the boxed error
  // where the builder boxes it), so a different failure cannot satisfy it. The fourth pair pins that the
  // host's missing API stays missing, not faked: a host that added a no-op `preventDefault` would turn
  // the failing half green and fail the test.
  report(std::vec![
    ("the name declared twice", redeclared_pair()),
    ("the `__proto__` key", proto_pair()),
    ("the reserved word", reserved_pair()),
    ("the `preventDefault` call", prevent_default_pair()),
  ])
}

// ---- S5: a simulated reload ---------------------------------------------------------------------------

/// The reload: runs `first` once and requires its WHOLE outcome to be the one declared, then builds the
/// second session from the host that run LEFT (`outcome.host`, the seed of the reload), and accepts it.
fn reload(
  first: Vector,
  second: impl FnOnce(HostEnv) -> std::result::Result<Vector, Failure>,
) -> std::result::Result<(), Failure> {
  let outcome = typewright_boa::run_session::run_session(&first.session)?;
  expect(
    "the outcome of the first session",
    &outcome,
    &first.expected,
  )?;
  crate::common::round_trip::accept(std::vec![second(outcome.host.clone())?])
}

/// The chain for a theme: a click chooses dark and saves it; a reload with no click boots dark, announces
/// it, and leaves the storage exactly as the first session left it.
fn theme_reload() -> std::result::Result<(), Failure> {
  let module = typewright::examples::theme_toggle::typed_theme_toggle()?;
  let mut first = crate::common::example_pages::theme_vector(
    "a click chooses dark",
    module.module(),
    std::option::Option::None,
    crate::common::example_pages::clicks_then_probe(&["toggle"])?,
    ("dark", "true"),
  )?;
  first
    .expected
    .host
    .local_storage
    .entries
    .push(crate::common::round_trip::storage_entry("theme", "dark"));
  reload(first, |env| {
    let probe = std::vec![crate::common::example_pages::probe_kickoff()?];
    crate::common::example_pages::theme_vector(
      "a reload keeps dark",
      module.module(),
      std::option::Option::Some(env),
      probe,
      ("dark", "true"),
    )
  })
}

/// The chain for a saved draft: a burst, then its quiet period, saves once at the virtual time the LAST
/// click's timer fell due; a reload boots `restored`, and ten seconds more of virtual time change nothing.
fn saved_draft_reload() -> std::result::Result<(), Failure> {
  let module = typewright::examples::autosave::typed_autosave()?;
  let mut first = crate::common::example_pages::autosave_vector(
    "a burst, then its quiet period",
    module.module(),
    std::option::Option::None,
    crate::common::example_pages::autosave_burst(300)?,
    "saved",
  )?;
  // DERIVED, not captured: the last click is at 400 ms and the delay is 300 ms, so the timer is due at
  // 700 ms, and a callback sees the time it was due.
  let stored = crate::common::round_trip::clock_stamp(700);
  first
    .expected
    .host
    .local_storage
    .entries
    .push(crate::common::round_trip::storage_entry(
      "draft_saved_at",
      &stored,
    ));
  reload(first, |env| {
    let later = std::vec![crate::common::round_trip::advance(10_000)];
    crate::common::example_pages::autosave_vector(
      "a reload after the save",
      module.module(),
      std::option::Option::Some(env),
      later,
      "restored",
    )
  })
}

/// The chain for a pending draft: the same burst, one millisecond short of the quiet period, leaves
/// `unsaved` and nothing stored; a reload boots `new` with nothing stored, and ten seconds more of virtual
/// time save nothing, so the first session's timer did not leak into the second.
fn pending_draft_reload() -> std::result::Result<(), Failure> {
  let module = typewright::examples::autosave::typed_autosave()?;
  let first = crate::common::example_pages::autosave_vector(
    "a burst, one millisecond short",
    module.module(),
    std::option::Option::None,
    crate::common::example_pages::autosave_burst(299)?,
    "unsaved",
  )?;
  reload(first, |env| {
    let later = std::vec![crate::common::round_trip::advance(10_000)];
    crate::common::example_pages::autosave_vector(
      "a reload before the save",
      module.module(),
      std::option::Option::Some(env),
      later,
      "new",
    )
  })
}

/// S5: the host state one run left seeds the next session, for a theme and for two drafts.
#[test]
fn a_saved_draft_survives_a_simulated_reload_and_a_pending_one_does_not()
-> std::result::Result<(), Failure> {
  // Test: three reload chains, each run as session one then session two seeded from `outcome.host` of
  // session one. (1) `theme_toggle`: a click chooses dark; the reloaded page boots dark and `aria-pressed`
  // true. (2) `autosave`: a burst of changes and its quiet period save a draft; the reloaded page says
  // `restored`, and its host equals what the first session left. (3) `autosave`: the same burst one
  // millisecond short leaves a pending draft; the reloaded page says `new`, with an empty host.
  // Justification: nothing fed one run's host state into the next. The chain fails if `read_env` reports
  // the seed instead of what the run left (the second page would boot as the first one did), if the
  // outcome host were not in settled order (the seeded run's expected host would differ), or if a timer
  // lived outside its session (ten seconds of virtual time in the reload would fire the first session's
  // pending save, so the pending reload would not read `new`).
  report(std::vec![
    ("the theme survives a reload", theme_reload()),
    ("a saved draft survives a reload", saved_draft_reload()),
    ("a pending draft does not", pending_draft_reload()),
  ])
}
