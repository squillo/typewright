//! The byte pins of the eight practical examples in `typewright::examples`, their corpus pairs for the
//! independent oracle, the `settings` refusal, and the guard that keeps the README quick start true.
//!
//! WHAT THESE ARE. The examples are DOCUMENTATION: complete programs a reader opens to see how the
//! builders are used (`src/examples/mod.rs`). Because a reader trusts them, their printed bytes are pinned
//! here, one `const <NAME>_TS` per example, the way `typed_primary_gate.rs` pins the gate. Each const was
//! DECLARED from the TypeScript the landing's examples contract prints for that program (typewright-v1 D0),
//! not copied from a run and not read off the example's own code. A pin and a program are therefore two
//! derivations, and a disagreement between them is information about one of them. The six `TYPED_<NAME>_TS`
//! pins were declared instead from the typed output the owner approved (the comment above them says where). The
//! JavaScript is not a
//! second text: each test computes it as the pin with the example's annotation spellings removed by
//! `str::replace` (the spellings that example's doctest lists), and asserts that the pin really contained
//! every spelling, so an example whose annotations change fails here instead of passing silently.
//!
//! WHAT CHANGING A PIN MEANS. A moved byte is a decision about what the printer or an example prints, never
//! an edit made to turn a test green. Read the example, the printer and the contract, decide which side is
//! wrong, and change that one. The README quick-start block is the `unmute` pin, checked by
//! `the_readme_quick_start_is_the_unmute_program`, so a change to that pin changes the README in the same
//! edit.
//!
//! WHAT IS NOT CLAIMED. `unmute` and the six tour programs whose names start with `typed_` are typed-layer
//! programs (`rust`); the six are pinned only on a leg that turns on their DOM features (and `serde-trace` for
//! `typed_load_more`), and the untyped L0 originals they replaced are retired. `settings` is the one L0
//! program left (`domain::ts_module`, built through `examples::l0`): it is covered by the printer's
//! well-formedness (the oxc parse-back and the erasure check, through the corpus pairs this file writes) and
//! by its Boa vector in the harness, and NOT by the typed-layer claims. Nothing here says a program ran in a
//! browser. `typed_disclosure` pins attribute strings only; it is not accessibility conformance evidence.
//! Generic fixtures only: nothing here names a product.
//!
//! Revision History
//! - 2026-11-05T14:53:46Z @AI(typewright-v1 D0): NEW. Eight pins (TypeScript, erased JavaScript, build-twice equality, corpus
//!   pair), the `unmute` module-kind pair, the `settings` refusal and its twins, and the README guard.
//! - 2026-11-06T01:07:29Z @AI(typewright-v1 D0): the data-contract guard. No file under `src/examples` may write an event or host-member name as a string literal (`no_example_spells_an_event_or_host_member_name_inline`), with a negative control for the scanner.
//! - 2026-11-08T21:58:50Z @AI(typewright-v1 W6 landing): `OWNED_SPELLINGS` takes the two event names the landing gave a home
//!   (`TransitionEnd`, `TransitionCancel`), LAST: the guard only widens, no existing entry or assertion changed.
//! - 2026-11-15T05:30:00Z @AI(typewright-v1 TW-11 S1, L14): the markers for the two new dependencies (`unicode-ident`, `unicode-normalization`).
//! - 2026-11-15T11:00:00Z @AI(typewright-v1 phase 1): the underscore guard: `no_underscore_path_is_in_this_repository`, with its must-fail arm over a scratch tree. The book reaches the public tree by an allow-list, and this is the cell that fails if an internal underscore directory ever does (security, ledger 222142).
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-19T15:56:14Z @AI(typewright-v1, the Rust front end, on the owner's ruling "Trace its serde impl"): the `serde-trace` feature's two crates marked, present only on an `--all-features` leg.
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): moved from `tests/examples_tour.rs` into the one suite (`tests/suite/main.rs`) as a module; the dependency markers are in `main.rs` once, the `mod` lines of the shared corpus modules are gone (`main.rs` declares each once) and each call names its module by path (`crate::corpus`); no test body or expected value changes otherwise.
//! - 2026-11-29T21:47:31Z @AI(typewright-v1 the typed-layer label, on the owner's ruling "Typed-layer stems (Recommended)"): `emitted_as_a_pair` takes the pair writer, last; the two `unmute` pairs are written by `corpus_typed::emit_typed`, which labels them as typed-layer stems, and the seven model-layer programs by `corpus::emit`, unlabelled. No pin or expected value changes.
//! - 2026-12-03T20:55:02Z @AI(typewright-v1 tour rebuild, on the owner's ruling "Rebuild on typed layer"): Build and check the typed tour replacement.
//! - 2026-12-03T21:24:35Z @AI(typewright-v1 tour rebuild, on the owner's ruling "Rebuild on typed layer"): Decode before rendering the next page of results.
//! - 2026-12-04T04:13:16Z @AI(typewright-v1 tour retirement, on the owner's ruling "Approve, retire old later (Recommended)"): the six L0 originals' pins, JavaScript checks, build-twice checks and corpus pairs are retired with the programs; the typed programs get the same three checks against the approved typed pins, appended last. `settings`, `unmute`, the README guard, the scans and every other expected value are unchanged.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).
//! - 2026-12-31T04:30:42Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)" and "The tests' scratch trees"): `underscore_paths` is the guard over relative paths; the walk is `tree_paths`, appended LAST. The must-fail test gives the guard the paths of its old scratch tree in memory, with the same three expected, in place of writing that tree; it also checks that the walk of `tests` lists the directory `suite` and this file inside it, so a walk that lists no directory or does not go down still fails.

