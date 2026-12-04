//! The Boa behaviour vectors of the eight practical examples (`typewright::examples`): `unmute`,
//! `safe_greeting`, `settings`, `consent_banner`, `theme_toggle`, `disclosure`, `autosave` and `load_more`.
//! Each vector runs one example's PRINTED program in the one Boa harness against a DOM page, a seeded host
//! (storage, cookies, scripted `fetch` answers, virtual time) and the events a visitor would cause.
//!
//! What a green run proves. Claim (c) of PRD-875 in its Boa half only: the JavaScript an example prints
//! behaves, in the one embedded Boa host, exactly as its vector declares. A vector names its page, the events
//! and virtual time it drives, the host it starts from, and the WHOLE outcome it expects (reads, host,
//! effects, console, refusals), compared by equality, so a console line, an effect or a refusal nobody
//! expected fails a vector as surely as a wrong value does. Every expected value is DECLARED from section 6
//! of `DOCS-EXAMPLES-CONTRACT.md` (what the program means) and never copied from a run; the one value that
//! depends on the harness (the stored time of `autosave`) is derived from the harness's own start constant.
//! Every vector is run twice by `round_trip::accept` and the two verdicts must agree.
//!
//! What it does NOT prove. Only `unmute` is a typed-layer program. The other seven are L0 programs
//! (`domain::ts_module`, built with the kit `examples::l0`), so the typed-layer claims, "well typed by
//! construction" and "zero `tsc` diagnostics", do NOT cover them and are not claimed here for any example.
//! What covers an L0 example is the printer's well-formedness (each test calls `round_trip::printed`: two
//! compiles are equal and the JavaScript is the TypeScript with the annotation spellings removed) and these
//! vectors. `tsc` (rung R6) and real browsers (rung R7) are not run for any example.
//!
//! The `disclosure` vectors assert ATTRIBUTE STATE only: the `aria-expanded` text of each button and whether
//! each panel carries `hidden`. The host dispatches only `click`, `ended` and `play`, so keyboard activation,
//! focus order and what a screen reader announces are not exercised. A green run is NOT accessibility
//! conformance evidence, and it is never a VPAT or HECVAT claim. Its first vector is also the first test that
//! calls `NodeList.forEach` with a callback (`dom_selectors` only asserts the function's identity): that
//! vector's first green run is the proof the callback form works in this host.
//!
//! The refusal of a `__proto__` key in `settings` is a build-time rule and leaves no program to run, so it is
//! not a vector here; it is pinned by the doctest on `settings` and by the build-only tests elsewhere.
//!
//! The pages and the probe come from `common::example_pages`; so do the `theme_toggle` and `autosave` vector
//! builders, which `end_to_end` runs too. The read rows, the kickoffs and the host seeds come from
//! `common::round_trip`. Two pages that both publish the global `probe` never share a session; every vector
//! here builds one session of its own around one page.
//!
//! Revision History
//! - 2026-11-05T14:52:01Z @AI(PRD-875-EXT D0): NEW. Twenty-four vectors in eight tests, one per example, and
//!   the negative control `a_wrong_expectation_is_not_accepted`.
//! - 2026-11-05T15:40:31Z @AI(PRD-875-EXT D0): de-duplication (wave 5). `row`, `found`, `missing`, `expecting`, `click_at`, `advance`, `storage` and `jar` moved to `common::round_trip` (as `found`, `missing`, `expecting`, `click_at`, `advance`, `storage_seed` and `cookie_jar`), `stamp` too (as `clock_stamp`), and `then_probe`, `burst_then`, `theme_vector` and `autosave_vector` to `common::example_pages` (as `clicks_then_probe`, `autosave_burst`, `theme_vector` and `autosave_vector`), because `end_to_end` carried the same helpers; no assertion, expected value, vector label, seed or order of kickoffs changed.
//! - 2026-12-03T20:58:46Z @AI(PRD-875-EXT tour rebuild, on Scott's ruling "Rebuild on typed layer"): Exercise the typed programs against the existing tour pages.
//! - 2026-12-03T21:24:35Z @AI(PRD-875-EXT tour rebuild, on Scott's ruling "Rebuild on typed layer"): Decode before rendering the next page of results.
//! - 2026-12-03T21:27:44Z @AI(PRD-875-EXT G7, on Scott's ruling "data_record! macro (Recommended)"): Pin the rejection of unchecked schema and field uses.

/// Any failure of a build step or of a test.
type Failure = crate::common::Failure;

/// One fallible build step.
type Made<T> = std::result::Result<T, Failure>;

/// One round-trip vector.
type Vector = typewright::domain::vectors::round_trip_vector::RoundTripVector;

