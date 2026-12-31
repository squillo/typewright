//! The printer, over generated programs: every one is emitted to the corpus for the oracle's tree comparison.
//!
//! A hand-picked fixture only covers the shapes its author thought of. This target generates programs over
//! the WHOLE model (every expression, statement, type and module item the builders can make, with literals
//! biased toward the awkward ones: 0 and -0, NaN and the infinities, strings holding quotes, backslashes,
//! control characters, U+2028 and `</script`), prints each, and writes it to the corpus with its model
//! digest (`corpus::emit`). The oracle then compares oxc's digest of every printed text with the digest of
//! the model it came from (`oracle/`), so a printer that dropped a parenthesis, mis-ordered an operator,
//! ran two tokens together or mis-quoted a string fails the gate on a program nobody wrote by hand.
//!
//! The generator draws a SPEC (a plain tree, `Debug` for shrinking) and a separate deterministic pass
//! BUILDS the model from it, giving every declared name a fresh `vN`: a generated program can therefore
//! never contain a redeclaration, so a failure is a printer finding and not an early error in the input.
//!
//! Runs are deterministic: a fixed case count, proptest's fixed ChaCha seed and failure persistence off,
//! so every gate run is the same run and writes the same 256 pairs. A second test, behind the `syntax`
//! feature, parses every generated JavaScript with the engine family's own parser (`syntax::check`), where
//! proptest can shrink a failure to a minimal program.
//!
//! Revision History
//! - 2026-10-24T00:10:00Z @AI(typewright-v1 P2): NEW.
//! - 2026-11-01T15:18:19Z @AI(typewright-v1 P11 step A1): the generator draws conditional expressions (`Ex::Cond`) too, and the vacuity guard requires
//!   `(cond ` in the digests; the 256 programs are a new population (one more kind of node to draw), still deterministic.
//!   One more test hands the oracle the conditional shapes whose grouping matters, by hand (`cond`).
//! - 2026-11-08T20:58:21Z @AI(typewright-v1 W6 landing lane E): one more test hands the oracle the W6 model nodes by hand, printed under `PrintStyle::HouseDouble` (`w6model`): a construct
//!   (every callee grouping), an array (empty, nested, assignment-level items) and `>` (against `+`, `===`, `&&` and itself). The generator's 256 programs are unchanged.
//! - 2026-11-09T01:47:34Z @AI(typewright-v1 W6 verify L7): a SECOND, wide generator family (`Wx`, `Ws`, `wide_ex`, `wide_program`, `build_wide`) draws the W6 forms on purpose: `new` (its callee a name, a
//!   member, a call, a `new` or an array), an array, and `>` against every operator, a shape and a negative literal. Three tests are appended LAST: `wide_programs_are_emitted_to_the_corpus_for_the_oracle` (pairs `w6g000`
//!   ... `w6g255`, `HouseClassic`), `the_wide_generator_reaches_construct_array_and_greater_than_where_grouping_is_decided` and, behind `syntax`, `every_wide_javascript_parses_under_the_engines_own_parser`. Nothing above changed: the
//!   first family's `Ex`, `ex`, `build_ex`, `OPS` and its 256 programs (`p000` ... `p255`) are the same bytes, so its corpus pairs and digests are the same.
//! - 2026-11-12T01:06:23Z @AI(typewright-v1 /loop L4 attempt 1): the test closure `foo` is renamed `new_foo` (clippy `disallowed_names`, `-D warnings`, verify.sh step 2 refused the placeholder name at tests/printer_roundtrip.rs:989 and this unit test is the same defect behind it); a rename only, no string literal, expected value or assertion changed, rustfmt reflowed the one line it lengthened.
//! - 2026-11-14T15:05:00Z @AI(a consumer calculator seam, the owner 2026-11-14: "Fold it into rung-6"): ONE test appended LAST hands the oracle `-`, `*`, `/` and `%` by hand
//!   (`arith`, `HouseClassic`): each left-associative at its level, against `+`, `===`, `>` and a negative literal, and the calculator's own `(a - a % b) / b`. `WIDE_OPS`, `OPS`, both
//!   generator families and their 512 pinned programs are untouched, so no existing corpus pair or digest moves.
//! - 2026-11-15T02:05:00Z @AI(typewright-v1 TW-11 S1, L11): `comments_are_emitted_for_the_oracle`: byte pins of every comment shape and the corpus pairs `comment` and `comment_module`.
//! - 2026-11-15T03:05:00Z @AI(typewright-v1 TW-11 S1, L6): `comparisons_are_emitted_for_the_oracle`: byte pins and the corpus pair `compare`, with the two shapes TypeScript would misread.
//! - 2026-11-15T03:40:00Z @AI(typewright-v1 TW-11 S1, L1): `function_declarations_are_emitted_for_the_oracle`: byte pins and the corpus pairs `function` and `function_module`.
//! - 2026-11-15T04:15:00Z @AI(typewright-v1 TW-11 S1, L2): `async_and_await_are_emitted_for_the_oracle`: byte pins and the corpus pairs `async` and `async_module`.
//! - 2026-11-15T04:55:00Z @AI(typewright-v1 TW-11 S1, L13): `a_json_value_is_emitted_for_the_oracle`: the byte pin and the corpus pair `json`.
//! - 2026-11-15T05:30:00Z @AI(typewright-v1 TW-11 S1, L14): the markers for the two new dependencies (`unicode-ident`, `unicode-normalization`).
//! - 2026-11-15T06:20:00Z @AI(typewright-v1 TW-11 L9): `default_exports_and_the_import_forms_are_emitted_for_the_oracle`: byte pins and the corpus pairs `default_module` and `default_name_module`.
//! - 2026-11-17T01:00:00Z @AI(typewright-v1 TW-11 L3): the template literal test for this file (TW-11 L3).
//! - 2026-11-17T17:00:00Z @AI(typewright-v1 TW-11 L5): the `??` test for this file.
//! - 2026-11-17T18:00:00Z @AI(typewright-v1 TW-11 L5): `optional_chains_are_emitted_for_the_oracle`: byte pins and the corpus pair `optional`.
//! - 2026-11-17T23:00:00Z @AI(typewright-v1 TW-11 L6): `negation_power_and_in_are_emitted_for_the_oracle`: byte pins and the corpus pair `power`.
//! - 2026-11-18T00:00:00Z @AI(typewright-v1 TW-11 L7): `a_switch_is_emitted_for_the_oracle`: byte pins and the corpus pair `switch`.
//! - 2026-11-18T01:00:00Z @AI(typewright-v1 TW-11 L10): `any_function_and_object_types_are_emitted_for_the_oracle`: byte pins and the corpus pair `fntypes`.
//! - 2026-11-18T02:00:00Z @AI(typewright-v1 TW-11 L10): `assertions_are_emitted_for_the_oracle`: byte pins and the corpus pair `assert`.
//! - 2026-11-18T02:30:00Z @AI(typewright-v1 TW-11 L8): `classes_are_emitted_for_the_oracle`: byte pins and the corpus pair `class`.
//! - 2026-11-18T02:50:00Z @AI(typewright-v1 TW-11 L10): `node_list_types_are_emitted_for_the_oracle`: byte pins and the corpus pair `nodelist`.
//! - 2026-11-18T03:20:00Z @AI(typewright-v1 TW-11 L8): `an_exported_class_is_emitted_for_the_oracle`: byte pins and the corpus pair `class_module`.
//! - 2026-11-18T04:40:00Z @AI(typewright-v1 TW-11 L5 follow-up): `optional_calls_are_emitted_for_the_oracle`: byte pins and the corpus pair `optional_call`.
//! - 2026-11-18T05:06:00Z @AI(typewright-v1 TW-11, spread): `spreads_are_emitted_for_the_oracle`: byte pins and the corpus pair `spread`.
//! - 2026-11-18T12:55:00Z @AI(typewright-v1 TW-11 L10, on the owner's ruling (2026-11-18, "One neutral word")): the corpus word list expects `(ty name ` in place of `(ty dom `.
//! - 2026-11-18T13:04:00Z @AI(typewright-v1 TW-11 L10, named types): `named_and_generic_types_are_emitted_for_the_oracle`: byte pins and the corpus pair `named`.
//! - 2026-11-18T13:22:00Z @AI(typewright-v1 TW-11 L9, type imports): `type_imports_are_emitted_for_the_oracle`: byte pins and the corpus pairs `import_type` and `import_type_run`.
//! - 2026-11-18T13:32:00Z @AI(typewright-v1 TW-11 L8, destructuring): `destructurings_are_emitted_for_the_oracle`: byte pins and the corpus pair `destructuring`.
//! - 2026-11-18T14:32:00Z @AI(typewright-v1 TW-11, Unicode names, on the owner's ruling "A name enum per position"): `Reference::Name` holds a `Name`, so its three constructions here convert their `JsIdent` with `.into()`; `a_unicode_name_prints_its_text_where_it_is_declared_and_read` pins the bytes and writes the `unicode_names` pair.
//! - 2026-11-19T04:02:31Z @AI(typewright-v1, declaration slice, on the owner's rulings "Both" and "Next, after keyed record"): `type_declarations_are_emitted_for_the_oracle`: an exported interface and type alias, pinned in both projections and emitted to the corpus (`type_declarations`, `type_declarations_only`).
//! - 2026-11-19T04:44:06Z @AI(typewright-v1, literal types, for the a consumer lane's ports): `literal_types_are_emitted_for_the_oracle`: a closed refusal set and a tagged result, emitted to the corpus (`literal_types`).
//! - 2026-11-19T13:58:00Z @AI(typewright-v1, the data model, on the owner's rulings "One Rust-semantic core" and "{ Ok: T } | { Err: E }"): `the_data_model_is_emitted_for_the_oracle`: every row of the one mapping, pinned byte for byte and emitted to the corpus (`data_model`).
//! - 2026-11-19T15:33:03Z @AI(typewright-v1, the data model's struct variants, for the Rust front end on the owner's ruling "Trace its serde impl"): `a_struct_variant_is_emitted_for_the_oracle`: pinned byte for byte and emitted to the corpus (`data_model_struct_variant`).
//! - 2026-11-19T15:56:14Z @AI(typewright-v1, the Rust front end, on the owner's ruling "Trace its serde impl"): the `serde-trace` feature's two crates marked, present only on an `--all-features` leg.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote`, and the tests named for them are renamed to match (names only; no printed byte and no expected value changes).
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): moved from `tests/printer_roundtrip.rs` into the one suite (`tests/suite/main.rs`) as a module; the dependency markers are in `main.rs` once, the `mod` lines of the shared corpus modules are gone (`main.rs` declares each once) and each call names its module by path (`crate::corpus`); no test body or expected value changes otherwise.
//! - 2026-11-28T20:40:46Z @AI(typewright-v1 iteration landing I1, on the owner's ruling "Expression body when it can"): `value_arrows_are_emitted_for_the_oracle`, appended last: the value arrows' pinned bytes, and the pair written to the corpus.
//! - 2026-11-28T20:41:39Z @AI(typewright-v1 iteration landing I4, on the owner's ruling "Replace with a match"): pin match exits and write the default-feature oracle specimen.
//! - 2026-11-28T22:21:02Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): convert the ASCII fixture names at widened pattern positions.
//! - 2026-11-28T22:33:37Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): use checked names for loop items and catch parameters.
//! - 2026-11-29T00:23:23Z @AI(typewright-v1 retiring Switch, on the owner's ruling "Retire it now (Recommended)"): the `Switch` corpus pair `switch` is deleted; the `match` pair is the switch statement the oracle verifies.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): check collection annotations against the corpus.
//! - 2026-11-29T19:27:46Z @AI(typewright-v1 TW-4 audit projection, per the PRD's §3.6 "The audit projection" and §3.2 "derived, never supplied"): pin inference-only returns and destructured names in audit text.
//! - 2026-12-05T01:48:55Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): a test, appended last: a classic script awaiting two dynamic imports inside a `try`, pinned in both projections and by its digest, and written to the corpus.
//! - 2026-12-05T03:16:37Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): the extension page's JSON writes (`examples::extension_storage`), pinned TS and JS and written to the typed corpus as `typed_extension_storage`; the test, appended last.
//! - 2026-12-05T04:10:10Z @AI(typewright-v1 15-r3-elements, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for element insertion): the popup's site rows (`examples::extension_popup::site_rows`), pinned TS and JS and written to the typed corpus as `typed_extension_site_rows`; the test, appended last.
//! - 2026-12-05T09:37:26Z @AI(typewright-v1 16-module-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): the popup's module calls (`examples::extension_popup::module_calls`), pinned TS and JS and written to the typed corpus as `typed_extension_module_calls`; the test, appended last.
//! - 2026-12-05T14:54:13Z @AI(typewright-v1 17-r3-tag, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for a found section parent): the site rows in a found `section` (`examples::extension_popup::site_rows_in_section`), pinned TS and JS and written to the typed corpus as `typed_extension_site_rows_section`; the test, appended last.
//! - 2026-12-05T14:59:41Z @AI(typewright-v1 18-hook-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): the popup's test hooks (`examples::extension_popup::hook_exports`), pinned TS and JS and written to the typed corpus as `typed_extension_hook_exports`; the test, appended last.
//! - 2026-12-05T21:49:13Z @AI(typewright-v1 19-char-class, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): the popup's site key, toggle listener and verb dispatch (`examples::extension_popup::{site_key, toggle_listener, verb_dispatch}`), pinned TS and JS and written to the typed corpus; the verb dispatch's audit projection holds the literal union; three tests, appended last.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-12T17:20:29Z @AI(typewright-v1 0.2.0 Phase A, on the owner's ruling "Fix it and update both pins (Recommended)", by card 2026-12-12): the popup's and the storage program's TypeScript pins assert `chrome.scripting.RegisteredContentScript[]` where they asserted `unknown[]`, which strict `tsc` refused (TS2345) against the real `@types/chrome`; their JavaScript pins are unchanged.
//! - 2026-12-08T14:29:17Z @AI(founder-invite lane, run-time dynamic import): a test, appended last: a classic script awaiting two dynamic imports whose specifiers are computed at run time (a sum holding a quote, a double quote and `</script>`, and a conditional) inside a `try`, pinned in both projections and by its digest, and written to the corpus as `dynamic_import_computed`.
//! - 2026-12-12T16:45:17Z @AI(typewright-v1 G24-G26, for the PRD-824-EXT STC lead): two tests, appended last: `never` and function types with a rest parameter (G24, G25), byte-pinned alone, in a union, as an array element, as a parameter and as an arrow's return annotation, with the model's digest; and the extension's `StcChromeScripting` declaration printed through `print_ambient_interface` (G26), pinned byte for byte with no `export`.
//! - 2026-12-12T17:27:07Z @AI(typewright-v1 G24-G26, for the PRD-824-EXT STC lead): a comment in the rest-parameter test: the pair is not written to the corpus, because the oracle does not read `never` or a rest parameter yet, so its digest is pinned by hand from the grammar.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).
//! - 2026-12-31T03:17:17Z @AI(typewright-v1 0.2.0 Phase D step (b), the optional index the web i18n store asked for (ICONS ask 2), under TW-11's optional chaining): optional indexes are emitted for the oracle as `optional_index`, appended LAST.

type Failure = std::boxed::Box<dyn std::error::Error>;
type Boxed<T> = proptest::strategy::BoxedStrategy<T>;
type Expr = typewright::domain::ts_module::expr::Expr;
type Stmt = typewright::domain::ts_module::stmt::Stmt;
type Item = typewright::domain::ts_module::module_item::ModuleItem;

/// Cases per run. Fixed, so every gate run is the same run.
const CASES: u32 = 256;

/// Names a program READS (globals and the like); declared names are fresh (`v0`, `v1`, ...).
const NAMES: &[&str] = &["a", "b", "c", "document", "event", "target", "x", "value"];

/// Property names, including reserved words (legal after a dot).
const PROPS: &[&str] = &[
  "b",
  "c",
  "value",
  "target",
  "class",
  "default",
  "new",
  "in",
  "delete",
  "constructor",
  "__proto__",
];

/// Object-literal keys: bare names, names that need quoting, and the empty string.
const KEYS: &[&str] = &[
  "k",
  "j",
  "a-b",
  "",
  "1",
  "class",
  "constructor",
  "\u{e9}",
  "x y",
];

/// String fragments, biased toward every escape and hazard.
const FRAGMENTS: &[&str] = &[
  "",
  "a",
  "it's",
  "say \"hi\"",
  "back\\slash",
  "line\nbreak",
  "tab\tstop",
  "cr\rlf",
  "</script>",
  "<!-- c -->",
  "<script",
  "\u{2028}",
  "\u{2029}",
  "\u{e9}",
  "\u{1f600}",
  "nul\0",
  "${x}",
  "`tick`",
  "'",
  "\"",
  "\\",
  "]]>",
  "//",
  "/*",
  "*/",
];

/// Numbers that have broken printers: the signs of zero, the non-finite ones, the extremes and the first
/// integer a double cannot hold.
const NUMBERS: &[f64] = &[
  0.0,
  -0.0,
  1.0,
  -1.0,
  1.5,
  0.1,
  1e21,
  1e-7,
  123456789.0,
  4294967295.0,
  9007199254740993.0,
  f64::MAX,
  f64::MIN_POSITIVE,
  5e-324,
  f64::INFINITY,
  f64::NEG_INFINITY,
  f64::NAN,
];

/// A type, as a spec.
#[derive(Debug, Clone)]
enum Ty {
  Dom(usize),
  Void,
  Null,
  Text,
  Num,
  Flag,
  Union(Box<Ty>, Box<Ty>),
}

/// An expression, as a spec.
#[derive(Debug, Clone)]
enum Ex {
  Text(String),
  Num(f64),
  Flag(bool),
  Null,
  Name(usize),
  Dom(usize),
  Member(Box<Ex>, usize),
  Call(Box<Ex>, Vec<Ex>),
  Arrow(Vec<Option<Ty>>, Option<Ty>, Vec<St>),
  AssignName(usize, Box<Ex>),
  AssignMember(Box<Ex>, usize, Box<Ex>),
  Not(Box<Ex>),
  TypeOf(Box<Ex>),
  Binary(usize, Box<Ex>, Box<Ex>),
  Object(Vec<(usize, Ex)>),
  Cond(Box<Ex>, Box<Ex>, Box<Ex>),
}

/// A statement, as a spec.
#[derive(Debug, Clone)]
enum St {
  Const(Option<Ty>, Ex),
  Let(Option<Ty>, Option<Ex>),
  Expr(Ex),
  If(Ex, Vec<St>, Option<Vec<St>>),
  Return(Option<Ex>),
  Block(Vec<St>),
}

/// A module item, as a spec.
#[derive(Debug, Clone)]
enum It {
  /// An import for its effect.
  Effect(String),
  /// A named import: the specifier, then `(imported name, renamed?)` for each name.
  Named(String, Vec<(usize, bool)>),
  ExportConst(Option<Ty>, Ex),
  ExportLet(Option<Ty>, Option<Ex>),
  Run(Vec<St>),
}

/// A whole program, as a spec.
#[derive(Debug, Clone)]
enum Prog {
  Iife(Vec<St>),
  Module(Vec<It>),
}

// ---- strategies ----------------------------------------------------------------------------------------

/// `strategy` boxed.
fn boxed<S>(strategy: S) -> Boxed<S::Value>
where
  S: proptest::strategy::Strategy + 'static,
{
  proptest::strategy::Strategy::boxed(strategy)
}

/// `strategy` with `f` applied to each value.
fn mapped<S, T>(strategy: S, f: impl Fn(S::Value) -> T + 'static) -> Boxed<T>
where
  S: proptest::strategy::Strategy + 'static,
  T: std::fmt::Debug + 'static,
{
  boxed(proptest::strategy::Strategy::prop_map(strategy, f))
}

/// One of `choices`, uniformly.
fn one_of<T: std::fmt::Debug + 'static>(choices: Vec<Boxed<T>>) -> Boxed<T> {
  boxed(proptest::strategy::Union::new(choices))
}

/// A list of `strategy`, of length in `range`.
fn list<T: std::fmt::Debug + 'static>(
  strategy: Boxed<T>,
  range: std::ops::Range<usize>,
) -> Boxed<Vec<T>> {
  boxed(proptest::collection::vec(strategy, range))
}

/// `strategy` or nothing.
fn maybe<T: std::fmt::Debug + 'static>(strategy: Boxed<T>) -> Boxed<Option<T>> {
  boxed(proptest::option::of(strategy))
}

/// An index below `bound`.
fn index(bound: usize) -> Boxed<usize> {
  boxed(0..bound)
}

/// A string: zero to three fragments joined.
fn text() -> Boxed<String> {
  mapped(
    list(boxed(proptest::sample::select(FRAGMENTS.to_vec())), 0..4),
    |parts| parts.concat(),
  )
}

/// A number: a known troublemaker or any bit pattern.
fn number() -> Boxed<f64> {
  one_of(vec![
    boxed(proptest::sample::select(NUMBERS.to_vec())),
    boxed(proptest::num::f64::ANY),
  ])
}

/// A type, two levels deep at most.
fn ty(depth: u32) -> Boxed<Ty> {
  let leaf = one_of(vec![
    mapped(index(10), Ty::Dom),
    boxed(proptest::strategy::Just(Ty::Void)),
    boxed(proptest::strategy::Just(Ty::Null)),
    boxed(proptest::strategy::Just(Ty::Text)),
    boxed(proptest::strategy::Just(Ty::Num)),
    boxed(proptest::strategy::Just(Ty::Flag)),
  ]);
  if depth == 0 {
    return leaf;
  }
  one_of(vec![
    leaf.clone(),
    leaf,
    mapped((ty(depth - 1), ty(depth - 1)), |(left, right)| {
      Ty::Union(Box::new(left), Box::new(right))
    }),
  ])
}

/// A leaf expression.
fn leaf() -> Boxed<Ex> {
  one_of(vec![
    mapped(text(), Ex::Text),
    mapped(number(), Ex::Num),
    mapped(boxed(proptest::bool::ANY), Ex::Flag),
    boxed(proptest::strategy::Just(Ex::Null)),
    mapped(index(NAMES.len()), Ex::Name),
    mapped(index(10), Ex::Dom),
  ])
}

/// An expression of nesting depth at most `depth`.
fn ex(depth: u32) -> Boxed<Ex> {
  if depth == 0 {
    return leaf();
  }
  let sub = || ex(depth - 1);
  let body = || list(st(depth - 1), 0..3);
  one_of(vec![
    leaf(),
    leaf(),
    leaf(),
    mapped((sub(), index(PROPS.len())), |(object, property)| {
      Ex::Member(Box::new(object), property)
    }),
    mapped((sub(), list(sub(), 0..3)), |(callee, args)| {
      Ex::Call(Box::new(callee), args)
    }),
    mapped(
      (list(maybe(ty(1)), 0..3), maybe(ty(1)), body()),
      |(params, returns, body)| Ex::Arrow(params, returns, body),
    ),
    mapped((index(NAMES.len()), sub()), |(name, value)| {
      Ex::AssignName(name, Box::new(value))
    }),
    mapped(
      (sub(), index(PROPS.len()), sub()),
      |(object, property, value)| Ex::AssignMember(Box::new(object), property, Box::new(value)),
    ),
    mapped(sub(), |operand| Ex::Not(Box::new(operand))),
    mapped(sub(), |operand| Ex::TypeOf(Box::new(operand))),
    mapped((index(6), sub(), sub()), |(op, left, right)| {
      Ex::Binary(op, Box::new(left), Box::new(right))
    }),
    mapped(list(boxed((index(KEYS.len()), sub())), 0..3), Ex::Object),
    mapped((sub(), sub(), sub()), |(test, consequent, alternate)| {
      Ex::Cond(Box::new(test), Box::new(consequent), Box::new(alternate))
    }),
  ])
}

/// A statement of nesting depth at most `depth`.
fn st(depth: u32) -> Boxed<St> {
  let value = || ex(depth);
  let simple = vec![
    mapped((maybe(ty(1)), value()), |(annotation, init)| {
      St::Const(annotation, init)
    }),
    mapped((maybe(ty(1)), maybe(value())), |(annotation, init)| {
      St::Let(annotation, init)
    }),
    mapped(value(), St::Expr),
    mapped(maybe(value()), St::Return),
  ];
  if depth == 0 {
    return one_of(simple);
  }
  let block = || list(st(depth - 1), 0..3);
  let mut all = simple;
  all.push(mapped(
    (value(), block(), maybe(block())),
    |(test, then, otherwise)| St::If(test, then, otherwise),
  ));
  all.push(mapped(block(), St::Block));
  one_of(all)
}

/// A module item of nesting depth at most `depth`.
fn item(depth: u32) -> Boxed<It> {
  let spec = || text();
  one_of(vec![
    mapped(spec(), It::Effect),
    mapped(
      (
        spec(),
        list(
          boxed((index(NAMES.len()), boxed(proptest::bool::ANY))),
          0..4,
        ),
      ),
      |(specifier, names)| It::Named(specifier, names),
    ),
    mapped((maybe(ty(1)), ex(depth)), |(annotation, init)| {
      It::ExportConst(annotation, init)
    }),
    mapped((maybe(ty(1)), maybe(ex(depth))), |(annotation, init)| {
      It::ExportLet(annotation, init)
    }),
    mapped(list(st(depth), 0..4), It::Run),
  ])
}

/// A whole program: three in four are the house IIFE, one in four an ES module.
fn program() -> Boxed<Prog> {
  one_of(vec![
    mapped(list(st(3), 0..4), Prog::Iife),
    mapped(list(st(3), 0..4), Prog::Iife),
    mapped(list(st(3), 0..4), Prog::Iife),
    mapped(list(item(3), 0..4), Prog::Module),
  ])
}

/// The deterministic runner every test here uses.
fn runner() -> proptest::test_runner::TestRunner {
  let config = proptest::test_runner::Config {
    cases: CASES,
    failure_persistence: None,
    ..proptest::test_runner::Config::default()
  };
  proptest::test_runner::TestRunner::new_with_rng(
    config,
    proptest::test_runner::TestRng::deterministic_rng(proptest::test_runner::RngAlgorithm::ChaCha),
  )
}

// ---- building the model from a spec --------------------------------------------------------------------

/// Hands out fresh declared names.
struct Namer {
  next: usize,
}