/// The one boxed error every fallible step here returns.
type Failure = std::boxed::Box<dyn std::error::Error>;

/// The result of a test body.
type Checked = std::result::Result<(), Failure>;

/// A built program, as the printer's input.
type Module = typewright::domain::ts_module::module::TsModule;

/// The result of building one example.
type Built = std::result::Result<Module, Failure>;

/// Owned text.
type Text = std::string::String;

/// The kind of script a program is printed as.
type Kind = typewright::domain::artifact::script_kind::ScriptKind;

/// `unmute`, declared from the examples contract section 6.1.
const UNMUTE_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const film = document.querySelector('video');
    if (!(film instanceof HTMLVideoElement)) {
      return;
    }
    film.muted = false;
  }, true);
})();
"#;

/// The annotation spellings `unmute`'s doctest removes to get its JavaScript.
const UNMUTE_ANNOTATIONS: &[&str] = &[": MouseEvent", ": void"];

/// `settings` over `SETTINGS_ENTRIES`, declared from the examples contract section 6.3. It has no
/// annotation slot, so its JavaScript is the same text.
const SETTINGS_TS: &str = r#"(function () {
  const settings = { theme: 'dark', 'accept-language': 'fr' };
  console.log(Object.keys(settings).join(','));
  console.log(Object.getPrototypeOf(settings) === Object.prototype);
})();
"#;

/// `settings` has no annotation to remove.
const SETTINGS_ANNOTATIONS: &[&str] = &[];

/// The entries the contract names for the `settings` pin.
const SETTINGS_ENTRIES: [(&str, &str); 2] = [("theme", "dark"), ("accept-language", "fr")];

/// The refused entry's `Display` text, read from the `ProtoKey` message in `src/error/print_error.rs` with
/// the entry index 1 filled in.
const PROTO_KEY_DISPLAY: &str = "object entry 1 has the key `__proto__`, which sets the prototype \
  instead of creating a property: rename the key";

/// `unmute` as a script of the given kind.
fn unmute_of(kind: Kind) -> Built {
  std::result::Result::Ok(typewright::examples::unmute::unmute(kind)?.module().clone())
}

/// `unmute` as a classic script.
fn built_unmute() -> Built {
  unmute_of(Kind::Classic)
}

/// `settings` over the contract's entries.
fn built_settings() -> Built {
  typewright::examples::settings::settings(&SETTINGS_ENTRIES)
}

/// The module's two projections as owned text: `(typescript, javascript)`.
fn projections(module: &Module) -> (Text, Text) {
  let artifact = typewright::domain::compile_native::compile_native(module);
  (artifact.ts().to_owned(), artifact.js().to_owned())
}

/// Check that `built` prints exactly `pin` as its TypeScript projection.
fn ts_is_pin(built: Built, pin: &str) -> Checked {
  let (typescript, _) = projections(&built?);
  std::assert_eq!(typescript, pin);
  std::result::Result::Ok(())
}

/// The pin with every annotation spelling removed by `str::replace`, after checking that the pin really
/// held each spelling (a spelling the pin lacks would make the erasure check vacuous).
fn erased(pin: &str, annotations: &[&str]) -> std::result::Result<Text, Failure> {
  let mut text = pin.to_owned();
  for &spelling in annotations {
    if !pin.contains(spelling) {
      let message = std::format!("the pin does not contain the annotation `{spelling}`");
      return std::result::Result::Err(Failure::from(message));
    }
    text = text.replace(spelling, "");
  }
  std::result::Result::Ok(text)
}

/// Check that `built` prints, as its JavaScript projection, the pin minus its annotation spellings, and
/// that no spelling survives in it.
fn js_is_pin_minus(built: Built, pin: &str, annotations: &[&str]) -> Checked {
  let (_, javascript) = projections(&built?);
  std::assert_eq!(javascript, erased(pin, annotations)?);
  for &spelling in annotations {
    let survives = javascript.contains(spelling);
    std::assert!(!survives, "the JavaScript still holds `{spelling}`");
  }
  std::result::Result::Ok(())
}

/// Check that two builds are equal modules that print equal bytes.
fn builds_equal(first: Built, second: Built) -> Checked {
  let (first, second) = (first?, second?);
  std::assert_eq!(first, second);
  std::assert_eq!(projections(&first), projections(&second));
  std::result::Result::Ok(())
}

/// Emit `built` with `write` as a corpus pair named `stem` and check that the files hold exactly the generator's
/// bytes. `write` is `crate::corpus::emit` for a model-layer program and `crate::corpus_typed::emit_typed`, which
/// labels the pair, for a typed-layer one.
fn emitted_as_a_pair(
  stem: &str,
  built: Built,
  write: fn(&str, &Module) -> std::io::Result<(std::path::PathBuf, std::path::PathBuf)>,
) -> Checked {
  let module = built?;
  let (typescript, javascript) = projections(&module);
  let (typescript_path, javascript_path) = write(stem, &module)?;
  std::assert_eq!(std::fs::read_to_string(typescript_path)?, typescript);
  std::assert_eq!(std::fs::read_to_string(javascript_path)?, javascript);
  std::result::Result::Ok(())
}

