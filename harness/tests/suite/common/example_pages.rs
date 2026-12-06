//! ONE home for the test pages of the eight practical examples, so the two suite modules that run them
//! (the examples' vectors and the end-to-end scenarios) build no page twice.
//!
//! A page is the PRELUDE of a session: the statements that build the document and publish its handles with
//! `common::set_global` (a handle is a global such as `film` or `banner`, so a vector can dispatch at it or
//! read through it). A prelude runs before the script under test, so every element a program looks up at
//! load (`document.getElementById(..)`) is already attached to the body. Each page function returns those
//! statements; the caller prints them with `common::script` into `session.preludes`.
//!
//! Where a vector must read ATTRIBUTES (the host's reads walk properties, not attributes), the page also
//! publishes a function named `probe`; the test kicks it off with `probe_kickoff()` after the events and
//! reads the globals it set. Those globals are named in each function's doc comment, with the vectors that
//! read them. A page publishes handles and probe results only; the example programs publish nothing.
//!
//! What these pages claim: nothing about correctness. They are fixtures. The programs they feed are the
//! library's examples (`typewright::examples`); `unmute` and the six `typed_` tour programs are typed-layer
//! programs (their untyped L0 originals are retired), and `settings` is the one body-model (L0) program left,
//! covered by the printer's well-formedness and the behaviour vectors, not by the typed layer's guarantees.
//!
//! Globals that more than one page publishes, so no two of those pages may share a session: `film`
//! (the two `unmute` pages), and `probe` (`consent_banner`, `theme_toggle`, `disclosure`, `load_more`; the
//! suite's own click-handler page in `vectors.rs` publishes `probe` too). Every element id is distinct across
//! the pages.
//!
//! A page's own kickoffs and the vector builders that drive it live beside it, so the two suite modules that
//! run the same example build its vector once: `clicks_then_probe` (clicks, then the probe),
//! `autosave_burst` (the editing burst), and `autosave_vector` and `theme_vector` (a whole vector of the
//! `autosave` and `theme_toggle` programs on their pages, used by both modules). The generic rows, kickoffs
//! and host seeds they use are in `round_trip`.
//!
//! Revision History
//! - 2026-11-05T14:32:39Z @AI(typewright-v1 D0): NEW. One page function per example, and `probe_kickoff`.
//! - 2026-11-05T14:36:00Z @AI(typewright-v1 D0): the `probe` collision is stated in the doc comment of each of the four pages that publish it.
//! - 2026-11-05T15:40:31Z @AI(typewright-v1 D0): de-duplication (wave 5). `clicks_then_probe`, `autosave_burst`, `autosave_vector` and `theme_vector` added from the private copies of `examples_tour` and `end_to_end`; the page functions are unchanged.
//! - 2026-12-04T04:13:16Z @AI(typewright-v1 tour retirement, on the owner's ruling "Approve, retire old later (Recommended)"): the intro names the typed tour programs these pages now feed; comments only, no page changes.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

type Failure = crate::common::Failure;

type Stmt = crate::common::Stmt;

type Expr = crate::common::Expr;

type Kickoff = typewright::domain::vectors::kickoff::Kickoff;

type Module = typewright::domain::ts_module::module::TsModule;

type HostEnv = typewright::domain::vectors::host::host_env::HostEnv;

type Vector = typewright::domain::vectors::round_trip_vector::RoundTripVector;

/// The statements that create one `tag` element with `attributes`, publish it as the global `global`, and
/// append it to the body.
fn placed(
  global: &str,
  tag: &str,
  attributes: &[(&str, &str)],
) -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  let mut statements = crate::common::element(global, tag, attributes)?;
  statements.push(crate::common::on_page(global)?);
  std::result::Result::Ok(statements)
}

/// `globalThis.probe = () => { body };`
fn publish_probe(body: std::vec::Vec<Stmt>) -> std::result::Result<Stmt, Failure> {
  crate::common::set_global("probe", crate::common::thunk(body))
}

/// `object.getAttribute(attribute)`: the attribute's text, or `null` when it is absent.
fn attribute_of(object: Expr, attribute: &str) -> std::result::Result<Expr, Failure> {
  crate::common::call(
    object,
    "getAttribute",
    std::vec![crate::common::text(attribute)],
  )
}

/// `object.hasAttribute(attribute)`: a boolean.
fn has_attribute(object: Expr, attribute: &str) -> std::result::Result<Expr, Failure> {
  crate::common::call(
    object,
    "hasAttribute",
    std::vec![crate::common::text(attribute)],
  )
}