impl Namer {
  /// `v0`, `v1`, ...
  fn fresh(&mut self) -> Result<typewright::domain::js_literal::js_ident::JsIdent, Failure> {
    let name = std::format!("v{}", self.next);
    self.next += 1;
    Ok(typewright::domain::js_literal::js_ident::JsIdent::new(
      &name,
    )?)
  }
}

/// A read name from the pool.
fn read(at: usize) -> Result<typewright::domain::js_literal::js_ident::JsIdent, Failure> {
  Ok(typewright::domain::js_literal::js_ident::JsIdent::new(
    NAMES[at % NAMES.len()],
  )?)
}

/// A property name from the pool.
fn property(at: usize) -> Result<typewright::domain::ts_module::member_name::MemberName, Failure> {
  Ok(typewright::domain::ts_module::member_name::MemberName::new(
    PROPS[at % PROPS.len()],
  )?)
}

/// The type a spec names.
fn build_ty(spec: &Ty) -> typewright::domain::ts_module::types::TsType {
  type Out = typewright::domain::ts_module::types::TsType;
  const DOM: [typewright::domain::ts_module::dom_interface::DomInterface; 10] = [
    typewright::domain::ts_module::dom_interface::DomInterface::Element,
    typewright::domain::ts_module::dom_interface::DomInterface::HtmlElement,
    typewright::domain::ts_module::dom_interface::DomInterface::HtmlVideoElement,
    typewright::domain::ts_module::dom_interface::DomInterface::Event,
    typewright::domain::ts_module::dom_interface::DomInterface::MouseEvent,
    typewright::domain::ts_module::dom_interface::DomInterface::HtmlFormElement,
    typewright::domain::ts_module::dom_interface::DomInterface::HtmlInputElement,
    typewright::domain::ts_module::dom_interface::DomInterface::HtmlButtonElement,
    typewright::domain::ts_module::dom_interface::DomInterface::KeyboardEvent,
    typewright::domain::ts_module::dom_interface::DomInterface::Response,
  ];
  match spec {
    Ty::Dom(at) => Out::Dom(DOM[*at % DOM.len()]),
    Ty::Void => Out::Void,
    Ty::Null => Out::Null,
    Ty::Text => Out::String,
    Ty::Num => Out::Number,
    Ty::Flag => Out::Boolean,
    Ty::Union(left, right) => Out::Union(Box::new(build_ty(left)), Box::new(build_ty(right))),
  }
}

/// The binding of a fresh name, annotated when the spec says so.
fn binding(
  annotation: &Option<Ty>,
  namer: &mut Namer,
) -> Result<typewright::domain::ts_module::binding::Binding, Failure> {
  let name = namer.fresh()?;
  Ok(match annotation {
    Some(spec) => typewright::domain::ts_module::binding::Binding::typed(name, build_ty(spec)),
    None => typewright::domain::ts_module::binding::Binding::untyped(name),
  })
}

/// The expression a spec names.
fn build_ex(spec: &Ex, namer: &mut Namer) -> Result<Expr, Failure> {
  type Op = typewright::domain::ts_module::binary_op::BinaryOp;
  const OPS: [Op; 6] = [
    Op::StrictEquals,
    Op::StrictNotEquals,
    Op::And,
    Op::Or,
    Op::InstanceOf,
    Op::Add,
  ];
  const DOM: [typewright::domain::ts_module::dom_interface::DomInterface; 10] = [
    typewright::domain::ts_module::dom_interface::DomInterface::Element,
    typewright::domain::ts_module::dom_interface::DomInterface::HtmlElement,
    typewright::domain::ts_module::dom_interface::DomInterface::HtmlVideoElement,
    typewright::domain::ts_module::dom_interface::DomInterface::Event,
    typewright::domain::ts_module::dom_interface::DomInterface::MouseEvent,
    typewright::domain::ts_module::dom_interface::DomInterface::HtmlFormElement,
    typewright::domain::ts_module::dom_interface::DomInterface::HtmlInputElement,
    typewright::domain::ts_module::dom_interface::DomInterface::HtmlButtonElement,
    typewright::domain::ts_module::dom_interface::DomInterface::KeyboardEvent,
    typewright::domain::ts_module::dom_interface::DomInterface::Response,
  ];
  Ok(match spec {
    Ex::Text(value) => Expr::string(value),
    Ex::Num(value) => Expr::number(*value),
    Ex::Flag(value) => Expr::boolean(*value),
    Ex::Null => Expr::null(),
    Ex::Name(at) => Expr::ident(read(*at)?),
    Ex::Dom(at) => Expr::dom_class(DOM[*at % DOM.len()]),
    Ex::Member(object, at) => Expr::member(build_ex(object, namer)?, property(*at)?),
    Ex::Call(callee, args) => {
      let args = args
        .iter()
        .map(|arg| build_ex(arg, namer))
        .collect::<Result<Vec<_>, _>>()?;
      Expr::call(build_ex(callee, namer)?, args)
    }
    Ex::Arrow(params, returns, body) => {
      let params = params
        .iter()
        .map(|annotation| binding(annotation, namer))
        .collect::<Result<Vec<_>, _>>()?;
      Expr::arrow(
        params,
        returns.as_ref().map(build_ty),
        build_body(body, namer)?,
      )
    }
    Ex::AssignName(at, value) => Expr::assign(
      typewright::domain::ts_module::reference::Reference::Name(read(*at)?.into()),
      build_ex(value, namer)?,
    ),
    Ex::AssignMember(object, at, value) => Expr::assign(
      typewright::domain::ts_module::reference::Reference::member(
        build_ex(object, namer)?,
        property(*at)?,
      ),
      build_ex(value, namer)?,
    ),
    Ex::Not(operand) => Expr::logical_not(build_ex(operand, namer)?),
    Ex::TypeOf(operand) => Expr::type_of(build_ex(operand, namer)?),
    Ex::Binary(op, left, right) => Expr::binary(
      OPS[*op % OPS.len()],
      build_ex(left, namer)?,
      build_ex(right, namer)?,
    ),
    Ex::Object(entries) => {
      // A key may appear once: a repeated `__proto__` is an early error, and a repeat adds nothing.
      let mut seen = std::collections::BTreeSet::new();
      let mut built = Vec::new();
      for (at, value) in entries {
        let key = KEYS[*at % KEYS.len()];
        let value = build_ex(value, namer)?;
        if seen.insert(key) {
          built.push((key, value));
        }
      }
      Expr::object(built)?
    }
    Ex::Cond(test, consequent, alternate) => Expr::conditional(
      build_ex(test, namer)?,
      build_ex(consequent, namer)?,
      build_ex(alternate, namer)?,
    ),
  })
}

/// The statements a spec names.
fn build_body(specs: &[St], namer: &mut Namer) -> Result<Vec<Stmt>, Failure> {
  specs.iter().map(|spec| build_st(spec, namer)).collect()
}

/// The statement a spec names.
fn build_st(spec: &St, namer: &mut Namer) -> Result<Stmt, Failure> {
  Ok(match spec {
    St::Const(annotation, init) => {
      let init = build_ex(init, namer)?;
      Stmt::Const {
        binding: binding(annotation, namer)?,
        init,
      }
    }
    St::Let(annotation, init) => {
      let init = init
        .as_ref()
        .map(|init| build_ex(init, namer))
        .transpose()?;
      Stmt::Let {
        binding: binding(annotation, namer)?,
        init,
      }
    }
    St::Expr(value) => Stmt::Expression(build_ex(value, namer)?),
    St::If(test, then, otherwise) => Stmt::If {
      test: build_ex(test, namer)?,
      consequent: build_body(then, namer)?,
      alternate: otherwise
        .as_ref()
        .map(|branch| build_body(branch, namer))
        .transpose()?,
    },
    St::Return(value) => Stmt::Return(
      value
        .as_ref()
        .map(|value| build_ex(value, namer))
        .transpose()?,
    ),
    St::Block(body) => Stmt::Block(build_body(body, namer)?),
  })
}

/// The module item a spec names.
fn build_item(spec: &It, namer: &mut Namer) -> Result<Item, Failure> {
  Ok(match spec {
    It::Effect(specifier) => Item::Import {
      specifier: specifier.clone(),
      clause: typewright::domain::ts_module::import_clause::ImportClause::SideEffect,
    },
    It::Named(specifier, names) => {
      let mut built = Vec::new();
      for (at, renamed) in names {
        let imported = read(*at)?;
        let local = if *renamed {
          namer.fresh()?
        } else {
          imported.clone()
        };
        built.push(typewright::domain::ts_module::import_name::ImportName::new(
          imported, local,
        ));
      }
      Item::Import {
        specifier: specifier.clone(),
        clause: typewright::domain::ts_module::import_clause::ImportClause::Named(built),
      }
    }
    It::ExportConst(annotation, init) => {
      let init = build_ex(init, namer)?;
      Item::ExportConst {
        binding: binding(annotation, namer)?,
        init,
      }
    }
    It::ExportLet(annotation, init) => {
      let init = init
        .as_ref()
        .map(|init| build_ex(init, namer))
        .transpose()?;
      Item::ExportLet {
        binding: binding(annotation, namer)?,
        init,
      }
    }
    It::Run(body) => Item::Run(build_body(body, namer)?),
  })
}

/// The program a spec names.
///
/// A module's UNRENAMED named imports bind the imported name itself (`import { a } from 'x'`), so two
/// of them, or one beside a fresh `vN`, never collide: `NAMES` holds no `vN`, and a repeated imported name
/// is dropped (a duplicate import binding is an early error).
fn build(spec: &Prog) -> Result<typewright::domain::ts_module::module::TsModule, Failure> {
  let mut namer = Namer { next: 0 };
  Ok(match spec {
    Prog::Iife(body) => typewright::domain::ts_module::module::TsModule::iife(
      typewright::domain::artifact::script_kind::ScriptKind::Classic,
      typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
      build_body(body, &mut namer)?,
    ),
    Prog::Module(items) => {
      let mut taken = std::collections::BTreeSet::new();
      let mut built = Vec::new();
      for item in items {
        let mut item = build_item(item, &mut namer)?;
        if let Item::Import {
          clause: typewright::domain::ts_module::import_clause::ImportClause::Named(names),
          ..
        } = &mut item
        {
          names.retain(|name| taken.insert(name.local().as_str().to_string()));
        }
        built.push(item);
      }
      typewright::domain::ts_module::module::TsModule::module(
        typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
        built,
      )
    }
  })
}

/// A test failure carrying `message`.
fn fail(message: String) -> proptest::test_runner::TestCaseError {
  proptest::test_runner::TestCaseError::fail(message)
}

#[test]
fn generated_programs_are_emitted_to_the_corpus_for_the_oracle() -> Result<(), Failure> {
  // Test: 256 deterministic programs over the whole model are built, printed twice (the two prints are
  // equal), and written to the corpus as `p000` ... `p255` with their model digests.
  // Justification: this is the input of the printer-correctness check. The oracle (`oracle/`, run by
  // `scripts/verify.sh`) compares oxc's digest of each printed text with the digest of the model it came
  // from, so a printer bug that changes a tree is found on programs nobody wrote by hand. Printing must be
  // deterministic (N_BOOK Code Generation :535-537), which is asserted here for every program.
  let emitted = std::cell::Cell::new(0_u32);
  let mut runner = runner();
  let result = runner.run(&program(), |spec| {
    let module =
      build(&spec).map_err(|error| fail(std::format!("the model refused a spec: {error}")))?;
    let first = typewright::domain::compile_native::compile_native(&module);
    let second = typewright::domain::compile_native::compile_native(&module);
    if first != second {
      return Err(fail(std::format!(
        "printing is not deterministic for {spec:?}"
      )));
    }
    let name = std::format!("p{:03}", emitted.get());
    crate::corpus::emit(&name, &module)
      .map_err(|error| fail(std::format!("could not emit {name}: {error}")))?;
    emitted.set(emitted.get() + 1);
    Ok(())
  });
  if let Err(failure) = result {
    return Err(Failure::from(std::format!("{failure}")));
  }
  std::assert_eq!(emitted.get(), CASES);
  Ok(())
}

#[test]
fn the_generator_reaches_every_construct_the_digest_covers() -> Result<(), Failure> {
  // Test: across the 256 programs, the digests of the models contain every kind of node the grammar has.
  // Justification: a generator that quietly stopped producing, say, `instanceof` or `else {}` would leave
  // the printer check green while testing nothing about it; this is the vacuity guard for the property.
  let seen = std::cell::RefCell::new(std::collections::BTreeSet::new());
  let mut runner = runner();
  let result = runner.run(&program(), |spec| {
    let module =
      build(&spec).map_err(|error| fail(std::format!("the model refused a spec: {error}")))?;
    for typed in [true, false] {
      seen
        .borrow_mut()
        .insert(crate::corpus::digest::digest(&module, typed));
    }
    Ok(())
  });
  if let Err(failure) = result {
    return Err(Failure::from(std::format!("{failure}")));
  }
  let all = seen.into_inner().into_iter().collect::<Vec<_>>().join("\n");
  let mut missing = Vec::new();
  for needle in [
    "(str ",
    "(num NaN)",
    "(num 0x8000000000000000)",
    "(num 0x7ff0000000000000)",
    "(num 0xfff0000000000000)",
    "(bool true)",
    "(bool false)",
    "(null)",
    "(name ",
    "(member ",
    "(call ",
    "(arrow ",
    "(assign (name ",
    "(assign (member ",
    "(unary not ",
    "(unary typeof ",
    "(binary eq ",
    "(binary ne ",
    "(binary and ",
    "(binary or ",
    "(binary instanceof ",
    "(binary add ",
    "(object ",
    "(entry ",
    "(cond ",
    "(const ",
    "(let (bind v",
    "(expr ",
    "(if ",
    "(else",
    "(return)",
    "(return (",
    "(block",
    "(import \"",
    "(names ",
    "(export const ",
    "(export let ",
    "(iife",
    "(returns ",
    "(ty union ",
    "(ty name ",
    "(ty void)",
    "(ty null)",
    "(ty string)",
    "(ty number)",
    "(ty boolean)",
  ] {
    if !all.contains(needle) {
      missing.push(needle);
    }
  }
  std::assert!(
    missing.is_empty(),
    "the generator never produced: {missing:?}"
  );
  Ok(())
}

#[cfg(feature = "syntax")]
#[test]
fn every_generated_javascript_parses_under_the_engines_own_parser() -> Result<(), Failure> {
  // Test: for each of the 256 programs, its JavaScript is `Valid` for `syntax::check` under the grammar of
  // its own kind (the engine family's parser, which is neither the generator nor oxc).
  // Justification: the ladder's R3 asks that printed JavaScript parse with `boa_parser`. Here proptest can
  // also SHRINK a failure to a minimal program, which the oracle's corpus run cannot.
  let mut runner = runner();
  let result = runner.run(&program(), |spec| {
    let module =
      build(&spec).map_err(|error| fail(std::format!("the model refused a spec: {error}")))?;
    let artifact = typewright::domain::compile_native::compile_native(&module);
    match typewright::domain::syntax::check::check(artifact.js(), artifact.kind()) {
      typewright::domain::syntax::syntax_verdict::SyntaxVerdict::Valid => Ok(()),
      typewright::domain::syntax::syntax_verdict::SyntaxVerdict::Invalid(fault) => Err(fail(
        std::format!("{fault:?}\n--- the JavaScript ---\n{}", artifact.js()),
      )),
    }
  });
  if let Err(failure) = result {
    return Err(Failure::from(std::format!("{failure}")));
  }
  Ok(())
}

/// A checked name.
fn name(text: &str) -> Result<Expr, Failure> {
  Ok(Expr::ident(
    typewright::domain::js_literal::js_ident::JsIdent::new(text)?,
  ))
}

/// A checked assignment target.
fn place(text: &str) -> Result<typewright::domain::ts_module::reference::Reference, Failure> {
  Ok(typewright::domain::ts_module::reference::Reference::name(
    typewright::domain::js_literal::js_ident::JsIdent::new(text)?,
  ))
}

/// A checked member read `object.text`.
fn dot(object: Expr, text: &str) -> Result<Expr, Failure> {
  Ok(Expr::member(
    object,
    typewright::domain::ts_module::member_name::MemberName::new(text)?,
  ))
}

/// `a ? b : c`.
fn abc() -> Result<Expr, Failure> {
  Ok(Expr::conditional(name("a")?, name("b")?, name("c")?))
}

/// The conditional inside itself, and the looser forms that must be grouped as a test.
fn nested_shapes() -> Result<Vec<Expr>, Failure> {
  let or = typewright::domain::ts_module::binary_op::BinaryOp::Or;
  Ok(vec![
    abc()?,
    Expr::conditional(
      name("a")?,
      name("b")?,
      Expr::conditional(name("c")?, name("d")?, name("e")?),
    ),
    Expr::conditional(
      name("a")?,
      Expr::conditional(name("b")?, name("c")?, name("d")?),
      name("e")?,
    ),
    Expr::conditional(abc()?, name("d")?, name("e")?),
    Expr::conditional(
      Expr::assign(place("a")?, name("b")?),
      name("c")?,
      name("d")?,
    ),
    Expr::conditional(
      Expr::binary(or, name("a")?, name("b")?),
      name("c")?,
      name("d")?,
    ),
  ])
}

/// The branches: an annotated arrow whose return type is erased, an assignment and an arrow, never grouped.
fn branch_shapes() -> Result<Vec<Expr>, Failure> {
  let void = typewright::domain::ts_module::types::TsType::Void;
  Ok(vec![
    Expr::conditional(
      name("x")?,
      Expr::arrow(vec![], Some(void), vec![]),
      name("y")?,
    ),
    Expr::conditional(
      name("x")?,
      Expr::assign(place("a")?, name("b")?),
      Expr::arrow(vec![], None, vec![]),
    ),
  ])
}

/// The conditional as a member object, a callee and a prefix operand; as the head of a statement led by a
/// contextual keyword or an object literal; and returned from an arrow.
fn tight_and_head_shapes() -> Result<Vec<Expr>, Failure> {
  Ok(vec![
    dot(abc()?, "d")?,
    Expr::call(abc()?, vec![]),
    Expr::logical_not(abc()?),
    Expr::conditional(name("type")?, name("a")?, name("b")?),
    Expr::conditional(name("async")?, name("declare")?, name("abstract")?),
    Expr::conditional(dot(Expr::object(vec![])?, "x")?, name("a")?, name("b")?),
    Expr::call(
      name("f")?,
      vec![Expr::arrow(vec![], None, vec![Stmt::Return(Some(abc()?))])],
    ),
  ])
}

/// A conditional on each side of each of the six binary operators.
fn operand_shapes() -> Result<Vec<Expr>, Failure> {
  type Op = typewright::domain::ts_module::binary_op::BinaryOp;
  let sides = |op: Op| -> Result<[Expr; 2], Failure> {
    Ok([
      Expr::binary(op, abc()?, name("x")?),
      Expr::binary(op, name("x")?, abc()?),
    ])
  };
  Ok(
    [
      Op::StrictEquals,
      Op::StrictNotEquals,
      Op::And,
      Op::Or,
      Op::InstanceOf,
      Op::Add,
    ]
    .into_iter()
    .map(sides)
    .collect::<Result<Vec<[Expr; 2]>, Failure>>()?
    .into_iter()
    .flatten()
    .collect(),
  )
}

#[test]
fn conditional_shapes_are_emitted_to_the_corpus_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script holding the conditional shapes whose grouping matters (a chain, a conditional in the
  // consequent and as the test, an assignment or `||` as the test, an annotated arrow, an assignment and an arrow
  // in the branches, a member object, a callee, a prefix operand, a conditional on each side of each binary
  // operator, a statement led by a contextual keyword or an object literal, and one returned from an arrow) is
  // built, printed twice (the prints are equal) and written to the corpus as `cond`.
  // Justification: the generated programs reach the conditional by chance; these are the shapes whose grouping
  // the printer must get right, handed to the oracle on purpose, so oxc's parse of the TypeScript and the engine's
  // parse of the JavaScript must both read back the tree the model holds.
  let values: Vec<Expr> = [
    nested_shapes()?,
    branch_shapes()?,
    tight_and_head_shapes()?,
    operand_shapes()?,
  ]
  .into_iter()
  .flatten()
  .collect();
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    values.into_iter().map(Stmt::Expression).collect(),
  );
  std::assert_eq!(
    typewright::domain::compile_native::compile_native(&module),
    typewright::domain::compile_native::compile_native(&module)
  );
  crate::corpus::emit("cond", &module)?;
  Ok(())
}

/// The construct shapes whose callee grouping matters (a call, or a member of a call, heading the callee), and
/// the ones that need none (a name, a member path, a construct in the chain, a loose callee that groups as any does).
fn construct_shapes() -> Result<Vec<Expr>, Failure> {
  type Op = typewright::domain::ts_module::binary_op::BinaryOp;
  let new_foo = || -> Result<Expr, Failure> { Ok(Expr::construct(name("Foo")?, vec![])) };
  let f = || -> Result<Expr, Failure> { Ok(Expr::call(name("f")?, vec![])) };
  Ok(vec![
    Expr::construct(name("Foo")?, vec![name("a")?, Expr::string("x")]),
    Expr::construct(dot(dot(name("a")?, "b")?, "C")?, vec![]),
    Expr::construct(f()?, vec![]),
    Expr::construct(dot(f()?, "x")?, vec![name("a")?]),
    Expr::construct(dot(new_foo()?, "bar")?, vec![]),
    Expr::construct(new_foo()?, vec![]),
    dot(new_foo()?, "bar")?,
    Expr::call(new_foo()?, vec![name("a")?]),
    Expr::construct(Expr::binary(Op::Or, name("a")?, name("b")?), vec![]),
    Expr::construct(
      abc()?,
      vec![Expr::construct(name("Foo")?, vec![name("x")?])],
    ),
  ])
}

/// The array shapes: empty, nested, strings and numbers, and assignment-level items, none of them grouped.
fn array_shapes() -> Result<Vec<Expr>, Failure> {
  Ok(vec![
    Expr::array(vec![]),
    Expr::array(vec![name("a")?, Expr::array(vec![name("b")?])]),
    Expr::array(vec![Expr::string("x"), Expr::number(1.5), Expr::null()]),
    Expr::array(vec![
      Expr::assign(place("a")?, name("b")?),
      Expr::arrow(vec![], None, vec![]),
      abc()?,
    ]),
    dot(Expr::array(vec![name("a")?]), "length")?,
    Expr::call(Expr::array(vec![]), vec![Expr::array(vec![name("a")?])]),
  ])
}

/// `>` against the operators around it: the sum binds tighter, equality and `&&` looser, and `>` itself groups left.
fn greater_than_shapes() -> Result<Vec<Expr>, Failure> {
  type Op = typewright::domain::ts_module::binary_op::BinaryOp;
  let gt = |left: Expr, right: Expr| Expr::binary(Op::GreaterThan, left, right);
  let ab = || -> Result<Expr, Failure> { Ok(gt(name("a")?, name("b")?)) };
  Ok(vec![
    ab()?,
    gt(Expr::binary(Op::Add, name("a")?, name("b")?), name("c")?),
    gt(name("a")?, Expr::binary(Op::Add, name("b")?, name("c")?)),
    gt(
      Expr::binary(Op::StrictEquals, name("a")?, name("b")?),
      name("c")?,
    ),
    Expr::binary(Op::StrictEquals, name("a")?, gt(name("b")?, name("c")?)),
    gt(ab()?, name("c")?),
    gt(name("a")?, gt(name("b")?, name("c")?)),
    gt(name("x")?, Expr::number(-1.0)),
    Expr::binary(Op::And, ab()?, name("c")?),
    Expr::binary(Op::And, name("c")?, ab()?),
  ])
}

#[test]
fn construct_array_and_greater_than_are_emitted_under_double_quote_for_the_oracle()
-> Result<(), Failure> {
  // Test: a classic script under `PrintStyle::DoubleQuote` holding the construct shapes (every callee grouping),
  // the array shapes and the `>` shapes, plus a `const` that holds all three, is built, printed twice (the prints
  // are equal), contains the double-quoted string and none single-quoted, and is written to the corpus as `w6model`.
  // Justification: the three W6 model nodes and the new style reach the oracle by hand, so oxc's parse of the
  // TypeScript and of the JavaScript must read back, as `(new ...)`, `(array ...)` and `(binary gt ...)`, the tree
  // the model holds: a wrong callee group, a grouped array item or a `>` that bound the wrong way fails the digest.
  let values: Vec<Expr> = [construct_shapes()?, array_shapes()?, greater_than_shapes()?]
    .into_iter()
    .flatten()
    .collect();
  let held = Expr::array(vec![
    Expr::construct(name("Foo")?, vec![Expr::string("x")]),
    Expr::binary(
      typewright::domain::ts_module::binary_op::BinaryOp::GreaterThan,
      name("a")?,
      name("b")?,
    ),
  ]);
  let binding = typewright::domain::ts_module::binding::Binding::untyped(
    typewright::domain::js_literal::js_ident::JsIdent::new("held")?,
  );
  let mut body: Vec<Stmt> = values.into_iter().map(Stmt::Expression).collect();
  body.push(Stmt::Const {
    binding,
    init: held,
  });
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    body,
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  std::assert!(
    artifact.js().contains("new Foo(a, \"x\");"),
    "{}",
    artifact.js()
  );
  std::assert!(!artifact.js().contains('\''), "{}", artifact.js());
  crate::corpus::emit("w6model", &module)?;
  Ok(())
}

// ---- the wide family: the W6 forms, drawn on purpose ---------------------------------------------------
//
// The 256 programs above are a PINNED population (`p000` ... `p255`: the corpus and the oracle are keyed on
// them), so nothing above is widened. A new entry in `ex`, a seventh operator in `build_ex`'s table or a new
// `Ex` variant would change the modulus of every draw and so re-draw all of them. The wide family is a
// SECOND family (LAST-POSITION additive, the design book ch15 section 172): its own spec types (`Wx`, `Ws`), its
// own strategies and builders, and its own corpus names (`w6g000` ...). It calls everything above that fits
// and edits none of it: `leaf` and `build_ex` for the leaves, `ty`, `list`, `maybe`, `mapped`, `one_of`,
// `index`, `binding`, `property`, `read`, `Namer`, `runner`, `fail`. `build_st` and `build_item` cannot be
// called: they take `St` and `It`, which hold an `Ex`, and `Ex` has no `new` or array to hold.
//
// What it adds over the first family is REACH: a construct (`new`), an array and `>` are drawn in every
// position where the printer decides a grouping, not left to land there by chance. A `shape` (`wide_head`) is
// a name, a leaf, a member, a call, a construct or an array built on a shape one level down, so a callee can
// be `f()`, `f().x`, `new Foo()`, `new Foo().bar`, `[a]` or `[a].b`, and the same shapes stand as a member
// object, a callee, a prefix operand and an operand of every operator. `>` is drawn against every operator,
// on both sides, and against a negative literal. A sub-strategy is built once and cloned, so the strategy tree
// is linear in the depth, not exponential as the first family's is.