/// Test: `unmute` prints the pinned TypeScript.
#[test]
fn unmute_prints_its_pinned_typescript() -> Checked {
  ts_is_pin(built_unmute(), UNMUTE_TS)
}

/// Test: `unmute`'s JavaScript is the pin without `: MouseEvent` and `: void`.
#[test]
fn unmute_javascript_is_its_pin_without_the_annotations() -> Checked {
  js_is_pin_minus(built_unmute(), UNMUTE_TS, UNMUTE_ANNOTATIONS)
}

/// Test: two builds of `unmute` are equal modules with equal bytes.
#[test]
fn unmute_builds_to_equal_bytes_twice() -> Checked {
  builds_equal(built_unmute(), built_unmute())
}

/// Test: `unmute` is emitted as a classic corpus pair holding the generator's own bytes.
#[test]
fn unmute_is_emitted_as_a_corpus_pair() -> Checked {
  emitted_as_a_pair(
    "tour_unmute",
    built_unmute(),
    crate::corpus_typed::emit_typed,
  )
}

/// Test: built as a MODULE, `unmute` prints the classic bytes and is emitted as a `module` pair.
/// Justification: the kind is metadata and never changes the text; the corpus label tells the independent
/// verifier to read the pair under the strict grammar of an ES module.
#[test]
fn unmute_as_a_module_is_the_classic_bytes_and_a_module_pair() -> Checked {
  let classic = projections(&built_unmute()?);
  let module = unmute_of(Kind::Module)?;
  std::assert_eq!(projections(&module), classic);
  let (typescript, javascript) = crate::corpus_typed::emit_typed("tour_unmute", &module)?;
  std::assert!(typescript.ends_with("tour_unmute.module.ts"));
  std::assert!(javascript.ends_with("tour_unmute.module.js"));
  std::result::Result::Ok(())
}

/// Test: `settings` prints the pinned TypeScript.
#[test]
fn settings_prints_its_pinned_typescript() -> Checked {
  ts_is_pin(built_settings(), SETTINGS_TS)
}

/// Test: `settings` has no annotation slot, so its JavaScript is the pin itself.
#[test]
fn settings_javascript_is_its_pin() -> Checked {
  js_is_pin_minus(built_settings(), SETTINGS_TS, SETTINGS_ANNOTATIONS)
}

/// Test: two builds of `settings` are equal modules with equal bytes.
#[test]
fn settings_builds_to_equal_bytes_twice() -> Checked {
  builds_equal(built_settings(), built_settings())
}

/// Test: `settings` is emitted as a corpus pair holding the generator's own bytes.
#[test]
fn settings_is_emitted_as_a_corpus_pair() -> Checked {
  emitted_as_a_pair("tour_settings", built_settings(), crate::corpus::emit)
}

/// Test: a `__proto__` key is refused when the program is BUILT, as `PrintError::ProtoKey` carrying the
/// index of the refused entry, and the boxed failure prints the refusal's own message.
/// Justification: no program exists for the refused case, so the absence of a module is the assertion.
#[test]
fn a_proto_key_is_refused_at_build_time_with_its_entry_index() -> Checked {
  let entries = [("theme", "dark"), ("__proto__", "x")];
  let failure = typewright::examples::settings::settings(&entries)
    .err()
    .ok_or_else(|| Failure::from("a `__proto__` key was accepted"))?;
  let expected = typewright::error::print_error::PrintError::ProtoKey { entry: 1 };
  let found = failure.downcast_ref::<typewright::error::print_error::PrintError>();
  std::assert_eq!(found, std::option::Option::Some(&expected));
  std::assert_eq!(failure.to_string(), PROTO_KEY_DISPLAY);
  std::result::Result::Ok(())
}

/// Test: the one-edit twin `proto` builds, and so do the other near spellings the contract names.
/// Justification: the refusal is exactly the key `__proto__`, not a family of lookalikes.
#[test]
fn the_near_twins_of_the_proto_key_build() -> Checked {
  for key in ["proto", "__Proto__", "__proto", "constructor"] {
    let built = typewright::examples::settings::settings(&[("theme", "dark"), (key, "x")]);
    std::assert!(built.is_ok(), "the key `{key}` was refused");
  }
  std::result::Result::Ok(())
}

/// The opening line of the README's quick-start block: the one fenced block tagged `typescript`.
const QUICK_START_OPENING: &str = "```typescript\n";

/// The README text of the stale facts of audit section 1, one per audited item. None may come back.
const STALE_FACTS: [&str; 5] = [
  // Item 1: the cargo roots were counted as three; there are four.
  "Three cargo roots",
  // Item 3: the verify steps were listed, and one was missing.
  "format, clippy, tests, docs, wasm32, cargo-deny, oracle, harness",
  // Item 4: `mutate.sh` was called "the mutation gates"; it runs one list.
  "# the mutation gates",
  // Item 5: the host list without `fetch` and `window`.
  "Web Storage, cookies, `location`, timers on virtual time",
  // Item 7: the manifest names a licence (read by `manifest_license`), so "unlicensed" is false.
  "unlicensed",
];

/// Values the README must cite by their derivation (a command or a header), never as a number.
const HARD_CODED_COUNTS: [&str; 3] = ["18 gates", "563 rows", "10 steps"];