/// An example's program.
type Module = typewright::domain::ts_module::module::TsModule;

/// The stamp an `autosave` vector seeds when an earlier visit left a draft. Any text will do: the vector
/// only needs the storage key to be present.
const EARLIER_VISIT: &str = "1700000000000";

/// The visitor names `safe_greeting` is run with: a label, the name, and whether the printed bytes must hold
/// the escaped script close. The hazards are spelled as Rust escapes, so this file holds none of them bare.
const GREETINGS: [(&str, &str, bool); 3] = [
  ("a plain name", "Ada", false),
  (
    "a name with a quote, a backslash, a script close, a comment opener, both line separators and a newline",
    "it's \\ \u{3c}/script> \u{3c}!-- \u{2028}\u{2029}\n",
    false,
  ),
  (
    "a name that closes the script block and opens another",
    "\u{3c}/script>\u{3c}script>alert(1)\u{3c}/script>",
    true,
  ),
];

/// A console line written through `console.log`.
fn log_line(text: &str) -> typewright::domain::vectors::console_line::ConsoleLine {
  typewright::domain::vectors::console_line::ConsoleLine {
    level: typewright::domain::vectors::console_level::ConsoleLevel::Log,
    text: std::string::String::from(text),
  }
}

/// The two `unmute` vectors, on `module`: (1) a page with a `video` published as `film`, starting
/// `muted = true`, then a click at the document: `film.muted` reads `false`; (2) a page holding only a `div`
/// published as `film`, then the click: `film.muted` reads `undefined`, with no console line, no refusal,
/// and a session that does not fail (the guard returned). Contract section 6.1.
fn unmute_vectors(module: &Module) -> Made<std::vec::Vec<Vector>> {
  let reads: &[&[&str]] = &[&["film", "muted"]];
  let video = crate::common::round_trip::session_of(
    crate::common::example_pages::unmute_video_page()?,
    module,
    std::vec![crate::common::round_trip::click_at("document")?],
    reads,
  )?;
  let div = crate::common::round_trip::session_of(
    crate::common::example_pages::unmute_div_page()?,
    module,
    std::vec![crate::common::round_trip::click_at("document")?],
    reads,
  )?;
  let turned_on = crate::common::round_trip::expecting(
    "unmute: a click at the document turns the sound on",
    video,
    std::vec![crate::common::round_trip::found(
      &["film", "muted"],
      serde_json::json!(false)
    )?],
  );
  let guarded = crate::common::round_trip::expecting(
    "unmute: a page whose film is a div is left alone and nothing throws",
    div,
    std::vec![crate::common::round_trip::missing(&["film", "muted"])?],
  );
  std::result::Result::Ok(std::vec![turned_on, guarded])
}

/// The vector of one visitor name on `module`: `greeting.textContent` reads `Hello, ` and the name exactly,
/// and the program records no effect (`textContent` is not an HTML sink). Contract section 6.2.
fn greeting_vector(label: &str, visitor: &str, module: &Module) -> Made<Vector> {
  let session = crate::common::round_trip::session_of(
    crate::common::example_pages::safe_greeting_page()?,
    module,
    std::vec![],
    &[&["greeting", "textContent"]],
  )?;
  let hello = std::format!("Hello, {visitor}");
  std::result::Result::Ok(crate::common::round_trip::expecting(
    &std::format!("safe_greeting: {label}"),
    session,
    std::vec![crate::common::round_trip::found(
      &["greeting", "textContent"],
      serde_json::json!(hello)
    )?],
  ))
}

/// The byte scan Boa cannot do (an engine accepts a bare script close inside a string): neither printed
/// projection of `module` holds a bare script close, a bare comment opener, U+2028 or U+2029, and, when
/// `escaped_close` is set, both hold the script close in its escaped spelling. It also runs
/// `round_trip::printed` with the one annotation the program prints (`: string`). Contract section 6.2.
fn scan_hazards(label: &str, module: &Module, escaped_close: bool) -> Made<()> {
  let annotations: &[&str] = if module.from_typed_layer() {
    &[]
  } else {
    &[": string"]
  };
  let artifact = crate::common::round_trip::printed(module, annotations)?;
  let bare: [(&str, &str); 4] = [
    ("the script close", "\u{3c}/script"),
    ("the comment opener", "\u{3c}!--"),
    ("the line separator U+2028", "\u{2028}"),
    ("the paragraph separator U+2029", "\u{2029}"),
  ];
  for (kind, text) in [("TypeScript", artifact.ts()), ("JavaScript", artifact.js())] {
    for (hazard, spelling) in bare {
      if text.contains(spelling) {
        return std::result::Result::Err(Failure::from(std::format!(
          "{label}: the printed {kind} holds {hazard} bare"
        )));
      }
    }
    if escaped_close && !text.contains("\\u003c/script>") {
      return std::result::Result::Err(Failure::from(std::format!(
        "{label}: the printed {kind} does not hold the escaped script close"
      )));
    }
  }
  std::result::Result::Ok(())
}