/// The binary operators the wide family draws from: the six the first family draws, then `>`.
const WIDE_OPS: [typewright::domain::ts_module::binary_op::BinaryOp; 7] = [
  typewright::domain::ts_module::binary_op::BinaryOp::StrictEquals,
  typewright::domain::ts_module::binary_op::BinaryOp::StrictNotEquals,
  typewright::domain::ts_module::binary_op::BinaryOp::And,
  typewright::domain::ts_module::binary_op::BinaryOp::Or,
  typewright::domain::ts_module::binary_op::BinaryOp::InstanceOf,
  typewright::domain::ts_module::binary_op::BinaryOp::Add,
  typewright::domain::ts_module::binary_op::BinaryOp::GreaterThan,
];

/// The index of `>` in `WIDE_OPS` (checked against the table by the vacuity test).
const GREATER_THAN: usize = 6;

/// An expression of the wide family, as a spec: every form the first family draws, and `new`, an array and `>`.
#[derive(Debug, Clone)]
enum Wx {
  /// A leaf the first family draws (`leaf`), built by `build_ex`.
  Leaf(Ex),
  Member(Box<Wx>, usize),
  Call(Box<Wx>, Vec<Wx>),
  /// `new callee(args)`.
  Construct(Box<Wx>, Vec<Wx>),
  /// `[item, item]`.
  Array(Vec<Wx>),
  Arrow(Vec<Option<Ty>>, Option<Ty>, Vec<Ws>),
  AssignName(usize, Box<Wx>),
  AssignMember(Box<Wx>, usize, Box<Wx>),
  Not(Box<Wx>),
  TypeOf(Box<Wx>),
  /// An index into `WIDE_OPS`, then the two operands.
  Binary(usize, Box<Wx>, Box<Wx>),
  Object(Vec<(usize, Wx)>),
  Cond(Box<Wx>, Box<Wx>, Box<Wx>),
}

/// A statement of the wide family, as a spec.
#[derive(Debug, Clone)]
enum Ws {
  Const(Option<Ty>, Wx),
  Let(Option<Ty>, Option<Wx>),
  Expr(Wx),
  If(Wx, Vec<Ws>, Option<Vec<Ws>>),
  Return(Option<Wx>),
  Block(Vec<Ws>),
}

/// A leaf of the wide family: whatever the first family's `leaf` draws.
fn wide_leaf() -> Boxed<Wx> {
  mapped(leaf(), Wx::Leaf)
}

/// A read of a pool name.
fn wide_name() -> Boxed<Wx> {
  mapped(index(NAMES.len()), |at| Wx::Leaf(Ex::Name(at)))
}

/// `object.property`, the property from the pool.
fn wide_member(object: Boxed<Wx>) -> Boxed<Wx> {
  mapped((object, index(PROPS.len())), |(object, at)| {
    Wx::Member(Box::new(object), at)
  })
}

/// `callee(args)`.
fn wide_call(callee: Boxed<Wx>, args: Boxed<Vec<Wx>>) -> Boxed<Wx> {
  mapped((callee, args), |(callee, args)| {
    Wx::Call(Box::new(callee), args)
  })
}

/// `new callee(args)`.
fn wide_construct(callee: Boxed<Wx>, args: Boxed<Vec<Wx>>) -> Boxed<Wx> {
  mapped((callee, args), |(callee, args)| {
    Wx::Construct(Box::new(callee), args)
  })
}

/// `left op right`, the operator any of `WIDE_OPS`.
fn wide_binary(left: Boxed<Wx>, right: Boxed<Wx>) -> Boxed<Wx> {
  mapped((index(WIDE_OPS.len()), left, right), |(op, left, right)| {
    Wx::Binary(op, Box::new(left), Box::new(right))
  })
}

/// `left > right`.
fn wide_greater_than(left: Boxed<Wx>, right: Boxed<Wx>) -> Boxed<Wx> {
  mapped((left, right), |(left, right)| {
    Wx::Binary(GREATER_THAN, Box::new(left), Box::new(right))
  })
}

/// `a > -1`: `>` against a negative literal, which prints as a prefix minus (the left is the first pool name).
fn wide_greater_than_negative() -> Boxed<Wx> {
  wide_greater_than(
    boxed(proptest::strategy::Just(Wx::Leaf(Ex::Name(0)))),
    boxed(proptest::strategy::Just(Wx::Leaf(Ex::Num(-1.0)))),
  )
}

/// A binary operator directly inside another, one of the two being `>` and the other any operator: `outer` is
/// `>` when `greater_outside` holds (`a > (b + c)`), otherwise the inner one is (`(a > b) + c`); the inner
/// operator is the left operand when `inside_on_left` holds and the right one otherwise.
fn wide_mixed_with_greater_than(
  child: &Boxed<Wx>,
  greater_outside: bool,
  inside_on_left: bool,
) -> Boxed<Wx> {
  mapped(
    (
      index(WIDE_OPS.len()),
      child.clone(),
      child.clone(),
      child.clone(),
    ),
    move |(other, a, b, c)| {
      let (outer, inner) = if greater_outside {
        (GREATER_THAN, other)
      } else {
        (other, GREATER_THAN)
      };
      if inside_on_left {
        Wx::Binary(
          outer,
          Box::new(Wx::Binary(inner, Box::new(a), Box::new(b))),
          Box::new(c),
        )
      } else {
        Wx::Binary(
          outer,
          Box::new(a),
          Box::new(Wx::Binary(inner, Box::new(b), Box::new(c))),
        )
      }
    },
  )
}

/// A shape that stands where the printer decides a grouping (a callee, a member object, an operand): a leaf, a
/// name, and a member, a call, a construct or an array built on a shape one level down.
fn wide_head(depth: u32) -> Boxed<Wx> {
  if depth == 0 {
    return wide_name();
  }
  let inner = wide_head(depth - 1);
  let items = list(wide_ex(depth - 1), 0..3);
  one_of(vec![
    wide_leaf(),
    wide_name(),
    wide_member(inner.clone()),
    wide_call(inner.clone(), items.clone()),
    wide_construct(inner, items.clone()),
    mapped(items, Wx::Array),
  ])
}

/// The forms the first family draws that read or call: a member, a call, an arrow and the two assignments.
fn wide_access_forms(child: &Boxed<Wx>, depth: u32) -> Vec<Boxed<Wx>> {
  let sub = || child.clone();
  vec![
    wide_member(sub()),
    wide_call(sub(), list(sub(), 0..3)),
    mapped(
      (
        list(maybe(ty(1)), 0..3),
        maybe(ty(1)),
        list(wide_st(depth - 1), 0..3),
      ),
      |(params, returns, body)| Wx::Arrow(params, returns, body),
    ),
    mapped((index(NAMES.len()), sub()), |(at, value)| {
      Wx::AssignName(at, Box::new(value))
    }),
    mapped((sub(), index(PROPS.len()), sub()), |(object, at, value)| {
      Wx::AssignMember(Box::new(object), at, Box::new(value))
    }),
  ]
}

/// The forms the first family draws that apply an operator: `!`, `typeof`, a binary, an object and a conditional.
fn wide_operator_forms(child: &Boxed<Wx>) -> Vec<Boxed<Wx>> {
  let sub = || child.clone();
  vec![
    mapped(sub(), |operand| Wx::Not(Box::new(operand))),
    mapped(sub(), |operand| Wx::TypeOf(Box::new(operand))),
    wide_binary(sub(), sub()),
    mapped(list(boxed((index(KEYS.len()), sub())), 0..3), Wx::Object),
    mapped((sub(), sub(), sub()), |(test, consequent, alternate)| {
      Wx::Cond(Box::new(test), Box::new(consequent), Box::new(alternate))
    }),
  ]
}

/// The new forms: `new` of any callee and, twice as often, of a shape (so every callee grouping is reached); an
/// array of anything and an array of shapes (arrays inside arrays, `new` and calls inside one); and `>`.
fn wide_new_forms(child: &Boxed<Wx>, shape: &Boxed<Wx>) -> Vec<Boxed<Wx>> {
  let args = || list(child.clone(), 0..3);
  vec![
    wide_construct(child.clone(), args()),
    wide_construct(shape.clone(), args()),
    wide_construct(shape.clone(), args()),
    mapped(list(child.clone(), 0..4), Wx::Array),
    mapped(list(shape.clone(), 0..4), Wx::Array),
    wide_greater_than(child.clone(), child.clone()),
  ]
}

/// The forms that put a shape, or `>`, where a grouping is decided: a shape as a member object, a callee, a
/// prefix operand and an operand of any operator; `>` beside a shape, against a negative literal, and mixed with
/// every operator on either side.
fn wide_grouping_forms(child: &Boxed<Wx>, shape: &Boxed<Wx>) -> Vec<Boxed<Wx>> {
  vec![
    wide_member(shape.clone()),
    wide_call(shape.clone(), list(child.clone(), 0..3)),
    wide_binary(shape.clone(), shape.clone()),
    wide_greater_than(shape.clone(), child.clone()),
    wide_greater_than(child.clone(), shape.clone()),
    wide_greater_than_negative(),
    wide_mixed_with_greater_than(child, true, true),
    wide_mixed_with_greater_than(child, true, false),
    wide_mixed_with_greater_than(child, false, true),
    wide_mixed_with_greater_than(child, false, false),
    mapped(shape.clone(), |operand| Wx::Not(Box::new(operand))),
    mapped(shape.clone(), |operand| Wx::TypeOf(Box::new(operand))),
  ]
}

/// An expression of the wide family, of nesting depth at most `depth`.
fn wide_ex(depth: u32) -> Boxed<Wx> {
  if depth == 0 {
    return wide_leaf();
  }
  let child = wide_ex(depth - 1);
  let shape = wide_head(depth - 1);
  let mut all = vec![wide_leaf(), wide_leaf(), wide_leaf()];
  all.extend(wide_access_forms(&child, depth));
  all.extend(wide_operator_forms(&child));
  all.extend(wide_new_forms(&child, &shape));
  all.extend(wide_grouping_forms(&child, &shape));
  one_of(all)
}

/// A statement of the wide family, of nesting depth at most `depth`.
fn wide_st(depth: u32) -> Boxed<Ws> {
  let value = wide_ex(depth);
  let simple = vec![
    mapped((maybe(ty(1)), value.clone()), |(annotation, init)| {
      Ws::Const(annotation, init)
    }),
    mapped(
      (maybe(ty(1)), maybe(value.clone())),
      |(annotation, init)| Ws::Let(annotation, init),
    ),
    mapped(value.clone(), Ws::Expr),
    mapped(maybe(value.clone()), Ws::Return),
  ];
  if depth == 0 {
    return one_of(simple);
  }
  let block = list(wide_st(depth - 1), 0..3);
  let mut all = simple;
  all.push(mapped(
    (value, block.clone(), maybe(block.clone())),
    |(test, then, otherwise)| Ws::If(test, then, otherwise),
  ));
  all.push(mapped(block, Ws::Block));
  one_of(all)
}

/// A whole wide program: the two to five statements of a house IIFE (the wide family has no ES modules; a
/// module differs from an IIFE in its wrapper and its items, which the first family already draws).
fn wide_program() -> Boxed<Vec<Ws>> {
  list(wide_st(3), 2..6)
}

// ---- building the wide family's model from a spec ----------------------------------------------------

/// The expressions a list of specs names, in order.
fn build_wide_list(specs: &[Wx], namer: &mut Namer) -> Result<Vec<Expr>, Failure> {
  specs
    .iter()
    .map(|spec| build_wide_ex(spec, namer))
    .collect()
}

/// A call or a construct (`apply` is `Expr::call` or `Expr::construct`): the arguments, then the callee.
fn build_wide_applied(
  callee: &Wx,
  args: &[Wx],
  apply: fn(Expr, Vec<Expr>) -> Expr,
  namer: &mut Namer,
) -> Result<Expr, Failure> {
  let args = build_wide_list(args, namer)?;
  Ok(apply(build_wide_ex(callee, namer)?, args))
}

/// An arrow function: its parameters (each a fresh name), its return annotation and its body.
fn build_wide_arrow(
  params: &[Option<Ty>],
  returns: Option<&Ty>,
  body: &[Ws],
  namer: &mut Namer,
) -> Result<Expr, Failure> {
  let params = params
    .iter()
    .map(|annotation| binding(annotation, namer))
    .collect::<Result<Vec<_>, _>>()?;
  Ok(Expr::arrow(
    params,
    returns.map(build_ty),
    build_wide_body(body, namer)?,
  ))
}

/// An assignment of `value` to `target`.
fn build_wide_assign(
  target: typewright::domain::ts_module::reference::Reference,
  value: &Wx,
  namer: &mut Namer,
) -> Result<Expr, Failure> {
  Ok(Expr::assign(target, build_wide_ex(value, namer)?))
}

/// An object literal. A key may appear once: a repeated `__proto__` is an early error, and a repeat adds nothing.
fn build_wide_object(entries: &[(usize, Wx)], namer: &mut Namer) -> Result<Expr, Failure> {
  let mut seen = std::collections::BTreeSet::new();
  let mut built = Vec::new();
  for (at, value) in entries {
    let key = KEYS[*at % KEYS.len()];
    let value = build_wide_ex(value, namer)?;
    if seen.insert(key) {
      built.push((key, value));
    }
  }
  Ok(Expr::object(built)?)
}

/// The expression a wide spec names.
fn build_wide_ex(spec: &Wx, namer: &mut Namer) -> Result<Expr, Failure> {
  Ok(match spec {
    Wx::Leaf(leaf) => build_ex(leaf, namer)?,
    Wx::Member(object, at) => Expr::member(build_wide_ex(object, namer)?, property(*at)?),
    Wx::Call(callee, args) => build_wide_applied(callee, args, Expr::call, namer)?,
    Wx::Construct(callee, args) => build_wide_applied(callee, args, Expr::construct, namer)?,
    Wx::Array(items) => Expr::array(build_wide_list(items, namer)?),
    Wx::Arrow(params, returns, body) => build_wide_arrow(params, returns.as_ref(), body, namer)?,
    Wx::AssignName(at, value) => {
      let target = typewright::domain::ts_module::reference::Reference::Name(read(*at)?.into());
      build_wide_assign(target, value, namer)?
    }
    Wx::AssignMember(object, at, value) => {
      let object = build_wide_ex(object, namer)?;
      let target =
        typewright::domain::ts_module::reference::Reference::member(object, property(*at)?);
      build_wide_assign(target, value, namer)?
    }
    Wx::Not(operand) => Expr::logical_not(build_wide_ex(operand, namer)?),
    Wx::TypeOf(operand) => Expr::type_of(build_wide_ex(operand, namer)?),
    Wx::Binary(op, left, right) => Expr::binary(
      WIDE_OPS[*op % WIDE_OPS.len()],
      build_wide_ex(left, namer)?,
      build_wide_ex(right, namer)?,
    ),
    Wx::Object(entries) => build_wide_object(entries, namer)?,
    Wx::Cond(test, consequent, alternate) => Expr::conditional(
      build_wide_ex(test, namer)?,
      build_wide_ex(consequent, namer)?,
      build_wide_ex(alternate, namer)?,
    ),
  })
}

/// The statements a list of wide specs names.
fn build_wide_body(specs: &[Ws], namer: &mut Namer) -> Result<Vec<Stmt>, Failure> {
  specs
    .iter()
    .map(|spec| build_wide_st(spec, namer))
    .collect()
}

/// The statement a wide spec names.
fn build_wide_st(spec: &Ws, namer: &mut Namer) -> Result<Stmt, Failure> {
  Ok(match spec {
    Ws::Const(annotation, init) => {
      let init = build_wide_ex(init, namer)?;
      Stmt::Const {
        binding: binding(annotation, namer)?,
        init,
      }
    }
    Ws::Let(annotation, init) => {
      let init = init
        .as_ref()
        .map(|init| build_wide_ex(init, namer))
        .transpose()?;
      Stmt::Let {
        binding: binding(annotation, namer)?,
        init,
      }
    }
    Ws::Expr(value) => Stmt::Expression(build_wide_ex(value, namer)?),
    Ws::If(test, then, otherwise) => Stmt::If {
      test: build_wide_ex(test, namer)?,
      consequent: build_wide_body(then, namer)?,
      alternate: otherwise
        .as_ref()
        .map(|branch| build_wide_body(branch, namer))
        .transpose()?,
    },
    Ws::Return(value) => Stmt::Return(
      value
        .as_ref()
        .map(|value| build_wide_ex(value, namer))
        .transpose()?,
    ),
    Ws::Block(body) => Stmt::Block(build_wide_body(body, namer)?),
  })
}

/// The program a wide spec names: a house IIFE under `SingleQuote`, like the first family's (a failure then
/// names a new form, never a new quote; `w6model` pins `DoubleQuote` by hand and the encoder's own properties
/// pin its quote against hazard strings).
fn build_wide(body: &[Ws]) -> Result<typewright::domain::ts_module::module::TsModule, Failure> {
  let mut namer = Namer { next: 0 };
  Ok(typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    build_wide_body(body, &mut namer)?,
  ))
}

#[test]
fn wide_programs_are_emitted_to_the_corpus_for_the_oracle() -> Result<(), Failure> {
  // Test: 256 deterministic programs of the wide family (the first family's forms and `new`, an array and `>`,
  // drawn in every position where the printer groups) are built, printed twice (the two prints are equal), and
  // written to the corpus as `w6g000` ... `w6g255` with their model digests. The count is `CASES`, the first
  // family's own constant, and the runner is `runner()`: one deterministic runner for every test here.
  // Justification: the hand-built `w6model` pair covers the W6 nodes in the shapes its author thought of, and the
  // first family's 256 programs are pinned and so cannot draw them. This is the same property over the new nodes:
  // the oracle compares oxc's digest of every printed text with the digest of the model it came from, so a wrong
  // callee group (`new (f())()`, `new (a.b())()`), an array operand or object that lost its place (`[a].b`,
  // `[a]()`), a `>` that bound the wrong way against `instanceof`, `+`, `===` or a negative literal, or a `new`
  // inside a call, member, operator, conditional or arrow body fails on a program nobody wrote by hand. The
  // style is `SingleQuote`, the first family's, so a failure names a new form and not a new quote. The names
  // start `w6g`, which no other pair here does (`p` and three digits, `cond`, `w6model`, the examples and the
  // typed targets' own stems).
  let emitted = std::cell::Cell::new(0_u32);
  let mut runner = runner();
  let result = runner.run(&wide_program(), |spec| {
    let module =
      build_wide(&spec).map_err(|error| fail(std::format!("the model refused a spec: {error}")))?;
    let first = typewright::domain::compile_native::compile_native(&module);
    let second = typewright::domain::compile_native::compile_native(&module);
    if first != second {
      return Err(fail(std::format!(
        "printing is not deterministic for {spec:?}"
      )));
    }
    let name = std::format!("w6g{:03}", emitted.get());
    crate::corpus::emit(&name, &module)
      .map_err(|error| fail(std::format!("could not emit {name}: {error}")))?;
    emitted.set(emitted.get() + 1);
    Ok(())
  });
  if let Err(failure) = result {
    return Err(Failure::from(std::format!("{failure}")));
  }
  std::assert_eq!(emitted.get(), CASES);
  Ok(())
}

/// The digest spellings the wide family must produce, as written in the digest grammar (`corpus/digest.rs`): the
/// three W6 forms; a `new` whose callee is a call, a member, a `new` or an array (the callee shapes the printer
/// groups or leaves bare); a call or a member of an array or a `new`; arrays and `new` inside an array; `>` over
/// an array and over a `new`; and the first family's own expression and statement forms, which the wide family
/// draws too (its literals, imports, exports and types aside).
const WIDE_NEEDLES: &[&str] = &[
  "(new ",
  "(array",
  "(binary gt ",
  "(new (call ",
  "(new (member ",
  "(new (new ",
  "(new (array",
  "(call (array",
  "(call (new ",
  "(member (array",
  "(member (new ",
  "(array (array",
  "(array (new ",
  "(binary gt (array",
  "(binary gt (new ",
  "(str ",
  "(bool true)",
  "(bool false)",
  "(null)",
  "(name ",
  "(member ",
  "(call ",
  "(arrow ",
  "(returns ",
  "(assign (name ",
  "(assign (member ",
  "(unary not ",
  "(unary typeof ",
  "(object ",
  "(entry ",
  "(cond ",
  "(const ",
  "(let (bind v",
  "(expr ",
  "(if ",
  "(else",
  "(return)",
  "(return (",
  "(block",
  "(iife",
];

/// `WIDE_NEEDLES`, then for each operator word: the operator, the operator with `>` as its left operand, and `>`
/// with the operator as its left operand; then `>` against the first pool name and minus one (`0xbff0000000000000`
/// holds the bits of -1).
fn wide_needles() -> Vec<String> {
  let mut needles: Vec<String> = WIDE_NEEDLES
    .iter()
    .map(|needle| String::from(*needle))
    .collect();
  for word in ["eq", "ne", "and", "or", "instanceof", "add", "gt"] {
    needles.push(std::format!("(binary {word} "));
    needles.push(std::format!("(binary {word} (binary gt "));
    needles.push(std::format!("(binary gt (binary {word} "));
  }
  needles.push(std::format!(
    "(binary gt (name {}) (num 0xbff0000000000000))",
    NAMES[0]
  ));
  needles
}

#[test]
fn the_wide_generator_reaches_construct_array_and_greater_than_where_grouping_is_decided()
-> Result<(), Failure> {
  // Test: across the 256 wide programs, the digests of the models contain `(new `, `(array` and `(binary gt `;
  // a `new` whose callee is a call, a member, a `new` or an array; a call or a member of an array or a `new`;
  // an array inside an array and a `new` inside one; `>` over an array and over a `new`; each binary operator
  // with `>` as its left operand and as the left operand of `>`; `>` against the first pool name and minus one;
  // and the forms the first family's vacuity guard names (its literals, imports, exports and types aside). Also
  // that `GREATER_THAN` indexes `>` in `WIDE_OPS`. The first family's own vacuity guard is untouched.
  // Justification: a wide generator that quietly stopped drawing, say, a `new` of a call (the shape that needs
  // `new (f())()`) would leave the wide corpus green while testing nothing about the callee group; this is the
  // vacuity guard for the property, and it names the shapes the family exists to reach. A needle here is a
  // spelling of the digest grammar (`corpus/digest.rs`), declared from it and not copied from a run.
  std::assert_eq!(
    WIDE_OPS[GREATER_THAN],
    typewright::domain::ts_module::binary_op::BinaryOp::GreaterThan
  );
  let seen = std::cell::RefCell::new(std::collections::BTreeSet::new());
  let mut runner = runner();
  let result = runner.run(&wide_program(), |spec| {
    let module =
      build_wide(&spec).map_err(|error| fail(std::format!("the model refused a spec: {error}")))?;
    for typed in [true, false] {
      seen
        .borrow_mut()
        .insert(crate::corpus::digest::digest(&module, typed));
    }
    Ok(())
  });
  if let Err(failure) = result {
    return Err(Failure::from(std::format!("{failure}")));
  }
  let all = seen.into_inner().into_iter().collect::<Vec<_>>().join("\n");
  let missing = wide_needles()
    .into_iter()
    .filter(|needle| !all.contains(needle.as_str()))
    .collect::<Vec<_>>();
  std::assert!(
    missing.is_empty(),
    "the wide generator never produced: {missing:?}"
  );
  Ok(())
}

#[cfg(feature = "syntax")]
#[test]
fn every_wide_javascript_parses_under_the_engines_own_parser() -> Result<(), Failure> {
  // Test: for each of the 256 wide programs, its JavaScript is `Valid` for `syntax::check` under the grammar of
  // its own kind (the engine family's parser, which is neither the generator nor oxc).
  // Justification: the ladder's R3 asks that printed JavaScript parse with `boa_parser`. A construct whose callee
  // lost its group where the grammar needs one (`new -1()`, a bare arrow after `new`), or an array or a `>`
  // printed into a token the parser rejects, is a parse error here, and proptest can SHRINK the failure to a
  // minimal program, which the oracle's corpus run cannot. (A group that is missing but not required, such as
  // `new f()()` for `new (f())()`, parses and is the oracle's to find, through the digest.)
  let mut runner = runner();
  let result = runner.run(&wide_program(), |spec| {
    let module =
      build_wide(&spec).map_err(|error| fail(std::format!("the model refused a spec: {error}")))?;
    let artifact = typewright::domain::compile_native::compile_native(&module);
    match typewright::domain::syntax::check::check(artifact.js(), artifact.kind()) {
      typewright::domain::syntax::syntax_verdict::SyntaxVerdict::Valid => Ok(()),
      typewright::domain::syntax::syntax_verdict::SyntaxVerdict::Invalid(fault) => Err(fail(
        std::format!("{fault:?}\n--- the JavaScript ---\n{}", artifact.js()),
      )),
    }
  });
  if let Err(failure) = result {
    return Err(Failure::from(std::format!("{failure}")));
  }
  Ok(())
}