/// What the corrected README must still say: the four roots with their `mutate/` and `scripts/` rows and the
/// `src/examples/` pointer (audit items 2 and 6), the gate commands (item 4), the host's `fetch` and `window`
/// (item 5), and the layer facts of the examples (only `unmute` is typed; the rest are model-layer).
const CURRENT_FACTS: [&str; 10] = [
  "Four cargo roots",
  "`mutate/`",
  "`typewright-mutate`",
  "`scripts/`",
  "`src/examples/`",
  "scripts/mutate-all.sh --list",
  "`fetch`",
  "`window`",
  "Only `unmute` is typed",
  "model-layer programs",
];

/// The eight practical examples; each must have its own row in the README table.
const EXAMPLE_NAMES: [&str; 8] = [
  "unmute",
  "safe_greeting",
  "settings",
  "consent_banner",
  "theme_toggle",
  "disclosure",
  "autosave",
  "load_more",
];

/// A file at the repository root, read at run time.
fn root_file(name: &str) -> std::result::Result<Text, Failure> {
  let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
  std::result::Result::Ok(std::fs::read_to_string(path)?)
}

/// The text of the README's one quick-start block: from the line after the opening fence to the next fence.
fn quick_start(readme: &str) -> std::result::Result<&str, Failure> {
  std::assert_eq!(
    readme.matches(QUICK_START_OPENING).count(),
    1,
    "the README must hold exactly one block tagged `typescript`"
  );
  let (_, after) = readme
    .split_once(QUICK_START_OPENING)
    .ok_or_else(|| Failure::from("the README has no quick-start block"))?;
  let (block, _) = after
    .split_once("```")
    .ok_or_else(|| Failure::from("the quick-start block is never closed"))?;
  std::result::Result::Ok(block)
}

/// The start of the `license` line of the manifest's `[package]` table.
const LICENSE_KEY: &str = "license = \"";

/// The value of the `license` key in the manifest's `[package]` table.
fn manifest_license() -> std::result::Result<Text, Failure> {
  let manifest = root_file("Cargo.toml")?;
  let line = manifest
    .lines()
    .find(|line| line.starts_with(LICENSE_KEY))
    .ok_or_else(|| Failure::from("Cargo.toml has no `license` line"))?;
  let rest = line.trim_start_matches(LICENSE_KEY);
  std::result::Result::Ok(rest.trim_end_matches('"').to_owned())
}

/// Assert that `readme` holds none of `needles`, naming the one it holds.
fn holds_none_of(readme: &str, needles: &[&str]) {
  for &needle in needles {
    let held = readme.contains(needle);
    std::assert!(!held, "the README still says `{needle}`");
  }
}

/// Assert that `readme` holds every one of `needles`, naming the one it lacks.
fn holds_all_of(readme: &str, needles: &[&str]) {
  for &needle in needles {
    let held = readme.contains(needle);
    std::assert!(held, "the README no longer says `{needle}`");
  }
}

/// Test: the README's quick-start block is exactly the `unmute` TypeScript pin, none of the stale facts of
/// the README audit is back, and the README still states the facts that replaced them: four roots, the
/// `mutate/`, `scripts/` and `src/examples/` rows, the gate commands, the host's `fetch` and `window`, the
/// layer of each example, and the licence token the manifest declares.
/// Justification: a README quick start nobody checks is the defect class the audit found; this reads the
/// file at run time, so the block cannot drift from the program the pin and the example print.
#[test]
fn the_readme_quick_start_is_the_unmute_program() -> Checked {
  let readme = root_file("README.md")?;
  std::assert_eq!(quick_start(&readme)?, UNMUTE_TS);
  holds_none_of(&readme, &STALE_FACTS);
  holds_none_of(&readme, &HARD_CODED_COUNTS);
  holds_all_of(&readme, &CURRENT_FACTS);
  holds_all_of(&readme, &[manifest_license()?.as_str()]);
  for name in EXAMPLE_NAMES {
    holds_all_of(&readme, &[std::format!("| `{name}` |").as_str()]);
  }
  std::result::Result::Ok(())
}

/// Quoted spellings of a platform event or a host member. Each has ONE home in the crate: an event's name is
/// its `EventKey::NAME` (`Click`, `Play`, `Ended`, `TransitionEnd`, `TransitionCancel`) and a host member's name is
/// a `host_member` const.
const OWNED_SPELLINGS: [&str; 11] = [
  "\"addEventListener\"",
  "\"removeEventListener\"",
  "\"getElementById\"",
  "\"fetch\"",
  "\"setTimeout\"",
  "\"clearTimeout\"",
  "\"click\"",
  "\"play\"",
  "\"ended\"",
  "\"transitionend\"",
  "\"transitioncancel\"",
];

/// The owned spellings that `source` writes out as a string literal.
fn inline_spellings(source: &str) -> std::vec::Vec<&'static str> {
  OWNED_SPELLINGS
    .iter()
    .copied()
    .filter(|spelling| source.contains(*spelling))
    .collect()
}