/// A kickoff that calls the page's published `probe` with no arguments.
///
/// Used by every vector that reads a probe global: `consent_banner` (4 vectors), `theme_toggle` (4),
/// `disclosure` (3) and `load_more` (3). Place it after the dispatches and time advances it should observe.
pub fn probe_kickoff() -> std::result::Result<typewright::domain::vectors::kickoff::Kickoff, Failure>
{
  std::result::Result::Ok(typewright::domain::vectors::kickoff::Kickoff::Call {
    path: crate::common::path("probe")?,
    args: std::vec![],
  })
}

/// A plain click at each global of `targets`, in order, then the page's `probe`.
///
/// Used by the `consent_banner` (its clicks at `accept`), `theme_toggle` (at `toggle`), `disclosure` (at
/// `first` and `second`) and `load_more` (at `more`) vectors of `examples_tour`, and by the theme reload
/// chain of `end_to_end`. With no target it is the probe alone.
pub fn clicks_then_probe(targets: &[&str]) -> std::result::Result<std::vec::Vec<Kickoff>, Failure> {
  let mut kickoffs = std::vec::Vec::new();
  for target in targets {
    kickoffs.push(crate::common::round_trip::click_at(target)?);
  }
  kickoffs.push(probe_kickoff()?);
  std::result::Result::Ok(kickoffs)
}

/// The `unmute` page with a video: a `video` element appended to the body and published as `film`, starting
/// `muted = true`.
///
/// Used by `unmute` vector 1 (a click at `document` leaves `film.muted` `false`) and by any scenario that
/// loads `unmute` against a real video. Publishes `film`. No `probe`.
pub fn unmute_video_page() -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  let mut page = placed("film", "video", &[])?;
  page.push(crate::common::put(
    crate::common::name("film")?,
    "muted",
    Expr::boolean(true),
  )?);
  std::result::Result::Ok(page)
}

/// The `unmute` page with no video: a `div` appended to the body and published as `film`.
///
/// Used by `unmute` vector 2 (the guard returns: `film.muted` reads `undefined`, with no console line, no
/// refusal and no failed session). Publishes `film`. No `probe`.
pub fn unmute_div_page() -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  placed("film", "div", &[])
}

/// The `safe_greeting` page: one `p` element with id `greeting`, appended to the body and published as
/// `greeting`.
///
/// Used by the three `safe_greeting` vectors (each reads `greeting.textContent`). Publishes `greeting`. No
/// `probe`.
pub fn safe_greeting_page() -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  placed("greeting", "p", &[("id", "greeting")])
}

/// The `settings` page: none. The program touches no element, so the prelude is empty.
///
/// Used by the `settings` vector (console `theme,accept-language` then `true`). Publishes nothing.
pub fn settings_page() -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  std::result::Result::Ok(std::vec![])
}

/// The `consent_banner` page: a `div` with id `consent-banner` that SHIPS with the `hidden` attribute
/// (published `banner`), and a `button` with id `consent-accept` (published `accept`), both appended to the
/// body, then the `probe`.
///
/// Used by the four `consent_banner` vectors: no cookie, no cookie then a click at `accept`, a seeded
/// `consent=yes; theme=dark`, and a seeded `noconsent=yes`. Publishes `banner`, `accept` and `probe`; the
/// probe sets `banner_hidden`, a boolean (`banner.hasAttribute('hidden')`).
///
/// COLLISION: the global `probe` is also published by `theme_toggle_page`, `disclosure_page` and
/// `load_more_page` and by the click-handler page of `vectors.rs`, so two such pages must never share one
/// session (the later prelude overwrites the earlier probe).
pub fn consent_banner_page() -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  let mut page = placed("banner", "div", &[("id", "consent-banner"), ("hidden", "")])?;
  page.extend(placed("accept", "button", &[("id", "consent-accept")])?);
  let hidden = has_attribute(crate::common::name("banner")?, "hidden")?;
  let row = crate::common::set_global("banner_hidden", hidden)?;
  page.push(publish_probe(std::vec![row])?);
  std::result::Result::Ok(page)
}