/// `-`, `*`, `/` and `%` against the operators around them: `+` and `-` share a level, `*`, `/` and `%` bind tighter,
/// every one groups left, and a negative literal is a prefix tighter than both.
fn arithmetic_shapes() -> Result<Vec<Expr>, Failure> {
  type Op = typewright::domain::ts_module::binary_op::BinaryOp;
  let bin = Expr::binary;
  Ok(vec![
    bin(Op::Subtract, name("a")?, name("b")?),
    bin(
      Op::Subtract,
      bin(Op::Subtract, name("a")?, name("b")?),
      name("c")?,
    ),
    bin(
      Op::Subtract,
      name("a")?,
      bin(Op::Subtract, name("b")?, name("c")?),
    ),
    bin(
      Op::Subtract,
      name("a")?,
      bin(Op::Add, name("b")?, name("c")?),
    ),
    bin(
      Op::Add,
      name("a")?,
      bin(Op::Multiply, name("b")?, name("c")?),
    ),
    bin(
      Op::Multiply,
      bin(Op::Add, name("a")?, name("b")?),
      name("c")?,
    ),
    bin(
      Op::Multiply,
      name("a")?,
      bin(Op::Subtract, name("b")?, name("c")?),
    ),
    bin(
      Op::Divide,
      name("a")?,
      bin(Op::Multiply, name("b")?, name("c")?),
    ),
    bin(
      Op::Divide,
      bin(Op::Multiply, name("a")?, name("b")?),
      name("c")?,
    ),
    bin(
      Op::Remainder,
      name("a")?,
      bin(Op::Remainder, name("b")?, name("c")?),
    ),
    bin(
      Op::StrictEquals,
      bin(Op::Remainder, name("a")?, name("b")?),
      Expr::number(0.0),
    ),
    bin(
      Op::GreaterThan,
      bin(Op::Subtract, name("a")?, name("b")?),
      name("c")?,
    ),
    bin(Op::Multiply, name("x")?, Expr::number(-1.0)),
    bin(Op::Subtract, Expr::number(-1.0), name("x")?),
    bin(Op::Subtract, name("a")?, Expr::number(-1.0)),
    bin(
      Op::Divide,
      bin(
        Op::Subtract,
        name("a")?,
        bin(Op::Remainder, name("a")?, name("b")?),
      ),
      name("b")?,
    ),
  ])
}

#[test]
fn arithmetic_is_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script holding the arithmetic shapes is built, printed twice (the prints are equal), carries the
  // calculator's whole-number division as `(a - a % b) / b`, and is written to the corpus as `arith`.
  // Justification: the four operators reach the oracle by hand, so oxc's parse of the TypeScript and of the JavaScript
  // must read back, as `(binary sub|mul|div|rem ...)`, the tree the model holds: an operator at the wrong level or a
  // group dropped on the right fails the digest, and in a calculator that is a wrong number.
  let body: Vec<Stmt> = arithmetic_shapes()?
    .into_iter()
    .map(Stmt::Expression)
    .collect();
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    body,
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  std::assert!(
    artifact.js().contains("(a - a % b) / b"),
    "{}",
    artifact.js()
  );
  crate::corpus::emit("arith", &module)?;
  Ok(())
}

/// The comments of the comment corpus pair: every printed shape, and text that tries to leave the comment.
fn comment_shapes() -> Vec<typewright::domain::ts_module::comment::Comment> {
  type Comment = typewright::domain::ts_module::comment::Comment;
  vec![
    Comment::block("the total, in cents"),
    Comment::doc("Adds two numbers.")
      .and_line("")
      .and_line("@returns the sum"),
    Comment::block("closes */ early, </script> and <!-- then --> end"),
    Comment::doc("line one\nline two\u{2028}three").and_line("right-to-left \u{202e}override"),
    Comment::block(""),
    Comment::block("a\\b").and_line("").and_line(" padded "),
  ]
}

#[test]
fn comments_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script and an ES module that hold a comment of every printed shape (before a statement,
  // between two, inside a nested block and after the last one, and between module items) print the pinned
  // bytes, the same in both projections, and are written to the corpus as `comment` and `comment_module`.
  // Justification: a comment is caller text that is not a string literal. The pins show each hostile
  // sequence neutralised; the corpus pair lets oxc read every comment back, decode it, and compare it with
  // the text the model holds, so a dropped, misplaced or wrongly encoded comment fails the digest.
  let mut shapes = comment_shapes().into_iter();
  let mut next = || shapes.next().ok_or("the comment shapes ran out");
  let call = |callee: &str| -> Result<Stmt, Failure> {
    Ok(Stmt::Expression(Expr::call(name(callee)?, vec![])))
  };
  let body = vec![
    Stmt::Comment(next()?),
    call("first")?,
    Stmt::Comment(next()?),
    Stmt::If {
      test: name("ready")?,
      consequent: vec![Stmt::Comment(next()?), call("second")?],
      alternate: Some(vec![Stmt::Comment(next()?)]),
    },
    Stmt::Comment(next()?),
  ];
  let last = next()?;
  let classic = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    body.clone(),
  );
  let artifact = typewright::domain::compile_native::compile_native(&classic);
  let pinned = "(function () {\n  /* the total, in cents */\n  first();\n  /**\n   * Adds two numbers.\n   *\n   * @returns the sum\n   */\n  if (ready) {\n    /* closes *\\/ early, \\u{3c}/script> and \\u{3c}!-- then --\\u{3e} end */\n    second();\n  } else {\n    /**\n     * line one\\nline two\\u{2028}three\n     * right-to-left \\u{202e}override\n     */\n  }\n  /*  */\n})();\n";
  std::assert_eq!(artifact.ts(), pinned);
  std::assert_eq!(artifact.js(), pinned);
  crate::corpus::emit("comment", &classic)?;
  let module = typewright::domain::ts_module::module::TsModule::module(
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    vec![Item::Comment(last), Item::Run(body)],
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert!(
    artifact
      .js()
      .starts_with("/*\n * a\\\\b\n *\n *  padded \n */\n(function () {\n"),
    "{}",
    artifact.js()
  );
  std::assert_eq!(artifact.ts(), artifact.js());
  crate::corpus::emit("comment_module", &module)?;
  Ok(())
}

#[test]
fn comparisons_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script holding `<`, `<=` and `>=` in the shapes where grouping is decided is printed twice
  // (the prints are equal), carries the two shapes TypeScript would read as a call with type arguments in their
  // grouped form, and is written to the corpus as `compare`.
  // Justification: the oracle parses the TypeScript and the JavaScript separately. If the printer left a `<`
  // ungrouped, oxc would read `f(a < b, c > (d = e))` as a generic call in the TypeScript and as two comparisons
  // in the JavaScript, and the digests would differ; this pair is where that shows.
  type Op = typewright::domain::ts_module::binary_op::BinaryOp;
  let bin = Expr::binary;
  let place = |text: &str| -> Result<typewright::domain::ts_module::reference::Reference, Failure> {
    Ok(typewright::domain::ts_module::reference::Reference::Name(
      typewright::domain::js_literal::js_ident::JsIdent::new(text)?.into(),
    ))
  };
  let grouped = Expr::assign(place("d")?, name("e")?);
  let shapes = vec![
    bin(Op::LessThan, name("a")?, name("b")?),
    bin(
      Op::GreaterThan,
      bin(Op::LessThan, name("a")?, name("b")?),
      grouped.clone(),
    ),
    Expr::call(
      name("f")?,
      vec![
        bin(Op::LessThan, name("a")?, name("b")?),
        bin(Op::GreaterThan, name("c")?, grouped),
      ],
    ),
    bin(
      Op::LessThan,
      bin(Op::LessThan, name("a")?, name("b")?),
      name("c")?,
    ),
    bin(
      Op::LessThanOrEqual,
      bin(Op::Add, name("a")?, name("b")?),
      bin(Op::GreaterThanOrEqual, name("c")?, name("d")?),
    ),
    bin(
      Op::GreaterThanOrEqual,
      bin(Op::LessThanOrEqual, name("a")?, name("b")?),
      name("c")?,
    ),
    Expr::conditional(
      bin(Op::LessThan, name("a")?, Expr::number(-1.0)),
      name("c")?,
      name("d")?,
    ),
  ];
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    shapes.into_iter().map(Stmt::Expression).collect(),
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  let pinned = "(function () {\n  (a < b);\n  (a < b) > (d = e);\n  f((a < b), c > (d = e));\n  ((a < b) < c);\n  a + b <= (c >= d);\n  a <= b >= c;\n  (a < -1) ? c : d;\n})();\n";
  std::assert_eq!(artifact.js(), pinned);
  std::assert_eq!(artifact.ts(), pinned);
  crate::corpus::emit("compare", &module)?;
  Ok(())
}

/// `function NAME(left: number, right): number { return left + right; }` and a caller, as the model holds them.
fn adder(
  text: &str,
) -> Result<typewright::domain::ts_module::function_decl::FunctionDecl, Failure> {
  type Binding = typewright::domain::ts_module::binding::Binding;
  let id = typewright::domain::js_literal::js_ident::JsIdent::new;
  let number = typewright::domain::ts_module::types::TsType::Number;
  Ok(
    typewright::domain::ts_module::function_decl::FunctionDecl::new(
      id(text)?,
      vec![
        Binding::typed(id("left")?, number.clone()),
        Binding::untyped(id("right")?),
      ],
      Some(number),
      vec![Stmt::Return(Some(Expr::binary(
        typewright::domain::ts_module::binary_op::BinaryOp::Add,
        name("left")?,
        name("right")?,
      )))],
    ),
  )
}

#[test]
fn function_declarations_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script that calls a declaration BEFORE its line, declares one inside another, and declares
  // one with no parameter and no body; and an ES module that exports one. Both print the pinned bytes, with the
  // annotations in the TypeScript only, and are written to the corpus as `function` and `function_module`.
  // Justification: the oracle erases the TypeScript and compares it with the JavaScript, and reads each
  // declaration back as `(function NAME ...)`: a dropped parameter, a kept annotation or a declaration printed
  // as an expression would differ.
  let id = typewright::domain::js_literal::js_ident::JsIdent::new;
  let inner = typewright::domain::ts_module::function_decl::FunctionDecl::new(
    id("inner")?,
    vec![],
    None,
    vec![],
  );
  let outer = typewright::domain::ts_module::function_decl::FunctionDecl::new(
    id("outer")?,
    vec![],
    Some(typewright::domain::ts_module::types::TsType::Void),
    vec![
      Stmt::Expression(Expr::call(name("inner")?, vec![])),
      Stmt::Function(inner),
    ],
  );
  let body = vec![
    Stmt::Expression(Expr::call(
      name("add")?,
      vec![Expr::number(1.0), Expr::number(2.0)],
    )),
    Stmt::Function(adder("add")?),
    Stmt::Function(outer),
  ];
  let classic = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    body,
  );
  let artifact = typewright::domain::compile_native::compile_native(&classic);
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  add(1, 2);\n  function add(left: number, right): number {\n    return left + right;\n  }\n  function outer(): void {\n    inner();\n    function inner() {}\n  }\n})();\n"
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  add(1, 2);\n  function add(left, right) {\n    return left + right;\n  }\n  function outer() {\n    inner();\n    function inner() {}\n  }\n})();\n"
  );
  crate::corpus::emit("function", &classic)?;
  let module = typewright::domain::ts_module::module::TsModule::module(
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    vec![Item::ExportFunction(adder("sum")?)],
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact.ts(),
    "export function sum(left: number, right): number {\n  return left + right;\n}\n"
  );
  std::assert_eq!(
    artifact.js(),
    "export function sum(left, right) {\n  return left + right;\n}\n"
  );
  crate::corpus::emit("function_module", &module)?;
  Ok(())
}

#[test]
fn async_and_await_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script holding an async declaration, an async arrow that awaits a call, a member of an
  // awaited value and an awaited sum prints the pinned bytes (the return annotation in the TypeScript only);
  // an ES module holding an exported async declaration does too. They are written to the corpus as `async`
  // and `async_module`.
  // Justification: oxc must read `async` and `await` back as the nodes the model holds. A dropped `async`
  // would not parse (`await` is then an error), and a wrongly grouped `await` would digest differently.
  let id = typewright::domain::js_literal::js_ident::JsIdent::new;
  let load = adder("load")?.asynchronous();
  let member = Expr::member(
    Expr::await_of(Expr::call(name("load")?, vec![])),
    typewright::domain::ts_module::member_name::MemberName::new("size")?,
  );
  let sum = Expr::await_of(Expr::binary(
    typewright::domain::ts_module::binary_op::BinaryOp::Add,
    name("a")?,
    name("b")?,
  ));
  let runner = Expr::async_arrow(
    vec![typewright::domain::ts_module::binding::Binding::typed(
      id("n")?,
      typewright::domain::ts_module::types::TsType::Number,
    )],
    None,
    vec![
      Stmt::Expression(Expr::await_of(Expr::call(name("load")?, vec![]))),
      Stmt::Expression(member),
      Stmt::Return(Some(sum)),
    ],
  );
  let classic = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    vec![
      Stmt::Function(load),
      Stmt::Expression(Expr::call(name("run")?, vec![runner])),
    ],
  );
  let artifact = typewright::domain::compile_native::compile_native(&classic);
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  async function load(left: number, right): number {\n    return left + right;\n  }\n  run(async (n: number) => {\n    await load();\n    (await load()).size;\n    return await (a + b);\n  });\n})();\n"
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  async function load(left, right) {\n    return left + right;\n  }\n  run(async (n) => {\n    await load();\n    (await load()).size;\n    return await (a + b);\n  });\n})();\n"
  );
  crate::corpus::emit("async", &classic)?;
  let module = typewright::domain::ts_module::module::TsModule::module(
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    vec![Item::ExportFunction(adder("sum")?.asynchronous())],
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact.js(),
    "export async function sum(left, right) {\n  return left + right;\n}\n"
  );
  crate::corpus::emit("async_module", &module)?;
  Ok(())
}

#[test]
fn a_json_value_is_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a JSON value holding every kind, nested, with keys that are and are not identifiers and a string
  // carrying a script close tag, converts, prints the same bytes twice, and is written to the corpus as `json`.
  // Justification: the conversion builds only existing nodes, so the oracle needs no new word: oxc must read
  // the printed literal back as the object, arrays and scalars the conversion built, in key order.
  let value = serde_json::json!({
    "zeta": [1, -2.5, 9007199254740992_i64, true, null],
    "alpha": {"with space": "</script>", "10": [[]], "nested": {"deep": [{"k": "v"}]}},
    "": false
  });
  let built = typewright::domain::ts_module::json_expr::json_expr(&value)?;
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    vec![Stmt::Expression(Expr::call(name("use")?, vec![built]))],
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  use({ '': false, alpha: { '10': [[]], nested: { deep: [{ k: 'v' }] }, 'with space': '\\u003c/script>' }, zeta: [1, -2.5, 9007199254740992, true, null] });\n})();\n"
  );
  crate::corpus::emit("json", &module)?;
  Ok(())
}

#[test]
fn default_exports_and_the_import_forms_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: an ES module holding a default import, a namespace import and a default export of an object whose
  // member is an async arrow (the shape of a Worker's entry) prints the pinned bytes, the annotation in the
  // TypeScript only; a second module default-exports a plain name. They are written to the corpus as
  // `default_module` and `default_name_module`.
  // Justification: oxc must read each form back as the node the model holds. A default import printed as a
  // named one, or an `export default` printed as `export const`, parses but is a different program.
  type Clause = typewright::domain::ts_module::import_clause::ImportClause;
  let id = typewright::domain::js_literal::js_ident::JsIdent::new;
  let import = |specifier: &str, clause: Clause| Item::Import {
    specifier: specifier.to_string(),
    clause,
  };
  let handler = Expr::async_arrow(
    vec![typewright::domain::ts_module::binding::Binding::typed(
      id("request")?,
      typewright::domain::ts_module::types::TsType::String,
    )],
    None,
    vec![Stmt::Return(Some(Expr::await_of(Expr::call(
      name("respond")?,
      vec![name("request")?, name("tools")?],
    ))))],
  );
  let module = typewright::domain::ts_module::module::TsModule::module(
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    vec![
      import("./respond", Clause::Default(id("respond")?)),
      import("./tools", Clause::Namespace(id("tools")?)),
      Item::ExportDefault(Expr::object(vec![("fetch", handler)])?),
    ],
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact.ts(),
    "import respond from './respond';\nimport * as tools from './tools';\nexport default { fetch: async (request: string) => {\n  return await respond(request, tools);\n} };\n"
  );
  std::assert_eq!(
    artifact.js(),
    "import respond from './respond';\nimport * as tools from './tools';\nexport default { fetch: async (request) => {\n  return await respond(request, tools);\n} };\n"
  );
  crate::corpus::emit("default_module", &module)?;
  let named = typewright::domain::ts_module::module::TsModule::module(
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    vec![
      Item::ExportConst {
        binding: typewright::domain::ts_module::binding::Binding::untyped(id("worker")?),
        init: Expr::number(1.0),
      },
      Item::ExportDefault(name("worker")?),
    ],
  );
  let artifact = typewright::domain::compile_native::compile_native(&named);
  std::assert_eq!(
    artifact.js(),
    "export const worker = 1;\nexport default worker;\n"
  );
  crate::corpus::emit("default_name_module", &named)?;
  Ok(())
}

#[test]
fn templates_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script holding templates with one and several holes, an empty head and tail, a nested
  // template, a hole holding a conditional, and text carrying a backtick, `${`, a backslash, a line feed, a
  // line separator and a script close tag prints the pinned bytes twice, the same in both projections, and is
  // written to the corpus as `template`.
  // Justification: oxc reads back the COOKED text of every part, so the digest agrees only if each escape the
  // encoder wrote decodes to the text the model holds, and each hole sits where the model put it.
  let hostile = "a`b${c\\d\n\u{2028}</script>";
  let shapes = vec![
    Expr::template("Hello, ", name("who")?, "!"),
    Expr::template("", name("a")?, "").and_hole(name("b")?, ""),
    Expr::template(hostile, name("e")?, hostile),
    Expr::template("[", Expr::template("(", name("x")?, ")"), "]").and_hole(
      Expr::conditional(name("p")?, name("q")?, name("r")?),
      " end",
    ),
  ];
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    shapes
      .into_iter()
      .map(|shape| Ok(Stmt::Expression(Expr::call(name("use")?, vec![shape]))))
      .collect::<Result<Vec<Stmt>, Failure>>()?,
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  let pinned = "(function () {\n  use(`Hello, ${who}!`);\n  use(`${a}${b}`);\n  use(`a\\`b\\${c\\\\d\\n\\u2028\\u003c/script>${e}a\\`b\\${c\\\\d\\n\\u2028\\u003c/script>`);\n  use(`[${`(${x})`}]${p ? q : r} end`);\n})();\n";
  std::assert_eq!(artifact.js(), pinned);
  std::assert_eq!(artifact.ts(), pinned);
  crate::corpus::emit("template", &module)?;
  Ok(())
}

#[test]
fn coalesce_is_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script holding `??` alone, chained, and on each side of `||` and `&&` prints the pinned
  // bytes twice and is written to the corpus as `coalesce`.
  // Justification: `a ?? b || c` does not parse, so the oracle's clean parse of this pair is the proof that
  // the printer groups every mix, and its digest that each group holds what the model holds.
  type Op = typewright::domain::ts_module::binary_op::BinaryOp;
  let co = |l: Expr, r: Expr| Expr::binary(Op::Coalesce, l, r);
  let shapes = vec![
    co(co(name("a")?, name("b")?), name("c")?),
    co(Expr::binary(Op::Or, name("a")?, name("b")?), name("c")?),
    Expr::binary(Op::And, name("c")?, co(name("a")?, name("b")?)),
    co(name("a")?, Expr::binary(Op::And, name("b")?, name("c")?)),
  ];
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    shapes.into_iter().map(Stmt::Expression).collect(),
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  a ?? b ?? c;\n  (a || b) ?? c;\n  c && (a ?? b);\n  a ?? (b && c);\n})();\n"
  );
  crate::corpus::emit("coalesce", &module)?;
  Ok(())
}

#[test]
fn optional_chains_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script holding an optional link alone, continued by a member and by a call, under a
  // `??`, as a `new` callee and as the object of an assignment target prints the pinned bytes twice and is
  // written to the corpus as `optional`.
  // Justification: where a chain ends decides what is skipped. The oracle reads `(chain ...)` where oxc ends
  // each chain, so a group the printer added or dropped moves the wrapper and the digests differ.
  let member = typewright::domain::ts_module::member_name::MemberName::new;
  let opt = |object: Expr, text: &str| -> Result<Expr, Failure> {
    Ok(Expr::optional_member(object, member(text)?))
  };
  let place = typewright::domain::ts_module::reference::Reference::Member {
    object: Box::new(opt(name("a")?, "b")?),
    property: member("c")?,
  };
  let shapes = vec![
    opt(name("a")?, "b")?,
    Expr::member(opt(name("a")?, "b")?, member("c")?),
    Expr::call(
      opt(Expr::member(name("a")?, member("b")?), "c")?,
      vec![name("d")?],
    ),
    Expr::binary(
      typewright::domain::ts_module::binary_op::BinaryOp::Coalesce,
      opt(name("a")?, "b")?,
      Expr::string("none"),
    ),
    Expr::construct(opt(name("a")?, "b")?, vec![]),
    Expr::assign(place, name("d")?),
  ];
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    shapes.into_iter().map(Stmt::Expression).collect(),
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  a?.b;\n  a?.b.c;\n  a.b?.c(d);\n  a?.b ?? 'none';\n  new (a?.b)();\n  (a?.b).c = d;\n})();\n"
  );
  crate::corpus::emit("optional", &module)?;
  Ok(())
}

#[test]
fn throw_try_and_the_loops_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script holding a `try` with a `catch` and a `finally` around a `throw`, a `catch` with no
  // parameter, a `for`..`of` that continues and a `while` that breaks prints the pinned bytes twice and is
  // written to the corpus as `control`.
  // Justification: the oracle reads each of these from oxc's own statement nodes, so a printer that dropped a
  // clause, bound another name or swapped the two jumps gives a digest that differs from the model's.
  let ident = typewright::domain::js_literal::js_ident::JsIdent::new;
  let call = |callee: &str| -> Result<Stmt, Failure> {
    Ok(Stmt::Expression(Expr::call(name(callee)?, vec![])))
  };
  let clause =
    |param: Option<&str>| -> Result<typewright::domain::ts_module::try_rest::CatchClause, Failure> {
      Ok(typewright::domain::ts_module::try_rest::CatchClause {
        param: match param {
          Some(text) => Some(ident(text)?.into()),
          None => None,
        },
        body: vec![call("report")?],
      })
    };
  let body = vec![
    Stmt::Try {
      block: vec![Stmt::Throw(name("failure")?)],
      rest: typewright::domain::ts_module::try_rest::TryRest::CatchFinally(
        clause(Some("error"))?,
        vec![call("done")?],
      ),
    },
    Stmt::Try {
      block: vec![call("refresh")?],
      rest: typewright::domain::ts_module::try_rest::TryRest::Catch(clause(None)?),
    },
    Stmt::Try {
      block: vec![call("refresh")?],
      rest: typewright::domain::ts_module::try_rest::TryRest::Finally(vec![call("done")?]),
    },
    Stmt::ForOf {
      item: ident("item")?.into(),
      iterable: name("items")?,
      body: vec![Stmt::Continue],
    },
    Stmt::While {
      test: name("ready")?,
      body: vec![call("refresh")?, Stmt::Break],
    },
  ];
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    body,
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  try {\n    throw failure;\n  } catch (error) {\n    report();\n  } finally {\n    done();\n  }\n  try {\n    refresh();\n  } catch {\n    report();\n  }\n  try {\n    refresh();\n  } finally {\n    done();\n  }\n  for (const item of items) {\n    continue;\n  }\n  while (ready) {\n    refresh();\n    break;\n  }\n})();\n"
  );
  crate::corpus::emit("control", &module)?;
  Ok(())
}

#[test]
fn the_container_types_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script of `let` declarations annotated with `undefined`, `unknown`, an array, an array of
  // a union, a union with an array, a promise of a promise and a record of arrays prints the pinned TypeScript,
  // erases to bare `let`s, and is written to the corpus as `types`.
  // Justification: the oracle reads each type from oxc's own type nodes. A printer that dropped the group
  // around a union element would print `string | null[]`, which is another type and another digest.
  type Ty = typewright::domain::ts_module::types::TsType;
  let declare = |text: &str, ty: Ty| -> Result<Stmt, Failure> {
    Ok(Stmt::Let {
      binding: typewright::domain::ts_module::binding::Binding::typed(
        typewright::domain::js_literal::js_ident::JsIdent::new(text)?,
        ty,
      ),
      init: None,
    })
  };
  let body = vec![
    declare("a", Ty::Undefined)?,
    declare("b", Ty::Unknown)?,
    declare("c", Ty::array(Ty::String))?,
    declare("d", Ty::array(Ty::String.or_null()))?,
    declare("e", Ty::array(Ty::String).or_null())?,
    declare("f", Ty::promise(Ty::promise(Ty::Void)))?,
    declare("g", Ty::record(Ty::array(Ty::Number)))?,
  ];
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    body,
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  let a: undefined;\n  let b: unknown;\n  let c: string[];\n  let d: (string | null)[];\n  let e: string[] | null;\n  let f: Promise< Promise< void>>;\n  let g: Record< string, number[]>;\n})();\n"
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  let a;\n  let b;\n  let c;\n  let d;\n  let e;\n  let f;\n  let g;\n})();\n"
  );
  crate::corpus::emit("types", &module)?;
  Ok(())
}

#[test]
fn computed_members_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script reading a string key and an integer key, calling through an index, indexing inside an
  // optional chain, and assigning to an index and to an index whose object is a chain prints the pinned bytes
  // twice and is written to the corpus as `index`.
  // Justification: the oracle reads each computed member from oxc's own node, with its key's kind; a printer that
  // wrote `a.b` for `a['b-c']`, dropped the group around a chain, or quoted an integer key gives another digest.
  let key = typewright::domain::ts_module::index_key::IndexKey::string;
  let position = typewright::domain::ts_module::index_key::IndexKey::position;
  let chain = || -> Result<Expr, Failure> {
    Ok(Expr::optional_member(
      name("a")?,
      typewright::domain::ts_module::member_name::MemberName::new("b")?,
    ))
  };
  let shapes = vec![
    Expr::index(name("a")?, key("data-id")?),
    Expr::index(name("items")?, position(0)),
    Expr::call(Expr::index(name("on")?, key("load-end")?), vec![name("d")?]),
    Expr::index(chain()?, key("c-d")?),
    Expr::assign(
      typewright::domain::ts_module::reference::Reference::index(name("a")?, key("data-id")?),
      name("d")?,
    ),
    Expr::assign(
      typewright::domain::ts_module::reference::Reference::index(chain()?, position(2)),
      name("d")?,
    ),
  ];
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    shapes.into_iter().map(Stmt::Expression).collect(),
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  a['data-id'];\n  items[0];\n  on['load-end'](d);\n  a?.b['c-d'];\n  a['data-id'] = d;\n  (a?.b)[2] = d;\n})();\n"
  );
  crate::corpus::emit("index", &module)?;
  Ok(())
}