#[test]
fn no_example_spells_an_event_or_host_member_name_inline() -> Checked {
  // Test: no file under `src/examples` writes `"addEventListener"`, `"click"` or any other owned name
  // as a string literal; each program names an event by its type and a host member by its const.
  // Justification: a spelling written at a call site is a second home for a name the crate already
  // owns, so a typo or a rename there prints a page that no test of the owner would catch.
  let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/examples");
  let mut scanned = 0;
  for entry in std::fs::read_dir(dir)? {
    let path = entry?.path();
    if path.extension().and_then(|ext| ext.to_str()) != std::option::Option::Some("rs") {
      continue;
    }
    scanned += 1;
    let found = inline_spellings(&std::fs::read_to_string(&path)?);
    std::assert!(
      found.is_empty(),
      "{} spells {found:?} inline",
      path.display()
    );
  }
  std::assert!(
    scanned >= EXAMPLE_NAMES.len(),
    "the scan reached only {scanned} files"
  );
  std::result::Result::Ok(())
}

#[test]
fn the_inline_spelling_scan_sees_a_literal_and_ignores_a_typed_event() {
  // Test: `inline_spellings` reports `"click"` for source that writes it as a literal, and nothing
  // for source that names the event by its type.
  // Justification: without this a scan that matched nothing would let the guard above pass on any tree.
  let inline = "Expr::string(\"click\"), listener";
  std::assert_eq!(inline_spellings(inline), std::vec!["\"click\""]);
  let typed = "listen::<crate::examples::l0::Click>(target, handler, false)";
  std::assert!(inline_spellings(typed).is_empty());
}

/// The paths among `paths` (relative, `/`-separated) whose own name starts with an underscore, sorted.
fn underscore_paths(paths: &[String]) -> Vec<String> {
  let mut found: Vec<String> = paths
    .iter()
    .filter(|path| {
      path
        .rsplit('/')
        .next()
        .is_some_and(|name| name.starts_with('_'))
    })
    .cloned()
    .collect();
  found.sort();
  found
}

#[test]
fn the_guard_finds_an_underscore_directory_at_any_depth() -> Result<(), Failure> {
  // Test: among the paths of a tree holding `book/_notes/plan.md`, `book/1. Start/_draft.md`, `book/README.md` and
  // the empty directory `book/2. More/deep/_kept`, the guard reports the directory, the file inside the numbered
  // chapter and an underscore directory two levels down, and nothing else; and the walk of this repository's
  // `tests` lists the directory `suite` and this file inside it.
  // Justification: this is the guard's must-fail arm. A guard that could not find an underscore path, or a walk
  // that listed no directory or did not go down into one, would let the next test pass on a tree that holds one.
  let paths = [
    "book",
    "book/_notes",
    "book/_notes/plan.md",
    "book/1. Start",
    "book/1. Start/_draft.md",
    "book/2. More",
    "book/2. More/deep",
    "book/2. More/deep/_kept",
    "book/README.md",
  ]
  .map(String::from);
  std::assert_eq!(
    underscore_paths(&paths),
    [
      "book/1. Start/_draft.md",
      "book/2. More/deep/_kept",
      "book/_notes"
    ]
  );
  let walked = tree_paths(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests"))?;
  for path in ["suite", "suite/examples_tour.rs"] {
    std::assert!(
      walked.iter().any(|found| found == path),
      "{path} in {walked:?}"
    );
  }
  Ok(())
}

#[test]
fn no_underscore_path_is_in_this_repository() -> Result<(), Failure> {
  // Test: nothing under `TYPEWRIGHT_BOOK`, at any depth, and nothing at the top of this repository has a name
  // that starts with an underscore. Build output is not the public tree and is not walked.
  // Justification: the book's working directories (`_archive`, `_audit`, `_pending_integration`, `_prompts`)
  // are internal and cite internal records. The public tree takes the book by an allow-list, and this is the
  // cell that fails if one of them, or any later underscore directory, ever reaches it.
  let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
  let mut found = underscore_paths(&tree_paths(&root.join("TYPEWRIGHT_BOOK"))?);
  for entry in std::fs::read_dir(root)? {
    let name = entry?.file_name().to_string_lossy().into_owned();
    if name.starts_with('_') {
      found.push(name);
    }
  }
  std::assert!(
    found.is_empty(),
    "underscore paths in the public tree: {found:?}"
  );
  Ok(())
}

#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
#[test]
fn replacements_emit_typed_tour_programs() -> Checked {
  for (name, module) in [
    (
      "typed_tour_safe_greeting",
      typewright::examples::safe_greeting::typed_safe_greeting("O'Neil")?,
    ),
    (
      "typed_tour_autosave",
      typewright::examples::autosave::typed_autosave()?,
    ),
    (
      "typed_tour_consent_banner",
      typewright::examples::consent_banner::typed_consent_banner()?,
    ),
    (
      "typed_tour_theme_toggle",
      typewright::examples::theme_toggle::typed_theme_toggle()?,
    ),
    (
      "typed_tour_disclosure",
      typewright::examples::disclosure::typed_disclosure()?,
    ),
  ] {
    crate::corpus_typed::emit_typed(name, module.module())?;
  }
  Ok(())
}

#[cfg(all(
  feature = "serde-trace",
  feature = "dom-net",
  feature = "dom-html",
  feature = "dom-ui-events"
))]
#[test]
fn a_typed_load_more_validates_the_body_before_reading_items() -> Checked {
  let module = typewright::examples::load_more::typed_load_more()?;
  crate::corpus_typed::emit_typed("typed_tour_load_more", module.module())?;
  Ok(())
}