/// The `theme_toggle` page: a `button` with id `theme-toggle`, appended to the body and published as
/// `toggle`, then the `probe`.
///
/// Used by the four `theme_toggle` vectors (empty storage; one click; two clicks; seeded `theme=dark`), by
/// the reload chain that seeds a second session from the first outcome, and by the end-to-end scenario that
/// shares one page between two scripts. Publishes `toggle` and `probe`; the probe sets `theme`, the text of
/// `document.documentElement`'s `data-theme` attribute, and `pressed`, the text of the toggle's
/// `aria-pressed` attribute. Both are STRINGS (`"light"`, `"dark"`, `"true"`, `"false"`), or `null` when the
/// attribute was never set.
///
/// COLLISION: the global `probe` is also published by `consent_banner_page`, `disclosure_page` and
/// `load_more_page` and by the click-handler page of `vectors.rs`, so two such pages must never share one
/// session (the later prelude overwrites the earlier probe). The end-to-end scenario that puts this page
/// beside a click-handler page must build that click page without a `probe`.
pub fn theme_toggle_page() -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  let mut page = placed("toggle", "button", &[("id", "theme-toggle")])?;
  let root = crate::common::dot(crate::common::name("document")?, "documentElement")?;
  let theme = crate::common::set_global("theme", attribute_of(root, "data-theme")?)?;
  let pressed_text = attribute_of(crate::common::name("toggle")?, "aria-pressed")?;
  let pressed = crate::common::set_global("pressed", pressed_text)?;
  page.push(publish_probe(std::vec![theme, pressed])?);
  std::result::Result::Ok(page)
}

/// A vector of the `theme_toggle` program `module` on its page: the `kickoffs` run in order, the probe's
/// `(theme, pressed)` texts are declared as `state`, and the host starts from `env` when one is given (a
/// seeded storage, or the host a first session left, for a reload), else the default empty document. The
/// expected host is the settled form of that start; the caller sets any local storage the run must leave,
/// for example `vector.expected.host.local_storage = round_trip::storage_seed(&[("theme", "dark")]);`.
///
/// The kickoffs must end with the probe (`clicks_then_probe`), because the reads are the globals it sets.
/// Used by the four `theme_toggle` vectors and the negative control of `examples_tour`, and by the theme
/// reload chain of `end_to_end`.
pub fn theme_vector(
  name: &str,
  module: &Module,
  env: std::option::Option<HostEnv>,
  kickoffs: std::vec::Vec<Kickoff>,
  state: (&str, &str),
) -> std::result::Result<Vector, Failure> {
  let reads: &[&[&str]] = &[&["theme"], &["pressed"]];
  let mut session =
    crate::common::round_trip::session_of(theme_toggle_page()?, module, kickoffs, reads)?;
  if let std::option::Option::Some(env) = env {
    session.host.env = env;
  }
  let rows = std::vec![
    crate::common::round_trip::found(&["theme"], serde_json::json!(state.0))?,
    crate::common::round_trip::found(&["pressed"], serde_json::json!(state.1))?,
  ];
  std::result::Result::Ok(crate::common::round_trip::expecting(name, session, rows))
}

/// The `disclosure` page: two `button` elements carrying `aria-controls` (`answer-1`, `answer-2`) and
/// `aria-expanded` `false`, published `first` and `second`, each followed by the `div` panel whose id matches
/// its `aria-controls` and that SHIPS with the `hidden` attribute, published `first_panel` and `second_panel`;
/// everything is appended to the body in that order; then the `probe`.
///
/// Used by the three `disclosure` vectors (click `first`; click `first` twice; click `second` then `first`).
/// Publishes `first`, `second`, `first_panel`, `second_panel` and `probe`; the probe sets `first_expanded` and
/// `second_expanded` (the `aria-expanded` text, `"true"` or `"false"`) and `first_hidden` and `second_hidden`
/// (booleans, `hasAttribute('hidden')` of each panel). The vectors assert ATTRIBUTE STATE only: the host
/// dispatches click, ended and play, so keyboard use, focus and screen-reader behaviour are not exercised, and
/// a green run is not accessibility conformance evidence and never a VPAT or HECVAT claim.
///
/// COLLISION: the global `probe` is also published by `consent_banner_page`, `theme_toggle_page` and
/// `load_more_page` and by the click-handler page of `vectors.rs`, so two such pages must never share one
/// session (the later prelude overwrites the earlier probe).
pub fn disclosure_page() -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  let first_button = [("aria-controls", "answer-1"), ("aria-expanded", "false")];
  let second_button = [("aria-controls", "answer-2"), ("aria-expanded", "false")];
  let first_shut = [("id", "answer-1"), ("hidden", "")];
  let second_shut = [("id", "answer-2"), ("hidden", "")];
  let mut page = placed("first", "button", &first_button)?;
  page.extend(placed("first_panel", "div", &first_shut)?);
  page.extend(placed("second", "button", &second_button)?);
  page.extend(placed("second_panel", "div", &second_shut)?);
  let first_open = attribute_of(crate::common::name("first")?, "aria-expanded")?;
  let second_open = attribute_of(crate::common::name("second")?, "aria-expanded")?;
  let first_hidden = has_attribute(crate::common::name("first_panel")?, "hidden")?;
  let second_hidden = has_attribute(crate::common::name("second_panel")?, "hidden")?;
  page.push(publish_probe(std::vec![
    crate::common::set_global("first_expanded", first_open)?,
    crate::common::set_global("second_expanded", second_open)?,
    crate::common::set_global("first_hidden", first_hidden)?,
    crate::common::set_global("second_hidden", second_hidden)?,
  ])?);
  std::result::Result::Ok(page)
}