#[test]
fn negation_power_and_in_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script of negations (of a name, a number, a negative number and a negation), powers nested
  // both ways, a negation and a negative number on each side of `**`, a product under `**`, and `in` alone and
  // under `!` prints the pinned bytes twice and is written to the corpus as `power`.
  // Justification: the oracle reads each from oxc's tree, where `- -1` is a negation and `-1` a number, and where a
  // dropped group around `(a ** b) ** c` or `(-a) ** b` is another tree or a SyntaxError.
  type BinaryOp = typewright::domain::ts_module::binary_op::BinaryOp;
  let pow = |left: Expr, right: Expr| Expr::binary(BinaryOp::Exponent, left, right);
  let shapes = vec![
    Expr::negate(name("a")?),
    Expr::negate(Expr::number(1.0)),
    Expr::negate(Expr::number(-1.0)),
    Expr::negate(Expr::negate(name("a")?)),
    Expr::negate(Expr::number(f64::NAN)),
    Expr::negate(Expr::number(f64::INFINITY)),
    Expr::binary(BinaryOp::Subtract, name("a")?, Expr::negate(name("b")?)),
    pow(name("a")?, pow(name("b")?, name("c")?)),
    pow(pow(name("a")?, name("b")?), name("c")?),
    pow(Expr::negate(name("a")?), name("b")?),
    pow(Expr::number(-2.0), name("b")?),
    pow(name("a")?, Expr::negate(name("b")?)),
    pow(
      Expr::binary(BinaryOp::Multiply, name("a")?, name("b")?),
      name("c")?,
    ),
    Expr::binary(BinaryOp::In, Expr::string("k"), name("o")?),
    Expr::logical_not(Expr::binary(BinaryOp::In, Expr::string("k"), name("o")?)),
  ];
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    shapes.into_iter().map(Stmt::Expression).collect(),
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  -a;\n  -1;\n  - -1;\n  - -a;\n  -NaN;\n  -Infinity;\n  a - -b;\n  a ** b ** c;\n  (a ** b) ** c;\n  (-a) ** b;\n  (-2) ** b;\n  a ** -b;\n  (a * b) ** c;\n  'k' in o;\n  !('k' in o);\n})();\n"
  );
  crate::corpus::emit("power", &module)?;
  Ok(())
}

#[test]
fn any_function_and_object_types_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script declaring `let`s typed `any`, a two-parameter function type, a function type in a
  // union, an object type with required, optional and function-typed members and an array of object types, and an
  // arrow whose return type is a function type, prints the pinned JavaScript and TypeScript and is written to the
  // corpus as `fntypes`.
  // Justification: oxc reads each type back, so a function type left bare in a union (another type), a dropped
  // `?` or a return type the parser ends early gives a digest that differs from the model's; every type is gone
  // from the JavaScript, which the erasure check compares with oxc's own strip.
  type Ty = typewright::domain::ts_module::types::TsType;
  let ident = typewright::domain::js_literal::js_ident::JsIdent::new;
  let member = typewright::domain::ts_module::member_name::MemberName::new;
  let required = typewright::domain::ts_module::type_member::TypeMember::required;
  let declare = |text: &str, ty: Ty| -> Result<Stmt, Failure> {
    Ok(Stmt::Let {
      binding: typewright::domain::ts_module::binding::Binding::typed(ident(text)?, ty),
      init: None,
    })
  };
  let callback = || Ty::function(vec![], Ty::Void);
  let body = vec![
    declare("a", Ty::Any)?,
    declare(
      "b",
      Ty::function(
        vec![(ident("x")?, Ty::String), (ident("y")?, Ty::Number)],
        Ty::Boolean,
      ),
    )?,
    declare("c", callback().or_null())?,
    declare(
      "d",
      Ty::object(vec![
        required(member("id")?, Ty::String),
        typewright::domain::ts_module::type_member::TypeMember::optional(
          member("label")?,
          Ty::String,
        ),
        required(member("onDone")?, callback()),
      ]),
    )?,
    declare(
      "e",
      Ty::array(Ty::object(vec![required(member("a")?, Ty::String)])),
    )?,
    Stmt::Const {
      binding: typewright::domain::ts_module::binding::Binding::untyped(ident("f")?),
      init: Expr::arrow(
        vec![],
        Some(callback()),
        vec![Stmt::Return(Some(Expr::arrow(vec![], None, vec![])))],
      ),
    },
  ];
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    body,
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  let a;\n  let b;\n  let c;\n  let d;\n  let e;\n  const f = () => {\n    return () => {};\n  };\n})();\n"
  );
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  let a: any;\n  let b: (x: string, y: number) => boolean;\n  let c: (() => void) | null;\n  let d: { id: string; label?: string; onDone: () => void };\n  let e: { a: string }[];\n  const f = (): (() => void) => {\n    return () => {};\n  };\n})();\n"
  );
  crate::corpus::emit("fntypes", &module)?;
  Ok(())
}

#[test]
fn assertions_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script of assertions: of a name, under a member, of a sum under a product, of a comparison,
  // of an optional chain under a member, of an object literal at a statement head, and as an initializer,
  // prints the pinned JavaScript and TypeScript and is written to the corpus as `assert`.
  // Justification: the erasure check compares the JavaScript with oxc's own strip of the TypeScript, so a
  // JavaScript that lost a group the assertion's parentheses held (`(a + b) * 2` printed `a + b * 2`) is
  // another program; the digest reads `(as ..)` back from oxc's TSAsExpression.
  type Ty = typewright::domain::ts_module::types::TsType;
  let member = typewright::domain::ts_module::member_name::MemberName::new;
  let assert = Expr::as_type;
  let body = vec![
    Stmt::Expression(assert(name("a")?, Ty::String)),
    Stmt::Expression(Expr::member(
      assert(
        name("a")?,
        Ty::Dom(typewright::domain::ts_module::dom_interface::DomInterface::HtmlElement),
      ),
      member("b")?,
    )),
    Stmt::Expression(Expr::binary(
      typewright::domain::ts_module::binary_op::BinaryOp::Multiply,
      assert(
        Expr::binary(
          typewright::domain::ts_module::binary_op::BinaryOp::Add,
          name("a")?,
          name("b")?,
        ),
        Ty::Number,
      ),
      Expr::number(2.0),
    )),
    Stmt::Expression(assert(
      Expr::binary(
        typewright::domain::ts_module::binary_op::BinaryOp::GreaterThan,
        name("a")?,
        name("b")?,
      ),
      Ty::Boolean,
    )),
    Stmt::Expression(Expr::member(
      assert(Expr::optional_member(name("a")?, member("b")?), Ty::String),
      member("c")?,
    )),
    Stmt::Expression(assert(Expr::object(vec![])?, Ty::record(Ty::Number))),
    Stmt::Const {
      binding: typewright::domain::ts_module::binding::Binding::untyped(
        typewright::domain::js_literal::js_ident::JsIdent::new("v")?,
      ),
      init: assert(name("a")?, Ty::Unknown),
    },
  ];
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    body,
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  (a);\n  (a).b;\n  (a + b) * 2;\n  ((a > b));\n  (a?.b).c;\n  ({});\n  const v = (a);\n})();\n"
  );
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  (a as string);\n  (a as HTMLElement).b;\n  (a + b as number) * 2;\n  ((a > b) as boolean);\n  (a?.b as string).c;\n  ({} as Record< string, number>);\n  const v = (a as unknown);\n})();\n"
  );
  crate::corpus::emit("assert", &module)?;
  Ok(())
}

#[test]
fn classes_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script declaring a base class with a typed static field, a typed field with no value, a
  // field with one, a constructor, a method that reads and writes `this` and a static async method; a derived
  // class whose constructor calls `super(start, 'x')` first; a class whose instance and static members are each
  // named `static`, `get` and `async`; an empty class; and two derived classes with no body, one whose base is grouped. It prints the
  // pinned bytes twice and is written to the corpus as `class`.
  // Justification: oxc reads each class back, so a member printed in another order, a field run into the next
  // member, a `super` call not first, or a base read as part of a looser expression gives a digest that differs
  // from the model's; every annotation is gone from the JavaScript, which the erasure check compares with oxc's
  // own strip, and a member named like a modifier reads as a name only because of what follows it.
  type Ty = typewright::domain::ts_module::types::TsType;
  type Field = typewright::domain::ts_module::class_field::ClassField;
  type Method = typewright::domain::ts_module::class_method::ClassMethod;
  let ident = typewright::domain::js_literal::js_ident::JsIdent::new;
  let member = typewright::domain::ts_module::member_name::MemberName::new;
  let this = |text: &str| -> Result<typewright::domain::ts_module::reference::Reference, Failure> {
    Ok(typewright::domain::ts_module::reference::Reference::member(
      Expr::This,
      member(text)?,
    ))
  };
  let field =
    |text: &str, is_static: bool, ty: Option<Ty>, init: Option<Expr>| -> Result<Field, Failure> {
      Ok(Field {
        name: member(text)?,
        is_static,
        ty,
        init,
      })
    };
  let method = |text: &str, is_static: bool, is_async: bool| -> Result<Method, Failure> {
    Ok(Method {
      name: member(text)?,
      is_static,
      is_async,
      params: vec![],
      returns: None,
      body: vec![],
    })
  };
  let class =
    |text: &str,
     extends: Option<Expr>,
     fields: Vec<Field>,
     constructor: Option<typewright::domain::ts_module::class_constructor::ClassConstructor>,
     methods: Vec<Method>|
     -> Result<Stmt, Failure> {
      Ok(Stmt::Class(
        typewright::domain::ts_module::class_decl::ClassDecl::new(
          ident(text)?,
          extends,
          fields,
          constructor,
          methods,
        )?,
      ))
    };
  let count = || -> Result<Expr, Failure> { Ok(Expr::Reference(this("count")?)) };
  let counter = class(
    "Counter",
    None,
    vec![
      field("made", true, Some(Ty::Number), Some(Expr::number(0.0)))?,
      field("count", false, Some(Ty::Number), None)?,
      field("label", false, None, Some(Expr::string("c")))?,
    ],
    Some(
      typewright::domain::ts_module::class_constructor::ClassConstructor {
        params: vec![typewright::domain::ts_module::binding::Binding::typed(
          ident("start")?,
          Ty::Number,
        )],
        super_args: None,
        body: vec![Stmt::Expression(Expr::assign(
          this("count")?,
          name("start")?,
        ))],
      },
    ),
    vec![
      Method {
        name: member("step")?,
        is_static: false,
        is_async: false,
        params: vec![typewright::domain::ts_module::binding::Binding::typed(
          ident("by")?,
          Ty::Number,
        )],
        returns: Some(Ty::Number),
        body: vec![
          Stmt::Expression(Expr::assign(
            this("count")?,
            Expr::binary(
              typewright::domain::ts_module::binary_op::BinaryOp::Add,
              count()?,
              name("by")?,
            ),
          )),
          Stmt::Return(Some(count()?)),
        ],
      },
      method("load", true, true)?,
    ],
  )?;
  let named = class(
    "Named",
    Some(name("Counter")?),
    vec![],
    Some(
      typewright::domain::ts_module::class_constructor::ClassConstructor {
        params: vec![typewright::domain::ts_module::binding::Binding::untyped(
          ident("start")?,
        )],
        super_args: Some(vec![name("start")?, Expr::string("x")]),
        body: vec![Stmt::Expression(Expr::assign(
          this("label")?,
          Expr::string("n"),
        ))],
      },
    ),
    vec![],
  )?;
  let odd = class(
    "Odd",
    None,
    vec![
      field("static", false, None, None)?,
      field("get", false, None, Some(Expr::number(1.0)))?,
      field("static", true, None, Some(Expr::number(2.0)))?,
    ],
    None,
    vec![
      method("async", false, false)?,
      method("get", true, false)?,
      method("async", true, true)?,
    ],
  )?;
  let either = Expr::binary(
    typewright::domain::ts_module::binary_op::BinaryOp::Or,
    name("a")?,
    name("b")?,
  );
  let body = vec![
    counter,
    named,
    odd,
    class("Empty", None, vec![], None, vec![])?,
    class("Late", Some(either), vec![], None, vec![])?,
    class(
      "Made",
      Some(Expr::call(name("make")?, vec![])),
      vec![],
      None,
      vec![],
    )?,
  ];
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    body,
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  class Counter {\n    static made = 0;\n    count;\n    label = 'c';\n    constructor(start) {\n      this.count = start;\n    }\n    step(by) {\n      this.count = this.count + by;\n      return this.count;\n    }\n    static async load() {}\n  }\n  class Named extends Counter {\n    constructor(start) {\n      super(start, 'x');\n      this.label = 'n';\n    }\n  }\n  class Odd {\n    static;\n    get = 1;\n    static static = 2;\n    async() {}\n    static get() {}\n    static async async() {}\n  }\n  class Empty {}\n  class Late extends (a || b) {}\n  class Made extends make() {}\n})();\n"
  );
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  class Counter {\n    static made: number = 0;\n    count: number;\n    label = 'c';\n    constructor(start: number) {\n      this.count = start;\n    }\n    step(by: number): number {\n      this.count = this.count + by;\n      return this.count;\n    }\n    static async load() {}\n  }\n  class Named extends Counter {\n    constructor(start) {\n      super(start, 'x');\n      this.label = 'n';\n    }\n  }\n  class Odd {\n    static;\n    get = 1;\n    static static = 2;\n    async() {}\n    static get() {}\n    static async async() {}\n  }\n  class Empty {}\n  class Late extends (a || b) {}\n  class Made extends make() {}\n})();\n"
  );
  crate::corpus::emit("class", &module)?;
  Ok(())
}

#[test]
fn node_list_types_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script declaring `let`s typed `NodeListOf<HTMLElement>`, `NodeListOf<Element> | null` and
  // `NodeListOf<HTMLInputElement>[]` prints the pinned bytes twice and is written to the corpus as `nodelist`.
  // Justification: oxc reads each type back, so a printer that wrote another container or another interface gives
  // a digest that differs from the model's; every type is gone from the JavaScript, which the erasure check
  // compares with oxc's own strip.
  type Ty = typewright::domain::ts_module::types::TsType;
  type Dom = typewright::domain::ts_module::dom_interface::DomInterface;
  let ident = typewright::domain::js_literal::js_ident::JsIdent::new;
  let list = |interface| -> Result<Ty, Failure> {
    Ok(Ty::node_list(
      typewright::domain::ts_module::node_interface::NodeInterface::new(interface)?,
    ))
  };
  let declare = |text: &str, ty: Ty| -> Result<Stmt, Failure> {
    Ok(Stmt::Let {
      binding: typewright::domain::ts_module::binding::Binding::typed(ident(text)?, ty),
      init: None,
    })
  };
  let body = vec![
    declare("a", list(Dom::HtmlElement)?)?,
    declare("b", list(Dom::Element)?.or_null())?,
    declare("c", Ty::array(list(Dom::HtmlInputElement)?))?,
  ];
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    body,
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  let a;\n  let b;\n  let c;\n})();\n"
  );
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  let a: NodeListOf< HTMLElement>;\n  let b: NodeListOf< Element> | null;\n  let c: NodeListOf< HTMLInputElement>[];\n})();\n"
  );
  crate::corpus::emit("nodelist", &module)?;
  Ok(())
}

#[test]
fn named_and_generic_types_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script declaring `let`s typed `Point`, `Point | null`, `Point[]`, `Map<string, Point>` and a
  // generic holding a union, a function type and another generic prints the pinned bytes twice and is written to the
  // corpus as `named`.
  // Justification: oxc reads each type back, so a printer that dropped a name, reordered the arguments or lost one
  // gives a digest that differs from the model's; every type is gone from the JavaScript, which the erasure check
  // compares with oxc's own strip.
  type Ty = typewright::domain::ts_module::types::TsType;
  let ident = typewright::domain::js_literal::js_ident::JsIdent::new;
  let name = |text: &str| -> Result<typewright::domain::ts_module::type_name::TypeName, Failure> {
    Ok(typewright::domain::ts_module::type_name::TypeName::new(
      ident(text)?,
    )?)
  };
  let generic = |text: &str, arguments: Vec<Ty>| -> Result<Ty, Failure> {
    Ok(Ty::Generic(
      typewright::domain::ts_module::generic_type::GenericType::new(name(text)?, arguments)?,
    ))
  };
  let declare = |text: &str, ty: Ty| -> Result<Stmt, Failure> {
    Ok(Stmt::Let {
      binding: typewright::domain::ts_module::binding::Binding::typed(ident(text)?, ty),
      init: None,
    })
  };
  let point = Ty::Named(name("Point")?);
  let map = generic("Map", vec![Ty::String, point.clone()])?;
  let body = vec![
    declare("a", point.clone())?,
    declare("b", point.clone().or_null())?,
    declare("c", Ty::array(point))?,
    declare("d", map.clone())?,
    declare(
      "e",
      generic(
        "Box",
        vec![
          Ty::String.or_null(),
          Ty::function(Vec::new(), Ty::Void),
          map,
        ],
      )?,
    )?,
  ];
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    body,
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  let a;\n  let b;\n  let c;\n  let d;\n  let e;\n})();\n"
  );
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  let a: Point;\n  let b: Point | null;\n  let c: Point[];\n  let d: Map< string, Point>;\n  let e: Box< string | null, () => void, Map< string, Point>>;\n})();\n"
  );
  crate::corpus::emit("named", &module)?;
  Ok(())
}

#[test]
fn an_exported_class_is_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: an ES module exporting a class that extends `Base` with a typed field and a constructor that calls
  // `super(start)`, then an empty exported class, prints the pinned bytes twice and is written to the corpus as
  // `class_module`.
  // Justification: oxc parses the module and reads each `export class` back, so a printer that dropped the
  // `export`, or printed the class differently at module level than inside a script, gives a digest that differs
  // from the model's; the annotation is gone from the JavaScript, which the erasure check compares with oxc's own
  // strip.
  let ident = typewright::domain::js_literal::js_ident::JsIdent::new;
  let counter = typewright::domain::ts_module::class_decl::ClassDecl::new(
    ident("Counter")?,
    Some(name("Base")?),
    vec![typewright::domain::ts_module::class_field::ClassField {
      name: typewright::domain::ts_module::member_name::MemberName::new("count")?,
      is_static: false,
      ty: Some(typewright::domain::ts_module::types::TsType::Number),
      init: Some(Expr::number(0.0)),
    }],
    Some(
      typewright::domain::ts_module::class_constructor::ClassConstructor {
        params: vec![typewright::domain::ts_module::binding::Binding::untyped(
          ident("start")?,
        )],
        super_args: Some(vec![name("start")?]),
        body: vec![],
      },
    ),
    vec![],
  )?;
  let empty = typewright::domain::ts_module::class_decl::ClassDecl::new(
    ident("Empty")?,
    None,
    vec![],
    None,
    vec![],
  )?;
  let module = typewright::domain::ts_module::module::TsModule::module(
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    vec![Item::ExportClass(counter), Item::ExportClass(empty)],
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  std::assert_eq!(
    artifact.ts(),
    "export class Counter extends Base {\n  count: number = 0;\n  constructor(start) {\n    super(start);\n  }\n}\nexport class Empty {}\n"
  );
  std::assert_eq!(
    artifact.js(),
    "export class Counter extends Base {\n  count = 0;\n  constructor(start) {\n    super(start);\n  }\n}\nexport class Empty {}\n"
  );
  crate::corpus::emit("class_module", &module)?;
  Ok(())
}

#[test]
fn destructurings_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script with an object pattern (a short property, a rename, a default, a nested object, a
  // reserved-word key and a rest), an array pattern (a hole, a default, a nested array and object, a rest), an
  // annotated object pattern, an array pattern with a leading hole, and an empty object and array pattern prints the
  // pinned bytes twice and is written to the corpus as `destructuring`.
  // Justification: oxc reads each pattern back, so a printer that dropped a hole, a rename, a default or a rest, or
  // wrote a property in the wrong form, gives a digest that differs from the model's; the annotation is gone from
  // the JavaScript, which the erasure check compares with oxc's own strip.
  type Pattern = typewright::domain::ts_module::pattern::Pattern;
  let ident = typewright::domain::js_literal::js_ident::JsIdent::new;
  let name = |text: &str| -> Result<Pattern, Failure> { Ok(Pattern::Name(ident(text)?.into())) };
  let property =
    |key: &str,
     value: Pattern,
     default: Option<Expr>|
     -> Result<typewright::domain::ts_module::pattern_property::PatternProperty, Failure> {
      Ok(
        typewright::domain::ts_module::pattern_property::PatternProperty {
          key: typewright::domain::ts_module::member_name::MemberName::new(key)?,
          value,
          default,
        },
      )
    };
  let element = |value: Pattern, default: Option<Expr>| {
    Some(typewright::domain::ts_module::pattern_element::PatternElement { value, default })
  };
  let checked = |pattern: Pattern| -> Result<
    typewright::domain::ts_module::destructuring::Destructuring,
    Failure,
  > {
    Ok(typewright::domain::ts_module::destructuring::Destructuring::new(pattern)?)
  };
  let read = |text: &str| -> Result<Expr, Failure> { Ok(Expr::ident(ident(text)?)) };
  let object = checked(Pattern::Object {
    properties: vec![
      property("a", name("a")?, None)?,
      property("b", name("c")?, None)?,
      property("d", name("d")?, Some(Expr::number(1.0)))?,
      property(
        "e",
        Pattern::Object {
          properties: vec![property("f", name("f")?, None)?],
          rest: None,
        },
        None,
      )?,
      property("default", name("g")?, None)?,
    ],
    rest: Some(ident("rest")?.into()),
  })?;
  let array = checked(Pattern::Array {
    elements: vec![
      element(name("h")?, None),
      None,
      element(name("i")?, Some(Expr::number(2.0))),
      element(
        Pattern::Array {
          elements: vec![element(name("j")?, None)],
          rest: None,
        },
        None,
      ),
      element(
        Pattern::Object {
          properties: vec![property("k", name("k")?, None)?],
          rest: None,
        },
        None,
      ),
    ],
    rest: Some(ident("more")?.into()),
  })?;
  let annotated = checked(Pattern::Object {
    properties: vec![property("l", name("l")?, None)?],
    rest: None,
  })?;
  let leading = checked(Pattern::Array {
    elements: vec![None, element(name("m")?, None)],
    rest: None,
  })?;
  let empty_object = checked(Pattern::Object {
    properties: vec![],
    rest: None,
  })?;
  let empty_array = checked(Pattern::Array {
    elements: vec![],
    rest: None,
  })?;
  let body = vec![
    Stmt::ConstPattern {
      pattern: object,
      annotation: None,
      init: read("source")?,
    },
    Stmt::LetPattern {
      pattern: array,
      annotation: None,
      init: read("list")?,
    },
    Stmt::ConstPattern {
      pattern: annotated,
      annotation: Some(typewright::domain::ts_module::types::TsType::object(vec![
        typewright::domain::ts_module::type_member::TypeMember {
          name: typewright::domain::ts_module::member_name::MemberName::new("l")?,
          optional: false,
          ty: typewright::domain::ts_module::types::TsType::String,
        },
      ])),
      init: read("typed")?,
    },
    Stmt::LetPattern {
      pattern: leading,
      annotation: None,
      init: read("pair")?,
    },
    Stmt::ConstPattern {
      pattern: empty_object,
      annotation: None,
      init: read("empty")?,
    },
    Stmt::ConstPattern {
      pattern: empty_array,
      annotation: None,
      init: read("none")?,
    },
  ];
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    body,
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  const { a, b: c, d = 1, e: { f }, default: g, ...rest } = source;\n  let [h, , i = 2, [j], { k }, ...more] = list;\n  const { l }: { l: string } = typed;\n  let [, m] = pair;\n  const {} = empty;\n  const [] = none;\n})();\n"
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  const { a, b: c, d = 1, e: { f }, default: g, ...rest } = source;\n  let [h, , i = 2, [j], { k }, ...more] = list;\n  const { l } = typed;\n  let [, m] = pair;\n  const {} = empty;\n  const [] = none;\n})();\n"
  );
  crate::corpus::emit("destructuring", &module)?;
  Ok(())
}

#[test]
fn type_imports_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a module with a type import (one name renamed), a value import, an empty type import and an export typed
  // by the imported name; and a module with a type import before a run. Each prints the pinned bytes twice and is
  // written to the corpus, as `import_type` and `import_type_run`.
  // Justification: oxc reads the type import back with its kind, so a printer that dropped `type` gives a value
  // import the digest tells apart; oxc's own strip drops every type import and ends a file left with no import or
  // export with `export {};`, which the erasure check compares with the printer's JavaScript.
  let ident = typewright::domain::js_literal::js_ident::JsIdent::new;
  let import_name = |imported: &str,
                     local: &str|
   -> Result<typewright::domain::ts_module::import_name::ImportName, Failure> {
    Ok(typewright::domain::ts_module::import_name::ImportName::new(
      ident(imported)?,
      ident(local)?,
    ))
  };
  let point = || -> Result<typewright::domain::ts_module::types::TsType, Failure> {
    Ok(typewright::domain::ts_module::types::TsType::Named(
      typewright::domain::ts_module::type_name::TypeName::new(ident("Point")?)?,
    ))
  };
  let module = typewright::domain::ts_module::module::TsModule::module(
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    vec![
      Item::ImportType {
        specifier: String::from("./geometry"),
        names: vec![
          import_name("Point", "Point")?,
          import_name("Shape", "Form")?,
        ],
      },
      Item::Import {
        specifier: String::from("./geometry"),
        clause: typewright::domain::ts_module::import_clause::ImportClause::Named(vec![
          import_name("make", "make")?,
        ]),
      },
      Item::ImportType {
        specifier: String::from("./empty"),
        names: vec![],
      },
      Item::ExportConst {
        binding: typewright::domain::ts_module::binding::Binding::typed(ident("origin")?, point()?),
        init: Expr::call(Expr::ident(ident("make")?), vec![]),
      },
    ],
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  std::assert_eq!(
    artifact.ts(),
    "import type { Point, Shape as Form } from './geometry';\nimport { make } from './geometry';\nimport type {} from './empty';\nexport const origin: Point = make();\n"
  );
  std::assert_eq!(
    artifact.js(),
    "import { make } from './geometry';\nexport const origin = make();\n"
  );
  crate::corpus::emit("import_type", &module)?;
  let run = typewright::domain::ts_module::module::TsModule::module(
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    vec![
      Item::ImportType {
        specifier: String::from("./geometry"),
        names: vec![import_name("Point", "Point")?],
      },
      Item::Run(vec![Stmt::Let {
        binding: typewright::domain::ts_module::binding::Binding::typed(ident("p")?, point()?),
        init: None,
      }]),
    ],
  );
  let artifact = typewright::domain::compile_native::compile_native(&run);
  std::assert_eq!(
    artifact.ts(),
    "import type { Point } from './geometry';\n(function () {\n  let p: Point;\n})();\n"
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  let p;\n})();\nexport {};\n"
  );
  crate::corpus::emit("import_type_run", &run)?;
  Ok(())
}