// The typed tour programs' pins below were DECLARED from the per-program output the owner approved with the ruling
// "Approve, retire old later (Recommended)" (slice 06, `PIN-DIFFS.md`, the `typed_tour_<name>.classic.ts` side
// of each diff), and each list of annotation spellings from the `typed_tour_<name>.classic.js` side of the same
// record. They replace the pins of the retired L0 originals with the same three checks per
// program (the TypeScript byte for byte, the JavaScript as that pin minus its annotations, and two
// builds equal), on the program that is now the example.

/// `typed_safe_greeting("O'Neil")`, the approved typed tour pin.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
const TYPED_SAFE_GREETING_TS: &str = r#"(function () {
  const visitor = 'O\'Neil';
  const greeting = document.getElementById('greeting');
  if (!(greeting instanceof HTMLParagraphElement)) {
    return;
  }
  greeting.textContent = 'Hello, ' + visitor;
})();
"#;

/// `typed_safe_greeting` prints no annotation, so its JavaScript is the pin itself.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
const TYPED_SAFE_GREETING_ANNOTATIONS: &[&str] = &[];

/// `typed_safe_greeting`, as the pins build it.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
fn built_typed_safe_greeting() -> Built {
  std::result::Result::Ok(
    typewright::examples::safe_greeting::typed_safe_greeting("O'Neil")?
      .module()
      .clone(),
  )
}

/// Test: `typed_safe_greeting` prints its approved TypeScript pin.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
#[test]
fn typed_safe_greeting_prints_its_pinned_typescript() -> Checked {
  ts_is_pin(built_typed_safe_greeting(), TYPED_SAFE_GREETING_TS)
}

/// Test: `typed_safe_greeting`'s JavaScript is its pin without its annotation spellings.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
#[test]
fn typed_safe_greeting_javascript_is_its_pin_without_the_annotations() -> Checked {
  js_is_pin_minus(
    built_typed_safe_greeting(),
    TYPED_SAFE_GREETING_TS,
    TYPED_SAFE_GREETING_ANNOTATIONS,
  )
}

/// Test: two builds of `typed_safe_greeting` are equal modules with equal bytes.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
#[test]
fn typed_safe_greeting_builds_to_equal_bytes_twice() -> Checked {
  builds_equal(built_typed_safe_greeting(), built_typed_safe_greeting())
}

/// `typed_consent_banner()`, the approved typed tour pin.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
const TYPED_CONSENT_BANNER_TS: &str = r#"(function () {
  const banner = document.getElementById('consent-banner');
  if (banner === null) {
    return;
  }
  const accept = document.getElementById('consent-accept');
  if (accept === null) {
    return;
  }
  ('; ' + document.cookie).includes('; consent=yes') ? banner.setAttribute('hidden', '') : banner.removeAttribute('hidden');
  accept.addEventListener('click', (event: PointerEvent): void => {
    document.cookie = 'consent=yes; Max-Age=31536000; Path=/; SameSite=Lax';
    banner.setAttribute('hidden', '');
  }, false);
})();
"#;

/// The annotation spellings `typed_consent_banner` prints and its JavaScript does not.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
const TYPED_CONSENT_BANNER_ANNOTATIONS: &[&str] = &[": PointerEvent", ": void"];

/// `typed_consent_banner`, as the pins build it.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
fn built_typed_consent_banner() -> Built {
  std::result::Result::Ok(
    typewright::examples::consent_banner::typed_consent_banner()?
      .module()
      .clone(),
  )
}

/// Test: `typed_consent_banner` prints its approved TypeScript pin.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
#[test]
fn typed_consent_banner_prints_its_pinned_typescript() -> Checked {
  ts_is_pin(built_typed_consent_banner(), TYPED_CONSENT_BANNER_TS)
}

/// Test: `typed_consent_banner`'s JavaScript is its pin without its annotation spellings.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
#[test]
fn typed_consent_banner_javascript_is_its_pin_without_the_annotations() -> Checked {
  js_is_pin_minus(
    built_typed_consent_banner(),
    TYPED_CONSENT_BANNER_TS,
    TYPED_CONSENT_BANNER_ANNOTATIONS,
  )
}

/// Test: two builds of `typed_consent_banner` are equal modules with equal bytes.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
#[test]
fn typed_consent_banner_builds_to_equal_bytes_twice() -> Checked {
  builds_equal(built_typed_consent_banner(), built_typed_consent_banner())
}

/// `typed_theme_toggle()`, the approved typed tour pin.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
const TYPED_THEME_TOGGLE_TS: &str = r#"(function () {
  const toggle = document.getElementById('theme-toggle');
  if (toggle === null) {
    return;
  }
  const root = document.documentElement;
  const apply = (theme: string): void => {
    root.setAttribute('data-theme', theme);
    toggle.ariaPressed = theme === 'dark' ? 'true' : 'false';
  };
  apply(localStorage.getItem('theme') === 'dark' ? 'dark' : 'light');
  toggle.addEventListener('click', (event: PointerEvent): void => {
    const next = root.getAttribute('data-theme') === 'dark' ? 'light' : 'dark';
    localStorage.setItem('theme', next);
    apply(next);
  }, false);
})();
"#;

/// The annotation spellings `typed_theme_toggle` prints and its JavaScript does not.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
const TYPED_THEME_TOGGLE_ANNOTATIONS: &[&str] = &[": PointerEvent", ": string", ": void"];