/// The one `settings` vector, on `module` built from `theme=dark` and `accept-language=fr`: the console reads
/// the keys in entry order and then `true` (the settings object kept `Object.prototype`), and there is no
/// refusal. Contract section 6.3, Boa vector.
fn settings_vector(module: &Module) -> Made<Vector> {
  let session = crate::common::round_trip::session_of(
    crate::common::example_pages::settings_page()?,
    module,
    std::vec![],
    &[],
  )?;
  let mut vector = crate::common::round_trip::vector(
    "settings: the keys are logged in order and the prototype is intact",
    session,
  );
  vector.expected.console = std::vec![log_line("theme,accept-language"), log_line("true")];
  std::result::Result::Ok(vector)
}

/// One `consent_banner` vector on `module`: the jar `seed` the visit starts with, the globals clicked in
/// order, and whether the probe must find the banner hidden (`banner_hidden`). Contract section 6.4.
fn consent_vector(
  name: &str,
  module: &Module,
  seed: &[(&str, &str)],
  clicks: &[&str],
  hidden: bool,
) -> Made<Vector> {
  let mut session = crate::common::round_trip::session_of(
    crate::common::example_pages::consent_banner_page()?,
    module,
    crate::common::example_pages::clicks_then_probe(clicks)?,
    &[&["banner_hidden"]],
  )?;
  session.host.env.cookies = crate::common::round_trip::cookie_jar(seed)?;
  std::result::Result::Ok(crate::common::round_trip::expecting(
    name,
    session,
    std::vec![crate::common::round_trip::found(
      &["banner_hidden"],
      serde_json::json!(hidden)
    )?],
  ))
}

/// The four `consent_banner` vectors on `module` (contract section 6.4): (1) no cookie, the banner is shown;
/// (2) no cookie, a click at `accept` hides it and leaves the jar holding `consent=yes`; (3) a seeded
/// `consent=yes; theme=dark` hides it and leaves the jar as seeded; (4) a seeded `noconsent=yes` is NOT
/// consent, so the banner is shown and the jar is as seeded.
fn consent_vectors(module: &Module) -> Made<std::vec::Vec<Vector>> {
  let first_visit = consent_vector(
    "consent_banner: no cookie shows the banner",
    module,
    &[],
    &[],
    false,
  )?;
  let mut accepted = consent_vector(
    "consent_banner: accepting hides the banner and remembers the answer",
    module,
    &[],
    &["accept"],
    true,
  )?;
  accepted.expected.host.cookies = crate::common::round_trip::cookie_jar(&[("consent", "yes")])?;
  let consented = consent_vector(
    "consent_banner: a consent cookie hides the banner at load and the jar is unchanged",
    module,
    &[("consent", "yes"), ("theme", "dark")],
    &[],
    true,
  )?;
  let lookalike = consent_vector(
    "consent_banner: a cookie that only ends in the consent name is not consent",
    module,
    &[("noconsent", "yes")],
    &[],
    false,
  )?;
  std::result::Result::Ok(std::vec![first_visit, accepted, consented, lookalike])
}

/// The four `theme_toggle` vectors on `module` (contract section 6.5): (1) empty storage loads `light` and
/// `false`, storage stays empty; (2) one click gives `dark` and `true` and stores `theme=dark`; (3) two
/// clicks give `light` and `false` and store `theme=light`; (4) a seeded `theme=dark` loads `dark` and
/// `true`, storage unchanged.
fn theme_vectors(module: &Module) -> Made<std::vec::Vec<Vector>> {
  let dark = [("theme", "dark")];
  let light = [("theme", "light")];
  let mut fresh = crate::common::example_pages::theme_vector(
    "theme_toggle: an empty store loads light and not pressed",
    module,
    std::option::Option::None,
    crate::common::example_pages::clicks_then_probe(&[])?,
    ("light", "false"),
  )?;
  fresh.expected.host.local_storage = crate::common::round_trip::storage_seed(&[]);
  let mut once = crate::common::example_pages::theme_vector(
    "theme_toggle: one click turns dark on, announces it and saves it",
    module,
    std::option::Option::None,
    crate::common::example_pages::clicks_then_probe(&["toggle"])?,
    ("dark", "true"),
  )?;
  once.expected.host.local_storage = crate::common::round_trip::storage_seed(&dark);
  let mut twice = crate::common::example_pages::theme_vector(
    "theme_toggle: a second click turns it off again and saves light",
    module,
    std::option::Option::None,
    crate::common::example_pages::clicks_then_probe(&["toggle", "toggle"])?,
    ("light", "false"),
  )?;
  twice.expected.host.local_storage = crate::common::round_trip::storage_seed(&light);
  let saved = crate::common::round_trip::local_storage_env(&dark)?;
  let mut returning = crate::common::example_pages::theme_vector(
    "theme_toggle: a saved dark choice is restored at load without a click",
    module,
    std::option::Option::Some(saved),
    crate::common::example_pages::clicks_then_probe(&[])?,
    ("dark", "true"),
  )?;
  returning.expected.host.local_storage = crate::common::round_trip::storage_seed(&dark);
  std::result::Result::Ok(std::vec![fresh, once, twice, returning])
}