#[test]
fn type_declarations_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a module exporting an interface (a function-typed member, an optional member, a generic member), a type
  // alias and a constant annotated with the alias; and a module exporting only an empty interface and a type alias.
  // Each prints the pinned bytes and is written to the corpus, as `type_declarations` and `type_declarations_only`.
  // Justification: the owner's rulings "Both" (interface and type alias) and "Next, after keyed record". oxc reads both
  // declarations back, so a printer that dropped a member, an `export` or a `?` gives a tree the digest tells apart;
  // oxc's own strip drops both, and ends a file left with no import or export with `export {};`, which the erasure
  // check compares with the printer's JavaScript.
  let ident = typewright::domain::js_literal::js_ident::JsIdent::new;
  let member = typewright::domain::ts_module::member_name::MemberName::new;
  let type_name =
    |text: &str| -> Result<typewright::domain::ts_module::type_name::TypeName, Failure> {
      Ok(typewright::domain::ts_module::type_name::TypeName::new(
        ident(text)?,
      )?)
    };
  let port = typewright::domain::ts_module::interface_decl::InterfaceDecl::new(
    type_name("WorkflowPort")?,
    vec![
      typewright::domain::ts_module::type_member::TypeMember::required(
        member("run")?,
        typewright::domain::ts_module::types::TsType::function(
          vec![(
            ident("workflow")?,
            typewright::domain::ts_module::types::TsType::String,
          )],
          typewright::domain::ts_module::types::TsType::Void,
        ),
      ),
      typewright::domain::ts_module::type_member::TypeMember::optional(
        member("name")?,
        typewright::domain::ts_module::types::TsType::String,
      ),
      typewright::domain::ts_module::type_member::TypeMember::required(
        member("scores")?,
        typewright::domain::ts_module::types::TsType::array(
          typewright::domain::ts_module::types::TsType::Number,
        ),
      ),
    ],
  )?;
  let id = typewright::domain::ts_module::type_alias_decl::TypeAliasDecl::new(
    type_name("Id")?,
    typewright::domain::ts_module::types::TsType::String,
  );
  let module = typewright::domain::ts_module::module::TsModule::module(
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    vec![
      Item::ExportInterface(port),
      Item::ExportTypeAlias(id.clone()),
      Item::ExportConst {
        binding: typewright::domain::ts_module::binding::Binding::typed(
          ident("first")?,
          typewright::domain::ts_module::types::TsType::Named(type_name("Id")?),
        ),
        init: Expr::string("a"),
      },
    ],
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact.ts(),
    "export interface WorkflowPort {\n  run: (workflow: string) => void;\n  name?: string;\n  scores: number[];\n}\nexport type Id = string;\nexport const first: Id = 'a';\n"
  );
  std::assert_eq!(artifact.js(), "export const first = 'a';\n");
  crate::corpus::emit("type_declarations", &module)?;
  let only = typewright::domain::ts_module::module::TsModule::module(
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    vec![
      Item::ExportInterface(
        typewright::domain::ts_module::interface_decl::InterfaceDecl::new(
          type_name("Empty")?,
          vec![],
        )?,
      ),
      Item::ExportTypeAlias(id),
    ],
  );
  let artifact = typewright::domain::compile_native::compile_native(&only);
  std::assert_eq!(
    artifact.ts(),
    "export interface Empty {}\nexport type Id = string;\n"
  );
  std::assert_eq!(artifact.js(), "export {};\n");
  crate::corpus::emit("type_declarations_only", &only)?;
  Ok(())
}

#[test]
fn literal_types_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a module exporting a closed refusal set (a union of string literal types), a result as a tagged union
  // (object types tagged `ok: true` and `ok: false`) and a string literal type holding a quote and `</script>`
  // prints the pinned TypeScript, erases to `export {};` and is written to the corpus as `literal_types`.
  // Justification: the a consumer lane's ports return `Result<Outcome, Refusal>` with a closed refusal enum, which
  // TypeScript spells this way. oxc reads each literal back, so a printer that dropped a tag, wrote `true` as
  // `boolean` or wrote the hazardous text raw gives a tree the digest tells apart.
  let ident = typewright::domain::js_literal::js_ident::JsIdent::new;
  let member = typewright::domain::ts_module::member_name::MemberName::new;
  let type_name =
    |text: &str| -> Result<typewright::domain::ts_module::type_name::TypeName, Failure> {
      Ok(typewright::domain::ts_module::type_name::TypeName::new(
        ident(text)?,
      )?)
    };
  let literal =
    |text: &str| typewright::domain::ts_module::types::TsType::StringLiteral(String::from(text));
  let tagged = |ok: bool,
                name: &str,
                ty: typewright::domain::ts_module::types::TsType|
   -> Result<typewright::domain::ts_module::types::TsType, Failure> {
    Ok(typewright::domain::ts_module::types::TsType::object(vec![
      typewright::domain::ts_module::type_member::TypeMember::required(
        member("ok")?,
        typewright::domain::ts_module::types::TsType::BooleanLiteral(ok),
      ),
      typewright::domain::ts_module::type_member::TypeMember::required(member(name)?, ty),
    ]))
  };
  let module = typewright::domain::ts_module::module::TsModule::module(
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    vec![
      Item::ExportTypeAlias(
        typewright::domain::ts_module::type_alias_decl::TypeAliasDecl::new(
          type_name("WorkflowRefusal")?,
          typewright::domain::ts_module::types::TsType::union(literal("NotFound"), literal("Busy")),
        ),
      ),
      Item::ExportTypeAlias(
        typewright::domain::ts_module::type_alias_decl::TypeAliasDecl::new(
          type_name("RunResult")?,
          typewright::domain::ts_module::types::TsType::union(
            tagged(
              true,
              "value",
              typewright::domain::ts_module::types::TsType::String,
            )?,
            tagged(
              false,
              "refusal",
              typewright::domain::ts_module::types::TsType::Named(type_name("WorkflowRefusal")?),
            )?,
          ),
        ),
      ),
      Item::ExportTypeAlias(
        typewright::domain::ts_module::type_alias_decl::TypeAliasDecl::new(
          type_name("Hazard")?,
          literal("it's </script>"),
        ),
      ),
    ],
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  let ts = artifact.ts();
  std::assert!(ts.starts_with(
    "export type WorkflowRefusal = 'NotFound' | 'Busy';\nexport type RunResult = { ok: true; value: string } | { ok: false; refusal: WorkflowRefusal };\nexport type Hazard = '"
  ), "{ts}");
  std::assert!(!ts.contains("</script"), "{ts}");
  std::assert_eq!(artifact.js(), "export {};\n");
  crate::corpus::emit("literal_types", &module)?;
  Ok(())
}

#[test]
fn the_data_model_is_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a record using every type of the data model, an enum of unit and newtype variants and an alias map to the
  // pinned TypeScript, which erases to `export {};` and is written to the corpus as `data_model`.
  // Justification: the data model is the one place Rust and N Lang declarations become TypeScript (the owner's ruling
  // "One Rust-semantic core"); the pin is the mapping table read row by row, and oxc reads it back, so a row that
  // spelled a type wrongly, dropped `| null` or re-cased `Ok` gives a tree the digest tells apart.
  type DataType = typewright::domain::data_model::data_type::DataType;
  type Scalar = typewright::domain::data_model::scalar::Scalar;
  let member = typewright::domain::ts_module::member_name::MemberName::new;
  let type_name =
    |text: &str| -> Result<typewright::domain::ts_module::type_name::TypeName, Failure> {
      Ok(typewright::domain::ts_module::type_name::TypeName::new(
        typewright::domain::js_literal::js_ident::JsIdent::new(text)?,
      )?)
    };
  let field = |name: &str,
               ty: DataType|
   -> Result<typewright::domain::data_model::data_field::DataField, Failure> {
    Ok(typewright::domain::data_model::data_field::DataField::new(
      member(name)?,
      ty,
    ))
  };
  let refusal = DataType::OneOf(vec![String::from("NotFound"), String::from("Busy")]);
  let decls = [
    typewright::domain::data_model::data_decl::DataDecl::new(
      type_name("Run")?,
      typewright::domain::data_model::data_shape::DataShape::Record(vec![
        field("id", DataType::Scalar(Scalar::Str))?,
        field("attempts", DataType::Scalar(Scalar::U32))?,
        field("ok", DataType::Scalar(Scalar::Bool))?,
        field("note", DataType::option(DataType::Scalar(Scalar::Str)))?,
        field("tags", DataType::list(DataType::Scalar(Scalar::Str)))?,
        field("scores", DataType::map(DataType::Scalar(Scalar::F64)))?,
        field("state", DataType::Named(type_name("State")?))?,
        field(
          "outcome",
          DataType::result(DataType::Named(type_name("Run")?), refusal),
        )?,
        field(
          "grid",
          DataType::list(DataType::list(DataType::Scalar(Scalar::I64))),
        )?,
      ]),
    ),
    typewright::domain::data_model::data_decl::DataDecl::new(
      type_name("State")?,
      typewright::domain::data_model::data_shape::DataShape::Enum(vec![
        typewright::domain::data_model::data_variant::DataVariant::Unit(String::from(
          "<$::State::Idle>",
        )),
        typewright::domain::data_model::data_variant::DataVariant::Newtype(
          member("Custom")?,
          DataType::Scalar(Scalar::Str),
        ),
        typewright::domain::data_model::data_variant::DataVariant::Unit(String::from(
          "<$::State::Done>",
        )),
      ]),
    ),
    typewright::domain::data_model::data_decl::DataDecl::new(
      type_name("Tags")?,
      typewright::domain::data_model::data_shape::DataShape::Alias(DataType::map(
        DataType::Scalar(Scalar::Str),
      )),
    ),
  ];
  let mut items = Vec::new();
  for decl in &decls {
    items.push(decl.module_item()?);
  }
  let module = typewright::domain::ts_module::module::TsModule::module(
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    items,
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact.ts(),
    "export interface Run {\n  id: string;\n  attempts: number;\n  ok: boolean;\n  note: string | null;\n  tags: string[];\n  scores: Record< string, number>;\n  state: State;\n  outcome: { Ok: Run } | { Err: 'NotFound' | 'Busy' };\n  grid: number[][];\n}\nexport type State = '<$::State::Idle>' | { Custom: string } | '<$::State::Done>';\nexport type Tags = Record< string, string>;\n"
  );
  std::assert_eq!(artifact.js(), "export {};\n");
  crate::corpus::emit("data_model", &module)?;
  Ok(())
}

#[test]
fn a_struct_variant_is_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: an enum of a unit variant and two struct variants maps to the pinned TypeScript, `{ Tag: { field: T } }`
  // for each struct variant, which erases to `export {};` and is written to the corpus as
  // `data_model_struct_variant`.
  // Justification: serde writes a struct variant as its tag holding an object of its fields; oxc reads the nested
  // object type back, so a printer that flattened the fields into the tag's object or dropped one gives a tree the
  // digest tells apart.
  type DataType = typewright::domain::data_model::data_type::DataType;
  type Scalar = typewright::domain::data_model::scalar::Scalar;
  type Variant = typewright::domain::data_model::data_variant::DataVariant;
  let member = typewright::domain::ts_module::member_name::MemberName::new;
  let field = |name: &str,
               ty: DataType|
   -> Result<typewright::domain::data_model::data_field::DataField, Failure> {
    Ok(typewright::domain::data_model::data_field::DataField::new(
      member(name)?,
      ty,
    ))
  };
  let refusal = typewright::domain::data_model::data_decl::DataDecl::new(
    typewright::domain::ts_module::type_name::TypeName::new(
      typewright::domain::js_literal::js_ident::JsIdent::new("Refusal")?,
    )?,
    typewright::domain::data_model::data_shape::DataShape::Enum(vec![
      Variant::Unit(String::from("Busy")),
      Variant::Struct(
        member("NotFound")?,
        vec![
          field("id", DataType::Scalar(Scalar::Str))?,
          field("at", DataType::Scalar(Scalar::U32))?,
        ],
      ),
      Variant::Struct(
        member("Invalid")?,
        vec![field(
          "reason",
          DataType::option(DataType::Scalar(Scalar::Str)),
        )?],
      ),
    ]),
  );
  let module = typewright::domain::ts_module::module::TsModule::module(
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    vec![refusal.module_item()?],
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact.ts(),
    "export type Refusal = 'Busy' | { NotFound: { id: string; at: number } } | { Invalid: { reason: string | null } };\n"
  );
  std::assert_eq!(artifact.js(), "export {};\n");
  crate::corpus::emit("data_model_struct_variant", &module)?;
  Ok(())
}

#[test]
fn optional_calls_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script holding an optional call alone, with arguments, on a member callee, on an optional
  // link, continued by a member and by a call, under a `??`, as a `new` callee and as the object of an assignment
  // target prints the pinned bytes twice and is written to the corpus as `optional_call`.
  // Justification: an optional call is a link of its chain, so where the chain ends decides what is skipped. The
  // oracle reads `(chain ...)` where oxc ends each chain and `optcall` for the link, so a dropped `?.` or a group
  // the printer added or dropped makes the digests differ.
  let member = typewright::domain::ts_module::member_name::MemberName::new;
  let opt = |callee: Expr, args: Vec<Expr>| Expr::optional_call(callee, args);
  let place = typewright::domain::ts_module::reference::Reference::Member {
    object: Box::new(opt(name("a")?, vec![])),
    property: member("b")?,
  };
  let shapes = vec![
    opt(name("a")?, vec![]),
    opt(name("a")?, vec![name("b")?, name("c")?]),
    opt(Expr::member(name("a")?, member("b")?), vec![]),
    opt(Expr::optional_member(name("a")?, member("b")?), vec![]),
    Expr::member(opt(name("a")?, vec![]), member("c")?),
    Expr::call(opt(name("a")?, vec![]), vec![]),
    Expr::binary(
      typewright::domain::ts_module::binary_op::BinaryOp::Coalesce,
      opt(name("f")?, vec![]),
      Expr::string("none"),
    ),
    Expr::construct(opt(name("a")?, vec![]), vec![]),
    Expr::assign(place, name("c")?),
  ];
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    shapes.into_iter().map(Stmt::Expression).collect(),
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  a?.();\n  a?.(b, c);\n  a.b?.();\n  a?.b?.();\n  a?.().c;\n  a?.()();\n  f?.() ?? 'none';\n  new (a?.())();\n  (a?.()).b = c;\n})();\n"
  );
  crate::corpus::emit("optional_call", &module)?;
  Ok(())
}

#[test]
fn spreads_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script holding a spread alone and among values in a call, in a `new`, in an optional call and
  // in an array, and a spread of a conditional, prints the pinned bytes twice and is written to the corpus as
  // `spread`.
  // Justification: the oracle reads `(spread ...)` where oxc finds `...`, so a dropped or moved spread, or a
  // conditional the printer cut short, makes the digests differ.
  type Arg = typewright::domain::ts_module::argument::Argument;
  let shapes = vec![
    Expr::call_with(name("f")?, vec![Arg::Spread(name("a")?)]),
    Expr::call_with(
      name("f")?,
      vec![
        Arg::Value(name("a")?),
        Arg::Spread(name("b")?),
        Arg::Value(name("c")?),
      ],
    ),
    Expr::construct_with(name("F")?, vec![Arg::Spread(name("a")?)]),
    Expr::optional_call_with(name("g")?, vec![Arg::Spread(name("a")?)]),
    Expr::array_with(vec![Arg::Spread(name("a")?), Arg::Value(name("b")?)]),
    Expr::call_with(
      name("f")?,
      vec![Arg::Spread(Expr::conditional(
        name("a")?,
        name("b")?,
        name("c")?,
      ))],
    ),
  ];
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    shapes.into_iter().map(Stmt::Expression).collect(),
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  f(...a);\n  f(a, ...b, c);\n  new F(...a);\n  g?.(...a);\n  [...a, b];\n  f(...a ? b : c);\n})();\n"
  );
  crate::corpus::emit("spread", &module)?;
  Ok(())
}

#[test]
fn a_unicode_name_prints_its_text_where_it_is_declared_and_read() -> Result<(), Failure> {
  // Test: `let größe: number = 2;`, the write `größe = größe * 3;`, and an arrow whose parameter is `zähler` and
  // whose body reads both names print the pinned bytes, the names raw, in both projections; the pair goes to the
  // corpus, where oxc parses each name back.
  // Justification: a `UnicodeIdent` reaches a program only through a binding and a read (`Name`); the printer
  // writes its text as it writes other non-ASCII text, unescaped, so the TypeScript and the JavaScript are the
  // program the model holds.
  type TsType = typewright::domain::ts_module::types::TsType;
  type Op = typewright::domain::ts_module::binary_op::BinaryOp;
  let size = typewright::domain::js_literal::unicode_ident::UnicodeIdent::new("größe")?;
  let count = typewright::domain::js_literal::unicode_ident::UnicodeIdent::new("zähler")?;
  let body = vec![
    Stmt::Let {
      binding: typewright::domain::ts_module::binding::Binding::typed(size.clone(), TsType::Number),
      init: Some(Expr::number(2.0)),
    },
    Stmt::Expression(Expr::assign(
      typewright::domain::ts_module::reference::Reference::name(size.clone()),
      Expr::binary(Op::Multiply, Expr::ident(size.clone()), Expr::number(3.0)),
    )),
    Stmt::Const {
      binding: typewright::domain::ts_module::binding::Binding::untyped(
        typewright::domain::js_literal::js_ident::JsIdent::new("wert")?,
      ),
      init: Expr::arrow(
        vec![typewright::domain::ts_module::binding::Binding::typed(
          count.clone(),
          TsType::Number,
        )],
        Some(TsType::Number),
        vec![Stmt::Return(Some(Expr::binary(
          Op::Add,
          Expr::ident(count),
          Expr::ident(size),
        )))],
      ),
    },
  ];
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    body,
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  let größe: number = 2;\n  größe = größe * 3;\n  const wert = (zähler: number): number => {\n    return zähler + größe;\n  };\n})();\n"
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  let größe = 2;\n  größe = größe * 3;\n  const wert = (zähler) => {\n    return zähler + größe;\n  };\n})();\n"
  );
  crate::corpus::emit("unicode_names", &module)?;
  Ok(())
}

#[test]
fn value_arrows_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script holding a typed value arrow, two whose value begins with `{` (an object literal, and a
  // member of one), a curried one and one called at once prints the pinned bytes twice and is written to the
  // corpus as `value_arrow`.
  // Justification: `() => { a: 1 }` parses as a block, so the oracle's digest of this pair (an object, not a
  // labelled statement) proves the wrap, and its clean parse that every other value stands bare.
  type TsType = typewright::domain::ts_module::types::TsType;
  let bind = |text: &str| -> Result<typewright::domain::ts_module::binding::Binding, Failure> {
    Ok(typewright::domain::ts_module::binding::Binding::typed(
      typewright::domain::js_literal::js_ident::JsIdent::new(text)?,
      TsType::Number,
    ))
  };
  let constant = |text: &str, init: Expr| -> Result<Stmt, Failure> {
    Ok(Stmt::Const {
      binding: typewright::domain::ts_module::binding::Binding::untyped(
        typewright::domain::js_literal::js_ident::JsIdent::new(text)?,
      ),
      init,
    })
  };
  let literal = Expr::object(vec![("a", Expr::number(1.0))])?;
  let body = vec![
    constant(
      "same",
      Expr::value_arrow(vec![bind("item")?], Some(TsType::Number), name("item")?),
    )?,
    constant("boxed", Expr::value_arrow(vec![], None, literal.clone()))?,
    constant(
      "picked",
      Expr::value_arrow(
        vec![],
        None,
        Expr::member(
          literal,
          typewright::domain::ts_module::member_name::MemberName::new("a")?,
        ),
      ),
    )?,
    constant(
      "add",
      Expr::value_arrow(
        vec![bind("left")?],
        None,
        Expr::value_arrow(
          vec![bind("right")?],
          Some(TsType::Number),
          Expr::binary(
            typewright::domain::ts_module::binary_op::BinaryOp::Add,
            name("left")?,
            name("right")?,
          ),
        ),
      ),
    )?,
    Stmt::Expression(Expr::call(
      Expr::value_arrow(vec![], None, Expr::number(1.0)),
      vec![],
    )),
  ];
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    body,
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  const same = (item: number): number => item;\n  const boxed = () => ({ a: 1 });\n  const picked = () => ({ a: 1 }.a);\n  const add = (left: number) => (right: number): number => left + right;\n  (() => 1)();\n})();\n"
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  const same = (item) => item;\n  const boxed = () => ({ a: 1 });\n  const picked = () => ({ a: 1 }.a);\n  const add = (left) => (right) => left + right;\n  (() => 1)();\n})();\n"
  );
  crate::corpus::emit("value_arrow", &module)?;
  Ok(())
}

#[test]
fn a_match_is_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: an empty case breaks, a returning case exits directly, and the fallback breaks.
  // Justification: both projections must parse to the same control flow, including generated exits.
  let case = |text, body| typewright::domain::ts_module::switch_case::SwitchCase {
    test: Expr::string(text),
    body,
  };
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    vec![Stmt::Match {
      subject: name("mode")?,
      arms: typewright::domain::ts_module::match_arms::MatchArms::new(
        vec![case("idle", vec![]), case("done", vec![Stmt::Return(None)])],
        Some(vec![Stmt::Expression(name("fallback")?)]),
      ),
    }],
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  let text = "(function () {\n  switch (mode) {\n    case 'idle': {\n      break;\n    }\n    case 'done': {\n      return;\n    }\n    default: {\n      fallback;\n      break;\n    }\n  }\n})();\n";
  std::assert_eq!(artifact.ts(), text);
  std::assert_eq!(artifact.js(), text);
  crate::corpus::emit("match", &module)?;
  Ok(())
}

// Shared by the Boa execution vector.
#[path = "../fixtures/unicode_pattern.rs"]
mod unicode_pattern;

#[test]
fn unicode_pattern_targets_round_trip() -> Result<(), Failure> {
  // Test: pin the leaf and both rest positions, then emit the same pair for oxc.
  // Justification: a property key and its target use different validators and print at different positions.
  let module = unicode_pattern::program()?;
  let artifact = typewright::domain::compile_native::compile_native(&module);
  let expected = "(function () {\n  const [{ item: π, ...résidu }, ...余り] = [{ item: 2, other: 5 }, 9];\n  const values = [π, 余り, résidu];\n  for (const 数 of [π]) {\n    try {\n      throw 数;\n    } catch (誤) {\n      values.push(誤);\n    }\n  }\n})();\n";
  std::assert_eq!(artifact.ts(), expected);
  std::assert_eq!(artifact.js(), expected);
  crate::corpus::emit("unicode-pattern", &module)?;
  Ok(())
}

#[test]
fn domof_annotations_round_trip() -> Result<(), Failure> {
  // Test: a bare collection, a nullable list and mutable and readonly arrays of collections.
  // Justification: the parser must recover the checked element and grouping from the printed annotation.
  type Ty = typewright::domain::ts_module::types::TsType;
  type Head = typewright::domain::ts_module::lib_generic::LibGeneric;
  type Class = typewright::domain::ts_module::dom_interface::DomInterface;
  type Lib = typewright::domain::ts_module::lib_type::LibType;
  let collection = |class| Ty::dom_of(Head::HtmlCollectionOf, vec![Ty::Dom(class)]);
  let mut body = vec![];
  for (name, ty) in [
    ("elements", collection(Class::HtmlElement)?),
    (
      "children",
      Ty::dom_of(Head::NodeListOf, vec![Ty::Lib(Lib::ChildNode)])?.or_null(),
    ),
    ("forms", Ty::array(collection(Class::HtmlFormElement)?)),
    (
      "readonlyForms",
      Ty::readonly_array(collection(Class::HtmlFormElement)?),
    ),
  ] {
    body.push(Stmt::Let {
      binding: typewright::domain::ts_module::binding::Binding::typed(
        typewright::domain::js_literal::js_ident::JsIdent::new(name)?,
        ty,
      ),
      init: None,
    });
  }
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    body,
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  assert_eq!(
    artifact.ts(),
    "(function () {\n  let elements: HTMLCollectionOf< HTMLElement>;\n  let children: NodeListOf< ChildNode> | null;\n  let forms: HTMLCollectionOf< HTMLFormElement>[];\n  let readonlyForms: readonly HTMLCollectionOf< HTMLFormElement>[];\n})();\n"
  );
  assert_eq!(
    crate::corpus::digest::digest(&module, true),
    "(program (iife (let (bind elements (ty generic HTMLCollectionOf (ty name HTMLElement)))) (let (bind children (ty union (ty nodelist (ty name ChildNode)) (ty null)))) (let (bind forms (ty array (ty generic HTMLCollectionOf (ty name HTMLFormElement))))) (let (bind readonlyForms (ty readonlyarray (ty generic HTMLCollectionOf (ty name HTMLFormElement)))))))"
  );
  crate::corpus::emit("domof", &module)?;
  Ok(())
}

#[test]
fn audit_preserves_model_inference_slots() -> Result<(), Failure> {
  // Test: pin a destructuring and a contextually typed callback with inferred return.
  // Justification: these model-only slots carry no Rust marker to print.
  let pattern = unicode_pattern::program()?;
  let callback = typewright::examples::theme_hook::hooks_server()?;
  std::assert_eq!(
    typewright::domain::compile_native::compile_native(&pattern).audit_ts(),
    r#"(function () {
  const [{ item: π, ...résidu }, ...余り] = [{ item: 2, other: 5 }, 9];
  const values = [π, 余り, résidu];
  for (const 数 of [π]) {
    try {
      throw 数;
    } catch (誤) {
      values.push(誤);
    }
  }
})();
"#
  );
  std::assert_eq!(
    typewright::domain::compile_native::compile_native(&callback).audit_ts(),
    r#"import { sequence } from '@sveltejs/kit/hooks';
import type { Handle } from '@sveltejs/kit';
export const handle: Handle = sequence(async (input) => {
  const newTheme = input.event.url.searchParams.get('theme');
  const cookieTheme = input.event.cookies.get('colortheme');
  const theme = newTheme || cookieTheme;
  if (theme === 'dark' || theme === 'light' || theme === 'system') {
    return await input.resolve(input.event, { transformPageChunk: (chunk) => {
      return chunk.html.replace('data-theme=""', `data-theme="${theme}"`);
    } });
  }
  return await input.resolve(input.event);
});
"#
  );
  Ok(())
}