/// `typed_theme_toggle`, as the pins build it.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
fn built_typed_theme_toggle() -> Built {
  std::result::Result::Ok(
    typewright::examples::theme_toggle::typed_theme_toggle()?
      .module()
      .clone(),
  )
}

/// Test: `typed_theme_toggle` prints its approved TypeScript pin.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
#[test]
fn typed_theme_toggle_prints_its_pinned_typescript() -> Checked {
  ts_is_pin(built_typed_theme_toggle(), TYPED_THEME_TOGGLE_TS)
}

/// Test: `typed_theme_toggle`'s JavaScript is its pin without its annotation spellings.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
#[test]
fn typed_theme_toggle_javascript_is_its_pin_without_the_annotations() -> Checked {
  js_is_pin_minus(
    built_typed_theme_toggle(),
    TYPED_THEME_TOGGLE_TS,
    TYPED_THEME_TOGGLE_ANNOTATIONS,
  )
}

/// Test: two builds of `typed_theme_toggle` are equal modules with equal bytes.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
#[test]
fn typed_theme_toggle_builds_to_equal_bytes_twice() -> Checked {
  builds_equal(built_typed_theme_toggle(), built_typed_theme_toggle())
}

/// `typed_disclosure()`, the approved typed tour pin.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
const TYPED_DISCLOSURE_TS: &str = r#"(function () {
  for (const button of document.querySelectorAll('button')) {
    if (button.hasAttribute('aria-controls') === false) {
      continue;
    }
    button.addEventListener('click', (event: PointerEvent): void => {
      const open = button.getAttribute('aria-expanded') === 'true';
      const id = button.getAttribute('aria-controls');
      if (id === null) {
        return;
      }
      const panel = document.getElementById(id);
      if (panel === null) {
        return;
      }
      button.ariaExpanded = open ? 'false' : 'true';
      open ? panel.setAttribute('hidden', '') : panel.removeAttribute('hidden');
    }, false);
  }
})();
"#;

/// The annotation spellings `typed_disclosure` prints and its JavaScript does not.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
const TYPED_DISCLOSURE_ANNOTATIONS: &[&str] = &[": PointerEvent", ": void"];

/// `typed_disclosure`, as the pins build it.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
fn built_typed_disclosure() -> Built {
  std::result::Result::Ok(
    typewright::examples::disclosure::typed_disclosure()?
      .module()
      .clone(),
  )
}

/// Test: `typed_disclosure` prints its approved TypeScript pin.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
#[test]
fn typed_disclosure_prints_its_pinned_typescript() -> Checked {
  ts_is_pin(built_typed_disclosure(), TYPED_DISCLOSURE_TS)
}

/// Test: `typed_disclosure`'s JavaScript is its pin without its annotation spellings.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
#[test]
fn typed_disclosure_javascript_is_its_pin_without_the_annotations() -> Checked {
  js_is_pin_minus(
    built_typed_disclosure(),
    TYPED_DISCLOSURE_TS,
    TYPED_DISCLOSURE_ANNOTATIONS,
  )
}

/// Test: two builds of `typed_disclosure` are equal modules with equal bytes.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
#[test]
fn typed_disclosure_builds_to_equal_bytes_twice() -> Checked {
  builds_equal(built_typed_disclosure(), built_typed_disclosure())
}

/// `typed_autosave()`, the approved typed tour pin.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
const TYPED_AUTOSAVE_TS: &str = r#"(function () {
  const change = document.getElementById('change');
  if (change === null) {
    return;
  }
  const state = document.getElementById('state');
  if (!(state instanceof HTMLSpanElement)) {
    return;
  }
  state.textContent = localStorage.getItem('draft_saved_at') === null ? 'new' : 'restored';
  let timer: number = 0;
  change.addEventListener('click', (event: PointerEvent): void => {
    state.textContent = 'unsaved';
    clearTimeout(timer);
    timer = setTimeout((): void => {
      localStorage.setItem('draft_saved_at', String(Date.now()));
      state.textContent = 'saved';
    }, 300);
  }, false);
})();
"#;

/// The annotation spellings `typed_autosave` prints and its JavaScript does not.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
const TYPED_AUTOSAVE_ANNOTATIONS: &[&str] = &[": PointerEvent", ": number", ": void"];

/// `typed_autosave`, as the pins build it.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
fn built_typed_autosave() -> Built {
  std::result::Result::Ok(
    typewright::examples::autosave::typed_autosave()?
      .module()
      .clone(),
  )
}

/// Test: `typed_autosave` prints its approved TypeScript pin.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
#[test]
fn typed_autosave_prints_its_pinned_typescript() -> Checked {
  ts_is_pin(built_typed_autosave(), TYPED_AUTOSAVE_TS)
}

/// Test: `typed_autosave`'s JavaScript is its pin without its annotation spellings.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
#[test]
fn typed_autosave_javascript_is_its_pin_without_the_annotations() -> Checked {
  js_is_pin_minus(
    built_typed_autosave(),
    TYPED_AUTOSAVE_TS,
    TYPED_AUTOSAVE_ANNOTATIONS,
  )
}

/// Test: two builds of `typed_autosave` are equal modules with equal bytes.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
#[test]
fn typed_autosave_builds_to_equal_bytes_twice() -> Checked {
  builds_equal(built_typed_autosave(), built_typed_autosave())
}