/// One `disclosure` vector on `module`: the buttons clicked in order (the globals `first` and `second`), the
/// `(first, second)` `aria-expanded` texts the probe must publish, and the `(first, second)` booleans of
/// whether each panel carries `hidden`. Attribute state only. Contract section 6.6.
fn disclosure_vector(
  name: &str,
  module: &Module,
  clicks: &[&str],
  expanded: (&str, &str),
  hidden: (bool, bool),
) -> Made<Vector> {
  let reads: &[&[&str]] = &[
    &["first_expanded"],
    &["second_expanded"],
    &["first_hidden"],
    &["second_hidden"],
  ];
  let session = crate::common::round_trip::session_of(
    crate::common::example_pages::disclosure_page()?,
    module,
    crate::common::example_pages::clicks_then_probe(clicks)?,
    reads,
  )?;
  let rows = std::vec![
    crate::common::round_trip::found(&["first_expanded"], serde_json::json!(expanded.0))?,
    crate::common::round_trip::found(&["second_expanded"], serde_json::json!(expanded.1))?,
    crate::common::round_trip::found(&["first_hidden"], serde_json::json!(hidden.0))?,
    crate::common::round_trip::found(&["second_hidden"], serde_json::json!(hidden.1))?,
  ];
  std::result::Result::Ok(crate::common::round_trip::expecting(name, session, rows))
}

/// The three `disclosure` vectors on `module` (contract section 6.6): (1) a click at `first` opens it and
/// shows its panel while `second` stays shut and hidden (the first call of `NodeList.forEach` with a
/// callback: this vector's first green run is its proof); (2) two clicks at `first` close it again; (3) a
/// click at `second` then at `first` opens both, each on its own. Attribute state only.
fn disclosure_vectors(module: &Module) -> Made<std::vec::Vec<Vector>> {
  let one = disclosure_vector(
    "disclosure: a click opens its own button and panel and leaves the other alone",
    module,
    &["first"],
    ("true", "false"),
    (false, true),
  )?;
  let again = disclosure_vector(
    "disclosure: a second click on the same button closes it again",
    module,
    &["first", "first"],
    ("false", "false"),
    (true, true),
  )?;
  let both = disclosure_vector(
    "disclosure: two buttons open independently",
    module,
    &["second", "first"],
    ("true", "true"),
    (false, false),
  )?;
  std::result::Result::Ok(std::vec![one, again, both])
}