/// The shim's path inside the extension package, a compile-time constant.
struct ShimPath;

impl typewright::domain::ts_module::static_path::StaticPath for ShimPath {
  const PATH: &'static str = "wasm/shim.js";
}

/// A module beside the script, a compile-time constant.
struct LocalModule;

impl typewright::domain::ts_module::static_path::StaticPath for LocalModule {
  const PATH: &'static str = "./local.js";
}

#[test]
fn a_classic_script_awaits_two_dynamic_imports_inside_a_try() -> Result<(), Failure> {
  // Test: a classic script whose async arrow awaits the import of an extension URL and of a constant path inside a
  // `try` with an empty `catch` prints each import in its own group, asserted `Promise<unknown>` in TypeScript and
  // bare in JavaScript; the model's digest pins the same tree; the pair joins the corpus the oracle parses.
  // Justification: the oracle's digest of oxc's parse must equal the model's, which holds the grouping and the
  // assertion to the tree the model means in both projections; a classic script must stay a script.
  type Specifier = typewright::domain::ts_module::import_specifier::ImportSpecifier;
  let shim = Expr::await_of(Expr::dynamic_import(Specifier::extension_url(
    typewright::domain::ts_module::extension_url::ExtensionUrl::get_url::<ShimPath>(),
  )));
  let local = Expr::await_of(Expr::dynamic_import(Specifier::literal::<LocalModule>()));
  let bind = |name: &str, init: Expr| -> Result<Stmt, Failure> {
    Ok(Stmt::Const {
      binding: typewright::domain::ts_module::binding::Binding::typed(
        typewright::domain::js_literal::js_ident::JsIdent::new(name)?,
        typewright::domain::ts_module::types::TsType::Unknown,
      ),
      init,
    })
  };
  let load = Expr::async_arrow(
    std::vec![],
    Some(typewright::domain::ts_module::types::TsType::promise(
      typewright::domain::ts_module::types::TsType::Void,
    )),
    std::vec![Stmt::Try {
      block: std::vec![bind("shim", shim)?, bind("local", local)?],
      rest: typewright::domain::ts_module::try_rest::TryRest::Catch(
        typewright::domain::ts_module::try_rest::CatchClause {
          param: None,
          body: std::vec![],
        },
      ),
    }],
  );
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    std::vec![Stmt::Const {
      binding: typewright::domain::ts_module::binding::Binding::untyped(
        typewright::domain::js_literal::js_ident::JsIdent::new("load")?,
      ),
      init: load,
    }],
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  assert_eq!(
    artifact.ts(),
    "(function () {\n  const load = async (): Promise< void> => {\n    try {\n      const shim: unknown = await (import(chrome.runtime.getURL('wasm/shim.js')) as Promise< unknown>);\n      const local: unknown = await (import('./local.js') as Promise< unknown>);\n    } catch {}\n  };\n})();\n"
  );
  assert_eq!(
    artifact.js(),
    "(function () {\n  const load = async () => {\n    try {\n      const shim = await (import(chrome.runtime.getURL('wasm/shim.js')));\n      const local = await (import('./local.js'));\n    } catch {}\n  };\n})();\n"
  );
  assert_eq!(
    crate::corpus::digest::digest(&module, false),
    "(program (iife (const (bind load) (asyncarrow (params) (body (try (block (const (bind shim) (await (dynimport (call (member (member (name chrome) runtime) getURL) (str \"wasm/shim.js\"))))) (const (bind local) (await (dynimport (str \"./local.js\"))))) (catch)))))))"
  );
  crate::corpus::emit("dynamic_import", &module)?;
  Ok(())
}

#[test]
fn the_extension_popup_prints_its_typed_builders() -> Result<(), Failure> {
  // Test: the extension popup example prints, in TypeScript and in JavaScript, exactly the program below, and
  // the pair joins the corpus as built through the typed layer.
  // Justification: every typed builder the consumer asked for is spelled here once; a builder that printed
  // another member, dropped a group or bound the catch would change these bytes, and the oracle's digest of
  // the corpus pair holds the parse to the model.
  let module = typewright::examples::extension_popup::program()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  assert_eq!(
    artifact.ts(),
    "declare var report: (a: string, b: string) => void;\n(function () {\n  try {\n    report(\"broken\", JSON.stringify((JSON.parse(\"{\") as unknown)));\n  } catch {\n    report(\"broken\", \"caught\");\n  }\n  const frame = (JSON.parse(\"{\\\"row\\\":{\\\"a\\\":1},\\\"actions\\\":[1,2]}\") as unknown);\n  report(\"row\", JSON.stringify(((typeof frame === \"object\" && frame !== null && Object.prototype.hasOwnProperty.call(frame, \"row\") ? Reflect.get(frame, \"row\") : null) as unknown)));\n  const actions = ((typeof frame === \"object\" && frame !== null && Object.prototype.hasOwnProperty.call(frame, \"actions\") ? Reflect.get(frame, \"actions\") : null) as unknown);\n  if (Array.isArray(actions)) {\n    report(\"count\", String(actions.length));\n  }\n  const seen: Set< string> = new Set();\n  seen.add(\"https://a.test\");\n  if (seen.has(\"https://a.test\")) {\n    report(\"held\", \"yes\");\n  } else {\n    report(\"held\", \"no\");\n  }\n  report(\"deleted\", String(seen.delete(\"https://a.test\")));\n  report(\"replaced\", \"stc-a.test\".replace(\".\", () => \"$&\"));\n  report(\"sliced\", \"stc-a.test\".slice(4, \"stc-a.test\".length));\n  report(\"hex\", (255).toString(16));\n  report(\"roll\", String(Math.random()));\n  report(\"url\", chrome.runtime.getURL(\"wasm/shim.js\"));\n  const manifest = (chrome.runtime.getManifest() as unknown);\n  const port = chrome.runtime.connect({ name: \"popup\" });\n  port.onMessage.addListener((message: unknown): void => {\n    report(\"message\", JSON.stringify(message));\n  });\n  port.onDisconnect.addListener((): void => {\n    report(\"disconnected\", \"yes\");\n  });\n  port.postMessage(manifest);\n  (chrome.storage.local.get([\"grant\"]) as Promise< unknown>);\n  chrome.storage.local.set((frame as Record< string, unknown>));\n  chrome.storage.local.remove([\"grant\"]);\n  chrome.permissions.contains({ origins: [\"https://a.test/*\"] }).then((granted: boolean): void => {\n    report(\"granted\", String(granted));\n  });\n  chrome.permissions.request({ origins: [\"https://a.test/*\"] });\n  chrome.permissions.remove({ origins: [\"https://a.test/*\"] });\n  chrome.scripting.registerContentScripts((((typeof frame === \"object\" && frame !== null && Object.prototype.hasOwnProperty.call(frame, \"row\") ? Reflect.get(frame, \"row\") : null) as unknown) as chrome.scripting.RegisteredContentScript[]));\n  chrome.scripting.unregisterContentScripts({ ids: [\"stc-a\"] });\n  if (chrome.runtime.lastError !== undefined) {\n    report(\"failed\", \"yes\");\n  } else {\n    report(\"failed\", \"no\");\n  }\n})();\n"
  );
  assert_eq!(
    artifact.js(),
    "(function () {\n  try {\n    report(\"broken\", JSON.stringify((JSON.parse(\"{\"))));\n  } catch {\n    report(\"broken\", \"caught\");\n  }\n  const frame = (JSON.parse(\"{\\\"row\\\":{\\\"a\\\":1},\\\"actions\\\":[1,2]}\"));\n  report(\"row\", JSON.stringify(((typeof frame === \"object\" && frame !== null && Object.prototype.hasOwnProperty.call(frame, \"row\") ? Reflect.get(frame, \"row\") : null))));\n  const actions = ((typeof frame === \"object\" && frame !== null && Object.prototype.hasOwnProperty.call(frame, \"actions\") ? Reflect.get(frame, \"actions\") : null));\n  if (Array.isArray(actions)) {\n    report(\"count\", String(actions.length));\n  }\n  const seen = new Set();\n  seen.add(\"https://a.test\");\n  if (seen.has(\"https://a.test\")) {\n    report(\"held\", \"yes\");\n  } else {\n    report(\"held\", \"no\");\n  }\n  report(\"deleted\", String(seen.delete(\"https://a.test\")));\n  report(\"replaced\", \"stc-a.test\".replace(\".\", () => \"$&\"));\n  report(\"sliced\", \"stc-a.test\".slice(4, \"stc-a.test\".length));\n  report(\"hex\", (255).toString(16));\n  report(\"roll\", String(Math.random()));\n  report(\"url\", chrome.runtime.getURL(\"wasm/shim.js\"));\n  const manifest = (chrome.runtime.getManifest());\n  const port = chrome.runtime.connect({ name: \"popup\" });\n  port.onMessage.addListener((message) => {\n    report(\"message\", JSON.stringify(message));\n  });\n  port.onDisconnect.addListener(() => {\n    report(\"disconnected\", \"yes\");\n  });\n  port.postMessage(manifest);\n  (chrome.storage.local.get([\"grant\"]));\n  chrome.storage.local.set((frame));\n  chrome.storage.local.remove([\"grant\"]);\n  chrome.permissions.contains({ origins: [\"https://a.test/*\"] }).then((granted) => {\n    report(\"granted\", String(granted));\n  });\n  chrome.permissions.request({ origins: [\"https://a.test/*\"] });\n  chrome.permissions.remove({ origins: [\"https://a.test/*\"] });\n  chrome.scripting.registerContentScripts((((typeof frame === \"object\" && frame !== null && Object.prototype.hasOwnProperty.call(frame, \"row\") ? Reflect.get(frame, \"row\") : null))));\n  chrome.scripting.unregisterContentScripts({ ids: [\"stc-a\"] });\n  if (chrome.runtime.lastError !== undefined) {\n    report(\"failed\", \"yes\");\n  } else {\n    report(\"failed\", \"no\");\n  }\n})();\n"
  );
  crate::corpus_typed::emit_typed("typed_extension_popup", module.module())?;
  Ok(())
}

#[test]
#[cfg(feature = "serde-trace")]
fn the_extension_storage_writes_json_built_from_typed_parts() -> Result<(), Failure> {
  // Test: the extension page's JSON writes print a computed-key object per stored value, a record literal under the
  // keys its serde impl writes, one value under every key of a list, a finite number guard, and one permission
  // request with origins and the `debugger` permission.
  // Justification: every key a value is stored under is a computed key, so a `__proto__` key is an own property; a
  // builder that printed a plain key, another wire key, or a second request would change these bytes.
  let module = typewright::examples::extension_storage::program()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    r#"declare var report: (a: string, b: string) => void;
(function () {
  const origin = "https://a.test";
  const toggle = { ["toggle:" + origin]: true };
  chrome.storage.local.set((toggle as Record< string, unknown>));
  report("toggle", JSON.stringify(toggle));
  const page = { ["page_activation:" + origin]: { workflow_id: "wf-1", expires_at_ms: 1700, write_class: "drive" } };
  chrome.storage.local.set((page as Record< string, unknown>));
  report("activation", JSON.stringify(page));
  const proto = { ["__proto__"]: true };
  report("proto", JSON.stringify(proto));
  const typewright$held0 = false;
  const denied = ["a", "b"].reduce((entries, key) => ({ ...entries, [key]: typewright$held0 }), {});
  chrome.storage.local.set((denied as Record< string, unknown>));
  report("denied", JSON.stringify(denied));
  const scripts = [{ id: "stc-a", matches: ["https://a.test/*"], js: ["content.js"], runAt: "document_idle" }];
  chrome.scripting.registerContentScripts((scripts as chrome.scripting.RegisteredContentScript[]));
  report("scripts", JSON.stringify(scripts));
  const limit = "42";
  const typewright$number0 = Number(limit);
  if (limit.trim() === "" || Number.isNaN(typewright$number0)) {
    return;
  }
  if (!Number.isFinite(typewright$number0)) {
    return;
  }
  report("limit", JSON.stringify(typewright$number0));
  chrome.permissions.request({ origins: ["https://a.test/*"], permissions: ["debugger"] });
})();
"#
  );
  std::assert_eq!(
    artifact.js(),
    r#"(function () {
  const origin = "https://a.test";
  const toggle = { ["toggle:" + origin]: true };
  chrome.storage.local.set((toggle));
  report("toggle", JSON.stringify(toggle));
  const page = { ["page_activation:" + origin]: { workflow_id: "wf-1", expires_at_ms: 1700, write_class: "drive" } };
  chrome.storage.local.set((page));
  report("activation", JSON.stringify(page));
  const proto = { ["__proto__"]: true };
  report("proto", JSON.stringify(proto));
  const typewright$held0 = false;
  const denied = ["a", "b"].reduce((entries, key) => ({ ...entries, [key]: typewright$held0 }), {});
  chrome.storage.local.set((denied));
  report("denied", JSON.stringify(denied));
  const scripts = [{ id: "stc-a", matches: ["https://a.test/*"], js: ["content.js"], runAt: "document_idle" }];
  chrome.scripting.registerContentScripts((scripts));
  report("scripts", JSON.stringify(scripts));
  const limit = "42";
  const typewright$number0 = Number(limit);
  if (limit.trim() === "" || Number.isNaN(typewright$number0)) {
    return;
  }
  if (!Number.isFinite(typewright$number0)) {
    return;
  }
  report("limit", JSON.stringify(typewright$number0));
  chrome.permissions.request({ origins: ["https://a.test/*"], permissions: ["debugger"] });
})();
"#
  );
  crate::corpus_typed::emit_typed("typed_extension_storage", module.module())?;
  Ok(())
}

#[test]
#[cfg(feature = "dom-html")]
fn the_popup_site_rows_insert_built_elements_before_child_references() -> Result<(), Failure> {
  // Test: the site rows print each built element as `document.createElement`, and each insertion as one
  // `insertBefore` over saved operands, guarded by `reference === null || reference.parentNode === parent`.
  // Justification: the node doors must print lib.dom.d.ts's own `insertBefore` once per insertion over exactly the
  // operands given, and a nullable reference must append when it is `null`; another guard or a second evaluation of
  // an operand would change these bytes.
  let module = typewright::examples::extension_popup::site_rows()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    r#"(function () {
  const list = document.getElementById("stc-site-list");
  if (list === null) {
    return;
  }
  const holder = list.parentNode;
  if (!(holder instanceof HTMLDivElement)) {
    return;
  }
  const heading = document.createElement("h2");
  heading.appendChild(document.createTextNode("Sites"));
  const typewright$range13 = holder;
  const typewright$range14 = heading;
  const typewright$range15 = list.nextSibling;
  if (typewright$range15 === null || typewright$range15.parentNode === typewright$range13) {
    typewright$range13.insertBefore(typewright$range14, typewright$range15);
  }
  const note = document.createElement("p");
  note.appendChild(document.createTextNode("Allowed sites run the extension."));
  const typewright$range17 = holder;
  const typewright$range18 = note;
  const typewright$range19 = heading.nextSibling;
  if (typewright$range19 === null || typewright$range19.parentNode === typewright$range17) {
    typewright$range17.insertBefore(typewright$range18, typewright$range19);
  }
  const rows = document.createElement("ul");
  const typewright$range21 = holder;
  const typewright$range22 = rows;
  const typewright$range23 = note.nextSibling;
  if (typewright$range23 === null || typewright$range23.parentNode === typewright$range21) {
    typewright$range21.insertBefore(typewright$range22, typewright$range23);
  }
  const allow = document.createElement("label");
  allow.appendChild(document.createTextNode("Allow"));
  const allowBox = document.createElement("input");
  allowBox.type = "checkbox";
  const typewright$range26 = allow;
  const typewright$range27 = allowBox;
  const typewright$range28 = allow.firstChild;
  if (typewright$range28 === null || typewright$range28.parentNode === typewright$range26) {
    typewright$range26.insertBefore(typewright$range27, typewright$range28);
  }
  const typewright$range29 = holder;
  const typewright$range30 = allow;
  typewright$range29.insertBefore(typewright$range30, null);
  const pause = document.createElement("label");
  pause.appendChild(document.createTextNode("Pause"));
  const pauseBox = document.createElement("input");
  pauseBox.type = "checkbox";
  const typewright$range33 = pause;
  const typewright$range34 = pauseBox;
  const typewright$range35 = pause.firstChild;
  if (typewright$range35 === null || typewright$range35.parentNode === typewright$range33) {
    typewright$range33.insertBefore(typewright$range34, typewright$range35);
  }
  const typewright$range36 = holder;
  const typewright$range37 = pause;
  typewright$range36.insertBefore(typewright$range37, null);
})();
"#
  );
  std::assert_eq!(
    artifact.js(),
    r#"(function () {
  const list = document.getElementById("stc-site-list");
  if (list === null) {
    return;
  }
  const holder = list.parentNode;
  if (!(holder instanceof HTMLDivElement)) {
    return;
  }
  const heading = document.createElement("h2");
  heading.appendChild(document.createTextNode("Sites"));
  const typewright$range13 = holder;
  const typewright$range14 = heading;
  const typewright$range15 = list.nextSibling;
  if (typewright$range15 === null || typewright$range15.parentNode === typewright$range13) {
    typewright$range13.insertBefore(typewright$range14, typewright$range15);
  }
  const note = document.createElement("p");
  note.appendChild(document.createTextNode("Allowed sites run the extension."));
  const typewright$range17 = holder;
  const typewright$range18 = note;
  const typewright$range19 = heading.nextSibling;
  if (typewright$range19 === null || typewright$range19.parentNode === typewright$range17) {
    typewright$range17.insertBefore(typewright$range18, typewright$range19);
  }
  const rows = document.createElement("ul");
  const typewright$range21 = holder;
  const typewright$range22 = rows;
  const typewright$range23 = note.nextSibling;
  if (typewright$range23 === null || typewright$range23.parentNode === typewright$range21) {
    typewright$range21.insertBefore(typewright$range22, typewright$range23);
  }
  const allow = document.createElement("label");
  allow.appendChild(document.createTextNode("Allow"));
  const allowBox = document.createElement("input");
  allowBox.type = "checkbox";
  const typewright$range26 = allow;
  const typewright$range27 = allowBox;
  const typewright$range28 = allow.firstChild;
  if (typewright$range28 === null || typewright$range28.parentNode === typewright$range26) {
    typewright$range26.insertBefore(typewright$range27, typewright$range28);
  }
  const typewright$range29 = holder;
  const typewright$range30 = allow;
  typewright$range29.insertBefore(typewright$range30, null);
  const pause = document.createElement("label");
  pause.appendChild(document.createTextNode("Pause"));
  const pauseBox = document.createElement("input");
  pauseBox.type = "checkbox";
  const typewright$range33 = pause;
  const typewright$range34 = pauseBox;
  const typewright$range35 = pause.firstChild;
  if (typewright$range35 === null || typewright$range35.parentNode === typewright$range33) {
    typewright$range33.insertBefore(typewright$range34, typewright$range35);
  }
  const typewright$range36 = holder;
  const typewright$range37 = pause;
  typewright$range36.insertBefore(typewright$range37, null);
})();
"#
  );
  let audit = artifact.audit_ts();
  std::assert!(
    audit.contains("  const heading: HTMLHeadingElement = document.createElement(\"h2\");\n"),
    "a built element is typed as its marker in the audit projection:\n{audit}"
  );
  crate::corpus_typed::emit_typed("typed_extension_site_rows", module.module())?;
  Ok(())
}

#[test]
fn the_popup_module_calls_narrow_the_namespace_and_call_each_export() -> Result<(), Failure> {
  // Test: the module calls print the awaited import inside a try, the run-time check of every export the contract
  // lists (`typeof Reflect.get(t, name) !== "function"`) throwing a `TypeError`, the namespace asserted to the
  // contract's object type, and one call per export with its arguments.
  // Justification: a check that skipped an export, a call to another member, or a namespace typed without its
  // contract would change these bytes; the corpus pair lets the oracle and the pinned compiler check the text.
  let module = typewright::examples::extension_popup::module_calls()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    r#"declare var report: (a: string, b: string) => void;
(function () {
  (async (): Promise< void> => {
    try {
      const loaded = await (import("./wasm/shim.js") as Promise< unknown>);
      const typewright$held0 = loaded;
      if (typeof typewright$held0 !== "object" || typewright$held0 === null || typeof Reflect.get(typewright$held0, "default") !== "function" || typeof Reflect.get(typewright$held0, "version") !== "function" || typeof Reflect.get(typewright$held0, "origin_key") !== "function" || typeof Reflect.get(typewright$held0, "site_label") !== "function" || typeof Reflect.get(typewright$held0, "site_title") !== "function" || typeof Reflect.get(typewright$held0, "summarize") !== "function" || typeof Reflect.get(typewright$held0, "compose") !== "function" || typeof Reflect.get(typewright$held0, "row") !== "function") {
        throw new TypeError("module contract");
      }
      const shim = (typewright$held0 as { default: (a: string) => Promise< unknown>; version: () => string; origin_key: (a: string) => string; site_label: (a: string) => string; site_title: (a: string) => string; summarize: (a: string, b: string, c: string) => string; compose: (a: string, b: string, c: string) => string; row: (a: string, b: string | null, c: string) => string });
      await shim.default("wasm/shim_bg.wasm");
      report("version", shim.version());
      report("key", shim.origin_key("https://a.test"));
      report("label", shim.site_label("https://a.test"));
      report("title", shim.site_title("https://a.test"));
      report("summary", shim.summarize("https://a.test", "on", "wf-1"));
      report("composed", shim.compose("wf-1", "https://a.test", "on"));
      report("row", shim.row("https://a.test", "wf-1", "on"));
      report("bare", shim.row("https://a.test", null, "on"));
    } catch {
      report("module", "refused");
    }
  })();
})();
"#
  );
  std::assert_eq!(
    artifact.js(),
    r#"(function () {
  (async () => {
    try {
      const loaded = await (import("./wasm/shim.js"));
      const typewright$held0 = loaded;
      if (typeof typewright$held0 !== "object" || typewright$held0 === null || typeof Reflect.get(typewright$held0, "default") !== "function" || typeof Reflect.get(typewright$held0, "version") !== "function" || typeof Reflect.get(typewright$held0, "origin_key") !== "function" || typeof Reflect.get(typewright$held0, "site_label") !== "function" || typeof Reflect.get(typewright$held0, "site_title") !== "function" || typeof Reflect.get(typewright$held0, "summarize") !== "function" || typeof Reflect.get(typewright$held0, "compose") !== "function" || typeof Reflect.get(typewright$held0, "row") !== "function") {
        throw new TypeError("module contract");
      }
      const shim = (typewright$held0);
      await shim.default("wasm/shim_bg.wasm");
      report("version", shim.version());
      report("key", shim.origin_key("https://a.test"));
      report("label", shim.site_label("https://a.test"));
      report("title", shim.site_title("https://a.test"));
      report("summary", shim.summarize("https://a.test", "on", "wf-1"));
      report("composed", shim.compose("wf-1", "https://a.test", "on"));
      report("row", shim.row("https://a.test", "wf-1", "on"));
      report("bare", shim.row("https://a.test", null, "on"));
    } catch {
      report("module", "refused");
    }
  })();
})();
"#
  );
  crate::corpus_typed::emit_typed("typed_extension_module_calls", module.module())?;
  Ok(())
}

