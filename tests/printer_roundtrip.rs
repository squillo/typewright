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
//! - 2026-10-24T00:10:00Z @AI(PRD-875-EXT P2): NEW.
//! - 2026-11-01T15:18:19Z @AI(PRD-875-EXT P11 step A1): the generator draws conditional expressions (`Ex::Cond`) too, and the vacuity guard requires
//!   `(cond ` in the digests; the 256 programs are a new population (one more kind of node to draw), still deterministic.
//!   One more test hands the oracle the conditional shapes whose grouping matters, by hand (`cond`).

// The crate's other dependencies are not exercised here; the house marker keeps
// `unused_crate_dependencies` (workspace `warn`) quiet for this test target.
extern crate hexser as _;
extern crate serde_json as _;
extern crate squillo_neutrality_guard as _;
extern crate thiserror as _;
extern crate trybuild as _;
// Present only when the optional parse-only `syntax` feature is on (an `--all-features` leg).
#[cfg(feature = "syntax")]
extern crate boa_ast as _;
#[cfg(feature = "syntax")]
extern crate boa_interner as _;
#[cfg(feature = "syntax")]
extern crate boa_parser as _;

mod corpus;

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
      typewright::domain::ts_module::reference::Reference::Name(read(*at)?),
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
      typewright::domain::ts_module::print_style::PrintStyle::HouseClassic,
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
        typewright::domain::ts_module::print_style::PrintStyle::HouseClassic,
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
    corpus::emit(&name, &module)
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
        .insert(corpus::digest::digest(&module, typed));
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
    "(ty dom ",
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
    typewright::domain::ts_module::print_style::PrintStyle::HouseClassic,
    values.into_iter().map(Stmt::Expression).collect(),
  );
  std::assert_eq!(
    typewright::domain::compile_native::compile_native(&module),
    typewright::domain::compile_native::compile_native(&module)
  );
  corpus::emit("cond", &module)?;
  Ok(())
}