/// The four `autosave` vectors on `module` (contract section 6.7). With `S` the harness's clock start: (A) a
/// burst and then 299 ms, one short of the delay after the LAST change: `unsaved`, storage empty; (B) the
/// same burst and 300 ms: `saved`, with `draft_saved_at` the time of the last change plus the delay,
/// `S + 700`; (C) a click, 300 ms, a click, 300 ms: `saved`, `draft_saved_at` `S + 600`; (D) a seeded
/// `draft_saved_at` and no click: `restored`, storage unchanged.
fn autosave_vectors(module: &Module) -> Made<std::vec::Vec<Vector>> {
  let at_700 = crate::common::round_trip::clock_stamp(700);
  let at_600 = crate::common::round_trip::clock_stamp(600);
  let earlier = ("draft_saved_at", EARLIER_VISIT);
  let mut short = crate::common::example_pages::autosave_vector(
    "autosave: a burst, one millisecond short of the delay after the last change, has not saved",
    module,
    std::option::Option::None,
    crate::common::example_pages::autosave_burst(299)?,
    "unsaved",
  )?;
  short.expected.host.local_storage = crate::common::round_trip::storage_seed(&[]);
  let mut once = crate::common::example_pages::autosave_vector(
    "autosave: a burst saves once, 300 ms after the LAST change",
    module,
    std::option::Option::None,
    crate::common::example_pages::autosave_burst(300)?,
    "saved",
  )?;
  once.expected.host.local_storage =
    crate::common::round_trip::storage_seed(&[("draft_saved_at", at_700.as_str())]);
  let steps = std::vec![
    crate::common::round_trip::click_at("change")?,
    crate::common::round_trip::advance(300),
    crate::common::round_trip::click_at("change")?,
    crate::common::round_trip::advance(300)
  ];
  let mut twice = crate::common::example_pages::autosave_vector(
    "autosave: a change after a save is saved again, 300 ms later",
    module,
    std::option::Option::None,
    steps,
    "saved",
  )?;
  twice.expected.host.local_storage =
    crate::common::round_trip::storage_seed(&[("draft_saved_at", at_600.as_str())]);
  let saved = crate::common::round_trip::local_storage_env(&[earlier])?;
  let mut restored = crate::common::example_pages::autosave_vector(
    "autosave: an earlier draft is reported as restored and left alone",
    module,
    std::option::Option::Some(saved),
    std::vec![],
    "restored",
  )?;
  restored.expected.host.local_storage = crate::common::round_trip::storage_seed(&[earlier]);
  std::result::Result::Ok(std::vec![short, once, twice, restored])
}

/// The absolute URL of results page `page`, as the session's location (`https://example.test/`) resolves
/// the program's `/v1/items?page=` request.
fn page_url(page: u32) -> std::string::String {
  std::format!("https://example.test/v1/items?page={page}")
}

/// The scripted answer to results page `page`: a `GET` with `status` and `body`.
fn page_row(
  page: u32,
  status: u16,
  body: &str,
) -> Made<typewright::domain::vectors::host::fetch_row::FetchRow> {
  std::result::Result::Ok(typewright::domain::vectors::host::fetch_row::FetchRow::new(
    typewright::domain::vectors::host::fetch_method::FetchMethod::Get,
    &page_url(page),
    status,
    body,
  )?)
}

/// The effect of one request for results page `page`: a `GET` of its URL with no body.
fn asked(page: u32) -> typewright::domain::vectors::host::host_effect::HostEffect {
  typewright::domain::vectors::host::host_effect::HostEffect::fetch_request(
    typewright::domain::vectors::host::fetch_method::FetchMethod::Get,
    &page_url(page),
    std::option::Option::None,
  )
}

/// The refusal of a request for results page `page` that no scripted row answers.
fn unscripted(page: u32) -> typewright::domain::vectors::refusal::Refusal {
  typewright::domain::vectors::refusal::Refusal::UnscriptedFetch {
    method: typewright::domain::vectors::host::fetch_method::FetchMethod::Get,
    url: page_url(page),
  }
}

/// One `load_more` vector on `module`: the scripted `rows`, how many clicks reach `more`, and the
/// `(list, note, data-page)` texts the run must leave. The caller sets the effects and refusals it expects.
/// Contract section 6.8.
fn load_more_vector(
  name: &str,
  module: &Module,
  rows: std::vec::Vec<typewright::domain::vectors::host::fetch_row::FetchRow>,
  clicks: usize,
  shown: (&str, &str, &str),
) -> Made<Vector> {
  let reads: &[&[&str]] = &[
    &["list", "textContent"],
    &["note", "textContent"],
    &["data_page"],
  ];
  let mut session = crate::common::round_trip::session_of(
    crate::common::example_pages::load_more_page()?,
    module,
    crate::common::example_pages::clicks_then_probe(&std::vec!["more"; clicks])?,
    reads,
  )?;
  session.host.fetch.rows = rows;
  let expected = std::vec![
    crate::common::round_trip::found(&["list", "textContent"], serde_json::json!(shown.0))?,
    crate::common::round_trip::found(&["note", "textContent"], serde_json::json!(shown.1))?,
    crate::common::round_trip::found(&["data_page"], serde_json::json!(shown.2))?,
  ];
  std::result::Result::Ok(crate::common::round_trip::expecting(
    name, session, expected,
  ))
}