#[test]
#[cfg(feature = "dom-html")]
fn the_popup_site_rows_take_a_found_section_checked_by_its_tag() -> Result<(), Failure> {
  // Test: the section variant narrows the holder with `instanceof HTMLElement` and `localName !== "section"`, each
  // returning early, and then inserts as the div variant does.
  // Justification: a found `section` is typed `HTMLElement`, which may be a `noscript`; the tag check is what makes it
  // a flow parent, so a guard that skipped it, or checked another tag, would change these bytes.
  let module = typewright::examples::extension_popup::site_rows_in_section()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    r#"(function () {
  const list = document.getElementById("stc-site-list");
  if (list === null) {
    return;
  }
  const holder = list.parentNode;
  if (!(holder instanceof HTMLElement)) {
    return;
  }
  if (holder.localName !== "section") {
    return;
  }
  const heading = document.createElement("h2");
  heading.appendChild(document.createTextNode("Sites"));
  const typewright$range14 = holder;
  const typewright$range15 = heading;
  const typewright$range16 = list.nextSibling;
  if (typewright$range16 === null || typewright$range16.parentNode === typewright$range14) {
    typewright$range14.insertBefore(typewright$range15, typewright$range16);
  }
  const note = document.createElement("p");
  note.appendChild(document.createTextNode("Allowed sites run the extension."));
  const typewright$range18 = holder;
  const typewright$range19 = note;
  const typewright$range20 = heading.nextSibling;
  if (typewright$range20 === null || typewright$range20.parentNode === typewright$range18) {
    typewright$range18.insertBefore(typewright$range19, typewright$range20);
  }
  const rows = document.createElement("ul");
  const typewright$range22 = holder;
  const typewright$range23 = rows;
  const typewright$range24 = note.nextSibling;
  if (typewright$range24 === null || typewright$range24.parentNode === typewright$range22) {
    typewright$range22.insertBefore(typewright$range23, typewright$range24);
  }
  const allow = document.createElement("label");
  allow.appendChild(document.createTextNode("Allow"));
  const allowBox = document.createElement("input");
  allowBox.type = "checkbox";
  const typewright$range27 = allow;
  const typewright$range28 = allowBox;
  const typewright$range29 = allow.firstChild;
  if (typewright$range29 === null || typewright$range29.parentNode === typewright$range27) {
    typewright$range27.insertBefore(typewright$range28, typewright$range29);
  }
  const typewright$range30 = holder;
  const typewright$range31 = allow;
  typewright$range30.insertBefore(typewright$range31, null);
  const pause = document.createElement("label");
  pause.appendChild(document.createTextNode("Pause"));
  const pauseBox = document.createElement("input");
  pauseBox.type = "checkbox";
  const typewright$range34 = pause;
  const typewright$range35 = pauseBox;
  const typewright$range36 = pause.firstChild;
  if (typewright$range36 === null || typewright$range36.parentNode === typewright$range34) {
    typewright$range34.insertBefore(typewright$range35, typewright$range36);
  }
  const typewright$range37 = holder;
  const typewright$range38 = pause;
  typewright$range37.insertBefore(typewright$range38, null);
})();
"#
  );
  std::assert_eq!(
    artifact.js(),
    r#"(function () {
  const list = document.getElementById("stc-site-list");
  if (list === null) {
    return;
  }
  const holder = list.parentNode;
  if (!(holder instanceof HTMLElement)) {
    return;
  }
  if (holder.localName !== "section") {
    return;
  }
  const heading = document.createElement("h2");
  heading.appendChild(document.createTextNode("Sites"));
  const typewright$range14 = holder;
  const typewright$range15 = heading;
  const typewright$range16 = list.nextSibling;
  if (typewright$range16 === null || typewright$range16.parentNode === typewright$range14) {
    typewright$range14.insertBefore(typewright$range15, typewright$range16);
  }
  const note = document.createElement("p");
  note.appendChild(document.createTextNode("Allowed sites run the extension."));
  const typewright$range18 = holder;
  const typewright$range19 = note;
  const typewright$range20 = heading.nextSibling;
  if (typewright$range20 === null || typewright$range20.parentNode === typewright$range18) {
    typewright$range18.insertBefore(typewright$range19, typewright$range20);
  }
  const rows = document.createElement("ul");
  const typewright$range22 = holder;
  const typewright$range23 = rows;
  const typewright$range24 = note.nextSibling;
  if (typewright$range24 === null || typewright$range24.parentNode === typewright$range22) {
    typewright$range22.insertBefore(typewright$range23, typewright$range24);
  }
  const allow = document.createElement("label");
  allow.appendChild(document.createTextNode("Allow"));
  const allowBox = document.createElement("input");
  allowBox.type = "checkbox";
  const typewright$range27 = allow;
  const typewright$range28 = allowBox;
  const typewright$range29 = allow.firstChild;
  if (typewright$range29 === null || typewright$range29.parentNode === typewright$range27) {
    typewright$range27.insertBefore(typewright$range28, typewright$range29);
  }
  const typewright$range30 = holder;
  const typewright$range31 = allow;
  typewright$range30.insertBefore(typewright$range31, null);
  const pause = document.createElement("label");
  pause.appendChild(document.createTextNode("Pause"));
  const pauseBox = document.createElement("input");
  pauseBox.type = "checkbox";
  const typewright$range34 = pause;
  const typewright$range35 = pauseBox;
  const typewright$range36 = pause.firstChild;
  if (typewright$range36 === null || typewright$range36.parentNode === typewright$range34) {
    typewright$range34.insertBefore(typewright$range35, typewright$range36);
  }
  const typewright$range37 = holder;
  const typewright$range38 = pause;
  typewright$range37.insertBefore(typewright$range38, null);
})();
"#
  );
  crate::corpus_typed::emit_typed("typed_extension_site_rows_section", module.module())?;
  Ok(())
}

#[test]
fn the_popup_hooks_are_written_into_a_hook_object_only_when_there_is_one() -> Result<(), Failure> {
  // Test: the hooks print one read of `Reflect.get(globalThis, "__STC_TEST_HOOK__")`, a test that it is a non-null
  // object, and inside it one `Reflect.set` per entry, in order, each of a typed arrow the script built.
  // Justification: an absent hook must write nothing and throw nothing, and each write must be a plain property
  // write of a function the harness can read; another guard, key or value would change these bytes.
  let module = typewright::examples::extension_popup::hook_exports()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    r#"declare var report: (a: string, b: string) => void;
(function () {
  const typewright$held0 = Reflect.get(globalThis, "__STC_TEST_HOOK__");
  if (typewright$held0 !== null && typeof typewright$held0 === "object") {
    Reflect.set(typewright$held0, "onGrantGranted", (origin: string): void => {
      report("granted", origin);
    });
    Reflect.set(typewright$held0, "onGrantDenied", (origin: string): void => {
      report("denied", origin);
    });
    Reflect.set(typewright$held0, "onReady", (): void => {
      report("ready", "yes");
    });
    Reflect.set(typewright$held0, "describeSite", (origin: string): string => "site:" + origin);
    Reflect.set(typewright$held0, "onRow", (origin: string, workflow: string, state: string): void => {
      report("row", origin + "|" + workflow + "|" + state);
    });
  }
})();
"#
  );
  std::assert_eq!(
    artifact.js(),
    r#"(function () {
  const typewright$held0 = Reflect.get(globalThis, "__STC_TEST_HOOK__");
  if (typewright$held0 !== null && typeof typewright$held0 === "object") {
    Reflect.set(typewright$held0, "onGrantGranted", (origin) => {
      report("granted", origin);
    });
    Reflect.set(typewright$held0, "onGrantDenied", (origin) => {
      report("denied", origin);
    });
    Reflect.set(typewright$held0, "onReady", () => {
      report("ready", "yes");
    });
    Reflect.set(typewright$held0, "describeSite", (origin) => "site:" + origin);
    Reflect.set(typewright$held0, "onRow", (origin, workflow, state) => {
      report("row", origin + "|" + workflow + "|" + state);
    });
  }
})();
"#
  );
  crate::corpus_typed::emit_typed("typed_extension_hook_exports", module.module())?;
  Ok(())
}

#[test]
fn the_site_key_replaces_every_code_unit_outside_ascii_letters_and_digits() -> Result<(), Failure> {
  // Test: the site key prints `siteOrigin.replace(/[^a-zA-Z0-9]/g, () => "-")` after its prefix.
  // Justification: the id is frozen in users' profiles, so its pattern, flag and replacement are pinned byte for byte,
  // and its digest reads the literal as `(regex \"[^a-zA-Z0-9]\" \"g\")`.
  let module = typewright::examples::extension_popup::site_key()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    r#"declare var siteOrigin: string;
declare var report: (a: string, b: string) => void;
(function () {
  const key = "stc-non-catalog-" + siteOrigin.replace(/[^a-zA-Z0-9]/g, () => "-");
  report("key", key);
})();
"#
  );
  std::assert_eq!(
    artifact.js(),
    r#"(function () {
  const key = "stc-non-catalog-" + siteOrigin.replace(/[^a-zA-Z0-9]/g, () => "-");
  report("key", key);
})();
"#
  );
  std::assert!(
    crate::corpus::digest::digest(module.module(), false)
      .contains("(regex \"[^a-zA-Z0-9]\" \"g\")"),
    "{}",
    crate::corpus::digest::digest(module.module(), false)
  );
  crate::corpus_typed::emit_typed("typed_extension_site_key", module.module())?;
  Ok(())
}

#[test]
#[cfg(feature = "dom-html")]
fn the_toggle_listens_for_change_on_a_built_checkbox_widened_to_html_element() -> Result<(), Failure>
{
  // Test: the toggle prints the built checkbox, its insertion, and `addEventListener("change", …)` on it, with the
  // handler reading `toggle.checked`.
  // Justification: `widen` prints nothing, so the listener is on the very element the script built.
  let module = typewright::examples::extension_popup::toggle_listener()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    r#"declare var report: (a: string, b: string) => void;
(function () {
  const found = document.getElementById("toggles");
  if (!(found instanceof HTMLDivElement)) {
    return;
  }
  const toggle = document.createElement("input");
  toggle.type = "checkbox";
  const typewright$range11 = found;
  const typewright$range12 = toggle;
  typewright$range11.insertBefore(typewright$range12, null);
  toggle.addEventListener("change", (event: Event): void => {
    report("checked", String(toggle.checked));
  }, false);
})();
"#
  );
  std::assert_eq!(
    artifact.js(),
    r#"(function () {
  const found = document.getElementById("toggles");
  if (!(found instanceof HTMLDivElement)) {
    return;
  }
  const toggle = document.createElement("input");
  toggle.type = "checkbox";
  const typewright$range11 = found;
  const typewright$range12 = toggle;
  typewright$range11.insertBefore(typewright$range12, null);
  toggle.addEventListener("change", (event) => {
    report("checked", String(toggle.checked));
  }, false);
})();
"#
  );
  crate::corpus_typed::emit_typed("typed_extension_toggle", module.module())?;
  Ok(())
}

#[test]
#[cfg(feature = "dom-core")]
fn the_verb_dispatch_narrows_a_string_to_the_literal_union_and_matches_it() -> Result<(), Failure> {
  // Test: the dispatch prints `if (!(verb === "open" || verb === "close" || verb === "toggle")) { return; }` and a
  // switch with one case per verb; the audit projection types `fallback` as `"open" | "close" | "toggle"`.
  // Justification: an unlisted string must return before any arm, and the union is what TypeScript narrows to.
  let module = typewright::examples::extension_popup::verb_dispatch()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    r#"declare var requestedVerb: string;
declare var report: (a: string, b: string) => void;
(function () {
  const fallback = "open";
  const verb = requestedVerb;
  if (!(verb === "open" || verb === "close" || verb === "toggle")) {
    return;
  }
  switch ((verb as "open" | "close" | "toggle")) {
    case "open": {
      report("verb", "opened");
      break;
    }
    case "close": {
      report("verb", "closed");
      break;
    }
    case "toggle": {
      report("verb", "toggled");
      break;
    }
  }
})();
"#
  );
  std::assert_eq!(
    artifact.js(),
    r#"(function () {
  const fallback = "open";
  const verb = requestedVerb;
  if (!(verb === "open" || verb === "close" || verb === "toggle")) {
    return;
  }
  switch ((verb)) {
    case "open": {
      report("verb", "opened");
      break;
    }
    case "close": {
      report("verb", "closed");
      break;
    }
    case "toggle": {
      report("verb", "toggled");
      break;
    }
  }
})();
"#
  );
  std::assert!(
    artifact
      .audit_ts()
      .contains("  const fallback: \"open\" | \"close\" | \"toggle\" = \"open\";\n"),
    "{}",
    artifact.audit_ts()
  );
  crate::corpus_typed::emit_typed("typed_extension_verb_dispatch", module.module())?;
  Ok(())
}

/// `name: ty` as a parameter or declaration binding.
fn typed_binding(
  name: &str,
  ty: typewright::domain::ts_module::types::TsType,
) -> Result<typewright::domain::ts_module::binding::Binding, Failure> {
  Ok(typewright::domain::ts_module::binding::Binding::typed(
    typewright::domain::js_literal::js_ident::JsIdent::new(name)?,
    ty,
  ))
}

/// A read of `name`.
fn read_name(name: &str) -> Result<Expr, Failure> {
  Ok(Expr::ident(
    typewright::domain::js_literal::js_ident::JsIdent::new(name)?,
  ))
}

/// `const joined: unknown = await import(base + 'it\'s "q" </script>.js');` and `const picked: unknown = await
/// import(flag ? 'a.js' : 'b.js');`, each specifier computed when the program runs.
fn computed_import_constants() -> Result<std::vec::Vec<Stmt>, Failure> {
  let unknown = typewright::domain::ts_module::types::TsType::Unknown;
  let joined = Expr::await_of(Expr::dynamic_import_computed(Expr::binary(
    typewright::domain::ts_module::binary_op::BinaryOp::Add,
    read_name("base")?,
    Expr::string("it's \"q\" </script>.js"),
  )));
  let picked = Expr::await_of(Expr::dynamic_import_computed(Expr::conditional(
    read_name("flag")?,
    Expr::string("a.js"),
    Expr::string("b.js"),
  )));
  Ok(std::vec![
    Stmt::Const {
      binding: typed_binding("joined", unknown.clone())?,
      init: joined,
    },
    Stmt::Const {
      binding: typed_binding("picked", unknown)?,
      init: picked,
    },
  ])
}

/// A classic script: `const load = async (base: string, flag: boolean): Promise<void> => { try { <the two
/// computed imports> } catch {} };`.
fn computed_import_program() -> Result<typewright::domain::ts_module::module::TsModule, Failure> {
  let load = Expr::async_arrow(
    std::vec![
      typed_binding("base", typewright::domain::ts_module::types::TsType::String)?,
      typed_binding(
        "flag",
        typewright::domain::ts_module::types::TsType::Boolean
      )?,
    ],
    Some(typewright::domain::ts_module::types::TsType::promise(
      typewright::domain::ts_module::types::TsType::Void,
    )),
    std::vec![Stmt::Try {
      block: computed_import_constants()?,
      rest: typewright::domain::ts_module::try_rest::TryRest::Catch(
        typewright::domain::ts_module::try_rest::CatchClause {
          param: None,
          body: std::vec![],
        },
      ),
    }],
  );
  Ok(typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    std::vec![Stmt::Const {
      binding: typewright::domain::ts_module::binding::Binding::untyped(
        typewright::domain::js_literal::js_ident::JsIdent::new("load")?,
      ),
      init: load,
    }],
  ))
}

#[test]
fn a_classic_script_awaits_two_computed_dynamic_imports_inside_a_try() -> Result<(), Failure> {
  // Test: a classic script whose async arrow takes `base` and `flag` and awaits the import of `base + 'it\'s "q"
  // </script>.js'` and of `flag ? 'a.js' : 'b.js'` inside a `try` prints each import in its own group, the specifier
  // whole and its string through the one encoder, asserted `Promise<unknown>` in TypeScript and bare in JavaScript;
  // the model's digest pins the same tree; the pair joins the corpus the oracle parses.
  // Justification: a specifier computed at run time is printed text the oracle must parse back to the model's tree,
  // in both projections, with no group added inside the call and the hazard string unable to close a script element.
  let module = computed_import_program()?;
  let artifact = typewright::domain::compile_native::compile_native(&module);
  assert_eq!(
    artifact.ts(),
    "(function () {\n  const load = async (base: string, flag: boolean): Promise< void> => {\n    try {\n      const joined: unknown = await (import(base + 'it\\'s \"q\" \\u003c/script>.js') as Promise< unknown>);\n      const picked: unknown = await (import(flag ? 'a.js' : 'b.js') as Promise< unknown>);\n    } catch {}\n  };\n})();\n"
  );
  assert_eq!(
    artifact.js(),
    "(function () {\n  const load = async (base, flag) => {\n    try {\n      const joined = await (import(base + 'it\\'s \"q\" \\u003c/script>.js'));\n      const picked = await (import(flag ? 'a.js' : 'b.js'));\n    } catch {}\n  };\n})();\n"
  );
  assert!(!artifact.js().contains("</script"), "{}", artifact.js());
  assert_eq!(
    crate::corpus::digest::digest(&module, false),
    "(program (iife (const (bind load) (asyncarrow (params (bind base) (bind flag)) (body (try (block (const (bind joined) (await (dynimport (binary add (name base) (str \"it's \\\"q\\\" </script>.js\"))))) (const (bind picked) (await (dynimport (cond (name flag) (str \"a.js\") (str \"b.js\")))))) (catch)))))))"
  );
  crate::corpus::emit("dynamic_import_computed", &module)?;
  Ok(())
}

#[test]
fn never_and_function_types_with_a_rest_print_their_typescript_spelling() -> Result<(), Failure> {
  // Test: a classic script declaring `let`s typed `never`, `never[]`, `never | null`, a function of a rest alone
  // (`(...args: never[]) => unknown`), of a parameter and a rest, of a rest whose element is a union and one whose
  // element is a function type, a function with a rest in a union, as an array element and as a parameter of another
  // function, and an arrow whose return type is a function with a rest, prints the pinned TypeScript and JavaScript;
  // the model's digest pins the same tree.
  // Justification: the rest holds its ELEMENT type and the printer writes `E[]`, so `(...xs: string | number[])` would
  // be a rest of another type; the element is grouped exactly as an array's, and the whole function type is grouped
  // wherever `FunctionOf` is, since `(...a: never[]) => unknown | null` is a function returning `unknown | null`.
  // The pair is not written to the corpus: the oracle (`oracle/src/digest.rs`) does not read `never` or a rest
  // parameter yet, so the model's digest is pinned here by hand, from the grammar.
  type Ty = typewright::domain::ts_module::types::TsType;
  let ident = typewright::domain::js_literal::js_ident::JsIdent::new;
  let declare = |text: &str, ty: Ty| -> Result<Stmt, Failure> {
    Ok(Stmt::Let {
      binding: typewright::domain::ts_module::binding::Binding::typed(ident(text)?, ty),
      init: None,
    })
  };
  let callback = || Ty::function(vec![], Ty::Void);
  let spread = || -> Result<Ty, Failure> {
    Ok(Ty::function_with_rest(
      vec![],
      (ident("args")?, Ty::Never),
      Ty::Unknown,
    ))
  };
  let body = vec![
    declare("a", Ty::Never)?,
    declare("b", Ty::array(Ty::Never))?,
    declare("c", Ty::Never.or_null())?,
    declare("d", spread()?)?,
    declare(
      "e",
      Ty::function_with_rest(
        vec![(ident("tabId")?, Ty::Number)],
        (ident("ids")?, Ty::String),
        Ty::Void,
      ),
    )?,
    declare(
      "f",
      Ty::function_with_rest(
        vec![],
        (ident("xs")?, Ty::union(Ty::String, Ty::Number)),
        Ty::Void,
      ),
    )?,
    declare(
      "g",
      Ty::function_with_rest(
        vec![(ident("x")?, Ty::String), (ident("y")?, Ty::Number)],
        (ident("fs")?, callback()),
        Ty::Boolean,
      ),
    )?,
    declare("h", spread()?.or_null())?,
    declare("i", Ty::union(Ty::Null, spread()?))?,
    declare("j", Ty::array(spread()?))?,
    declare(
      "k",
      Ty::function(vec![(ident("run")?, spread()?)], Ty::Void),
    )?,
    Stmt::Const {
      binding: typewright::domain::ts_module::binding::Binding::untyped(ident("l")?),
      init: Expr::arrow(
        vec![],
        Some(spread()?),
        vec![Stmt::Return(Some(Expr::arrow(vec![], None, vec![])))],
      ),
    },
  ];
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    body,
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  let a: never;\n  let b: never[];\n  let c: never | null;\n  let d: (...args: never[]) => unknown;\n  let e: (tabId: number, ...ids: string[]) => void;\n  let f: (...xs: (string | number)[]) => void;\n  let g: (x: string, y: number, ...fs: (() => void)[]) => boolean;\n  let h: ((...args: never[]) => unknown) | null;\n  let i: null | ((...args: never[]) => unknown);\n  let j: ((...args: never[]) => unknown)[];\n  let k: (run: (...args: never[]) => unknown) => void;\n  const l = (): ((...args: never[]) => unknown) => {\n    return () => {};\n  };\n})();\n"
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  let a;\n  let b;\n  let c;\n  let d;\n  let e;\n  let f;\n  let g;\n  let h;\n  let i;\n  let j;\n  let k;\n  const l = () => {\n    return () => {};\n  };\n})();\n"
  );
  std::assert_eq!(
    crate::corpus::digest::digest(&module, true),
    "(program (iife (let (bind a (ty never))) (let (bind b (ty array (ty never)))) (let (bind c (ty union (ty never) (ty null)))) (let (bind d (ty fn (params (rest (bind args (ty array (ty never))))) (returns (ty unknown))))) (let (bind e (ty fn (params (bind tabId (ty number)) (rest (bind ids (ty array (ty string))))) (returns (ty void))))) (let (bind f (ty fn (params (rest (bind xs (ty array (ty union (ty string) (ty number)))))) (returns (ty void))))) (let (bind g (ty fn (params (bind x (ty string)) (bind y (ty number)) (rest (bind fs (ty array (ty fn (params) (returns (ty void))))))) (returns (ty boolean))))) (let (bind h (ty union (ty fn (params (rest (bind args (ty array (ty never))))) (returns (ty unknown))) (ty null)))) (let (bind i (ty union (ty null) (ty fn (params (rest (bind args (ty array (ty never))))) (returns (ty unknown)))))) (let (bind j (ty array (ty fn (params (rest (bind args (ty array (ty never))))) (returns (ty unknown)))))) (let (bind k (ty fn (params (bind run (ty fn (params (rest (bind args (ty array (ty never))))) (returns (ty unknown))))) (returns (ty void))))) (const (bind l) (arrow (params) (returns (ty fn (params (rest (bind args (ty array (ty never))))) (returns (ty unknown)))) (body (return (arrow (params) (body))))))))"
  );
  Ok(())
}

#[test]
fn an_interface_prints_alone_with_no_export_through_the_ambient_door() -> Result<(), Failure> {
  // Test: the extension's `StcChromeScripting`, one member `executeScript` typed a function of `details` (an object
  // of `target: { tabId: number; documentIds?: string[] }`, `func: (...args: never[]) => unknown` and `args?:
  // unknown[]`) returning `Promise<{ result?: unknown }[]>`, printed through `print_ambient_interface`, is the pinned
  // text byte for byte, with no `export` and nothing after the closing brace, in either style; an empty interface is
  // `interface Name {}`; a string literal member is quoted as the style says; and the same declaration exported as a module item prints `export ` and then the same text.
  // Justification: a declaration file that holds an `export` is a module, and its interfaces no longer merge with the
  // script-scope interface of the same name; the door must print the one body an exported interface prints, with
  // only the `export` left out, so the two can never drift.
  type Ty = typewright::domain::ts_module::types::TsType;
  let ident = typewright::domain::js_literal::js_ident::JsIdent::new;
  let member = typewright::domain::ts_module::member_name::MemberName::new;
  let required = typewright::domain::ts_module::type_member::TypeMember::required;
  let optional = typewright::domain::ts_module::type_member::TypeMember::optional;
  let name = |text: &str| -> Result<typewright::domain::ts_module::type_name::TypeName, Failure> {
    Ok(typewright::domain::ts_module::type_name::TypeName::new(
      ident(text)?,
    )?)
  };
  let target = Ty::object(vec![
    required(member("tabId")?, Ty::Number),
    optional(member("documentIds")?, Ty::array(Ty::String)),
  ]);
  let details = Ty::object(vec![
    required(member("target")?, target),
    required(
      member("func")?,
      Ty::function_with_rest(vec![], (ident("args")?, Ty::Never), Ty::Unknown),
    ),
    optional(member("args")?, Ty::array(Ty::Unknown)),
  ]);
  let result = Ty::array(Ty::object(vec![optional(member("result")?, Ty::Unknown)]));
  let scripting = typewright::domain::ts_module::interface_decl::InterfaceDecl::new(
    name("StcChromeScripting")?,
    vec![required(
      member("executeScript")?,
      Ty::function(vec![(ident("details")?, details)], Ty::promise(result)),
    )],
  )?;
  let expected = "interface StcChromeScripting {\n  executeScript: (details: { target: { tabId: number; documentIds?: string[] }; func: (...args: never[]) => unknown; args?: unknown[] }) => Promise<{ result?: unknown }[]>;\n}";
  for style in [
    typewright::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
  ] {
    std::assert_eq!(
      typewright::domain::ts_module::ambient_interface_printer::print_ambient_interface(
        &scripting, style
      ),
      expected
    );
  }
  let empty =
    typewright::domain::ts_module::interface_decl::InterfaceDecl::new(name("Empty")?, vec![])?;
  std::assert_eq!(
    typewright::domain::ts_module::ambient_interface_printer::print_ambient_interface(
      &empty,
      typewright::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    ),
    "interface Empty {}"
  );
  let tagged = typewright::domain::ts_module::interface_decl::InterfaceDecl::new(
    name("Tagged")?,
    vec![required(
      member("kind")?,
      Ty::StringLiteral(String::from("page")),
    )],
  )?;
  for (style, text) in [
    (
      typewright::domain::ts_module::print_style::PrintStyle::DoubleQuote,
      "interface Tagged {\n  kind: \"page\";\n}",
    ),
    (
      typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
      "interface Tagged {\n  kind: 'page';\n}",
    ),
  ] {
    std::assert_eq!(
      typewright::domain::ts_module::ambient_interface_printer::print_ambient_interface(
        &tagged, style
      ),
      text
    );
  }
  let module = typewright::domain::ts_module::module::TsModule::module(
    typewright::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    vec![Item::ExportInterface(scripting)],
  );
  std::assert_eq!(
    typewright::domain::compile_native::compile_native(&module).ts(),
    std::format!("export {expected}\n")
  );
  Ok(())
}

#[test]
fn optional_indexes_are_emitted_for_the_oracle() -> Result<(), Failure> {
  // Test: a classic script holding an optional index alone, after an optional member, continued by a member and by a
  // call, under a `??`, as a `new` callee and as the object of an assignment target prints the pinned bytes twice and
  // is written to the corpus as `optional_index`.
  // Justification: where a chain ends decides what is skipped. The oracle reads `(chain ...)` where oxc ends each
  // chain and `(optindex ...)` for each optional index, so a group the printer added or dropped, or a `?.` it lost,
  // moves the wrapper or the word and the digests differ.
  let member = typewright::domain::ts_module::member_name::MemberName::new;
  let opt = |object: Expr| -> Result<Expr, Failure> {
    Ok(Expr::optional_index(
      object,
      typewright::domain::ts_module::index_key::IndexKey::string("2fa")?,
    ))
  };
  let place = typewright::domain::ts_module::reference::Reference::Member {
    object: Box::new(opt(name("a")?)?),
    property: member("b")?,
  };
  let shapes = vec![
    opt(name("a")?)?,
    opt(Expr::optional_member(name("S0")?, member("STORE")?))?,
    Expr::member(opt(name("a")?)?, member("b")?),
    Expr::call(opt(name("a")?)?, vec![name("d")?]),
    Expr::binary(
      typewright::domain::ts_module::binary_op::BinaryOp::Coalesce,
      opt(name("a")?)?,
      Expr::string("none"),
    ),
    Expr::construct(opt(name("a")?)?, vec![]),
    Expr::assign(place, name("d")?),
  ];
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    shapes.into_iter().map(Stmt::Expression).collect(),
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact,
    typewright::domain::compile_native::compile_native(&module)
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  a?.['2fa'];\n  S0?.STORE?.['2fa'];\n  a?.['2fa'].b;\n  a?.['2fa'](d);\n  a?.['2fa'] ?? 'none';\n  new (a?.['2fa'])();\n  (a?.['2fa']).b = d;\n})();\n"
  );
  crate::corpus::emit("optional_index", &module)?;
  Ok(())
}