/// The `autosave` page: a `button` with id `change` (published `change`) and a `span` with id `state`
/// (published `state`), appended to the body in that order.
///
/// Used by the four `autosave` vectors (A to D), which read `state.textContent` and the host's storage, and by
/// the reload chain that seeds a second session from the first outcome. Publishes `change` and `state`. No
/// `probe`: the state text is a property the harness reads directly.
pub fn autosave_page() -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  let mut page = placed("change", "button", &[("id", "change")])?;
  page.extend(placed("state", "span", &[("id", "state")])?);
  std::result::Result::Ok(page)
}

/// The editing burst of the `autosave` page: a click at `change` at 0, at 200 and at 400 virtual
/// milliseconds (three changes, 200 ms apart), then `wait` more milliseconds with no further change.
///
/// Used by the `autosave` vectors of `examples_tour` and by the saved-draft and pending-draft reload chains
/// of `end_to_end`.
pub fn autosave_burst(wait: u64) -> std::result::Result<std::vec::Vec<Kickoff>, Failure> {
  std::result::Result::Ok(std::vec![
    crate::common::round_trip::click_at("change")?,
    crate::common::round_trip::advance(200),
    crate::common::round_trip::click_at("change")?,
    crate::common::round_trip::advance(200),
    crate::common::round_trip::click_at("change")?,
    crate::common::round_trip::advance(wait),
  ])
}

/// A vector of the `autosave` program `module` on its page: the `kickoffs` run in order, `state.textContent`
/// is declared as `state`, and the host starts from `env` when one is given (a seeded storage, or the host a
/// first session left, for a reload), else the default empty document. The expected host is the settled form
/// of that start; the caller sets any local storage the run must leave, for example
/// `vector.expected.host.local_storage = round_trip::storage_seed(&[("draft_saved_at", stamp)]);`.
///
/// Used by the four `autosave` vectors of `examples_tour` and by the saved-draft and pending-draft reload
/// chains of `end_to_end`.
pub fn autosave_vector(
  name: &str,
  module: &Module,
  env: std::option::Option<HostEnv>,
  kickoffs: std::vec::Vec<Kickoff>,
  state: &str,
) -> std::result::Result<Vector, Failure> {
  let read: &[&str] = &["state", "textContent"];
  let mut session =
    crate::common::round_trip::session_of(autosave_page()?, module, kickoffs, &[read])?;
  if let std::option::Option::Some(env) = env {
    session.host.env = env;
  }
  let rows = std::vec![crate::common::round_trip::found(
    read,
    serde_json::json!(state)
  )?];
  std::result::Result::Ok(crate::common::round_trip::expecting(name, session, rows))
}

/// The `load_more` page: a `ul` with id `results` (published `list`), a `button` with id `more` and
/// `data-page` `1` (published `more`), and a `p` with id `note` (published `note`), appended to the body in
/// that order, then the `probe`.
///
/// Used by the three `load_more` vectors (two successful pages; a 500 answer; no scripted row), which read the
/// list, the note, the effects and the refusals. Publishes `list`, `more`, `note` and `probe`; the probe sets
/// `data_page`, the TEXT of the button's `data-page` attribute (`"1"`, `"3"`, ...).
///
/// COLLISION: the global `probe` is also published by `consent_banner_page`, `theme_toggle_page` and
/// `disclosure_page` and by the click-handler page of `vectors.rs`, so two such pages must never share one
/// session (the later prelude overwrites the earlier probe).
pub fn load_more_page() -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  let mut page = placed("list", "ul", &[("id", "results")])?;
  page.extend(placed(
    "more",
    "button",
    &[("id", "more"), ("data-page", "1")],
  )?);
  page.extend(placed("note", "p", &[("id", "note")])?);
  let counter = attribute_of(crate::common::name("more")?, "data-page")?;
  page.push(publish_probe(std::vec![crate::common::set_global(
    "data_page",
    counter
  )?])?);
  std::result::Result::Ok(page)
}