/// The three `load_more` vectors on `module` (contract section 6.8): (1) pages 2 and 3 answer, and two
/// clicks list `abc`, clear the note, leave `data-page` at `3`, and send `GET page=2` then `GET page=3`;
/// (2) page 2 answers 500: one click shows `Could not load more`, lists nothing, leaves `data-page` at `1`,
/// and there is no refusal, because a row answered; (3) no row at all and two clicks: the same visible
/// failure, the retry asks for the SAME page (`GET page=2` twice) and each request is refused as unscripted.
fn load_more_vectors(module: &Module) -> Made<std::vec::Vec<Vector>> {
  let mut paged = load_more_vector(
    "load_more: two pages load in turn",
    module,
    std::vec![
      page_row(2, 200, r#"{"items":["a","b"]}"#)?,
      page_row(3, 200, r#"{"items":["c"]}"#)?,
    ],
    2,
    ("abc", "", "3"),
  )?;
  paged.expected.effects.effects = std::vec![asked(2), asked(3)];
  let mut refused = load_more_vector(
    "load_more: a 500 answer is a visible failure and the page does not advance",
    module,
    std::vec![page_row(2, 500, "")?],
    1,
    ("", "Could not load more", "1"),
  )?;
  refused.expected.effects.effects = std::vec![asked(2)];
  let mut offline = load_more_vector(
    "load_more: with no answer the failure is visible and a retry asks for the same page",
    module,
    std::vec![],
    2,
    ("", "Could not load more", "1"),
  )?;
  offline.expected.effects.effects = std::vec![asked(2), asked(2)];
  offline.expected.refusals = std::vec![unscripted(2), unscripted(2)];
  std::result::Result::Ok(std::vec![paged, refused, offline])
}

/// Test: `unmute` printed in the classic kind (its `: MouseEvent` and `: void` annotations erase to its
/// JavaScript), then run on a page with a video and on a page with a `div` where the video should be.
/// Vectors: a click turns the video's sound on (`film.muted` reads `false`); the page without a video is left
/// alone (`film.muted` reads `undefined`, nothing is logged, nothing is refused, the session does not fail).
/// Justification: the README quick start; a handler that set `muted` to `true`, or that dropped the
/// `instanceof` guard and threw on the `div` page, makes one of the two vectors red.
#[test]
fn unmute_turns_the_sound_on_and_a_page_without_a_video_is_left_alone() -> Made<()> {
  let module = typewright::examples::unmute::unmute(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
  )?;
  crate::common::round_trip::printed(&module, &[": MouseEvent", ": void"])?;
  crate::common::round_trip::accept(unmute_vectors(&module)?)
}

/// Test: `safe_greeting` for three visitor names, each printed and byte-scanned, then run.
/// Vectors: a plain name, a name holding a quote, a backslash, a script close, a comment opener, both line
/// separators and a newline, and a name that closes the script block and opens another: in every case
/// `greeting.textContent` reads `Hello, ` and the name exactly, and no effect is recorded. Byte scan: neither
/// printed projection holds a bare script close, comment opener, U+2028 or U+2029, and the last name's
/// printed projections hold the escaped script close.
/// Justification: the encoder is the only barrier between a registered name and the page's script block;
/// Boa alone cannot see a bare script close (an engine accepts one inside a string), so the scan is the half
/// of the proof that only bytes can give.
#[test]
fn safe_greeting_keeps_every_name_as_text_and_prints_no_bare_hazard() -> Made<()> {
  let mut vectors = std::vec::Vec::new();
  for (label, visitor, escaped_close) in GREETINGS {
    let module = typewright::examples::safe_greeting::safe_greeting(visitor)?;
    scan_hazards(label, &module, escaped_close)?;
    vectors.push(greeting_vector(label, visitor, &module)?);
  }
  crate::common::round_trip::accept(vectors)
}

/// Test: `settings` built from `theme=dark` and `accept-language=fr`; its TypeScript and JavaScript are equal
/// (no annotation slot). Vector: the console reads `theme,accept-language` and then `true`, and nothing else
/// is observed.
/// Justification: the entries keep their order, the quoted key `accept-language` parses, and the object
/// keeps `Object.prototype`; the refusal of `__proto__` is a build-time rule, covered elsewhere.
#[test]
fn settings_logs_its_keys_in_order_and_the_object_keeps_its_prototype() -> Made<()> {
  let module =
    typewright::examples::settings::settings(&[("theme", "dark"), ("accept-language", "fr")])?;
  crate::common::round_trip::printed(&module, &[])?;
  crate::common::round_trip::accept(std::vec![settings_vector(&module)?])
}

/// Test: `consent_banner` printed (its `: MouseEvent` and `: void` annotations erase), then four vectors.
/// Vectors: no cookie shows the banner; a click at `accept` hides it and the jar holds `consent=yes`; a
/// seeded `consent=yes; theme=dark` hides it at load and leaves the jar as seeded; a seeded `noconsent=yes`
/// is not consent, so the banner is shown.
/// Justification: the lookalike cookie is what the `; ` separator the program adds is for; a one-year
/// `Max-Age` that turned negative would make the host delete the cookie and leave the jar empty.
#[test]
fn consent_banner_asks_once_remembers_the_answer_and_is_not_fooled_by_a_lookalike() -> Made<()> {
  let module = typewright::examples::consent_banner::consent_banner()?;
  crate::common::round_trip::printed(&module, &[": MouseEvent", ": void"])?;
  crate::common::round_trip::accept(consent_vectors(&module)?)
}

/// Test: `theme_toggle` printed (its `: MouseEvent`, `: string` and `: void` annotations erase), then four
/// vectors.
/// Vectors: empty storage loads light and not pressed; one click gives dark, pressed and a stored
/// `theme=dark`; two clicks give light, not pressed and a stored `theme=light`; a seeded `theme=dark`
/// loads dark and pressed with no click and storage unchanged.
/// Justification: the page theme and the announced state come from one value, so they cannot disagree, and
/// the choice survives a reload because it is stored.
#[test]
fn theme_toggle_persists_the_choice_and_announces_it() -> Made<()> {
  let module = typewright::examples::theme_toggle::theme_toggle()?;
  crate::common::round_trip::printed(&module, &[": MouseEvent", ": string", ": void"])?;
  crate::common::round_trip::accept(theme_vectors(&module)?)
}

/// Test: `disclosure` printed (its `: MouseEvent`, `: Element` and `: void` annotations erase), then three
/// vectors, asserting ATTRIBUTE STATE only (`aria-expanded` and `hidden`).
/// Vectors: a click opens its own button and shows its own panel; a second click closes them again; clicks
/// at both buttons open both, each on its own.
/// Justification: a button that opens a panel without updating `aria-expanded` is the classic defect, and a
/// handler that found its panel by position would open the wrong one in the third vector. NOT accessibility
/// conformance evidence: keyboard use, focus and screen-reader output are not exercised, and a green run is
/// never a VPAT or HECVAT claim. The first vector is the first test of `NodeList.forEach` with a callback;
/// its first green run is the proof.
#[test]
fn disclosure_reports_and_hides_each_panel_on_its_own() -> Made<()> {
  let module = typewright::examples::disclosure::disclosure()?;
  crate::common::round_trip::printed(&module, &[": MouseEvent", ": Element", ": void"])?;
  crate::common::round_trip::accept(disclosure_vectors(&module)?)
}

/// Test: `autosave` printed (its `: MouseEvent`, `: number` and `: void` annotations erase), then four
/// vectors on virtual time; a click stands for one change because the host cannot type.
/// Vectors: a burst one millisecond short of the delay has not saved; the same burst saves once, 300 ms
/// after the last change; a change after a save is saved again; an earlier draft is reported as restored.
/// Justification: each vector observes only the end state, so each time point is its own vector; a dropped
/// `clearTimeout` would save the first change's timer early, and a delay typed `30` would fail the first two.
#[test]
fn autosave_saves_once_after_the_last_change_on_virtual_time() -> Made<()> {
  let module = typewright::examples::autosave::autosave()?;
  crate::common::round_trip::printed(&module, &[": MouseEvent", ": number", ": void"])?;
  crate::common::round_trip::accept(autosave_vectors(&module)?)
}

/// Test: `load_more` printed (its `: MouseEvent`, `: Response`, `: string` and `: void` annotations erase),
/// then three vectors against scripted `fetch` answers.
/// Vectors: two answered pages append their items and advance `data-page` to `3`; a 500 answer is a visible
/// failure and `data-page` stays `1`; no answer at all is the same visible failure, the retry asks for the
/// SAME page, and each request is refused as unscripted.
/// Justification: the counter advances only after a successful render, so a failure never skips a page.
#[test]
fn load_more_shows_a_failure_and_a_retry_asks_for_the_same_page() -> Made<()> {
  let module = typewright::examples::load_more::load_more()?;
  crate::common::round_trip::printed(
    &module,
    &[": MouseEvent", ": Response", ": string", ": void"],
  )?;
  crate::common::round_trip::accept(load_more_vectors(&module)?)
}

/// Test: the `theme_toggle` one-click vector with its stored theme expected the wrong way round (`light`,
/// where the click stores `dark`) is NOT accepted, and the failure names the vector and says the outcome
/// differs from what was expected (a mismatch, not a refusal to run).
/// Justification: a harness that accepted a wrong expectation would make every green vector above
/// meaningless; this is the control that `accept` can fail. Precedent: `vectors.rs`, the test whose
/// expectation is wrong.
#[test]
fn a_wrong_expectation_is_not_accepted() -> Made<()> {
  let module = typewright::examples::theme_toggle::theme_toggle()?;
  let name = "theme_toggle: one click, with the stored theme expected wrongly";
  let mut wrong = crate::common::example_pages::theme_vector(
    name,
    &module,
    std::option::Option::None,
    crate::common::example_pages::clicks_then_probe(&["toggle"])?,
    ("dark", "true"),
  )?;
  // The click stores `dark`; this vector expects `light`, so `accept` must not accept it.
  wrong.expected.host.local_storage =
    crate::common::round_trip::storage_seed(&[("theme", "light")]);
  match crate::common::round_trip::accept(std::vec![wrong]) {
    std::result::Result::Ok(()) => std::result::Result::Err(Failure::from(
      "a vector whose expected host was wrong was accepted",
    )),
    std::result::Result::Err(failure) => {
      let message = failure.to_string();
      std::assert!(
        message.contains(name),
        "the failure does not name the vector: {message}"
      );
      std::assert!(
        message.contains("the outcome differs from what Rust expected"),
        "the failure is not a mismatch: {message}"
      );
      std::result::Result::Ok(())
    }
  }
}

#[test]
fn typed_tour_replacements_meet_the_same_behavior_vectors() -> Made<()> {
  for (label, visitor, escaped_close) in GREETINGS {
    let module = typewright::examples::safe_greeting::typed_safe_greeting(visitor)?;
    scan_hazards(label, &module, escaped_close)?;
    crate::common::round_trip::accept(vec![greeting_vector(label, visitor, &module)?])?;
  }
  crate::common::round_trip::accept(consent_vectors(
    &typewright::examples::consent_banner::typed_consent_banner()?,
  )?)?;
  crate::common::round_trip::accept(theme_vectors(
    &typewright::examples::theme_toggle::typed_theme_toggle()?,
  )?)?;
  crate::common::round_trip::accept(disclosure_vectors(
    &typewright::examples::disclosure::typed_disclosure()?,
  )?)?;
  crate::common::round_trip::accept(autosave_vectors(
    &typewright::examples::autosave::typed_autosave()?,
  )?)
}

#[test]
fn typed_load_more_preserves_the_declared_request_and_retry_vectors() -> Made<()> {
  let module = typewright::examples::load_more::typed_load_more()?;
  let mut vectors = load_more_vectors(&module)?;
  for (label, raw) in [
    ("wrong item", r#"{"items":[1]}"#),
    ("wrong list", r#"{"items":"a"}"#),
    ("bad JSON", "<html>"),
  ] {
    let mut vector = load_more_vector(
      label,
      &module,
      vec![page_row(2, 200, raw)?],
      1,
      ("", "Could not load more", "1"),
    )?;
    vector.expected.effects.effects = vec![asked(2)];
    vectors.push(vector);
  }
  let mut vector = load_more_vector(
    "extra key",
    &module,
    vec![page_row(2, 200, r#"{"items":["a"],"total":9}"#)?],
    1,
    ("a", "", "2"),
  )?;
  vector.expected.effects.effects = vec![asked(2)];
  vectors.push(vector);
  crate::common::round_trip::accept(vectors)
}

#[test]
fn the_loading_note_is_visible_when_the_request_starts() -> Made<()> {
  type Expr = crate::common::Expr;
  let module = typewright::examples::load_more::typed_load_more()?;
  let mut page = crate::common::example_pages::load_more_page()?;
  page.push(crate::common::set_global(
    "originalFetch",
    crate::common::name("fetch")?,
  )?);
  let probe = crate::common::set_global(
    "loadingNote",
    Expr::member(
      crate::common::name("note")?,
      typewright::domain::ts_module::member_name::MemberName::new("textContent")?,
    ),
  )?;
  let delegate = Expr::call(
    crate::common::name("originalFetch")?,
    vec![crate::common::name("url")?],
  );
  let observed = Expr::arrow(
    vec![typewright::domain::ts_module::binding::Binding::untyped(
      crate::common::ident("url")?,
    )],
    None,
    vec![probe, crate::common::Stmt::Return(Some(delegate))],
  );
  page.push(crate::common::set_global("fetch", observed)?);
  let mut session = crate::common::round_trip::session_of(
    page,
    &module,
    vec![crate::common::round_trip::click_at("more")?],
    &[&["loadingNote"]],
  )?;
  session.host.fetch.rows = vec![page_row(2, 200, r#"{"items":[]}"#)?];
  let expected = crate::common::round_trip::found(&["loadingNote"], serde_json::json!("Loading"))?;
  let mut vector = crate::common::round_trip::expecting(
    "load_more shows Loading before fetch",
    session,
    vec![expected],
  );
  vector.expected.effects.effects = vec![asked(2)];
  crate::common::round_trip::accept(vec![vector])
}