/// `typed_load_more()`, the approved typed tour pin.
#[cfg(all(
  feature = "serde-trace",
  feature = "dom-net",
  feature = "dom-html",
  feature = "dom-ui-events"
))]
const TYPED_LOAD_MORE_TS: &str = r#"(function () {
  interface ItemsPage {
    items: string[];
  }
  const typewright$fail = (at: string) => {
    throw new TypeError(at);
  };
  const typewright$elements = (value: readonly unknown[]): readonly unknown[] => value;
  const typewright$decode$ItemsPage = (value: unknown): ItemsPage => typeof value === 'object' && value !== null && !Array.isArray(value) ? { items: typewright$decode$list$string(Object.prototype.hasOwnProperty.call(value, 'items') && 'items' in value ? value.items : undefined, 'ItemsPage.items') } : typewright$fail('ItemsPage');
  const typewright$decode$list$string = (value: unknown, at: string): string[] => Array.isArray(value) ? typewright$elements(value).map((item: unknown): string => typewright$decode$string(item, at)) : typewright$fail(at);
  const typewright$decode$string = (value: unknown, at: string): string => typeof value === 'string' ? value : typewright$fail(at);
  const more = document.getElementById('more');
  if (more === null) {
    return;
  }
  const list = document.getElementById('results');
  if (!(list instanceof HTMLUListElement)) {
    return;
  }
  const note = document.getElementById('note');
  if (!(note instanceof HTMLParagraphElement)) {
    return;
  }
  more.addEventListener('click', (event: PointerEvent): void => {
    const current = more.getAttribute('data-page');
    if (current === null) {
      return;
    }
    const typewright$number0 = Number(current);
    if (current.trim() === '' || Number.isNaN(typewright$number0)) {
      return;
    }
    const page = String(typewright$number0 + 1);
    note.textContent = 'Loading';
    fetch('/v1/items?page=' + page).then((response: Response): Promise< unknown> => response.ok ? response.json() : Promise.reject(response.status)).then(typewright$decode$ItemsPage).then((body: ItemsPage): void => {
      for (const item of body.items) {
        const entry = document.createElement('li');
        entry.textContent = item;
        list.appendChild(entry);
      }
      more.setAttribute('data-page', page);
      note.textContent = '';
    }).catch((): void => {
      note.textContent = 'Could not load more';
    });
  }, false);
})();
"#;

/// The annotation spellings `typed_load_more` prints and its JavaScript does not.
#[cfg(all(
  feature = "serde-trace",
  feature = "dom-net",
  feature = "dom-html",
  feature = "dom-ui-events"
))]
const TYPED_LOAD_MORE_ANNOTATIONS: &[&str] = &[
  "  interface ItemsPage {\n    items: string[];\n  }\n",
  ": readonly unknown[]",
  ": Promise< unknown>",
  ": ItemsPage",
  ": unknown",
  ": string[]",
  ": string",
  ": Response",
  ": PointerEvent",
  ": void",
];

/// `typed_load_more`, as the pins build it.
#[cfg(all(
  feature = "serde-trace",
  feature = "dom-net",
  feature = "dom-html",
  feature = "dom-ui-events"
))]
fn built_typed_load_more() -> Built {
  std::result::Result::Ok(
    typewright::examples::load_more::typed_load_more()?
      .module()
      .clone(),
  )
}

/// Test: `typed_load_more` prints its approved TypeScript pin.
#[cfg(all(
  feature = "serde-trace",
  feature = "dom-net",
  feature = "dom-html",
  feature = "dom-ui-events"
))]
#[test]
fn typed_load_more_prints_its_pinned_typescript() -> Checked {
  ts_is_pin(built_typed_load_more(), TYPED_LOAD_MORE_TS)
}

/// Test: `typed_load_more`'s JavaScript is its pin without its annotation spellings.
#[cfg(all(
  feature = "serde-trace",
  feature = "dom-net",
  feature = "dom-html",
  feature = "dom-ui-events"
))]
#[test]
fn typed_load_more_javascript_is_its_pin_without_the_annotations() -> Checked {
  js_is_pin_minus(
    built_typed_load_more(),
    TYPED_LOAD_MORE_TS,
    TYPED_LOAD_MORE_ANNOTATIONS,
  )
}

/// Test: two builds of `typed_load_more` are equal modules with equal bytes.
#[cfg(all(
  feature = "serde-trace",
  feature = "dom-net",
  feature = "dom-html",
  feature = "dom-ui-events"
))]
#[test]
fn typed_load_more_builds_to_equal_bytes_twice() -> Checked {
  builds_equal(built_typed_load_more(), built_typed_load_more())
}

/// Every path under `root` (files and directories, at any depth), relative to `root` and `/`-separated.
fn tree_paths(root: &std::path::Path) -> std::io::Result<Vec<String>> {
  let mut found = Vec::new();
  let mut pending = vec![root.to_path_buf()];
  while let Some(directory) = pending.pop() {
    for entry in std::fs::read_dir(&directory)? {
      let entry = entry?;
      let path = entry.path();
      found.push(
        path
          .strip_prefix(root)
          .unwrap_or(&path)
          .display()
          .to_string(),
      );
      if entry.file_type()?.is_dir() {
        pending.push(path);
      }
    }
  }
  Ok(found)
}
