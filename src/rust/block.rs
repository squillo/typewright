//! `Block`: the statements of one function body, built under the typing and scope rules.
//!
//! A block is the only place a statement can be written. Every statement it accepts has been
//! checked: each declaration it reads is in a scope that is still open (`OutOfScope` otherwise), a
//! new name is not already visible (`Redeclared` otherwise), and every operand has the type its
//! position wants (a Rust compile error otherwise). The type `R` is the enclosing function's return
//! type; the early-return guards exist only in a `void` block, so `return;` can never contradict a
//! signature.
//!
//! A global the script reads by its name holds that name from its first read: a class (`instanceof C`, `class_of`,
//! `class_constant`, `construct`), `String` (`string_of`), `Date` (`date_now`) and `Error` (`new_error`,
//! `throw_error`) and, with `dom-core`, a generated global (`innerWidth`). The script cannot declare the name
//! afterwards, and a read while one of the script's own declarations holds it is `Redeclared`, since the name would
//! read that declaration (the owner's rulings "Reserve read class names" and "Read holds the name"). The printed bytes
//! are those of a plain read.
//!
//! The type `At` is where the script runs (TW-10 E3): every block of a script carries the place its `Script`
//! constructor fixed, and `document` exists only where `At: Has<Dom>`. A DOM value the typed layer can hold (an
//! element, an event, a node list) is reached from `document`, from a class (`class_of`, `construct`) or from a
//! generated global, and each of those asks `Has<Dom>`, so the DOM stays out of a service worker's or a worker's
//! script: a compile error, not a `ReferenceError` at run time. A global every place has that yields no DOM value
//! (`atob`, `isSecureContext`) asks nothing. A builder that yields a DOM value without `document` must ask `Has<Dom>`
//! itself.
//!
//! Narrowing is a statement, not a cast: `guard_instance_of` and `guard_not_null` push the
//! `if (...) { return; }` TypeScript itself narrows on, and hand back a NEW handle of the narrowed
//! type. That handle is valid only in the block that proved it, so it cannot outlive the proof.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW. Constants, expression statements, `if`,
//!   zero-parameter `void` arrows, typed event listeners, member assignment and the two guards.
//! - 2026-10-23T00:40:00Z @AI(typewright-v1 TW-4): the narrowing forms the shipped `ended` and `play`
//!   listeners need: `if_instance_of` (narrow inside an `if`), `if_unknown_function` (narrow an
//!   `unknown` to `Function`), `null_or` (`x === null || <rhs using x narrowed>`) and
//!   `guard_instance_of_or` (an early-return guard with an extra bail condition on the narrowed
//!   value); plus `global_this` and `reflect_get` for `Reflect.get(globalThis, key)`.
//! - 2026-11-06T01:05:04Z @AI(typewright-v1 D0): the `addEventListener` member name is the `host_member::ADD_EVENT_LISTENER` const, not a string literal.
//! - 2026-11-18T21:50:53Z @AI(typewright-v1 TW-11, typed index, on the owner's ruling "Typed index + Trusted Types"): `array` (an array literal of one or more `T`) and `guard_defined` (`if (subject === undefined) { return; }`); two tests.
//! - 2026-11-19T00:03:26Z @AI(typewright-v1 TW-11, record read, on the owner's rulings "Own-property guard" and "Annotated const"): `record` (`const name: Record<string, T> = { ... };`, the one annotated `const`; a `__proto__` key and a key written twice refused) and `record_get` (`Object.prototype.hasOwnProperty.call(r, k) ? r[k] : undefined`, `T | undefined`, r and k declared names); three tests.
//! - 2026-11-19T02:26:37Z @AI(typewright-v1 TW-11, write contract, on the owner's rulings "All three" and "Annotated const" (the map card)): `map` (`const name: Map<string, T> = new Map();`); two tests.
//! - 2026-11-19T02:34:36Z @AI(typewright-v1 TW-11, write contract, on the owner's rulings "All three" and "Write only; reads guarded"): `if_slot` (`if (Number.isInteger(i) && i >= 0 && i < a.length) { body }`, the body holding a `Slot`) and `set_slot` (`a[i] = v;`); one test (the slot's escape is a compile-fail case, `slot_escapes_the_check`).
//! - 2026-11-19T03:11:47Z @AI(typewright-v1 TW-11, write contract, on the owner's rulings "All three", "Typed key, no guard", "Object type" and "Read and write"): `keyed_record` (`const name: { a: T; b: T } = { a: …, b: … };`, returning a `KeyedRecord`) and `set_key` (`record[key] = value;`, no run-time check).
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-20T06:29:23Z @AI(typewright-v1 TW-10 E3, the typed environment typestate): `Block` gains its place `At: Place`, appended last with the field `place`; every nested block keeps it; `document` asks `At: Has<Dom>`.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-22T22:13:51Z @AI(typewright-v1 TW-7 (c) FnN, on the owner's rulings "Exact type only", "Fn1 through Fn5 now", "Void returns only" and "Map structurally"): `void_arrow1` to `void_arrow5` (`(a: A, ...): void => { body }`, typed `Fn1` to `Fn5`) over one `parameter` helper, appended LAST; `add_event_listener` builds its listener with `void_arrow1`, which replaces `listener_body` (no printed byte changes); their tests, appended LAST.
//! - 2026-11-22T23:51:45Z @AI(typewright-v1 TW-7 (c) FnN, mutant X560): the test that a listener's reads reach the arrow around it, appended LAST.
//! - 2026-11-23T14:07:39Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's ruling "Enum is the marker"): `literal`, appended LAST with `dom-core`: a literal type's value as an expression.
//! - 2026-11-23T17:50:47Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's ruling "Annotate the const"): `constant` annotates a `const` whose value is an object or array literal of a type that `widens`, so TypeScript keeps a literal type it holds; `array`'s doc says so.
//! - 2026-11-24T16:05:04Z @AI(typewright-v1 TW-7 (c) constants, on the owner's ruling "Read by name"): `class_constant`, appended LAST with `dom-core`: a DOM constant read from its owner's class (`Node.ELEMENT_NODE`); its tests are in `dom_constant.rs`, beside the type, as `literal`'s are in `literal_enum.rs`.
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) class reads, on the owner's rulings "Class handle", "DOM for now" and "Reserve read class names"): `class_of` (a class as a `ClassOf<C>`, asking `Has<Dom>`, with `dom-core`) and the private `read_class`, appended LAST; `if_instance_of`, `guard_instance_of`, `guard_instance_of_or` and `class_constant` read their class through `read_class`, which holds the class's name (`Scope::ambient`), so the script's own declaration of it, before or after, is `Redeclared`; `class_constant` takes `&mut self` for that; no printed byte changes; the doc says so and the E3 paragraph names the class; their tests, appended LAST.
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) gated globals, on the owner's rulings "DOM unless shared" and "Read holds the name"): the crate-private `global_read` and `global_call` that the generated globals end in, appended LAST with `dom-core`; the E3 paragraph names the globals; their tests, appended LAST.
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): `listen`, appended LAST with `dom-core`: a listener on any target lib.dom.d.ts keys by an event map, its handler's event derived from the target's map and the key; `add_event_listener` is unchanged; its tests, over probe keys, a probe map and a probe target, appended LAST in a `dom-core` module.
//! - 2026-11-28T20:38:57Z @AI(typewright-v1 iteration landing I2, on the owner's ruling "Expression body when it can"): derive the signatures of value arrows and check their returned reads in the open frame.
//! - 2026-11-28T20:40:00Z @AI(typewright-v1 iteration landing I4, on the owner's ruling "Replace with a match"): build one scoped match arm per literal and retain its free reads.
//! - 2026-11-28T21:05:33Z @AI(typewright-v1 TW-11 L8, on the owner's ruling "Object spread, Nested rest, Class static blocks, Run-time computed key"): build fresh typed records with a computed string key and an optional same-type spread.
//! - 2026-11-28T21:05:19Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Support consumer-declared globals and constant script URLs.
//! - 2026-11-28T22:44:08Z @AI(typewright-v1 CRIT-1 take-in, on the owner's ruling "we NEVER hardcord a vendor into typewright"): the three value-arrow tests build their scope for `Environment::Page`, since `Scope::new` now takes the environment its root block runs in.
//! - 2026-11-28T22:15:44Z @AI(typewright-v1 TW-11 typed async, on the owner's ruling "Expression body when it can"): build an async arrow inside its own frame and derive its settled return type.
//! - 2026-11-28T22:21:01Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): accept checked Unicode names at constant and parameter positions.
//! - 2026-11-28T23:39:45Z @AI(typewright-v1 TW-11 take-in, on the owner's ruling "Object spread, Nested rest, Class static blocks, Run-time computed key"): `record_with` and its helper `declare_record` take a `BindingName`, as every typed binding does since the Unicode binding landing, so a record update can be named with a checked Unicode name.
//! - 2026-11-29T01:02:50Z @AI(typewright-v1 CRIT-1 integrity, on the owner's ruling "Optional SHA-384 (Recommended)"): `load_script` refuses a malformed `ScriptUrl::INTEGRITY` and passes a digest to the loader.
//! - 2026-11-29T17:31:17Z @AI(typewright-v1 foreign function arity, on the owner's ruling "Fn0 to Fn3 (Recommended)"): Call zero-, two- and three-argument host functions with their declared types.
//! - 2026-11-29T17:34:37Z @AI(typewright-v1 FD, on the owner's ruling "as D at construction (Recommended)"): keep the existing widening-const annotation for an asserted dictionary literal.
//! - 2026-11-29T17:32:59Z @AI(typewright-v1 FS, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Record a successful load in the current frame.
//! - 2026-11-29T19:24:24Z @AI(typewright-v1 TW-4 audit projection, per the PRD's §3.6 "The audit projection" and §3.2 "derived, never supplied"): keep a spellable inferred const type for QA.
//! - 2026-11-29T21:45:53Z @AI(typewright-v1 TW-7 overloads slice 2, on the owner's ruling "Checked args to Block::construct (Recommended)"): `construct`, appended LAST with `dom-core`: `new Class(operands)` from a class marker's checked constructor arguments, reading the class through `read_class` and checking the arguments' scopes; the E3 paragraph and the class reads name it; its tests, appended LAST in a `dom-webaudio` module.
//! - 2026-12-01T13:35:33Z @AI(typewright-v1 G4 ARIA state, on the owner's ruling "Generated ARIA properties (Recommended)"): `null`, appended LAST: the literal `null` as a `P | null`, which a generated setter of a `T | null` property takes (`toggle.ariaPressed = null;`).
//! - 2026-12-01T15:27:26Z @AI(typewright-v1 tour gap G4, on the owner's ruling "constant refuses bare null (Recommended)"): `constant` refuses a bare `null` initializer with `BuildError::NullConstant`, before it declares anything; the test, appended LAST.
//! - 2026-12-01T18:10:48Z @AI(typewright-v1 tour gap G8, on the owner's ruling "Build all three (Recommended)"): `string_of` (`String(value)` of a number or a boolean, holding `String`), `number_of` (`Number(text)` of a string) and `date_now` (`Date.now()`, holding `Date`), appended LAST; the paragraph on globals read by name names `String` and `Date`; their tests, appended LAST.
//! - 2026-12-01T18:27:45Z @AI(typewright-v1 tour gap G9, on the owner's rulings "Typed list recursion (Recommended)" and "Arm ends the step (Recommended)"): the `scope` field and `push`, `child` and `framed` are `pub(crate)`, so `Block::walk` and `WalkBody::when`, each in its own file, build their bodies as `if_` does; no behaviour changed.
//! - 2026-12-03T20:29:30Z @AI(typewright-v1 G5/G6, on the owner's ruling "Sealed timer cell (Recommended)"): Integrate the typed timer door and cell on the current scoped builder.
//! - 2026-12-03T20:33:56Z @AI(typewright-v1 G8, on the owner's ruling "Refuse an all-null array (Recommended)"): Check the numeric guard and array construction contract.
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T13:41:20Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): `statements`, appended last: the statements built so far, which `Block::define` reads to refuse one that could run code before a forward function's body exists; no behaviour changed.
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): `parameter` annotates a type with no plain spelling by its `local_spelling` and registers the declarations it names (a state record holding a decoded record, a nullable decoded record); no printed byte of an existing program changes.
//! - 2026-12-12T18:24:57Z @AI(typewright-v1 0.2.0 Phase B, on the owner's ruling "Contracts only (Recommended)"): `if_unknown_function` removed: it only fed the retired untyped call, and a value read from the page is narrowed by a declared contract (`Ex<Unknown>::narrow`) instead.
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): `load_script` no longer refuses a source at run time: `script_url!` checks the URL and the digest at `cargo check`, and `load_script` asserts the same `const fn` checks after monomorphization, the backstop of a source that bypassed the seal (`BuildError::InvalidScriptUrl` and `InvalidScriptIntegrity` are gone). Nothing else in this file changed.
//! - 2026-12-14T07:24:47Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Yes, all of Phase C (Recommended)"): `statements` removed (only `Block::define` read it); each arrow builder's body moves, unchanged in what it builds, into a crate-private builder of the same arrow as a `Lambda` with the parts its function declaration needs, a `GapArrow` (`void_lambda`, `void_lambda1` to `void_lambda5`, `lambda1`, `lambda2`, `async_lambda1`, `async_lambda`, `async_void_lambda`, with `void_lambda_of`, appended last), which `Gap`'s arrow builders return and the block's give as the `Ex` they gave before; `finish_value_arrow` and `async_body` give that `Lambda`; no signature of a public builder and no printed byte changes.
//! - 2026-12-14T15:05:00Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): `keyed_record` is `keyed_record::<K, T>(name, values)`: the keys are a `record_keys!` key set `K`, declared in `K::KEYS`' order, and each value is `values(key)`, a closure whose `match` must name every key (E0004); it returns a `KeyedRecord<'s, K, T>` and keeps no key list. Its `DuplicateKey`, member-name and `__proto__` checks stay, unchanged, as the backstop of a key set whose seal was bypassed through `__private`, since `record_keys!` refuses each at `cargo check`; the documentation says so. In the tests, the keyed records are declared over `record_keys!` key sets, and the refusals of a key set's names are written by hand with their seals, as only that bypass could: the assertions and expected values of those refusals, of `Redeclared` and of `Unannotatable` are unchanged; the `UnknownKey` assertions of a key the record was not declared with are gone, since such a key no longer compiles (`tests/ui/typed/keyed_record_key_of_another_record.rs`).
//! - 2026-12-22T02:20:55Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): `foreign_read` and every `foreign_call*` take a `ForeignGlobal<_, P>` with `P: Includes<At, I>`, `I` inferred, so reading or calling a foreign global in a place it was not declared for is a compile error; the run-time check and its `BuildError::ForeignGlobal` are gone, and the three value-arrow tests build their scope with `Scope::new()` (census mechanism D).
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): every marker is spelled, so no door refuses a type as `Unannotatable`: `record`, `record_with`, `map`, `keyed_record`, `parameter` and `finish_value_arrow` annotate from `Ty::spelling` through `Block::annotation`, which registers the declarations of the script's own a spelling names and holds the classes it queries (`parameter`'s `local_data` and `local_spelling` arms fold into it); `constant` annotates a fresh literal that widens from `Ty::widening`, with no refusal arm, and holds the classes its audit's inferred type queries; `match_literal`'s silent `string` fallback is gone, since every literal set is spelled; the docs say so; the tests that asserted `Unannotatable` (a record, a map and a keyed record of functions, a parameter and a listener of `EventTarget`, a value arrow of an `EventTarget` parameter and of a function result, a record update of a function) now pin the printed TypeScript, and the test markers deliver or spell `EventTarget` and `Document`.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): a fresh literal of a type that widens is annotated through `Block::annotation` with its `widening` spelling, and `match_literal` asserts the subject's `spelling`, in place of `Spelling::plain_type`, which is gone; `global_call` reads its callee as the ambient name's identifier, as `AnyFunction` is gone; the test probe gives `spelling`.
//! - 2026-12-22T04:01:08Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's rulings "Where T | null wanted (Recommended)" and "Yes, re-cut as a pin (Recommended)"): `null` gives a bare `null` as `Ex<TsNull>`, with no type argument; `constant` asks `T: Declarable` (`constant<T: Declarable>`) and no longer refuses a bare `null` at run time, since one does not compile there; `array` asks `T: Declarable` of its first element (`array<T: Declarable>`) and takes each later one as a `&dyn Given<'s, T>` (a `T`, or a bare `null` where `T` is `P | null`), and no longer refuses an all-null array, which does not compile either (`BuildError::NullConstant` and `AllNullArray` are gone; `array` still returns a `Result`, never an `Err`, so a caller's `?` stands). In the tests, the null literal's test compares an `Ex<TsNull>` (`a_null_literal_prints_null_and_is_a_bare_null`, its printed expectations unchanged), and `a_constant_refuses_a_bare_null_and_declares_nothing` is removed: `tests/ui/typed/constant_of_a_bare_null.rs` pins the refusal. `tests/ui/typed/timer_cell_value_is_not_an_ex.stderr` is re-pinned: the signature line its note quotes is `constant`'s, now `constant<T: Declarable>`.
//! - 2026-12-22T17:20:47Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Convert all (Recommended)"): `set_slot`'s and `set_key`'s value is a `&dyn Given<'s, T>`, so a bare `null` is written where the element or value is `P | null`; a value of exactly `T` passes as before and the printed write is unchanged; `null`'s doc lists the new positions.
//! - 2026-12-22T19:19:41Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Convert all, re-pin (Recommended)"): each value of `record` and `record_with` is a `&dyn Given<'s, T>`, so a bare `null` is a value of a `Record<string, P | null>`; a value of exactly `T` passes as before (the badValue case of `tests/ui/typed/computed_record_key_and_value.rs`, re-pinned, is `E0277` where it was `E0308`), and the printed records are unchanged. A test, appended last, of a bare `null` as a record value and as the operand of `strict_eq` and `strict_ne`.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).
//! - 2026-12-24T21:24:19Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Typed throw of an Error (Recommended)"): `push` and `finish_value_arrow` refuse with `BuildError::AfterThrow` once the block's last statement is a `throw` (`check_open`), so nothing builds after `Block::throw_error`; `global_construct` (`new Name(args)` of a global class every place has, read by its name as `global_call` reads one) and `check_open`, appended last in the generic impl; the paragraph on globals read by name names `Error` (`new_error`, `throw_error`); their tests, appended last. No printed byte of an existing program changes.
//! - 2026-12-29T00:15:39Z @AI(typewright-v1 0.2.0 value try, on the owner's rulings "Try as a body's tail (Recommended)" and "TryGiven (Recommended)"): `check_open` refuses with `AfterTryGive` once the block ends in a try whose attempt ends in `return value;`, which only `try_give` builds; `push`'s doc names it.
//! - 2026-12-30T02:15:50Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "0 and 3-5 (Recommended)"): sync value arrows of no parameters and of three to five, `arrow`, `arrow3`, `arrow4` and `arrow5`, and their crate-private parts `lambda`, `lambda3`, `lambda4` and `lambda5` for `Gap`'s builders of the same names, appended last in the generic impl; their test, appended last. No existing builder's signature or printed byte changes.

/// The statements of one function body.
pub struct Block<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place> {
  pub(crate) scope: &'b mut crate::rust::scope::Scope<'s>,
  stmts: std::vec::Vec<crate::domain::ts_module::stmt::Stmt>,
  ret: std::marker::PhantomData<fn(R) -> R>,
  place: std::marker::PhantomData<fn(At) -> At>,
}

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place> Block<'s, 'b, R, At> {
  /// The root block of a script.
  pub(crate) fn root(scope: &'b mut crate::rust::scope::Scope<'s>) -> Block<'s, 'b, R, At> {
    Block {
      scope,
      stmts: std::vec::Vec::new(),
      ret: std::marker::PhantomData,
      place: std::marker::PhantomData,
    }
  }

  /// The statements built so far, in order.
  pub(crate) fn into_stmts(self) -> std::vec::Vec<crate::domain::ts_module::stmt::Stmt> {
    self.stmts
  }

  /// The ambient `document`, in a place that has the DOM.
  pub fn document(&self) -> crate::rust::var::Var<'s, crate::rust::document::Document>
  where
    At: crate::rust::has::Has<crate::rust::dom::Dom>,
  {
    self.scope.document()
  }

  /// The ambient `globalThis`.
  pub fn global_this(&self) -> crate::rust::var::Var<'s, crate::rust::global_this::GlobalThis> {
    self.scope.global_this()
  }

  /// `Reflect.get(target, key)`: reads a property of `target` by name. Its type is `unknown` (the DOM
  /// library says `any`; `unknown` is stricter and prints the same), so using the result needs a
  /// narrowing, exactly as TypeScript demands.
  pub fn reflect_get(
    &self,
    target: &crate::rust::var::Var<'s, crate::rust::global_this::GlobalThis>,
    key: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::unknown::Unknown>,
    crate::error::build_error::BuildError,
  > {
    let reflect = self.scope.reflect_ref();
    let call = crate::domain::ts_module::expr::Expr::method_call(
      crate::domain::ts_module::expr::Expr::ident(reflect.name().clone()),
      crate::domain::ts_module::member_name::MemberName::new("get")?,
      std::vec![target.expr().clone(), key.expr().clone()],
    );
    let mut refs = std::vec![reflect];
    refs.extend(target.refs().iter().cloned());
    refs.extend(key.refs().iter().cloned());
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(call, refs))
  }

  /// `if (subject instanceof C) { body }`: `body` gets `subject` as a `C`, in its own scope only. The class read holds
  /// `C`'s name (`read_class`).
  pub fn if_instance_of<P, C, F>(
    &mut self,
    subject: &crate::rust::var::Var<'s, crate::rust::nullable::Nullable<P>>,
    then: F,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    P: crate::rust::non_null::NonNull,
    C: crate::rust::instance_class::InstanceClass + crate::rust::extends::Extends<P>,
    F: FnOnce(
      &mut Block<'s, '_, R, At>,
      &crate::rust::var::Var<'s, C>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.scope.check(subject.refs())?;
    let test = crate::domain::ts_module::expr::Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::InstanceOf,
      subject.expr().clone(),
      self.read_class::<C>()?,
    );
    let name = subject.name().clone();
    let (consequent, free) = self.framed(|me| {
      let alias = me.scope.alias();
      let narrowed: crate::rust::var::Var<'s, C> = crate::rust::var::Var::declared(name, alias);
      let mut inner = me.child::<R>();
      then(&mut inner, &narrowed)?;
      std::result::Result::Ok(inner.stmts)
    })?;
    let mut refs = subject.refs().to_vec();
    refs.extend(free);
    self.push(
      crate::domain::ts_module::stmt::Stmt::If {
        test,
        consequent,
        alternate: std::option::Option::None,
      },
      &refs,
    )
  }

  /// `subject === null || <rhs>`, where `rhs` sees `subject` as a `P` (TypeScript narrows the right
  /// side of `||` after the null test). The narrowing lives for `rhs` only: it is made in a frame that
  /// closes before this returns, so the narrowed handle cannot be used afterwards.
  pub fn null_or<P, F>(
    &mut self,
    subject: &crate::rust::var::Var<'s, crate::rust::nullable::Nullable<P>>,
    rhs: F,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >
  where
    P: crate::rust::non_null::NonNull,
    F: FnOnce(
      &crate::rust::var::Var<'s, P>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
      crate::error::build_error::BuildError,
    >,
  {
    self.scope.check(subject.refs())?;
    let name = subject.name().clone();
    let left = subject.is_null();
    let ((right_expr, right_refs), _free) = self.framed(|me| {
      let alias = me.scope.alias();
      let narrowed: crate::rust::var::Var<'s, P> = crate::rust::var::Var::declared(name, alias);
      let right = rhs(&narrowed)?;
      me.scope.check(right.refs())?;
      let outer: std::vec::Vec<crate::rust::decl_ref::DeclRef> = right
        .refs()
        .iter()
        .filter(|used| used.id() != alias)
        .cloned()
        .collect();
      std::result::Result::Ok((right.expr().clone(), outer))
    })?;
    let expr = crate::domain::ts_module::expr::Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::Or,
      left.expr().clone(),
      right_expr,
    );
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      expr,
      [left.refs(), &right_refs[..]].concat(),
    ))
  }

  /// A string literal (any text; the one encoder makes it safe to print).
  pub fn string(&self, value: &str) -> crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::string(value),
      std::vec::Vec::new(),
    )
  }

  /// A number literal.
  pub fn number(&self, value: f64) -> crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::number(value),
      std::vec::Vec::new(),
    )
  }

  /// `true` or `false`.
  pub fn boolean(
    &self,
    value: bool,
  ) -> crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::boolean(value),
      std::vec::Vec::new(),
    )
  }

  /// `[first, rest...]`: an array of `T`. At least one element, so TypeScript infers `T[]` for the unannotated
  /// `const` that holds it, unless `T` widens (a literal type, or what holds one), when `constant` annotates it.
  ///
  /// `first` supplies the type, so it is an `Ex<T>` of a `Declarable` `T`: an array of bare nulls, or one that starts
  /// with a bare `null`, does not compile, since TypeScript would infer `null[]` for `[null]` and refuse a later typed
  /// write (the owner's ruling "Where T | null wanted (Recommended)"). Each later element is given where a `T` is
  /// wanted (`Given`): a `T`, or a bare `null` where `T` is `P | null`, so `[element, null]` is an
  /// `(Element | null)[]`. It is never refused: the `Result` is always `Ok`.
  pub fn array<T: crate::rust::declarable::Declarable>(
    &self,
    first: &crate::rust::ex::Ex<'s, T>,
    rest: &[&dyn crate::rust::given::Given<'s, T>],
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_array::TsArray<T>>,
    crate::error::build_error::BuildError,
  > {
    let first: &dyn crate::rust::given::Given<'s, T> = first;
    let items = std::iter::once(first).chain(rest.iter().copied());
    let mut exprs = std::vec::Vec::new();
    let mut refs = std::vec::Vec::new();
    for item in items {
      exprs.push(item.expr().clone());
      refs.extend(item.refs().iter().cloned());
    }
    Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::array(exprs),
      refs,
    ))
  }

  /// `const name: Record<string, T> = { key: value, ... };`: declares a record of `T` holding `entries` in order, and
  /// returns its handle. This is the one `const` the typed layer annotates (the owner's ruling "Annotated const"):
  /// TypeScript infers a closed object type for the literal, which a run-time string key cannot read, so the
  /// annotation, derived from the marker, says what the record is. A `__proto__` key is refused (it would set the
  /// prototype, `Print`), and so is a key written twice (`DuplicateKey`). Each value is given where a `T` is wanted
  /// (`Given`): a `T`, or a bare `null` where `T` is `P | null` (the owner's ruling "Convert all, re-pin
  /// (Recommended)"); a record of bare nulls alone names its `T` (`record::<Nullable<P>>`).
  pub fn record<T: crate::rust::ty::Ty>(
    &mut self,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
    entries: &[(&str, &dyn crate::rust::given::Given<'s, T>)],
  ) -> std::result::Result<
    crate::rust::var::Var<'s, crate::rust::ts_record::TsRecord<T>>,
    crate::error::build_error::BuildError,
  > {
    let spelling = <crate::rust::ts_record::TsRecord<T> as crate::rust::ty::Ty>::spelling()?;
    let mut fields = std::vec::Vec::with_capacity(entries.len());
    let mut refs = std::vec::Vec::new();
    for (index, (key, value)) in entries.iter().enumerate() {
      if entries[..index].iter().any(|(earlier, _)| earlier == key) {
        return std::result::Result::Err(crate::error::build_error::BuildError::DuplicateKey {
          key: std::string::String::from(*key),
        });
      }
      fields.push((*key, value.expr().clone()));
      refs.extend(value.refs().iter().cloned());
    }
    let init = crate::domain::ts_module::expr::Expr::object(fields)?;
    self.declare_record(name, spelling, init, &refs)
  }

  /// Declares a fresh `Record<string, T>` with one computed data property.
  /// A base of the same type supplies the other own enumerable properties. The new value wins on a repeated key.
  /// The value is given where a `T` is wanted (`Given`): a `T`, or a bare `null` where `T` is `P | null`.
  pub fn record_with<T: crate::rust::ty::Ty>(
    &mut self,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
    base: std::option::Option<&crate::rust::ex::Ex<'s, crate::rust::ts_record::TsRecord<T>>>,
    key: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    value: &dyn crate::rust::given::Given<'s, T>,
  ) -> std::result::Result<
    crate::rust::var::Var<'s, crate::rust::ts_record::TsRecord<T>>,
    crate::error::build_error::BuildError,
  > {
    let spelling = <crate::rust::ts_record::TsRecord<T> as crate::rust::ty::Ty>::spelling()?;
    let mut properties = std::vec::Vec::new();
    let mut refs = std::vec::Vec::new();
    if let std::option::Option::Some(base) = base {
      properties.push(
        crate::domain::ts_module::object_property::ObjectProperty::Spread(base.expr().clone()),
      );
      refs.extend_from_slice(base.refs());
    }
    properties.push(
      crate::domain::ts_module::object_property::ObjectProperty::Computed {
        key: key.expr().clone(),
        value: value.expr().clone(),
      },
    );
    refs.extend_from_slice(key.refs());
    refs.extend_from_slice(value.refs());
    self.declare_record(
      name,
      spelling,
      crate::domain::ts_module::expr::Expr::Object(properties),
      &refs,
    )
  }

  /// Checks all reads before reserving the name and emitting the declaration, annotated by `spelling`.
  fn declare_record<T: crate::rust::ty::Ty>(
    &mut self,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
    spelling: crate::rust::spelling::Spelling,
    init: crate::domain::ts_module::expr::Expr,
    refs: &[crate::rust::decl_ref::DeclRef],
  ) -> std::result::Result<
    crate::rust::var::Var<'s, crate::rust::ts_record::TsRecord<T>>,
    crate::error::build_error::BuildError,
  > {
    self.scope.check(refs)?;
    let (ident, id) = self.scope.declare(name)?;
    let annotation = self.annotation(spelling)?;
    let binding = crate::domain::ts_module::binding::Binding::typed(ident.clone(), annotation);
    self.push(
      crate::domain::ts_module::stmt::Stmt::Const { binding, init },
      refs,
    )?;
    std::result::Result::Ok(crate::rust::var::Var::declared(ident, id))
  }

  /// `const name: Map<string, T> = new Map();`: declares an empty map of `T` and returns its handle. Annotated, like a
  /// record (the owner's ruling "Annotated const"): `new Map()` alone is `Map<any, any>`. A map is where a key from
  /// outside goes (`TsMap`): `set` is safe for every key, `__proto__` included.
  pub fn map<T: crate::rust::ty::Ty>(
    &mut self,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
  ) -> std::result::Result<
    crate::rust::var::Var<'s, crate::rust::ts_map::TsMap<T>>,
    crate::error::build_error::BuildError,
  > {
    let spelling = <crate::rust::ts_map::TsMap<T> as crate::rust::ty::Ty>::spelling()?;
    let constructor = self.scope.map_ref();
    let init = crate::domain::ts_module::expr::Expr::construct(
      crate::domain::ts_module::expr::Expr::ident(constructor.name().clone()),
      std::vec::Vec::new(),
    );
    let (ident, id) = self.scope.declare(name)?;
    let annotation = self.annotation(spelling)?;
    let binding = crate::domain::ts_module::binding::Binding::typed(ident.clone(), annotation);
    self.push(
      crate::domain::ts_module::stmt::Stmt::Const { binding, init },
      &[constructor],
    )?;
    std::result::Result::Ok(crate::rust::var::Var::declared(ident, id))
  }

  /// `if (Number.isInteger(index) && index >= 0 && index < array.length) { body }`: `body` gets the slot
  /// `array[index]`, proved in bounds, in its own scope only (the owner's rulings "All three" and "Write only; reads
  /// guarded"). The array and the index are declared names, because the check reads each of them again.
  pub fn if_slot<T, F>(
    &mut self,
    array: &crate::rust::var::Var<'s, crate::rust::ts_array::TsArray<T>>,
    index: &crate::rust::var::Var<'s, crate::rust::ts_number::TsNumber>,
    body: F,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    T: crate::rust::ty::Ty,
    F: FnOnce(
      &mut Block<'s, '_, R, At>,
      &crate::rust::slot::Slot<'s, T>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    let number = self.scope.number_ref();
    let integer = crate::domain::ts_module::expr::Expr::method_call(
      crate::domain::ts_module::expr::Expr::ident(number.name().clone()),
      crate::domain::ts_module::member_name::MemberName::new("isInteger")?,
      std::vec![index.expr().clone()],
    );
    let non_negative = crate::domain::ts_module::expr::Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::GreaterThanOrEqual,
      index.expr().clone(),
      crate::domain::ts_module::expr::Expr::number(0.0),
    );
    let below_length = crate::domain::ts_module::expr::Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::LessThan,
      index.expr().clone(),
      crate::domain::ts_module::expr::Expr::member(
        array.expr().clone(),
        crate::domain::ts_module::member_name::MemberName::new("length")?,
      ),
    );
    let test = crate::domain::ts_module::expr::Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::And,
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::And,
        integer,
        non_negative,
      ),
      below_length,
    );
    let mut read = array.refs().to_vec();
    read.extend(index.refs().iter().cloned());
    let target = crate::domain::ts_module::reference::Reference::index(
      array.expr().clone(),
      crate::domain::ts_module::index_key::IndexKey::computed(index.expr().clone()),
    );
    let slot = crate::rust::slot::Slot::proved(target, read.clone());
    let (consequent, free) = self.framed(|me| {
      let mut inner = me.child::<R>();
      body(&mut inner, &slot)?;
      std::result::Result::Ok(inner.stmts)
    })?;
    let mut refs = std::vec![number];
    refs.extend(read);
    refs.extend(free);
    self.push(
      crate::domain::ts_module::stmt::Stmt::If {
        test,
        consequent,
        alternate: std::option::Option::None,
      },
      &refs,
    )
  }

  /// `array[index] = value;`, through a slot `if_slot` proved. The slot exists only inside that check's body.
  /// `value` is given where an element is wanted (`Given`): an element, or a bare `null` where it is `P | null`.
  pub fn set_slot<T: crate::rust::ty::Ty>(
    &mut self,
    slot: &crate::rust::slot::Slot<'s, T>,
    value: &dyn crate::rust::given::Given<'s, T>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    self.push(
      crate::domain::ts_module::stmt::Stmt::Expression(
        crate::domain::ts_module::expr::Expr::assign(slot.target().clone(), value.expr().clone()),
      ),
      &[slot.refs(), value.refs()].concat(),
    )
  }

  /// `const name: { key: T; … } = { key: value, … };`: declares a keyed record, an object whose keys are exactly
  /// the key set `K`, in `K::KEYS`' order, each holding `values(key)`, and returns its handle (the owner's rulings
  /// "All three", "Typed key, no guard", "Object type", "Read and write" and "Exhaustive closure"). `values` is
  /// called once per key, so its `match` must name every key, or the program does not compile (E0004), and no key
  /// can be given twice. Every `T` is spelled (the owner's ruling "Spell all (Recommended)"). Its keys come from the
  /// handle only, so a write (`set_key`) or a read (`RecordKey::get`) needs no run-time check.
  ///
  /// `record_keys!` refuses at `cargo check` a key's name that is not a member name, is `__proto__`, or is another
  /// key's. The same checks run here, as the backstop of a key set whose seal was bypassed through `__private`, the
  /// only one that reaches them: a key whose name is not a member name is `BuildError::Ident`, a `__proto__` key
  /// `BuildError::Print`, and a name written twice `DuplicateKey`.
  pub fn keyed_record<K: crate::rust::record_keys::RecordKeys, T: crate::rust::ty::Ty>(
    &mut self,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
    mut values: impl FnMut(K) -> crate::rust::ex::Ex<'s, T>,
  ) -> std::result::Result<
    crate::rust::keyed_record::KeyedRecord<'s, K, T>,
    crate::error::build_error::BuildError,
  > {
    let spelled = <T as crate::rust::ty::Ty>::spelling()?;
    let entries = K::KEYS;
    let mut members = std::vec::Vec::with_capacity(entries.len());
    let mut fields = std::vec::Vec::with_capacity(entries.len());
    let mut refs = std::vec::Vec::new();
    for (index, (key, chosen)) in entries.iter().enumerate() {
      if entries[..index].iter().any(|(earlier, _)| earlier == key) {
        return std::result::Result::Err(crate::error::build_error::BuildError::DuplicateKey {
          key: std::string::String::from(*key),
        });
      }
      let value = values(*chosen);
      members.push(crate::domain::ts_module::type_member::TypeMember::required(
        crate::domain::ts_module::member_name::MemberName::new(key)?,
        spelled.ty().clone(),
      ));
      fields.push((*key, value.expr().clone()));
      refs.extend(value.refs().iter().cloned());
    }
    let init = crate::domain::ts_module::expr::Expr::object(fields)?;
    self.scope.check(&refs)?;
    let (ident, id) = self.scope.declare(name)?;
    let annotation =
      self.annotation(spelled.map(|_| crate::domain::ts_module::types::TsType::object(members)))?;
    let binding = crate::domain::ts_module::binding::Binding::typed(ident.clone(), annotation);
    self.push(
      crate::domain::ts_module::stmt::Stmt::Const { binding, init },
      &refs,
    )?;
    std::result::Result::Ok(crate::rust::keyed_record::KeyedRecord::declared(ident, id))
  }

  /// `record[key] = value;`: a write to a keyed record at one of its own keys. The key is typed by the record's
  /// key set, so the write needs no run-time check (the owner's ruling "Typed key, no guard"). `value` is given
  /// where the record's value type is wanted (`Given`): a value of it, or a bare `null` where it is `P | null`.
  pub fn set_key<T: crate::rust::ty::Ty>(
    &mut self,
    key: &crate::rust::record_key::RecordKey<'s, T>,
    value: &dyn crate::rust::given::Given<'s, T>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    self.push(
      crate::domain::ts_module::stmt::Stmt::Expression(
        crate::domain::ts_module::expr::Expr::assign(key.target(), value.expr().clone()),
      ),
      &[key.refs(), value.refs()].concat(),
    )
  }

  /// `Object.prototype.hasOwnProperty.call(record, key) ? record[key] : undefined`: the record's own value at `key`,
  /// or `undefined` (the owner's ruling "Own-property guard"). A key the record does not hold as its OWN property,
  /// `toString` or `__proto__` among them, reads `undefined`, never what the prototype holds. The record and the key
  /// are declared names, so reading each twice has no effect.
  pub fn record_get<T: crate::rust::non_null::NonNull>(
    &self,
    record: &crate::rust::var::Var<'s, crate::rust::ts_record::TsRecord<T>>,
    key: &crate::rust::var::Var<'s, crate::rust::ts_string::TsString>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::or_undefined::OrUndefined<T>>,
    crate::error::build_error::BuildError,
  > {
    let object = self.scope.object_ref();
    let has_own = crate::domain::ts_module::expr::Expr::method_call(
      crate::domain::ts_module::expr::Expr::member(
        crate::domain::ts_module::expr::Expr::member(
          crate::domain::ts_module::expr::Expr::ident(object.name().clone()),
          crate::domain::ts_module::member_name::MemberName::new("prototype")?,
        ),
        crate::domain::ts_module::member_name::MemberName::new("hasOwnProperty")?,
      ),
      crate::domain::ts_module::member_name::MemberName::new("call")?,
      std::vec![record.expr().clone(), key.expr().clone()],
    );
    let read = crate::domain::ts_module::expr::Expr::index(
      record.expr().clone(),
      crate::domain::ts_module::index_key::IndexKey::computed(key.expr().clone()),
    );
    let mut refs = std::vec![object];
    refs.extend(record.refs().iter().cloned());
    refs.extend(key.refs().iter().cloned());
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::conditional(
        has_own,
        read,
        crate::domain::ts_module::expr::Expr::undefined(),
      ),
      refs,
    ))
  }

  /// `const name = init;`: declares `name` (refused when already visible) and returns its handle.
  /// A constant is not annotated: TypeScript infers it, which is the shipped convention. The one exception is an
  /// object or array literal of a type that `widens` (the owner's ruling "Annotate the const"): TypeScript would infer
  /// `{ mode: string }` for `{ mode: 'open' }`, which a `ShadowRootInit` parameter refuses, so the `const` is
  /// annotated with the spelling the marker gives it (`Ty::widening`), through `Block::annotation`, as every door
  /// annotates. The audit projection writes the inferred type of every other `const` (`Binding::inferred`): every
  /// marker is spelled (the owner's ruling "Spell all (Recommended)"), except a type that names a declaration of the
  /// script's own, which the audit leaves unwritten, as TypeScript does. A class the inferred type queries is held
  /// (`Block::hold_classes`).
  ///
  /// `T` is `Declarable`, which a bare `null` (`TsNull`) is not: TypeScript would type `const n = null;` as `null`
  /// alone, so a guard that narrowed it would leave the rest of its block `never`, and such a constant does not
  /// compile (the owner's ruling "Where T | null wanted (Recommended)").
  pub fn constant<T: crate::rust::declarable::Declarable>(
    &mut self,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
    init: &crate::rust::ex::Ex<'s, T>,
  ) -> std::result::Result<crate::rust::var::Var<'s, T>, crate::error::build_error::BuildError> {
    self.scope.check(init.refs())?;
    let literal = match init.expr() {
      crate::domain::ts_module::expr::Expr::As { value, .. } => value.as_ref(),
      expr => expr,
    };
    let fresh = std::matches!(
      literal,
      crate::domain::ts_module::expr::Expr::Object(_)
        | crate::domain::ts_module::expr::Expr::Array(_)
    );
    let annotation = if fresh {
      <T as crate::rust::ty::Ty>::widening()?
    } else {
      std::option::Option::None
    };
    let (ident, id) = self.scope.declare(name)?;
    let binding = match annotation {
      std::option::Option::Some(spelling) => {
        crate::domain::ts_module::binding::Binding::typed(ident.clone(), self.annotation(spelling)?)
      }
      std::option::Option::None => {
        let inferred = T::ts_type();
        if let std::option::Option::Some(ty) = &inferred {
          self.hold_classes(ty)?;
        }
        crate::domain::ts_module::binding::Binding::inferred(ident.clone(), inferred)
      }
    };
    self.push(
      crate::domain::ts_module::stmt::Stmt::Const {
        binding,
        init: init.expr().clone(),
      },
      init.refs(),
    )?;
    std::result::Result::Ok(crate::rust::var::Var::declared(ident, id))
  }

  /// `expression;` as a statement.
  pub fn run<T: crate::rust::ty::Ty>(
    &mut self,
    expression: &crate::rust::ex::Ex<'s, T>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    self.push(
      crate::domain::ts_module::stmt::Stmt::Expression(expression.expr().clone()),
      expression.refs(),
    )
  }

  /// `if (test) { body }`: `body` builds the consequent in a new scope.
  pub fn if_<F>(
    &mut self,
    test: &crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    body: F,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    F: FnOnce(
      &mut Block<'s, '_, R, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.scope.check(test.refs())?;
    let (consequent, free) = self.nested::<R, F>(body)?;
    let mut refs = test.refs().to_vec();
    refs.extend(free);
    self.push(
      crate::domain::ts_module::stmt::Stmt::If {
        test: test.expr().clone(),
        consequent,
        alternate: std::option::Option::None,
      },
      &refs,
    )
  }

  /// `(): void => { body }`: a function of no parameters that returns nothing.
  pub fn void_arrow<F>(
    &mut self,
    body: F,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::fn0::Fn0<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  >
  where
    F: FnOnce(
      &mut Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self
      .void_lambda(body)
      .map(crate::rust::lambda::Lambda::into_ex)
  }

  /// `target.addEventListener('name', (param: Event): void => { handler }, capture);`.
  ///
  /// The event name and the parameter's type come from `key`, so the handler's parameter is the
  /// event the name delivers and nothing else. The parameter is annotated from its type, which every
  /// type has.
  pub fn add_event_listener<E, F>(
    &mut self,
    target: &crate::rust::var::Var<'s, crate::rust::document::Document>,
    _key: E,
    param: &(impl crate::rust::binding_name::BindingName + ?Sized),
    capture: bool,
    handler: F,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    E: crate::rust::event_key::EventKey,
    F: FnOnce(
      &mut Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, E::Event>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.scope.check(target.refs())?;
    let listener = self.void_arrow1::<E::Event, F>(param, handler)?;
    let call = crate::domain::ts_module::expr::Expr::method_call(
      target.expr().clone(),
      crate::domain::ts_module::member_name::MemberName::new(
        crate::domain::ts_module::host_member::ADD_EVENT_LISTENER,
      )?,
      std::vec![
        crate::domain::ts_module::expr::Expr::string(<E as crate::rust::event_key::EventKey>::NAME),
        listener.expr().clone(),
        crate::domain::ts_module::expr::Expr::boolean(capture),
      ],
    );
    let refs = [target.refs(), listener.refs()].concat();
    self.push(
      crate::domain::ts_module::stmt::Stmt::Expression(call),
      &refs,
    )
  }

  /// `object.property = value;`; only the interface setters call this.
  pub(crate) fn assign_member<T: crate::rust::ty::Ty, V: crate::rust::ty::Ty>(
    &mut self,
    object: &crate::rust::ex::Ex<'s, T>,
    property: &str,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    let member = crate::domain::ts_module::member_name::MemberName::new(property)?;
    let place =
      crate::domain::ts_module::reference::Reference::member(object.expr().clone(), member);
    let refs = [object.refs(), value.refs()].concat();
    self.push(
      crate::domain::ts_module::stmt::Stmt::Expression(
        crate::domain::ts_module::expr::Expr::assign(place, value.expr().clone()),
      ),
      &refs,
    )
  }

  /// Appends `stmt` after checking that every declaration it reads is in an open scope, and that no `throw` or value
  /// try has ended the block (`check_open`).
  pub(crate) fn push(
    &mut self,
    stmt: crate::domain::ts_module::stmt::Stmt,
    refs: &[crate::rust::decl_ref::DeclRef],
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    self.check_open()?;
    self.scope.check(refs)?;
    self.scope.record_used(refs);
    self.stmts.push(stmt);
    std::result::Result::Ok(())
  }

  /// A new, empty block over the same scope, for a nested body.
  pub(crate) fn child<Q: crate::rust::ty::Ty>(&mut self) -> Block<'s, '_, Q, At> {
    Block {
      scope: &mut *self.scope,
      stmts: std::vec::Vec::new(),
      ret: std::marker::PhantomData,
      place: std::marker::PhantomData,
    }
  }

  /// Runs `build` inside a new frame, closing the frame even when `build` refuses, and returns
  /// what it built with the outer declarations the closed frame read.
  pub(crate) fn framed<T, F>(
    &mut self,
    build: F,
  ) -> std::result::Result<
    (T, std::vec::Vec<crate::rust::decl_ref::DeclRef>),
    crate::error::build_error::BuildError,
  >
  where
    F: FnOnce(
      &mut Block<'s, 'b, R, At>,
    ) -> std::result::Result<T, crate::error::build_error::BuildError>,
  {
    self.scope.push_frame();
    let built = build(self);
    let free = self.scope.pop_frame();
    let value = built?;
    std::result::Result::Ok((value, free))
  }

  /// Builds a nested body of return type `Q` in a new frame.
  fn nested<Q, F>(
    &mut self,
    body: F,
  ) -> std::result::Result<
    (
      std::vec::Vec<crate::domain::ts_module::stmt::Stmt>,
      std::vec::Vec<crate::rust::decl_ref::DeclRef>,
    ),
    crate::error::build_error::BuildError,
  >
  where
    Q: crate::rust::ty::Ty,
    F: FnOnce(
      &mut Block<'s, '_, Q, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.framed(|me| {
      let mut inner = me.child::<Q>();
      body(&mut inner)?;
      std::result::Result::Ok(inner.stmts)
    })
  }

  /// Declares a parameter named `name` of type `A` in the open frame, and returns its binding,
  /// annotated from `A`, with its handle. Every type is spelled (the owner's ruling "Spell all (Recommended)"); the
  /// annotation registers the declarations of the script's own it names and holds the classes it queries
  /// (`Block::annotation`). A timer cell declares its `let` through it too.
  pub(crate) fn parameter<A: crate::rust::ty::Ty>(
    &mut self,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
  ) -> std::result::Result<
    (
      crate::domain::ts_module::binding::Binding,
      crate::rust::var::Var<'s, A>,
    ),
    crate::error::build_error::BuildError,
  > {
    let (ident, id) = self.scope.declare(name)?;
    let annotation = self.annotation(<A as crate::rust::ty::Ty>::spelling()?)?;
    let handle = crate::rust::var::Var::declared(ident.clone(), id);
    std::result::Result::Ok((
      crate::domain::ts_module::binding::Binding::typed(ident, annotation),
      handle,
    ))
  }

  /// `(a: A): void => { body }`: a function of one parameter that returns nothing. The parameter is
  /// annotated from `A`, which every type spells. `add_event_listener` builds its listener with it.
  pub fn void_arrow1<A, F>(
    &mut self,
    param: &(impl crate::rust::binding_name::BindingName + ?Sized),
    body: F,
  ) -> crate::rust::arrow::Arrow<'s, crate::rust::fn1::Fn1<A, crate::rust::ts_void::TsVoid>>
  where
    A: crate::rust::ty::Ty,
    F: FnOnce(
      &mut Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, A>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self
      .void_lambda1(param, body)
      .map(crate::rust::lambda::Lambda::into_ex)
  }

  /// `(a: A, b: B): void => { body }`: a function of two parameters that returns nothing, named by
  /// `params` in order. Each parameter is annotated from its type, which every type spells, and a
  /// name given twice is refused as the scope refuses it.
  pub fn void_arrow2<A, B, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 2],
    body: F,
  ) -> crate::rust::arrow::Arrow<'s, crate::rust::fn2::Fn2<A, B, crate::rust::ts_void::TsVoid>>
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    F: FnOnce(
      &mut Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self
      .void_lambda2(params, body)
      .map(crate::rust::lambda::Lambda::into_ex)
  }

  /// `(a: A, b: B, c: C): void => { body }`: a function of three parameters that returns nothing,
  /// named by `params` in order. Each parameter is annotated from its type, which every type
  /// spells, and a name given twice is refused as the scope refuses it.
  pub fn void_arrow3<A, B, C, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 3],
    body: F,
  ) -> crate::rust::arrow::Arrow<'s, crate::rust::fn3::Fn3<A, B, C, crate::rust::ts_void::TsVoid>>
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    F: FnOnce(
      &mut Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, C>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self
      .void_lambda3(params, body)
      .map(crate::rust::lambda::Lambda::into_ex)
  }

  /// `(a: A, b: B, c: C, d: D): void => { body }`: a function of four parameters that returns
  /// nothing, named by `params` in order. Each parameter is annotated from its type, which every
  /// type spells, and a name given twice is refused as the scope refuses it.
  pub fn void_arrow4<A, B, C, D, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 4],
    body: F,
  ) -> crate::rust::arrow::Arrow<'s, crate::rust::fn4::Fn4<A, B, C, D, crate::rust::ts_void::TsVoid>>
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    D: crate::rust::ty::Ty,
    F: FnOnce(
      &mut Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, C>,
      &crate::rust::var::Var<'s, D>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self
      .void_lambda4(params, body)
      .map(crate::rust::lambda::Lambda::into_ex)
  }

  /// `(a: A, b: B, c: C, d: D, e: E): void => { body }`: a function of five parameters that returns
  /// nothing, named by `params` in order. Each parameter is annotated from its type, which every
  /// type spells, and a name given twice is refused as the scope refuses it.
  pub fn void_arrow5<A, B, C, D, E, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 5],
    body: F,
  ) -> crate::rust::arrow::Arrow<
    's,
    crate::rust::fn5::Fn5<A, B, C, D, E, crate::rust::ts_void::TsVoid>,
  >
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    D: crate::rust::ty::Ty,
    E: crate::rust::ty::Ty,
    F: FnOnce(
      &mut Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, C>,
      &crate::rust::var::Var<'s, D>,
      &crate::rust::var::Var<'s, E>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self
      .void_lambda5(params, body)
      .map(crate::rust::lambda::Lambda::into_ex)
  }

  /// The literal `value` of a DOM string-literal type, printed as its text: `literal(AudioSampleFormat::F32)` is
  /// `'f32'`, an `Ex<'s, AudioSampleFormat>` (the owner's ruling "Enum is the marker").
  #[cfg(feature = "dom-core")]
  pub fn literal<L: crate::rust::literal_enum::LiteralEnum>(
    &self,
    value: L,
  ) -> crate::rust::ex::Ex<'s, L> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::string(value.text()),
      std::vec::Vec::new(),
    )
  }

  /// `Owner.NAME`: the constant `constant` read from its owner's global class, as a number:
  /// `class_constant(Node::ELEMENT_NODE)` is `Node.ELEMENT_NODE` (the owner's ruling "Read by name"). The owner must have
  /// a class (`InstanceClass`); a constant of a mixin or a WebGL extension, which has none, is read from a value with
  /// `DomConstant::of`. It reads nothing the script declares, and the class read holds the owner's name
  /// (`read_class`; the owner's ruling "Reserve read class names").
  ///
  /// # Errors
  ///
  /// `Redeclared` while one of the script's own declarations holds the owner's name. Otherwise none for a generated
  /// constant, whose name is a plain identifier: the error is the member-name check every member read makes.
  #[cfg(feature = "dom-core")]
  pub fn class_constant<O: crate::rust::instance_class::InstanceClass>(
    &mut self,
    constant: crate::rust::dom_constant::DomConstant<O>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    let name = crate::domain::ts_module::member_name::MemberName::new(constant.name())?;
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::member(self.read_class::<O>()?, name),
      std::vec::Vec::new(),
    ))
  }

  /// The class `C` itself, printed as its name (`AbortSignal`): the value on which `C`'s generated class reads, its
  /// statics, are offered (`ClassOf`). A class is a DOM value, so it asks `Has<Dom>`, as `document` does (the owner's
  /// rulings "Class handle" and "DOM for now"). The read holds `C`'s name (`read_class`).
  ///
  /// # Errors
  ///
  /// `Redeclared` while one of the script's own declarations holds `C`'s name.
  #[cfg(feature = "dom-core")]
  pub fn class_of<C: crate::rust::instance_class::InstanceClass>(
    &mut self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::class_of::ClassOf<C>>,
    crate::error::build_error::BuildError,
  >
  where
    At: crate::rust::has::Has<crate::rust::dom::Dom>,
  {
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      self.read_class::<C>()?,
      std::vec::Vec::new(),
    ))
  }

  /// The read of `C`'s global class, printed as its DOM name (`instanceof C`, `C.timeout(..)`, `C.NAME`). It holds
  /// that name as a global's first read holds its own (`Scope::ambient`; the owner's ruling "Reserve read class names"):
  /// afterwards the script cannot declare the name, and a read while one of the script's own declarations holds it
  /// is `Redeclared`, since the name would read that declaration and not the class. The name is declared in the
  /// root frame, which never closes, so the read carries no ref. Every `InstanceClass` reads a DOM interface
  /// (`Expr::DomClass`), and that interface's text is the name it holds.
  fn read_class<C: crate::rust::instance_class::InstanceClass>(
    &mut self,
  ) -> std::result::Result<
    crate::domain::ts_module::expr::Expr,
    crate::error::build_error::BuildError,
  > {
    let read = <C as crate::rust::instance_class::InstanceClass>::class_read();
    if let crate::domain::ts_module::expr::Expr::DomClass(interface) = &read {
      self.scope.ambient(interface.text())?;
    }
    std::result::Result::Ok(read)
  }

  /// The global `name` of lib.dom.d.ts, typed `T`; the generated globals and the timers (`set_timeout`,
  /// `clear_timeout`) call this. The read holds the name as a class read does (`Scope::ambient`): afterwards the
  /// script cannot declare it, and a read while one of the script's own declarations holds it is `Redeclared` (the owner's
  /// ruling "Read holds the name"). The name lives in the root frame, which never closes, so the read carries no ref.
  pub(crate) fn global_read<T: crate::rust::ty::Ty>(
    &mut self,
    name: &str,
  ) -> std::result::Result<crate::rust::ex::Ex<'s, T>, crate::error::build_error::BuildError> {
    let global = self.scope.ambient(name)?;
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::ident(global.name().clone()),
      std::vec::Vec::new(),
    ))
  }

  /// `name(args)`: the global function `name` of lib.dom.d.ts, called with `args` (which read `arg_refs`), typed
  /// `T`. The generated globals and the timers call this. Its name is read as `global_read` reads one.
  pub(crate) fn global_call<T: crate::rust::ty::Ty>(
    &mut self,
    name: &str,
    args: std::vec::Vec<crate::domain::ts_module::expr::Expr>,
    arg_refs: &[crate::rust::decl_ref::DeclRef],
  ) -> std::result::Result<crate::rust::ex::Ex<'s, T>, crate::error::build_error::BuildError> {
    let global = self.scope.ambient(name)?;
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::call(
        crate::domain::ts_module::expr::Expr::ident(global.name().clone()),
        args,
      ),
      arg_refs.to_vec(),
    ))
  }

  /// `target.addEventListener('name', (param: Event): void => { handler }, capture);` on any target whose
  /// `addEventListener` lib.dom.d.ts keys by an event map (`ListenTarget`): the key must be a name of that map
  /// (`EventIn`), and the handler's parameter is the event the map delivers for it, so `Click` on an
  /// `HTMLDivElement` hands it a `PointerEvent`, and `VisibilityChange` is no key of a div. The parameter is annotated
  /// from its type, which every type spells. The statement's reads are the
  /// target's and the listener's, so a target out of scope is refused as `OutOfScope`. `add_event_listener`, over the
  /// hand `Document` and the hand keys, is unchanged beside it.
  #[cfg(feature = "dom-core")]
  pub fn listen<T, K, F>(
    &mut self,
    target: &crate::rust::ex::Ex<'s, T>,
    _key: K,
    param: &(impl crate::rust::binding_name::BindingName + ?Sized),
    capture: bool,
    handler: F,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    T: crate::rust::listen_target::ListenTarget,
    K: crate::rust::event_in::EventIn<<T as crate::rust::listen_target::ListenTarget>::Map>,
    F: FnOnce(
      &mut Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<
        's,
        <K as crate::rust::event_in::EventIn<
          <T as crate::rust::listen_target::ListenTarget>::Map,
        >>::Event,
      >,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    let listener = self.void_arrow1::<<K as crate::rust::event_in::EventIn<
      <T as crate::rust::listen_target::ListenTarget>::Map,
    >>::Event, F>(param, handler)?;
    let call = crate::domain::ts_module::expr::Expr::method_call(
      target.expr().clone(),
      crate::domain::ts_module::member_name::MemberName::new(
        crate::domain::ts_module::host_member::ADD_EVENT_LISTENER,
      )?,
      std::vec![
        crate::domain::ts_module::expr::Expr::string(
          <K as crate::rust::event_name::EventName>::NAME
        ),
        listener.expr().clone(),
        crate::domain::ts_module::expr::Expr::boolean(capture),
      ],
    );
    let refs = [target.refs(), listener.refs()].concat();
    self.push(
      crate::domain::ts_module::stmt::Stmt::Expression(call),
      &refs,
    )
  }

  /// Builds an arrow whose body must give a value of type `U`.
  pub fn arrow1<A, U, F>(
    &mut self,
    param: &(impl crate::rust::binding_name::BindingName + ?Sized),
    body: F,
  ) -> crate::rust::arrow::Arrow<'s, crate::rust::fn1::Fn1<A, U>>
  where
    A: crate::rust::ty::Ty,
    U: crate::rust::value_ty::ValueTy,
    F: FnOnce(
      &mut Block<'s, '_, U, At>,
      &crate::rust::var::Var<'s, A>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    self
      .lambda1(param, body)
      .map(crate::rust::lambda::Lambda::into_ex)
  }

  /// Builds an arrow whose two parameters are bound in order and whose body gives a value of type `U`.
  pub fn arrow2<A, B, U, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 2],
    body: F,
  ) -> crate::rust::arrow::Arrow<'s, crate::rust::fn2::Fn2<A, B, U>>
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    U: crate::rust::value_ty::ValueTy,
    F: FnOnce(
      &mut Block<'s, '_, U, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    self
      .lambda2(params, body)
      .map(crate::rust::lambda::Lambda::into_ex)
  }

  /// Checks the final read before the frame closes. Only preceding statements need a block body. The `return` of the
  /// value follows them, so a body that ended in a `throw` is refused (`check_open`).
  fn finish_value_arrow<Return: crate::rust::ty::Ty, L: crate::rust::ty::Ty>(
    mut self,
    params: std::vec::Vec<crate::domain::ts_module::binding::Binding>,
    value: crate::rust::ex::Ex<'s, R>,
    asynchronous: bool,
  ) -> crate::rust::gap_arrow::GapArrow<'s, L> {
    let returns = self.annotation(<Return as crate::rust::ty::Ty>::spelling()?)?;
    self.check_open()?;
    self.scope.check(value.refs())?;
    self.scope.record_used(value.refs());
    std::result::Result::Ok(crate::rust::lambda::Lambda::value(
      params,
      std::option::Option::Some(returns),
      self.stmts,
      value.expr().clone(),
      asynchronous,
    ))
  }

  /// Builds one scoped arm per literal, in declaration order. A Rust match on the
  /// supplied variant checks the author's arms for exhaustiveness.
  #[cfg(feature = "dom-core")]
  pub fn match_literal<L, F>(
    &mut self,
    subject: &crate::rust::ex::Ex<'s, L>,
    mut arm: F,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    L: crate::rust::literal_enum::LiteralEnum,
    F: FnMut(
      &mut Block<'s, '_, R, At>,
      L,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.scope.check(subject.refs())?;
    let mut refs = subject.refs().to_vec();
    let mut cases = std::vec::Vec::with_capacity(L::ALL.len());
    for &variant in L::ALL {
      let (body, free) = self.nested::<R, _>(|child| arm(child, variant))?;
      refs.extend(free);
      cases.push(crate::domain::ts_module::switch_case::SwitchCase {
        test: crate::domain::ts_module::expr::Expr::string(variant.text()),
        body,
      });
    }
    // A const or a literal may have been narrowed to one member of L. Widen it
    // to its Rust-proven type so TypeScript admits every case label.
    let discriminant = crate::domain::ts_module::expr::Expr::as_type(
      subject.expr().clone(),
      <L as crate::rust::ty::Ty>::spelling()?.into_type(),
    );
    self.push(
      crate::domain::ts_module::stmt::Stmt::Match {
        subject: discriminant,
        arms: crate::domain::ts_module::match_arms::MatchArms::new(cases, None),
      },
      &refs,
    )
  }

  /// Reads a host value with its declared type and reserves its name against shadowing. The global's places must
  /// include the block's place (`Includes<At, I>`, with `I` inferred), so a read in a place the host does not supply
  /// it in does not compile.
  pub fn foreign_read<T, P, I>(
    &mut self,
    global: &crate::rust::foreign_global::ForeignGlobal<T, P>,
  ) -> std::result::Result<crate::rust::ex::Ex<'s, T>, crate::error::build_error::BuildError>
  where
    T: crate::rust::ty::Ty,
    P: crate::rust::includes::Includes<At, I>,
  {
    let declaration = &global.declaration;
    let name = declaration.name();
    self.scope.ambient(name.as_str())?;
    declaration.register(&mut self.scope.foreign)?;
    Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::ForeignGlobal(name.clone()),
      std::vec::Vec::new(),
    ))
  }

  /// Calls a unary foreign function. Its contract fixes both the argument and the result.
  pub fn foreign_call<A: crate::rust::ty::Ty, T: crate::rust::ty::Ty, P, I>(
    &mut self,
    global: &crate::rust::foreign_global::ForeignGlobal<crate::rust::fn1::Fn1<A, T>, P>,
    argument: &crate::rust::ex::Ex<'s, A>,
  ) -> std::result::Result<crate::rust::ex::Ex<'s, T>, crate::error::build_error::BuildError>
  where
    P: crate::rust::includes::Includes<At, I>,
  {
    let callee = self.foreign_read(global)?;
    Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::call(
        callee.expr().clone(),
        std::vec![argument.expr().clone()],
      ),
      argument.refs().to_vec(),
    ))
  }

  /// Loads the constant HTTPS source in a block whose place has a document. The URL and the digest were checked
  /// when `script_url!` declared the source; a source that bypassed the seal with a refused one fails the build here.
  pub fn load_script<S: crate::rust::script_url::ScriptUrl>(
    &mut self,
    on_load: &crate::rust::ex::Ex<'s, crate::rust::fn0::Fn0<crate::rust::ts_void::TsVoid>>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    At: crate::rust::has::Has<crate::rust::dom::Dom>,
  {
    const { std::assert!(crate::rust::script_loader::ScriptLoader::valid(S::URL)) };
    const {
      std::assert!(crate::rust::script_loader::ScriptLoader::valid_pin(
        S::INTEGRITY
      ))
    };
    self.push(
      crate::rust::script_loader::ScriptLoader::load(S::URL, on_load.expr(), S::INTEGRITY),
      on_load.refs(),
    )?;
    self.scope.record_script_load(S::URL);
    Ok(())
  }

  /// Builds a one-parameter async arrow. Promise resolution determines its return annotation.
  pub fn async_arrow1<A, U, F>(
    &mut self,
    param: &(impl crate::rust::binding_name::BindingName + ?Sized),
    body: F,
  ) -> crate::rust::arrow::Arrow<
    's,
    crate::rust::fn1::Fn1<A, crate::rust::promise::Promise<U::Value>>,
  >
  where
    A: crate::rust::ty::Ty,
    U: crate::rust::awaited::Awaited,
    F: FnOnce(
      &mut crate::rust::async_block::AsyncBlock<'s, '_, U, At>,
      &crate::rust::var::Var<'s, A>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    self
      .async_lambda1(param, body)
      .map(crate::rust::lambda::Lambda::into_ex)
  }

  /// Builds an async arrow with no parameters.
  pub fn async_arrow<U, F>(
    &mut self,
    body: F,
  ) -> crate::rust::arrow::Arrow<'s, crate::rust::fn0::Fn0<crate::rust::promise::Promise<U::Value>>>
  where
    U: crate::rust::awaited::Awaited,
    F: FnOnce(
      &mut crate::rust::async_block::AsyncBlock<'s, '_, U, At>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    self
      .async_lambda(body)
      .map(crate::rust::lambda::Lambda::into_ex)
  }

  /// Builds the body while its parameter frame is open.
  fn async_body<U, F, L>(
    &mut self,
    params: std::vec::Vec<crate::domain::ts_module::binding::Binding>,
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<'s, L>
  where
    U: crate::rust::awaited::Awaited,
    F: FnOnce(
      &mut crate::rust::async_block::AsyncBlock<'s, '_, U, At>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
    L: crate::rust::ty::Ty,
  {
    let mut inner = crate::rust::async_block::AsyncBlock {
      block: self.child::<U>(),
    };
    let value = body(&mut inner)?;
    inner
      .block
      .finish_value_arrow::<crate::rust::promise::Promise<U::Value>, L>(params, value, true)
  }
  /// An async effect with no parameters. Completion fulfils its promise with `undefined`.
  pub fn async_void_arrow<F>(
    &mut self,
    body: F,
  ) -> crate::rust::arrow::Arrow<
    's,
    crate::rust::fn0::Fn0<crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
  >
  where
    F: FnOnce(
      &mut crate::rust::async_block::AsyncBlock<'s, '_, crate::rust::ts_void::TsVoid, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self
      .async_void_lambda(body)
      .map(crate::rust::lambda::Lambda::into_ex)
  }

  /// Calls a foreign function of no arguments with its declared result type.
  pub fn foreign_call0<T: crate::rust::ty::Ty, P, I>(
    &mut self,
    global: &crate::rust::foreign_global::ForeignGlobal<crate::rust::fn0::Fn0<T>, P>,
  ) -> std::result::Result<crate::rust::ex::Ex<'s, T>, crate::error::build_error::BuildError>
  where
    P: crate::rust::includes::Includes<At, I>,
  {
    Ok(self.foreign_read(global)?.call0())
  }

  /// Calls a foreign function of two arguments with its declared result type.
  pub fn foreign_call2<
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    T: crate::rust::ty::Ty,
    P,
    I,
  >(
    &mut self,
    global: &crate::rust::foreign_global::ForeignGlobal<crate::rust::fn2::Fn2<A, B, T>, P>,
    a: &crate::rust::ex::Ex<'s, A>,
    b: &crate::rust::ex::Ex<'s, B>,
  ) -> std::result::Result<crate::rust::ex::Ex<'s, T>, crate::error::build_error::BuildError>
  where
    P: crate::rust::includes::Includes<At, I>,
  {
    let callee = self.foreign_read(global)?;
    Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::call(
        callee.expr().clone(),
        std::vec![a.expr().clone(), b.expr().clone()],
      ),
      [a.refs(), b.refs()].concat(),
    ))
  }

  /// Calls a foreign function of three arguments with its declared result type.
  pub fn foreign_call3<
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    T: crate::rust::ty::Ty,
    P,
    I,
  >(
    &mut self,
    global: &crate::rust::foreign_global::ForeignGlobal<crate::rust::fn3::Fn3<A, B, C, T>, P>,
    a: &crate::rust::ex::Ex<'s, A>,
    b: &crate::rust::ex::Ex<'s, B>,
    c: &crate::rust::ex::Ex<'s, C>,
  ) -> std::result::Result<crate::rust::ex::Ex<'s, T>, crate::error::build_error::BuildError>
  where
    P: crate::rust::includes::Includes<At, I>,
  {
    let callee = self.foreign_read(global)?;
    Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::call(
        callee.expr().clone(),
        std::vec![a.expr().clone(), b.expr().clone(), c.expr().clone()],
      ),
      [a.refs(), b.refs(), c.refs()].concat(),
    ))
  }

  /// `new Class(operands)`: the value one constructor overload gives, from its checked arguments. The class marker's
  /// constructor function picks the overload (`OfflineAudioContext::new_3(&channels, &length, &rate)`) and fixes the
  /// value's type `C`, so `construct(args)` infers it and `construct::<C>(args)` names it (the owner's ruling "Checked
  /// args to Block::construct (Recommended)"). A class is a DOM value, so it asks `Has<Dom>`, as `class_of` does. The
  /// class `C::Class` is read once, through `read_class`, which holds its name even when the value is never used, so
  /// the script cannot declare that name afterwards (the owner's ruling "Reserve read class names"). Every declaration
  /// the arguments read must still be in scope here, and the value reads them all, in order. The arguments are checked
  /// before the class is read, so a refused construction holds no name.
  ///
  /// # Errors
  ///
  /// `Redeclared` while one of the script's own declarations holds the class's name; `OutOfScope` when an argument
  /// reads a declaration whose scope has closed.
  #[cfg(feature = "dom-core")]
  pub fn construct<C: crate::rust::constructed::Constructed>(
    &mut self,
    args: crate::rust::ctor_args::CtorArgs<'s, C>,
  ) -> std::result::Result<crate::rust::ex::Ex<'s, C>, crate::error::build_error::BuildError>
  where
    At: crate::rust::has::Has<crate::rust::dom::Dom>,
  {
    let (operands, refs) = args.into_parts();
    self.scope.check(&refs)?;
    let class = self.read_class::<<C as crate::rust::constructed::Constructed>::Class>()?;
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::construct(class, operands),
      refs,
    ))
  }

  /// `null`, a bare `null` (`TsNull`): the value that removes a nullable property. It passes exactly where a `T | null`
  /// is wanted (the owner's ruling "Where T | null wanted (Recommended)"): a generated setter of a `string | null`
  /// property takes it (`toggle.ariaPressed = null;` removes `aria-pressed`), as does a `P | null` argument of
  /// `call1` to `call5`, an array element after the first, `choose`'s alternate, a `P | null` value that `set_field`,
  /// `set_slot`, `set_key`, `push` or a map's `set` writes, and a state record's `P | null` field (the owner's ruling
  /// "Convert all (Recommended)"), and nothing that wants a non-null value does. It is never a declaration: TypeScript would type `const n = null;` as `null` alone,
  /// so a guard that narrowed it would leave the rest of its block typed `never`, and `constant` of it does not
  /// compile. `strict_eq_value` compares it with a non-null value.
  pub fn null(&self) -> crate::rust::ex::Ex<'s, crate::rust::ts_null::TsNull> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::null(),
      std::vec::Vec::new(),
    )
  }

  /// `String(value)`: the text of a number or a boolean, as a `string` (the owner's ruling "Build all three
  /// (Recommended)"). lib types `String(value?: any)`; this takes a `PlainText` only, whose text depends on the value
  /// alone: `String(1.5)` is `'1.5'`, `String(NaN)` is `'NaN'`, `String(true)` is `'true'`. A nullable, which would
  /// give `'null'`, an element or another object, which gives `'[object …]'` or its own `toString`, a function, an
  /// array and a string have no call. The read of `String` holds the name as a class read does (`Scope::ambient`):
  /// afterwards the script cannot declare `String`, and the name lives in the root frame, so the read carries no ref.
  /// The value reads every declaration `value` reads.
  ///
  /// # Errors
  ///
  /// `Redeclared` while one of the script's own declarations holds the name `String`, since the call would then call
  /// that declaration.
  pub fn string_of<T: crate::rust::plain_text::PlainText>(
    &mut self,
    value: &crate::rust::ex::Ex<'s, T>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    let string_class = self.scope.ambient("String")?;
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::call(
        crate::domain::ts_module::expr::Expr::ident(string_class.name().clone()),
        std::vec![value.expr().clone()],
      ),
      value.refs().to_vec(),
    ))
  }

  /// `Number(text)`: the number a string spells, as a `number` (the owner's ruling "Build all three (Recommended)"). lib
  /// types `Number(value?: any)`; this takes a `string` only. `Number(null)` is `0` and `Number(undefined)` is `NaN`, so
  /// a `string | null`, as `getAttribute` gives, is narrowed first (`guard_not_null`). Text that spells no number
  /// gives `NaN`: `Number('x')` is `NaN`, and so is `Number('2px')`. `NaN` is a `number` to TypeScript and to the
  /// typed layer alike, so nothing here tells it apart from a number that was read; it is unequal to every value,
  /// itself included. Empty or all-whitespace text gives `0`, not `NaN`. `Number` is declared in the root frame from
  /// the start, so the script can never declare it. The value reads every declaration `text` reads.
  pub fn number_of(
    &self,
    text: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
  ) -> crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber> {
    let number_class = self.scope.number_ref();
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::call(
        crate::domain::ts_module::expr::Expr::ident(number_class.name().clone()),
        std::vec![text.expr().clone()],
      ),
      text.refs().to_vec(),
    )
  }

  /// `Date.now()`: the milliseconds since the Unix epoch on the host's clock, as a `number` (the owner's ruling "Build all
  /// three (Recommended)"). It is named for the class it reads: `performance.now()` is another `now`, on another
  /// clock with another origin. The read of `Date` holds the name as `string_of`'s read of `String` does, and every
  /// place has it, so it asks no capability. The value reads nothing the script declares.
  ///
  /// # Errors
  ///
  /// `Redeclared` while one of the script's own declarations holds the name `Date`, since the call would then read
  /// that declaration.
  pub fn date_now(
    &mut self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    let date_class = self.scope.ambient("Date")?;
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::method_call(
        crate::domain::ts_module::expr::Expr::ident(date_class.name().clone()),
        crate::domain::ts_module::member_name::MemberName::fixed("now"),
        std::vec::Vec::new(),
      ),
      std::vec::Vec::new(),
    ))
  }

  /// `(): void => { body }` with the parts a function declaration of it needs: the arrow `void_arrow` gives, and
  /// `Gap::void_arrow`'s body of a forward function.
  pub(crate) fn void_lambda<F>(
    &mut self,
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<'s, crate::rust::fn0::Fn0<crate::rust::ts_void::TsVoid>>
  where
    F: FnOnce(
      &mut Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    let (stmts, free) = self.nested::<crate::rust::ts_void::TsVoid, F>(body)?;
    std::result::Result::Ok(Self::void_lambda_of(std::vec::Vec::new(), stmts, free))
  }

  /// `(params): void => { stmts }`, an arrow that reads the outer declarations in `free`.
  fn void_lambda_of<T: crate::rust::ty::Ty>(
    params: std::vec::Vec<crate::domain::ts_module::binding::Binding>,
    stmts: std::vec::Vec<crate::domain::ts_module::stmt::Stmt>,
    free: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  ) -> crate::rust::lambda::Lambda<'s, T> {
    crate::rust::lambda::Lambda::block(
      params,
      <crate::rust::ts_void::TsVoid as crate::rust::ty::Ty>::ts_type(),
      stmts,
      false,
    )
    .reading(free)
  }

  /// `(a: A): void => { body }` with its declaration's parts, for `void_arrow1` and `Gap::void_arrow1`.
  pub(crate) fn void_lambda1<A, F>(
    &mut self,
    param: &(impl crate::rust::binding_name::BindingName + ?Sized),
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<'s, crate::rust::fn1::Fn1<A, crate::rust::ts_void::TsVoid>>
  where
    A: crate::rust::ty::Ty,
    F: FnOnce(
      &mut Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, A>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    let ((params, stmts), free) = self.framed(|me| {
      let (a_param, a) = me.parameter::<A>(param)?;
      let mut inner = me.child::<crate::rust::ts_void::TsVoid>();
      body(&mut inner, &a)?;
      std::result::Result::Ok((std::vec![a_param], inner.stmts))
    })?;
    std::result::Result::Ok(Self::void_lambda_of(params, stmts, free))
  }

  /// `(a: A, b: B): void => { body }` with its declaration's parts, for `void_arrow2` and `Gap::void_arrow2`.
  pub(crate) fn void_lambda2<A, B, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 2],
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<'s, crate::rust::fn2::Fn2<A, B, crate::rust::ts_void::TsVoid>>
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    F: FnOnce(
      &mut Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    let [a_name, b_name] = params;
    let ((params, stmts), free) = self.framed(|me| {
      let (a_param, a) = me.parameter::<A>(a_name)?;
      let (b_param, b) = me.parameter::<B>(b_name)?;
      let mut inner = me.child::<crate::rust::ts_void::TsVoid>();
      body(&mut inner, &a, &b)?;
      std::result::Result::Ok((std::vec![a_param, b_param], inner.stmts))
    })?;
    std::result::Result::Ok(Self::void_lambda_of(params, stmts, free))
  }

  /// `(a: A, b: B, c: C): void => { body }` with its declaration's parts, for `void_arrow3` and `Gap::void_arrow3`.
  pub(crate) fn void_lambda3<A, B, C, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 3],
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<
    's,
    crate::rust::fn3::Fn3<A, B, C, crate::rust::ts_void::TsVoid>,
  >
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    F: FnOnce(
      &mut Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, C>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    let [a_name, b_name, c_name] = params;
    let ((params, stmts), free) = self.framed(|me| {
      let (a_param, a) = me.parameter::<A>(a_name)?;
      let (b_param, b) = me.parameter::<B>(b_name)?;
      let (c_param, c) = me.parameter::<C>(c_name)?;
      let mut inner = me.child::<crate::rust::ts_void::TsVoid>();
      body(&mut inner, &a, &b, &c)?;
      std::result::Result::Ok((std::vec![a_param, b_param, c_param], inner.stmts))
    })?;
    std::result::Result::Ok(Self::void_lambda_of(params, stmts, free))
  }

  /// `(a: A, b: B, c: C, d: D): void => { body }` with its declaration's parts, for `void_arrow4` and
  /// `Gap::void_arrow4`.
  pub(crate) fn void_lambda4<A, B, C, D, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 4],
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<
    's,
    crate::rust::fn4::Fn4<A, B, C, D, crate::rust::ts_void::TsVoid>,
  >
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    D: crate::rust::ty::Ty,
    F: FnOnce(
      &mut Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, C>,
      &crate::rust::var::Var<'s, D>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    let [a_name, b_name, c_name, d_name] = params;
    let ((params, stmts), free) = self.framed(|me| {
      let (a_param, a) = me.parameter::<A>(a_name)?;
      let (b_param, b) = me.parameter::<B>(b_name)?;
      let (c_param, c) = me.parameter::<C>(c_name)?;
      let (d_param, d) = me.parameter::<D>(d_name)?;
      let mut inner = me.child::<crate::rust::ts_void::TsVoid>();
      body(&mut inner, &a, &b, &c, &d)?;
      std::result::Result::Ok((std::vec![a_param, b_param, c_param, d_param], inner.stmts))
    })?;
    std::result::Result::Ok(Self::void_lambda_of(params, stmts, free))
  }

  /// `(a: A, b: B, c: C, d: D, e: E): void => { body }` with its declaration's parts, for `void_arrow5` and
  /// `Gap::void_arrow5`.
  pub(crate) fn void_lambda5<A, B, C, D, E, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 5],
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<
    's,
    crate::rust::fn5::Fn5<A, B, C, D, E, crate::rust::ts_void::TsVoid>,
  >
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    D: crate::rust::ty::Ty,
    E: crate::rust::ty::Ty,
    F: FnOnce(
      &mut Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, C>,
      &crate::rust::var::Var<'s, D>,
      &crate::rust::var::Var<'s, E>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    let [a_name, b_name, c_name, d_name, e_name] = params;
    let ((params, stmts), free) = self.framed(|me| {
      let (a_param, a) = me.parameter::<A>(a_name)?;
      let (b_param, b) = me.parameter::<B>(b_name)?;
      let (c_param, c) = me.parameter::<C>(c_name)?;
      let (d_param, d) = me.parameter::<D>(d_name)?;
      let (e_param, e) = me.parameter::<E>(e_name)?;
      let mut inner = me.child::<crate::rust::ts_void::TsVoid>();
      body(&mut inner, &a, &b, &c, &d, &e)?;
      std::result::Result::Ok((
        std::vec![a_param, b_param, c_param, d_param, e_param],
        inner.stmts,
      ))
    })?;
    std::result::Result::Ok(Self::void_lambda_of(params, stmts, free))
  }

  /// An arrow of one parameter whose body gives a value of type `U`, with its declaration's parts, for `arrow1` and
  /// `Gap::arrow1`.
  pub(crate) fn lambda1<A, U, F>(
    &mut self,
    param: &(impl crate::rust::binding_name::BindingName + ?Sized),
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<'s, crate::rust::fn1::Fn1<A, U>>
  where
    A: crate::rust::ty::Ty,
    U: crate::rust::value_ty::ValueTy,
    F: FnOnce(
      &mut Block<'s, '_, U, At>,
      &crate::rust::var::Var<'s, A>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    let (lambda, free) = self.framed(|me| {
      let (binding, arg) = me.parameter::<A>(param)?;
      let mut inner = me.child::<U>();
      let value = body(&mut inner, &arg)?;
      inner.finish_value_arrow::<U, _>(std::vec![binding], value, false)
    })?;
    std::result::Result::Ok(lambda.reading(free))
  }

  /// An arrow of two parameters whose body gives a value of type `U`, with its declaration's parts, for `arrow2` and
  /// `Gap::arrow2`.
  pub(crate) fn lambda2<A, B, U, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 2],
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<'s, crate::rust::fn2::Fn2<A, B, U>>
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    U: crate::rust::value_ty::ValueTy,
    F: FnOnce(
      &mut Block<'s, '_, U, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    let (lambda, free) = self.framed(|me| {
      let (first, a) = me.parameter::<A>(params[0])?;
      let (second, b) = me.parameter::<B>(params[1])?;
      let mut inner = me.child::<U>();
      let value = body(&mut inner, &a, &b)?;
      inner.finish_value_arrow::<U, _>(std::vec![first, second], value, false)
    })?;
    std::result::Result::Ok(lambda.reading(free))
  }

  /// A one-parameter async arrow with its declaration's parts, for `async_arrow1` and `Gap::async_arrow1`.
  pub(crate) fn async_lambda1<A, U, F>(
    &mut self,
    param: &(impl crate::rust::binding_name::BindingName + ?Sized),
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<
    's,
    crate::rust::fn1::Fn1<A, crate::rust::promise::Promise<U::Value>>,
  >
  where
    A: crate::rust::ty::Ty,
    U: crate::rust::awaited::Awaited,
    F: FnOnce(
      &mut crate::rust::async_block::AsyncBlock<'s, '_, U, At>,
      &crate::rust::var::Var<'s, A>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    let (lambda, free) = self.framed(|me| {
      let (binding, arg) = me.parameter::<A>(param)?;
      me.async_body(std::vec![binding], |inner| body(inner, &arg))
    })?;
    std::result::Result::Ok(lambda.reading(free))
  }

  /// An async arrow with no parameters, with its declaration's parts, for `async_arrow` and `Gap::async_arrow`.
  pub(crate) fn async_lambda<U, F>(
    &mut self,
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<
    's,
    crate::rust::fn0::Fn0<crate::rust::promise::Promise<U::Value>>,
  >
  where
    U: crate::rust::awaited::Awaited,
    F: FnOnce(
      &mut crate::rust::async_block::AsyncBlock<'s, '_, U, At>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    let (lambda, free) = self.framed(|me| me.async_body(std::vec![], body))?;
    std::result::Result::Ok(lambda.reading(free))
  }

  /// An async effect with no parameters, with its declaration's parts, for `async_void_arrow` and
  /// `Gap::async_void_arrow`.
  pub(crate) fn async_void_lambda<F>(
    &mut self,
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<
    's,
    crate::rust::fn0::Fn0<crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
  >
  where
    F: FnOnce(
      &mut crate::rust::async_block::AsyncBlock<'s, '_, crate::rust::ts_void::TsVoid, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    let (stmts, free) = self.framed(|me| {
      let mut inner = crate::rust::async_block::AsyncBlock { block: me.child() };
      body(&mut inner)?;
      Ok(inner.block.into_stmts())
    })?;
    std::result::Result::Ok(
      crate::rust::lambda::Lambda::block(
        std::vec![],
        <crate::rust::promise::Promise<crate::rust::ts_void::TsVoid> as crate::rust::ty::Ty>::ts_type(
        ),
        stmts,
        true,
      )
      .reading(free),
    )
  }

  /// `new Name(args)`: the global class `name` every place has (an ES built-in, `Error`), constructed with `args`
  /// (which read `arg_refs`), typed `T`. The hand ES constructors (`new_error`) call this, and the ES agreement check
  /// reads the class each passes. Its name is read as `global_call` reads one, so the script holds it from then on.
  pub(crate) fn global_construct<T: crate::rust::ty::Ty>(
    &mut self,
    name: &str,
    args: std::vec::Vec<crate::domain::ts_module::expr::Expr>,
    arg_refs: &[crate::rust::decl_ref::DeclRef],
  ) -> std::result::Result<crate::rust::ex::Ex<'s, T>, crate::error::build_error::BuildError> {
    let class = self.scope.ambient(name)?;
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::construct(
        crate::domain::ts_module::expr::Expr::ident(class.name().clone()),
        args,
      ),
      arg_refs.to_vec(),
    ))
  }

  /// Refuses with `AfterThrow` once the block's last statement is a `throw` (`Block::throw_error`): a throw ends its
  /// block (the owner's ruling "Typed throw of an Error (Recommended)"), so nothing after it builds. Refuses with
  /// `AfterTryGive` once it is a try whose attempt ends in `return value;`, which only `try_give` builds: both of its
  /// arms return, so it is its block's tail (the owner's ruling "Try as a body's tail (Recommended)"). `push` asks it
  /// of every statement, `finish_value_arrow` of the `return` it appends, and `Block::walk` and `WalkBody::when` of the
  /// step a body or an arm ends in.
  pub(crate) fn check_open(
    &self,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    match self.stmts.last() {
      std::option::Option::Some(crate::domain::ts_module::stmt::Stmt::Throw(_)) => {
        std::result::Result::Err(crate::error::build_error::BuildError::AfterThrow)
      }
      std::option::Option::Some(crate::domain::ts_module::stmt::Stmt::Try { block, .. })
        if std::matches!(
          block.last(),
          std::option::Option::Some(crate::domain::ts_module::stmt::Stmt::Return(
            std::option::Option::Some(_)
          ))
        ) =>
      {
        std::result::Result::Err(crate::error::build_error::BuildError::AfterTryGive)
      }
      _ => std::result::Result::Ok(()),
    }
  }

  /// Builds an arrow of no parameters whose body gives a value of type `U`, typed `Fn0<U>`.
  pub fn arrow<U, F>(&mut self, body: F) -> crate::rust::arrow::Arrow<'s, crate::rust::fn0::Fn0<U>>
  where
    U: crate::rust::value_ty::ValueTy,
    F: FnOnce(
      &mut Block<'s, '_, U, At>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    self.lambda(body).map(crate::rust::lambda::Lambda::into_ex)
  }

  /// Builds an arrow whose three parameters are bound in order and whose body gives a value of type `U`, typed
  /// `Fn3<A, B, C, U>`. A name given twice is refused as the scope refuses it.
  pub fn arrow3<A, B, C, U, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 3],
    body: F,
  ) -> crate::rust::arrow::Arrow<'s, crate::rust::fn3::Fn3<A, B, C, U>>
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    U: crate::rust::value_ty::ValueTy,
    F: FnOnce(
      &mut Block<'s, '_, U, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, C>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    self
      .lambda3(params, body)
      .map(crate::rust::lambda::Lambda::into_ex)
  }

  /// Builds an arrow whose four parameters are bound in order and whose body gives a value of type `U`, typed
  /// `Fn4<A, B, C, D, U>`. A name given twice is refused as the scope refuses it.
  pub fn arrow4<A, B, C, D, U, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 4],
    body: F,
  ) -> crate::rust::arrow::Arrow<'s, crate::rust::fn4::Fn4<A, B, C, D, U>>
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    D: crate::rust::ty::Ty,
    U: crate::rust::value_ty::ValueTy,
    F: FnOnce(
      &mut Block<'s, '_, U, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, C>,
      &crate::rust::var::Var<'s, D>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    self
      .lambda4(params, body)
      .map(crate::rust::lambda::Lambda::into_ex)
  }

  /// Builds an arrow whose five parameters are bound in order and whose body gives a value of type `U`, typed
  /// `Fn5<A, B, C, D, E, U>`. A name given twice is refused as the scope refuses it.
  pub fn arrow5<A, B, C, D, E, U, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 5],
    body: F,
  ) -> crate::rust::arrow::Arrow<'s, crate::rust::fn5::Fn5<A, B, C, D, E, U>>
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    D: crate::rust::ty::Ty,
    E: crate::rust::ty::Ty,
    U: crate::rust::value_ty::ValueTy,
    F: FnOnce(
      &mut Block<'s, '_, U, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, C>,
      &crate::rust::var::Var<'s, D>,
      &crate::rust::var::Var<'s, E>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    self
      .lambda5(params, body)
      .map(crate::rust::lambda::Lambda::into_ex)
  }

  /// An arrow of no parameters whose body gives a value of type `U`, with its declaration's parts, for `arrow` and
  /// `Gap::arrow`.
  pub(crate) fn lambda<U, F>(
    &mut self,
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<'s, crate::rust::fn0::Fn0<U>>
  where
    U: crate::rust::value_ty::ValueTy,
    F: FnOnce(
      &mut Block<'s, '_, U, At>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    let (lambda, free) = self.framed(|me| {
      let mut inner = me.child::<U>();
      let value = body(&mut inner)?;
      inner.finish_value_arrow::<U, _>(std::vec::Vec::new(), value, false)
    })?;
    std::result::Result::Ok(lambda.reading(free))
  }

  /// An arrow of three parameters whose body gives a value of type `U`, with its declaration's parts, for `arrow3`
  /// and `Gap::arrow3`.
  pub(crate) fn lambda3<A, B, C, U, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 3],
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<'s, crate::rust::fn3::Fn3<A, B, C, U>>
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    U: crate::rust::value_ty::ValueTy,
    F: FnOnce(
      &mut Block<'s, '_, U, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, C>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    let [a_name, b_name, c_name] = params;
    let (lambda, free) = self.framed(|me| {
      let (a_param, a) = me.parameter::<A>(a_name)?;
      let (b_param, b) = me.parameter::<B>(b_name)?;
      let (c_param, c) = me.parameter::<C>(c_name)?;
      let mut inner = me.child::<U>();
      let value = body(&mut inner, &a, &b, &c)?;
      inner.finish_value_arrow::<U, _>(std::vec![a_param, b_param, c_param], value, false)
    })?;
    std::result::Result::Ok(lambda.reading(free))
  }

  /// An arrow of four parameters whose body gives a value of type `U`, with its declaration's parts, for `arrow4`
  /// and `Gap::arrow4`.
  pub(crate) fn lambda4<A, B, C, D, U, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 4],
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<'s, crate::rust::fn4::Fn4<A, B, C, D, U>>
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    D: crate::rust::ty::Ty,
    U: crate::rust::value_ty::ValueTy,
    F: FnOnce(
      &mut Block<'s, '_, U, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, C>,
      &crate::rust::var::Var<'s, D>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    let [a_name, b_name, c_name, d_name] = params;
    let (lambda, free) = self.framed(|me| {
      let (a_param, a) = me.parameter::<A>(a_name)?;
      let (b_param, b) = me.parameter::<B>(b_name)?;
      let (c_param, c) = me.parameter::<C>(c_name)?;
      let (d_param, d) = me.parameter::<D>(d_name)?;
      let mut inner = me.child::<U>();
      let value = body(&mut inner, &a, &b, &c, &d)?;
      inner.finish_value_arrow::<U, _>(std::vec![a_param, b_param, c_param, d_param], value, false)
    })?;
    std::result::Result::Ok(lambda.reading(free))
  }

  /// An arrow of five parameters whose body gives a value of type `U`, with its declaration's parts, for `arrow5`
  /// and `Gap::arrow5`.
  pub(crate) fn lambda5<A, B, C, D, E, U, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 5],
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<'s, crate::rust::fn5::Fn5<A, B, C, D, E, U>>
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    D: crate::rust::ty::Ty,
    E: crate::rust::ty::Ty,
    U: crate::rust::value_ty::ValueTy,
    F: FnOnce(
      &mut Block<'s, '_, U, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, C>,
      &crate::rust::var::Var<'s, D>,
      &crate::rust::var::Var<'s, E>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    let [a_name, b_name, c_name, d_name, e_name] = params;
    let (lambda, free) = self.framed(|me| {
      let (a_param, a) = me.parameter::<A>(a_name)?;
      let (b_param, b) = me.parameter::<B>(b_name)?;
      let (c_param, c) = me.parameter::<C>(c_name)?;
      let (d_param, d) = me.parameter::<D>(d_name)?;
      let (e_param, e) = me.parameter::<E>(e_name)?;
      let mut inner = me.child::<U>();
      let value = body(&mut inner, &a, &b, &c, &d, &e)?;
      inner.finish_value_arrow::<U, _>(
        std::vec![a_param, b_param, c_param, d_param, e_param],
        value,
        false,
      )
    })?;
    std::result::Result::Ok(lambda.reading(free))
  }
}

impl<'s, 'b, At: crate::rust::place::Place> Block<'s, 'b, crate::rust::ts_void::TsVoid, At> {
  /// `return;`.
  pub fn bail(&mut self) -> std::result::Result<(), crate::error::build_error::BuildError> {
    self.push(
      crate::domain::ts_module::stmt::Stmt::Return(std::option::Option::None),
      &[],
    )
  }

  /// `if (!(subject instanceof C)) { return; }`, then `subject` as a `C`.
  ///
  /// `C` must be a subtype of the type `subject` may hold, so the test can only narrow. The handle
  /// returned reads the same name and is valid in this block only. The class read holds `C`'s name (`read_class`).
  pub fn guard_instance_of<P, C>(
    &mut self,
    subject: &crate::rust::var::Var<'s, crate::rust::nullable::Nullable<P>>,
  ) -> std::result::Result<crate::rust::var::Var<'s, C>, crate::error::build_error::BuildError>
  where
    P: crate::rust::non_null::NonNull,
    C: crate::rust::instance_class::InstanceClass + crate::rust::extends::Extends<P>,
  {
    let test = crate::domain::ts_module::expr::Expr::logical_not(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::InstanceOf,
        subject.expr().clone(),
        self.read_class::<C>()?,
      ),
    );
    self.push_early_return(test, subject.refs())?;
    std::result::Result::Ok(self.narrowed(subject))
  }

  /// `if (!(subject instanceof C) || <bail_when>) { return; }`, then `subject` as a `C`: an early-return
  /// guard with an extra bail condition that sees `subject` already narrowed (TypeScript narrows the
  /// right side of `||` after the `instanceof` test, and the rest of the block after the guard).
  pub fn guard_instance_of_or<P, C, F>(
    &mut self,
    subject: &crate::rust::var::Var<'s, crate::rust::nullable::Nullable<P>>,
    bail_when: F,
  ) -> std::result::Result<crate::rust::var::Var<'s, C>, crate::error::build_error::BuildError>
  where
    P: crate::rust::non_null::NonNull,
    C: crate::rust::instance_class::InstanceClass + crate::rust::extends::Extends<P>,
    F: FnOnce(
      &crate::rust::var::Var<'s, C>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
      crate::error::build_error::BuildError,
    >,
  {
    self.scope.check(subject.refs())?;
    let narrowed: crate::rust::var::Var<'s, C> = self.narrowed(subject);
    let extra = bail_when(&narrowed)?;
    let not_instance = crate::domain::ts_module::expr::Expr::logical_not(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::InstanceOf,
        subject.expr().clone(),
        self.read_class::<C>()?,
      ),
    );
    let test = crate::domain::ts_module::expr::Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::Or,
      not_instance,
      extra.expr().clone(),
    );
    let refs = [subject.refs(), extra.refs()].concat();
    self.push_early_return(test, &refs)?;
    std::result::Result::Ok(narrowed)
  }

  /// `if (subject === null) { return; }`, then `subject` as a `P`.
  pub fn guard_not_null<P: crate::rust::non_null::NonNull>(
    &mut self,
    subject: &crate::rust::var::Var<'s, crate::rust::nullable::Nullable<P>>,
  ) -> std::result::Result<crate::rust::var::Var<'s, P>, crate::error::build_error::BuildError> {
    let test = subject.is_null();
    self.push_early_return(test.expr().clone(), test.refs())?;
    std::result::Result::Ok(self.narrowed(subject))
  }

  /// `if (subject === undefined) { return; }`, then `subject` as a `P`.
  pub fn guard_defined<P: crate::rust::non_null::NonNull>(
    &mut self,
    subject: &crate::rust::var::Var<'s, crate::rust::or_undefined::OrUndefined<P>>,
  ) -> std::result::Result<crate::rust::var::Var<'s, P>, crate::error::build_error::BuildError> {
    let test = subject.is_undefined();
    self.push_early_return(test.expr().clone(), test.refs())?;
    std::result::Result::Ok(self.narrowed(subject))
  }

  /// `if (test) { return; }`.
  pub(crate) fn push_early_return(
    &mut self,
    test: crate::domain::ts_module::expr::Expr,
    refs: &[crate::rust::decl_ref::DeclRef],
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    self.push(
      crate::domain::ts_module::stmt::Stmt::If {
        test,
        consequent: std::vec![crate::domain::ts_module::stmt::Stmt::Return(
          std::option::Option::None
        )],
        alternate: std::option::Option::None,
      },
      refs,
    )
  }

  /// A handle that reads `subject`'s name as an `U`, valid in this block only: the narrowing alias
  /// is declared in this block's frame, so the handle is `OutOfScope` once the block closes.
  fn narrowed<S, U>(
    &mut self,
    subject: &crate::rust::var::Var<'s, S>,
  ) -> crate::rust::var::Var<'s, U>
  where
    S: crate::rust::ty::Ty,
    U: crate::rust::ty::Ty,
  {
    let alias = self.scope.alias();
    crate::rust::var::Var::declared(subject.name().clone(), alias)
  }
}

#[cfg(test)]
mod tests {
  /// An event key whose event type is `EventTarget`, spelled through its lib class. Only this crate can write one:
  /// the key trait is sealed.
  struct Targeted;

  impl crate::rust::seal::Seal for Targeted {}

  impl crate::rust::event_key::EventKey for Targeted {
    type Event = crate::rust::event_target::EventTarget;

    const NAME: &'static str = "targeted";
  }

  #[test]
  fn a_listener_parameter_of_event_target_is_annotated_event_target()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: registering a listener whose event type is `EventTarget` prints its parameter annotated
    // `EventTarget`; JavaScript drops the annotation.
    // Justification: an annotation is always derived, never guessed or dropped, and every marker is spelled (the
    // owner's ruling "Spell all (Recommended)"), so the parameter carries the type its key delivers.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let document = b.document();
        b.add_event_listener(&document, Targeted, "event", true, |_h, _event| {
          std::result::Result::Ok(())
        })
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    std::assert_eq!(
      artifact.ts(),
      "(function () {\n  document.addEventListener('targeted', (event: EventTarget): void => {}, true);\n})();\n"
    );
    std::assert_eq!(
      artifact.js(),
      "(function () {\n  document.addEventListener('targeted', (event) => {}, true);\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_failed_body_still_closes_its_frame() {
    // Test: after an `if` body refuses, the refusal is the script's result and the name the body
    // declared is not left behind to poison a later declaration in the same scope.
    // Justification: `framed` pops the frame before it propagates the error.
    let built = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let yes = b.boolean(true);
        let first = b.if_(&yes, |h| {
          let one = h.number(1.0);
          h.constant("x", &one)?;
          h.constant("x", &one)?;
          std::result::Result::Ok(())
        });
        std::assert!(first.is_err());
        let one = b.number(1.0);
        b.constant("x", &one)?;
        std::result::Result::Ok(())
      },
    );
    std::assert!(built.is_ok(), "{built:?}");
  }

  #[test]
  fn an_empty_void_arrow_prints_the_swallow_handler()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `void_arrow` with an empty body prints `(): void => {}` in TypeScript and `() => {}` in
    // JavaScript.
    // Justification: it is the handled-rejection handler every seam uses; the return annotation is
    // derived from `TsVoid`.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let swallow = b.void_arrow(|_| std::result::Result::Ok(()))?;
        b.constant("swallow", &swallow)?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    std::assert_eq!(
      artifact.ts(),
      "(function () {\n  const swallow = (): void => {};\n})();\n"
    );
    std::assert_eq!(
      artifact.js(),
      "(function () {\n  const swallow = () => {};\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn an_array_read_by_a_run_time_index_is_guarded_before_use()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: an array of two strings, read at a declared index, guarded with `guard_defined`, and the narrowed
    // element declared again, prints the pinned script, the same bytes in both projections (no annotation).
    // Justification: the read gives `T | undefined`, and the guard is the one way to a `T`. The pin shows the
    // read is `items[index]`, evaluated once into a name, and the guard returns before any use.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let a = b.string("a");
        let second = b.string("b");
        let list = b.array(&a, &[&second])?;
        let items = b.constant("items", &list)?;
        let one = b.number(1.0);
        let index = b.constant("index", &one)?;
        let read = items.index(&index);
        let item = b.constant("item", &read)?;
        let present = b.guard_defined(&item)?;
        b.constant("copy", &present)?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    let pinned = "(function () {\n  const items = ['a', 'b'];\n  const index = 1;\n  const item = items[index];\n  if (item === undefined) {\n    return;\n  }\n  const copy = item;\n})();\n";
    std::assert_eq!(artifact.ts(), pinned);
    std::assert_eq!(artifact.js(), pinned);
    std::result::Result::Ok(())
  }

  #[test]
  fn a_record_read_by_a_run_time_key_reads_only_its_own_properties()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a record of two numbers, read at a declared string key through `record_get`, guarded with
    // `guard_defined`, and the value declared again, prints the pinned script: the record's `const` is annotated
    // `Record<string, number>` in the TypeScript projection only, and the read is the own-property guard.
    // Justification: the owner's rulings "Own-property guard" and "Annotated const". Without the annotation TypeScript
    // types the literal `{ a: number; b: number }`, which `scores[key]` cannot read with a `string`; without the guard
    // the key `toString` would read the prototype's function as a `number`.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let one = b.number(1.0);
        let two = b.number(2.0);
        let scores = b.record("scores", &[("a", &one), ("b", &two)])?;
        let a = b.string("a");
        let key = b.constant("key", &a)?;
        let read = b.record_get(&scores, &key)?;
        let score = b.constant("score", &read)?;
        let present = b.guard_defined(&score)?;
        b.constant("copy", &present)?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    let body = "  const key = 'a';\n  const score = Object.prototype.hasOwnProperty.call(scores, key) ? scores[key] : undefined;\n  if (score === undefined) {\n    return;\n  }\n  const copy = score;\n})();\n";
    std::assert_eq!(
      artifact.ts(),
      std::format!(
        "(function () {{\n  const scores: Record< string, number> = {{ a: 1, b: 2 }};\n{body}"
      )
    );
    std::assert_eq!(
      artifact.js(),
      std::format!("(function () {{\n  const scores = {{ a: 1, b: 2 }};\n{body}")
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_record_refuses_a_proto_key_a_key_written_twice_and_a_taken_name_and_holds_a_function()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `record` refuses a `__proto__` key with the print refusal naming its entry, a key written twice naming
    // the key, and a name already declared; a record of a function is annotated `Record<string, () => void>`.
    // Justification: a `__proto__` entry sets the prototype instead of holding a value; a repeated key is TS1117 and
    // loses the first value; the annotation is the record's whole type, and every marker is spelled (the owner's
    // ruling "Spell all (Recommended)"), so a record of functions is declared with the function type.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let one = b.number(1.0);
        std::assert_eq!(
          b.record("scores", &[("a", &one), ("__proto__", &one)])
            .err(),
          std::option::Option::Some(crate::error::build_error::BuildError::Print(
            crate::error::print_error::PrintError::ProtoKey { entry: 1 }
          ))
        );
        std::assert_eq!(
          b.record("scores", &[("a", &one), ("b", &one), ("a", &one)])
            .err(),
          std::option::Option::Some(crate::error::build_error::BuildError::DuplicateKey {
            key: std::string::String::from("a"),
          })
        );
        std::assert_eq!(
          b.record("document", &[("a", &one)]).err(),
          std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
            ident: std::string::String::from("document"),
          })
        );
        let arrow = b.void_arrow(|_| std::result::Result::Ok(()))?;
        b.record("handlers", &[("a", &arrow)])?;
        b.record("scores", &[("a", &one), ("b", &one)])?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).ts(),
      "(function () {\n  const handlers: Record< string, () => void> = { a: (): void => {} };\n  const scores: Record< string, number> = { a: 1, b: 1 };\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_record_holds_its_entries_in_order_and_its_read_tests_the_record_and_the_key() {
    // Test: `record("r", [("x", 1), ("y", 2), ("z", 3)])` declares the model's object `{ x: 1, y: 2, z: 3 }`, and
    // `record_get(r, k)` is the conditional whose test passes `r` then `k` to `call`, whose read is `r[k]`, and whose
    // other arm is `undefined`.
    // Justification: an entry out of order or dropped is a different record; a guard that tested `k` then `r`, read
    // another key, or fell back to anything but `undefined` would read a value the record does not own.
    let built = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let x = b.number(1.0);
        let y = b.number(2.0);
        let z = b.number(3.0);
        let r = b.record("r", &[("x", &x), ("y", &y), ("z", &z)])?;
        let x_key = b.string("x");
        let k = b.constant("k", &x_key)?;
        let name = |text: &str| -> std::result::Result<
          crate::domain::ts_module::expr::Expr,
          crate::error::build_error::BuildError,
        > {
          std::result::Result::Ok(crate::domain::ts_module::expr::Expr::ident(
            crate::domain::js_literal::js_ident::JsIdent::new(text)?,
          ))
        };
        let member = |text: &str| crate::domain::ts_module::member_name::MemberName::new(text);
        std::assert_eq!(
          r.expr(),
          &name("r")?,
          "a record handle reads its declared name"
        );
        std::assert_eq!(
          b.record_get(&r, &k)?.expr(),
          &crate::domain::ts_module::expr::Expr::conditional(
            crate::domain::ts_module::expr::Expr::method_call(
              crate::domain::ts_module::expr::Expr::member(
                crate::domain::ts_module::expr::Expr::member(name("Object")?, member("prototype")?),
                member("hasOwnProperty")?,
              ),
              member("call")?,
              std::vec![name("r")?, name("k")?],
            ),
            crate::domain::ts_module::expr::Expr::index(
              name("r")?,
              crate::domain::ts_module::index_key::IndexKey::computed(name("k")?),
            ),
            crate::domain::ts_module::expr::Expr::undefined(),
          )
        );
        std::result::Result::Ok(())
      },
    );
    std::assert!(built.is_ok(), "{built:?}");
  }

  #[test]
  fn a_map_takes_any_key_and_its_read_is_guarded_before_use()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a map of numbers declared with `map`, set at a declared key and at the key `__proto__`, asked `has`, read
    // with `get`, guarded with `guard_defined`, and the value declared again, prints the pinned script: the `const` is
    // annotated `Map<string, number>` in the TypeScript projection only.
    // Justification: the owner's write contract ("All three"): an open-ended key goes in a map, where `__proto__` is an
    // ordinary key, so `set` takes it without a refusal; `get` of an absent key is `undefined`, so the read is
    // `T | undefined` and is guarded. Without the annotation `new Map()` would be `Map<any, any>`.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let scores = b.map::<crate::rust::ts_number::TsNumber>("scores")?;
        let a = b.string("a");
        let key = b.constant("key", &a)?;
        let one = b.number(1.0);
        b.run(&scores.set(&key, &one)?)?;
        let proto = b.string("__proto__");
        b.run(&scores.set(&proto, &one)?)?;
        let held = scores.has(&key)?;
        b.constant("held", &held)?;
        let read = scores.get(&key)?;
        let score = b.constant("score", &read)?;
        let present = b.guard_defined(&score)?;
        b.constant("copy", &present)?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    let body = "  const key = 'a';\n  scores.set(key, 1);\n  scores.set('__proto__', 1);\n  const held = scores.has(key);\n  const score = scores.get(key);\n  if (score === undefined) {\n    return;\n  }\n  const copy = score;\n})();\n";
    std::assert_eq!(
      artifact.ts(),
      std::format!("(function () {{\n  const scores: Map< string, number> = new Map();\n{body}")
    );
    std::assert_eq!(
      artifact.js(),
      std::format!("(function () {{\n  const scores = new Map();\n{body}")
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_map_refuses_a_taken_name_and_holds_a_function()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `map` refuses the name `Map` (an ambient global) and a name already declared as `Redeclared`; a map of
    // functions is annotated `Map< string, () => void>`.
    // Justification: a binding named `Map` would shadow the constructor every map is built with; the annotation is
    // the map's whole type, and every marker is spelled (the owner's ruling "Spell all (Recommended)"), so a map of
    // functions is declared with the function type.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        std::assert_eq!(
          b.map::<crate::rust::ts_number::TsNumber>("Map").err(),
          std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
            ident: std::string::String::from("Map"),
          })
        );
        b.map::<crate::rust::fn0::Fn0<crate::rust::ts_void::TsVoid>>("handlers")?;
        b.map::<crate::rust::ts_string::TsString>("names")?;
        std::assert_eq!(
          b.map::<crate::rust::ts_string::TsString>("names").err(),
          std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
            ident: std::string::String::from("names"),
          })
        );
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).ts(),
      "(function () {\n  const handlers: Map< string, () => void> = new Map();\n  const names: Map< string, string> = new Map();\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn an_array_is_written_only_through_a_checked_slot_and_grows_by_push()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: an array of two strings, written at a declared index through `if_slot` and `set_slot`, then grown with
    // `push`, prints the pinned script, the same bytes in both projections.
    // Justification: the owner's rulings "All three" and "Write only; reads guarded". The write sits inside the check
    // that the index is an integer from 0 to below the length, so it cannot leave a hole or add a property; growth is
    // `push` only.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let a = b.string("a");
        let second = b.string("b");
        let list = b.array(&a, &[&second])?;
        let items = b.constant("items", &list)?;
        let one = b.number(1.0);
        let index = b.constant("index", &one)?;
        b.if_slot(&items, &index, |inner, slot| {
          let c = inner.string("c");
          inner.set_slot(slot, &c)
        })?;
        let d = b.string("d");
        b.run(&items.push(&d)?)?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    // The `<` comparison is in its own parentheses, as the printer writes every one (`BinaryOp::LessThan`).
    let pinned = "(function () {\n  const items = ['a', 'b'];\n  const index = 1;\n  if (Number.isInteger(index) && index >= 0 && (index < items.length)) {\n    items[index] = 'c';\n  }\n  items.push('d');\n})();\n";
    std::assert_eq!(artifact.ts(), pinned);
    std::assert_eq!(artifact.js(), pinned);
    std::result::Result::Ok(())
  }

  #[test]
  fn a_keyed_record_is_written_and_read_by_a_typed_key_with_no_guard()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a keyed record of two numbers, written at a key chosen at run time between its two keys and read at one
    // of them, prints the pinned script: the `const` is annotated with the object type of its keys in the TypeScript
    // projection only, the write has no check around it, and the read has no guard after it.
    // Justification: the owner's rulings "Typed key, no guard", "Object type" and "Read and write". The key can only be
    // one of the record's own keys, which TypeScript sees as the literal union `'a' | 'b'`, and every key holds a
    // value from the start, so the write and the read are both safe by their types.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let one = b.number(1.0);
        let two = b.number(2.0);
        let scores = b.keyed_record("scores", |key: Pair| match key {
          Pair::A => one.clone(),
          Pair::B => two.clone(),
        })?;
        let yes = b.boolean(true);
        let flag = b.constant("flag", &yes)?;
        let chosen = scores.choose(&flag, Pair::A, Pair::B);
        let three = b.number(3.0);
        b.set_key(&chosen, &three)?;
        let first = scores.key(Pair::A);
        b.constant("copy", &first.get())?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    let body = " = { a: 1, b: 2 };\n  const flag = true;\n  scores[flag ? 'a' : 'b'] = 3;\n  const copy = scores['a'];\n})();\n";
    std::assert_eq!(
      artifact.ts(),
      std::format!("(function () {{\n  const scores: {{ a: number; b: number }}{body}")
    );
    std::assert_eq!(
      artifact.js(),
      std::format!("(function () {{\n  const scores{body}")
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_keyed_record_refuses_what_a_record_refuses_and_the_names_of_a_bypassed_key_set() {
    // Test: `keyed_record` refuses, over a key set written by hand, a `__proto__` key with the print refusal naming its
    // entry, a key written twice, and a key that is not a member name with the identifier area's refusal; and, over a
    // `record_keys!` key set, a name already declared. A keyed record of a function is annotated with the function
    // type, `{ a: () => void; b: () => void }`. A declared keyed record hands out its own keys: a read at `b` prints
    // `scores['b']`.
    // Justification: `record_keys!` refuses the three names at `cargo check`, so these refusals are the backstop of a
    // key set whose seal was bypassed through `__private`, the only one that reaches them; a key the record was not
    // declared with no longer compiles (`tests/ui/typed/keyed_record_key_of_another_record.rs`). The other refusals
    // are a record's, and the object type spells each key as a member name, each holding the value's spelling, which
    // every marker has (the owner's ruling "Spell all (Recommended)").
    let built = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let one = b.number(1.0);
        std::assert_eq!(
          b.keyed_record("scores", |_: Bypassed<0>| one.clone()).err(),
          std::option::Option::Some(crate::error::build_error::BuildError::Print(
            crate::error::print_error::PrintError::ProtoKey { entry: 1 }
          ))
        );
        std::assert_eq!(
          b.keyed_record("scores", |_: Bypassed<1>| one.clone()).err(),
          std::option::Option::Some(crate::error::build_error::BuildError::DuplicateKey {
            key: std::string::String::from("a"),
          })
        );
        std::assert_eq!(
          b.keyed_record("scores", |_: Bypassed<2>| one.clone()).err(),
          crate::domain::ts_module::member_name::MemberName::new("a-b")
            .err()
            .map(crate::error::build_error::BuildError::from)
        );
        std::assert_eq!(
          b.keyed_record("document", |_: Pair| one.clone()).err(),
          std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
            ident: std::string::String::from("document"),
          })
        );
        let arrow = b.void_arrow(|_| std::result::Result::Ok(()))?;
        b.keyed_record("handlers", |_: Pair| arrow.clone())?;
        let scores = b.keyed_record("scores", |_: Pair| one.clone())?;
        b.constant("copy", &scores.key(Pair::B).get())?;
        std::result::Result::Ok(())
      },
    );
    std::assert!(built.is_ok(), "{built:?}");
    std::assert!(built.is_ok_and(|module| {
      let artifact = crate::domain::compile_native::compile_native(module.module());
      artifact.js().contains("  const copy = scores['b'];\n")
        && artifact
          .ts()
          .contains("  const handlers: { a: () => void; b: () => void } = { a: (): void => {}, b: (): void => {} };\n")
    }));
  }

  #[test]
  fn an_array_holds_its_first_element_then_the_rest_in_order() {
    // Test: `array(x, [y, z])` is the model's array `[x, y, z]`.
    // Justification: the order of the elements is the order of the array; a builder that put the first element
    // last, or dropped one, would build a different array than the one written.
    let built = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let x = b.number(1.0);
        let y = b.number(2.0);
        let z = b.number(3.0);
        std::assert_eq!(
          b.array(&x, &[&y, &z])?.expr(),
          &crate::domain::ts_module::expr::Expr::array(std::vec![
            crate::domain::ts_module::expr::Expr::number(1.0),
            crate::domain::ts_module::expr::Expr::number(2.0),
            crate::domain::ts_module::expr::Expr::number(3.0),
          ])
        );
        std::result::Result::Ok(())
      },
    );
    std::assert!(built.is_ok(), "{built:?}");
  }

  #[test]
  fn the_arrows_of_one_to_five_parameters_annotate_each_parameter_in_order()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `void_arrow1` to `void_arrow5` print their parameters in order, each annotated from its
    // type, with a `void` return; each body reads its last parameter. JavaScript keeps the names and
    // drops the annotations.
    // Justification: a member that takes a function names its parameter types, and an arrow whose
    // annotations or order differed from them would print a script TypeScript refuses or one that
    // reads the wrong argument.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let one = b.void_arrow1::<crate::rust::ts_number::TsNumber, _>("a", |h, a| {
          h.constant("seen", a)?;
          std::result::Result::Ok(())
        })?;
        b.constant("one", &one)?;
        let two = b
          .void_arrow2::<crate::rust::ts_number::TsNumber, crate::rust::ts_string::TsString, _>(
            ["a", "b"],
            |h, _a, b| {
              h.constant("seen", b)?;
              std::result::Result::Ok(())
            },
          )?;
        b.constant("two", &two)?;
        let three = b.void_arrow3::<
          crate::rust::ts_number::TsNumber,
          crate::rust::ts_string::TsString,
          crate::rust::ts_boolean::TsBoolean,
          _,
        >(["a", "b", "c"], |h, _a, _b, c| {
          h.constant("seen", c)?;
          std::result::Result::Ok(())
        })?;
        b.constant("three", &three)?;
        let four = b.void_arrow4::<
          crate::rust::ts_number::TsNumber,
          crate::rust::ts_string::TsString,
          crate::rust::ts_boolean::TsBoolean,
          crate::rust::ts_number::TsNumber,
          _,
        >(["a", "b", "c", "d"], |h, _a, _b, _c, d| {
          h.constant("seen", d)?;
          std::result::Result::Ok(())
        })?;
        b.constant("four", &four)?;
        let five = b.void_arrow5::<
          crate::rust::ts_number::TsNumber,
          crate::rust::ts_string::TsString,
          crate::rust::ts_boolean::TsBoolean,
          crate::rust::ts_number::TsNumber,
          crate::rust::ts_string::TsString,
          _,
        >(["a", "b", "c", "d", "e"], |h, _a, _b, _c, _d, e| {
          h.constant("seen", e)?;
          std::result::Result::Ok(())
        })?;
        b.constant("five", &five)?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    std::assert_eq!(
      artifact.ts(),
      "(function () {\n  const one = (a: number): void => {\n    const seen = a;\n  };\n  const two = (a: number, b: string): void => {\n    const seen = b;\n  };\n  const three = (a: number, b: string, c: boolean): void => {\n    const seen = c;\n  };\n  const four = (a: number, b: string, c: boolean, d: number): void => {\n    const seen = d;\n  };\n  const five = (a: number, b: string, c: boolean, d: number, e: string): void => {\n    const seen = e;\n  };\n})();\n"
    );
    std::assert_eq!(
      artifact.js(),
      "(function () {\n  const one = (a) => {\n    const seen = a;\n  };\n  const two = (a, b) => {\n    const seen = b;\n  };\n  const three = (a, b, c) => {\n    const seen = c;\n  };\n  const four = (a, b, c, d) => {\n    const seen = d;\n  };\n  const five = (a, b, c, d, e) => {\n    const seen = e;\n  };\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn an_arrow_parameter_of_event_target_is_annotated_and_a_name_given_twice_is_refused()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a parameter of `EventTarget` is annotated `EventTarget`, and one of `Document` `Document`; two parameters
    // both named `a` are refused as `Redeclared`.
    // Justification: an annotation is derived, never printed bare, and every marker is spelled (the owner's ruling
    // "Spell all (Recommended)"); TypeScript refuses a duplicate parameter name, so the arrow must not print one.
    let spelled = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let target = b
          .void_arrow1::<crate::rust::event_target::EventTarget, _>("target", |_, _| {
            std::result::Result::Ok(())
          })?;
        b.constant("onTarget", &target)?;
        let document = b.void_arrow1::<crate::rust::document::Document, _>("page", |_, _| {
          std::result::Result::Ok(())
        })?;
        b.constant("onDocument", &document)?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(spelled.module()).ts(),
      "(function () {\n  const onTarget = (target: EventTarget): void => {};\n  const onDocument = (page: Document): void => {};\n})();\n"
    );
    let twice = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let _ = b
          .void_arrow2::<crate::rust::ts_number::TsNumber, crate::rust::ts_number::TsNumber, _>(
            ["a", "a"],
            |_, _, _| std::result::Result::Ok(()),
          )?;
        std::result::Result::Ok(())
      },
    );
    std::assert_eq!(
      twice,
      std::result::Result::Err(crate::error::build_error::BuildError::Redeclared {
        ident: std::string::String::from("a"),
      })
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn an_arrow_that_reads_a_declaration_cannot_outlive_it() {
    // Test: an arrow built inside an `if` body that reads the body's `x`, kept and declared after
    // the body closed, is refused as `OutOfScope` naming `x`.
    // Justification: the arrow carries what it reads from outside it, so a function value can never
    // close over a name that no longer exists where it is used.
    let built = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let yes = b.boolean(true);
        let mut escaped = std::option::Option::None;
        b.if_(&yes, |h| {
          let one = h.number(1.0);
          let x = h.constant("x", &one)?;
          escaped = std::option::Option::Some(
            h.void_arrow1::<crate::rust::ts_number::TsNumber, _>("n", |inner, _n| {
              inner.run(&x)?;
              std::result::Result::Ok(())
            })?,
          );
          std::result::Result::Ok(())
        })?;
        match escaped {
          std::option::Option::Some(arrow) => {
            b.constant("late", &arrow)?;
            std::result::Result::Ok(())
          }
          std::option::Option::None => std::result::Result::Ok(()),
        }
      },
    );
    std::assert_eq!(
      built,
      std::result::Result::Err(crate::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("x"),
      })
    );
  }

  #[test]
  fn a_listener_that_reads_a_declaration_keeps_its_enclosing_arrow_from_outliving_it() {
    // Test: an arrow built inside an `if` body whose own body registers a listener that reads the
    // body's `x`, kept and declared after the body closed, is refused as `OutOfScope` naming `x`.
    // Justification: the listener's reads become its statement's reads, so they reach every frame
    // around it; an arrow that registers such a listener reads `x` as surely as one that reads it
    // itself.
    let built = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let yes = b.boolean(true);
        let mut escaped = std::option::Option::None;
        b.if_(&yes, |h| {
          let one = h.number(1.0);
          let x = h.constant("x", &one)?;
          escaped = std::option::Option::Some(
            h.void_arrow1::<crate::rust::ts_number::TsNumber, _>("n", |inner, _n| {
              let document = inner.document();
              inner.add_event_listener(
                &document,
                crate::rust::click::Click,
                "ev",
                false,
                |listener, _ev| {
                  listener.run(&x)?;
                  std::result::Result::Ok(())
                },
              )
            })?,
          );
          std::result::Result::Ok(())
        })?;
        match escaped {
          std::option::Option::Some(arrow) => {
            b.constant("late", &arrow)?;
            std::result::Result::Ok(())
          }
          std::option::Option::None => std::result::Result::Ok(()),
        }
      },
    );
    std::assert_eq!(
      built,
      std::result::Result::Err(crate::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("x"),
      })
    );
  }

  #[test]
  fn a_class_read_holds_its_name_in_the_root_so_the_script_cannot_declare_it_after()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a guard to `HTMLElement` inside an arrow, an `if_instance_of` to `HTMLVideoElement` and a
    // `guard_instance_of_or` to `Element` print as plain class reads; afterwards, with the arrow closed, declaring any
    // of the three class names in the root is `Redeclared` naming it.
    // Justification: `instanceof C` reads whatever `C` names where it runs, so a script `const C` the read can see,
    // declared after it, would make the test read the script's value or throw in its temporal dead zone. Each form
    // holds its class's name in the root frame (the owner's ruling "Reserve read class names"), which no frame's closing
    // releases, and the printed bytes are those of a plain class read.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let selector = b.string("a");
        let document = b.document();
        let looked_up = document.query_selector(&selector)?;
        let found = b.constant("found", &looked_up)?;
        let task = b.void_arrow(|inner| {
          let _ = inner.guard_instance_of::<_, crate::rust::html_element::HtmlElement>(&found)?;
          std::result::Result::Ok(())
        })?;
        b.constant("task", &task)?;
        b.if_instance_of::<_, crate::rust::html_video_element::HtmlVideoElement, _>(
          &found,
          |h, _| {
            let two = h.number(2.0);
            h.constant("two", &two)?;
            std::result::Result::Ok(())
          },
        )?;
        let no = b.boolean(false);
        let _ = b.guard_instance_of_or::<_, crate::rust::element::Element, _>(&found, |_| {
          std::result::Result::Ok(no)
        })?;
        let one = b.number(1.0);
        for class in ["HTMLElement", "HTMLVideoElement", "Element"] {
          std::assert_eq!(
            b.constant(class, &one).err(),
            std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
              ident: std::string::String::from(class),
            })
          );
        }
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).ts(),
      "(function () {\n  const found = document.querySelector('a');\n  const task = (): void => {\n    if (!(found instanceof HTMLElement)) {\n      return;\n    }\n  };\n  if (found instanceof HTMLVideoElement) {\n    const two = 2;\n  }\n  if (!(found instanceof Element) || false) {\n    return;\n  }\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_class_read_while_the_script_holds_the_class_name_is_refused_by_each_narrowing()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: with `Element`, `HTMLElement` and `HTMLVideoElement` declared, `guard_instance_of` to `Element`,
    // `if_instance_of` to `HTMLElement` and `guard_instance_of_or` to `HTMLVideoElement` are each `Redeclared` naming
    // their class, and none of them prints a statement.
    // Justification: there each class name reads the script's constant, a number, so `found instanceof Element` would
    // throw a `TypeError` at run time. The read is refused where it is built (the owner's ruling "Reserve read class
    // names"), as a declaration of a held name is, and a refused narrowing must leave no half-built test behind.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let selector = b.string("a");
        let document = b.document();
        let looked_up = document.query_selector(&selector)?;
        let found = b.constant("found", &looked_up)?;
        let one = b.number(1.0);
        for class in ["Element", "HTMLElement", "HTMLVideoElement"] {
          b.constant(class, &one)?;
        }
        let refused = |class: &str| {
          std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
            ident: std::string::String::from(class),
          })
        };
        std::assert_eq!(
          b.guard_instance_of::<_, crate::rust::element::Element>(&found)
            .err(),
          refused("Element")
        );
        std::assert_eq!(
          b.if_instance_of::<_, crate::rust::html_element::HtmlElement, _>(&found, |_, _| {
            std::result::Result::Ok(())
          })
          .err(),
          refused("HTMLElement")
        );
        let no = b.boolean(false);
        std::assert_eq!(
          b.guard_instance_of_or::<_, crate::rust::html_video_element::HtmlVideoElement, _>(
            &found,
            |_| { std::result::Result::Ok(no) }
          )
          .err(),
          refused("HTMLVideoElement")
        );
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).ts(),
      "(function () {\n  const found = document.querySelector('a');\n  const Element = 1;\n  const HTMLElement = 1;\n  const HTMLVideoElement = 1;\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[cfg(feature = "dom-core")]
  #[test]
  fn a_class_and_the_scripts_own_declaration_of_its_name_refuse_each_other_in_either_order()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `const AbortSignal = 1;` then `class_of::<AbortSignal>()` is `Redeclared` naming `AbortSignal`. In a second
    // script, `class_of::<AbortSignal>()` twice, each held in a `const`, prints both, and then `const AbortSignal = 1;`
    // is `Redeclared`.
    // Justification: `AbortSignal.timeout(..)` reads whatever `AbortSignal` names where it runs, so the script's own
    // `AbortSignal`, before or after the read, would be the receiver instead of the class. The class's name is held
    // from its first read, and a second read is the same held name, not a clash with the first (the owner's ruling
    // "Reserve read class names").
    let refused = || {
      std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
        ident: std::string::String::from("AbortSignal"),
      })
    };
    let held_first = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let one = b.number(1.0);
        b.constant("AbortSignal", &one)?;
        let _ = b.class_of::<crate::rust::dom::core::abort_signal::AbortSignal>()?;
        std::result::Result::Ok(())
      },
    );
    std::assert_eq!(held_first.err(), refused());
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let class = b.class_of::<crate::rust::dom::core::abort_signal::AbortSignal>()?;
        b.constant("signals", &class)?;
        let again = b.class_of::<crate::rust::dom::core::abort_signal::AbortSignal>()?;
        b.constant("again", &again)?;
        let one = b.number(1.0);
        std::assert_eq!(b.constant("AbortSignal", &one).err(), refused());
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).ts(),
      "(function () {\n  const signals = AbortSignal;\n  const again = AbortSignal;\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[cfg(feature = "dom-core")]
  #[test]
  fn a_global_reads_and_calls_its_bare_name_and_holds_it_against_a_later_declaration()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `global_read` of `innerWidth` prints the bare name, twice; `global_call` of `btoa` with one argument
    // prints `btoa('tw')`; once `innerWidth` is read, declaring it is `Redeclared`.
    // Justification: a global is its bare name in the script, and the name is the global only while no declaration
    // of the script's own holds it; a later `const innerWidth` would make the earlier reads read the constant, in its
    // temporal dead zone.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let wide = b.global_read::<crate::rust::ts_number::TsNumber>("innerWidth")?;
        b.constant("wide", &wide)?;
        let text = b.string("tw");
        let encoded = b.global_call::<crate::rust::ts_string::TsString>(
          "btoa",
          std::vec![text.expr().clone()],
          text.refs(),
        )?;
        b.constant("encoded", &encoded)?;
        let again = b.global_read::<crate::rust::ts_number::TsNumber>("innerWidth")?;
        b.constant("again", &again)?;
        std::assert_eq!(
          b.constant("innerWidth", &again).err(),
          std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
            ident: std::string::String::from("innerWidth"),
          })
        );
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).ts(),
      "(function () {\n  const wide = innerWidth;\n  const encoded = btoa('tw');\n  const again = innerWidth;\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[cfg(feature = "dom-core")]
  #[test]
  fn a_global_read_where_the_script_declared_its_name_is_refused() {
    // Test: after `const origin = 1;`, reading the global `origin` is refused as `Redeclared` naming `origin`.
    // Justification: `origin` there reads the script's constant, so a `TsString` read of the global would be typed
    // as a value the name does not hold.
    let built = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let one = b.number(1.0);
        b.constant("origin", &one)?;
        let _ = b.global_read::<crate::rust::ts_string::TsString>("origin")?;
        std::result::Result::Ok(())
      },
    );
    std::assert_eq!(
      built,
      std::result::Result::Err(crate::error::build_error::BuildError::Redeclared {
        ident: std::string::String::from("origin"),
      })
    );
  }

  #[cfg(feature = "dom-core")]
  #[test]
  fn a_global_call_carries_its_arguments_reads() {
    // Test: an arrow built in an `if` body that reads the body's `x`, kept and passed to the global `queueMicrotask`
    // after the body closed, is refused as `OutOfScope` naming `x`.
    // Justification: a global call must carry its arguments' reads into its statement, or a queued task could close
    // over a name that no longer exists when it runs.
    let built = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let yes = b.boolean(true);
        let mut escaped = std::option::Option::None;
        b.if_(&yes, |h| {
          let one = h.number(1.0);
          let x = h.constant("x", &one)?;
          escaped = std::option::Option::Some(h.void_arrow(|inner| {
            inner.run(&x)?;
            std::result::Result::Ok(())
          })?);
          std::result::Result::Ok(())
        })?;
        match escaped {
          std::option::Option::Some(task) => {
            let queued = b.global_call::<crate::rust::ts_void::TsVoid>(
              "queueMicrotask",
              std::vec![task.expr().clone()],
              task.refs(),
            )?;
            b.run(&queued)
          }
          std::option::Option::None => std::result::Result::Ok(()),
        }
      },
    );
    std::assert_eq!(
      built,
      std::result::Result::Err(crate::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("x"),
      })
    );
  }

  /// `listen` over probes standing in for a generated map, key and target, so its tests do not depend on the
  /// generated files. Only this crate can write them: the key traits are sealed.
  #[cfg(feature = "dom-core")]
  mod listen {
    /// An event map.
    enum ProbeMap {}

    impl crate::rust::key_seal::KeySeal for ProbeMap {}

    impl crate::rust::event_map::EventMap for ProbeMap {}

    /// A key of `ProbeMap`, delivering a `MouseEvent`.
    struct Probe;

    impl crate::rust::key_seal::KeySeal for Probe {}

    impl crate::rust::event_name::EventName for Probe {
      const NAME: &'static str = "probe";
    }

    impl crate::rust::event_in::EventIn<ProbeMap> for Probe {
      type Event = crate::rust::mouse_event::MouseEvent;
    }

    /// A key of `ProbeMap` whose event is `EventTarget`, spelled through its lib class.
    struct Targeted;

    impl crate::rust::key_seal::KeySeal for Targeted {}

    impl crate::rust::event_name::EventName for Targeted {
      const NAME: &'static str = "targeted";
    }

    impl crate::rust::event_in::EventIn<ProbeMap> for Targeted {
      type Event = crate::rust::event_target::EventTarget;
    }

    /// A target whose listener `ProbeMap` keys, spelled as the `document` it is made from.
    enum ProbeTarget {}

    impl crate::rust::seal::Seal for ProbeTarget {}

    impl crate::rust::ty::Ty for ProbeTarget {
      fn spelling()
      -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError>
      {
        std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
          crate::domain::ts_module::types::TsType::Dom(
            crate::domain::ts_module::dom_interface::DomInterface::Lib(
              crate::domain::ts_module::lib_class::LibClass::Document,
            ),
          ),
        ))
      }
    }

    impl crate::rust::non_null::NonNull for ProbeTarget {}

    impl crate::rust::listen_target::ListenTarget for ProbeTarget {
      type Map = ProbeMap;
    }

    /// `document`'s expression and reads, as a `ProbeTarget`.
    fn target<'s>(
      document: &crate::rust::ex::Ex<'s, crate::rust::document::Document>,
    ) -> crate::rust::ex::Ex<'s, ProbeTarget> {
      crate::rust::ex::Ex::from_parts(document.expr().clone(), document.refs().to_vec())
    }

    #[test]
    fn a_listener_is_named_by_its_key_and_its_handler_takes_the_event_its_targets_map_delivers()
    -> std::result::Result<(), crate::error::build_error::BuildError> {
      // Test: `listen` on a `ProbeTarget` (keyed by `ProbeMap`) with `Probe` (which `ProbeMap` delivers as a
      // `MouseEvent`) and capture on prints `addEventListener('probe', (ev: MouseEvent): void => { body }, true)`,
      // the body reading the event; JavaScript drops the annotation.
      // Justification: the event name is the key's `NAME`, the annotation is the map's event for the key, and the
      // capture flag is passed through; a listener that named another event, typed another, dropped the handler or
      // flipped the flag would print a script with another meaning.
      let module = crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          let document = b.document();
          b.listen(&target(&document), Probe, "ev", true, |h, ev| {
            h.constant("seen", &**ev)?;
            std::result::Result::Ok(())
          })
        },
      )?;
      let artifact = crate::domain::compile_native::compile_native(module.module());
      std::assert_eq!(
        artifact.ts(),
        "(function () {\n  document.addEventListener('probe', (ev: MouseEvent): void => {\n    const seen = ev;\n  }, true);\n})();\n"
      );
      std::assert_eq!(
        artifact.js(),
        "(function () {\n  document.addEventListener('probe', (ev) => {\n    const seen = ev;\n  }, true);\n})();\n"
      );
      std::result::Result::Ok(())
    }

    #[test]
    fn a_listener_whose_event_is_event_target_is_annotated_event_target()
    -> std::result::Result<(), crate::error::build_error::BuildError> {
      // Test: `listen` with `Targeted`, whose event is `EventTarget`, prints its parameter annotated `EventTarget`.
      // Justification: an annotation is always derived, never guessed or dropped, as for `add_event_listener`, and
      // every marker is spelled (the owner's ruling "Spell all (Recommended)").
      let module = crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          let document = b.document();
          b.listen(&target(&document), Targeted, "ev", false, |_h, _ev| {
            std::result::Result::Ok(())
          })
        },
      )?;
      std::assert_eq!(
        crate::domain::compile_native::compile_native(module.module()).ts(),
        "(function () {\n  document.addEventListener('targeted', (ev: EventTarget): void => {}, false);\n})();\n"
      );
      std::result::Result::Ok(())
    }

    #[test]
    fn a_listener_on_a_target_out_of_scope_is_refused() {
      // Test: a target made from an `if` body's `x`, kept and listened on after the body closed, is `OutOfScope`
      // naming `x`.
      // Justification: the statement reads its target, so a target can never be a name that no longer exists.
      let built = crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          let yes = b.boolean(true);
          let mut kept = std::option::Option::None;
          b.if_(&yes, |h| {
            let document = h.document();
            let x = h.constant("x", &*document)?;
            kept = std::option::Option::Some(target(&x));
            std::result::Result::Ok(())
          })?;
          match kept {
            std::option::Option::Some(late) => b.listen(&late, Probe, "ev", false, |_h, _ev| {
              std::result::Result::Ok(())
            }),
            std::option::Option::None => std::result::Result::Ok(()),
          }
        },
      );
      std::assert_eq!(
        built,
        std::result::Result::Err(crate::error::build_error::BuildError::OutOfScope {
          ident: std::string::String::from("x"),
        })
      );
    }

    #[test]
    fn a_listener_that_reads_a_declaration_keeps_its_enclosing_arrow_from_outliving_it() {
      // Test: an arrow built inside an `if` body whose body listens with a handler that reads the body's `x`, kept and
      // declared after the body closed, is `OutOfScope` naming `x`.
      // Justification: the listener's reads are its statement's reads, so they reach every frame around it, as
      // `add_event_listener`'s do (X560).
      let built = crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          let yes = b.boolean(true);
          let mut escaped = std::option::Option::None;
          b.if_(&yes, |h| {
            let one = h.number(1.0);
            let x = h.constant("x", &one)?;
            escaped = std::option::Option::Some(
              h.void_arrow1::<crate::rust::ts_number::TsNumber, _>("n", |inner, _n| {
                let document = inner.document();
                inner.listen(&target(&document), Probe, "ev", false, |listener, _ev| {
                  listener.run(&x)?;
                  std::result::Result::Ok(())
                })
              })?,
            );
            std::result::Result::Ok(())
          })?;
          match escaped {
            std::option::Option::Some(arrow) => {
              b.constant("late", &arrow)?;
              std::result::Result::Ok(())
            }
            std::option::Option::None => std::result::Result::Ok(()),
          }
        },
      );
      std::assert_eq!(
        built,
        std::result::Result::Err(crate::error::build_error::BuildError::OutOfScope {
          ident: std::string::String::from("x"),
        })
      );
    }
  }

  #[test]
  fn array_iteration_a_returned_read_must_still_be_in_scope()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: returning a const from an already closed branch fails, even if its name is declared again.
    // Justification: the arrow's final expression must pass the same declaration-id check as its statements.
    let mut scope = crate::rust::scope::Scope::new()?;
    let mut block =
      super::Block::<crate::rust::ts_void::TsVoid, crate::rust::in_page::InPage>::root(&mut scope);
    let refused = block.arrow1::<crate::rust::ts_number::TsNumber, _, _>("item", |inner, item| {
      let mut result = (**item).clone();
      inner.if_(&inner.boolean(true), |branch| {
        result = (*branch.constant("x", item)?).clone();
        std::result::Result::Ok(())
      })?;
      inner.constant("x", item)?;
      std::result::Result::Ok(result)
    });
    std::assert_eq!(
      refused.unwrap_err(),
      crate::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("x")
      }
    );
    block.constant("item", &block.number(0.0))?;
    std::result::Result::Ok(())
  }

  #[test]
  fn array_iteration_both_value_arities_carry_reads_from_the_open_frame()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a unary expression reads an outer const. A binary block reads it through a listener and a second const in its return.
    // Justification: an arrow must retain each outer declaration while dropping its own parameters and locals.
    let mut scope = crate::rust::scope::Scope::new()?;
    let mut block =
      super::Block::<crate::rust::ts_void::TsVoid, crate::rust::in_page::InPage>::root(&mut scope);
    let x = block.constant("x", &block.number(1.0))?;
    let y = block.constant("y", &block.string("value"))?;
    let unary = block.arrow1::<crate::rust::ts_number::TsNumber, _, _>("p", |_, p| {
      std::result::Result::Ok(p.strict_eq(&x))
    })?;
    std::assert_eq!(unary.refs(), x.refs());
    let binary = block
      .arrow2::<crate::rust::ts_string::TsString, crate::rust::ts_number::TsNumber, _, _>(
        ["a", "b"],
        |inner, a, b| {
          inner.add_event_listener(
            &inner.document(),
            crate::rust::click::Click,
            "ev",
            false,
            |handler, _| handler.run(&x),
          )?;
          inner.run(b)?;
          std::result::Result::Ok(a.strict_eq(&y))
        },
      )?;
    std::assert!(binary.refs().contains(&x.refs()[0]));
    std::assert!(binary.refs().contains(&y.refs()[0]));
    block.run(&binary)?;
    std::result::Result::Ok(())
  }

  #[test]
  fn array_iteration_a_value_arrow_spells_every_parameter_and_result_and_refuses_a_duplicate_parameter()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: an arrow of an `EventTarget` parameter returning a number prints `(target: EventTarget): number => 1`, and
    // one returning a function prints its result grouped, `(p: string): (() => void) => (): void => {}`; a duplicate
    // parameter name is refused.
    // Justification: a successful arrow must print its complete TypeScript signature, and every marker is spelled
    // (the owner's ruling "Spell all (Recommended)"), so no parameter or result leaves it incomplete.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let target = b
          .arrow1::<crate::rust::event_target::EventTarget, _, _>("target", |inner, _| {
            std::result::Result::Ok(inner.number(1.0))
          })?;
        b.constant("count", &target)?;
        let maker = b.arrow1::<crate::rust::ts_string::TsString, _, _>("p", |inner, _| {
          inner.void_arrow(|_| std::result::Result::Ok(()))
        })?;
        b.constant("make", &maker)?;
        let duplicate = b
          .arrow2::<crate::rust::ts_string::TsString, crate::rust::ts_number::TsNumber, _, _>(
            ["p", "p"],
            |_, a, _| std::result::Result::Ok((**a).clone()),
          );
        std::assert_eq!(
          duplicate.unwrap_err(),
          crate::error::build_error::BuildError::Redeclared { ident: "p".into() }
        );
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).ts(),
      "(function () {\n  const count = (target: EventTarget): number => 1;\n  const make = (p: string): (() => void) => (): void => {};\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[cfg(feature = "dom-core")]
  #[test]
  fn a_match_checks_its_subject_before_building_and_discards_a_failed_arm()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a stale subject never invokes the callback. A refused second arm leaves no statements or local names.
    // Justification: a builder can recover from a refusal and keep building its enclosing block.
    type Mode = crate::rust::dom::core::shadow_root_mode::ShadowRootMode;
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let mut stale = None;
        b.if_(&b.boolean(true), |arm| {
          stale = Some(arm.constant("mode", &arm.literal(Mode::Open))?);
          Ok(())
        })?;
        let subject = stale.expect("the builder runs once");
        let mut calls = 0;
        let rejection = b.match_literal(&subject, |_, _| {
          calls += 1;
          Ok(())
        });
        std::assert_eq!(calls, 0);
        std::assert_eq!(
          rejection,
          Err(crate::error::build_error::BuildError::OutOfScope {
            ident: "mode".into()
          })
        );
        let mut local = None;
        let rejection = b.match_literal(&b.literal(Mode::Open), |arm, value| match value {
          Mode::Closed => {
            local = Some(arm.constant("local", &arm.number(1.0))?);
            Ok(())
          }
          Mode::Open => arm.run(local.as_deref().expect("the first arm was built")),
        });
        std::assert_eq!(
          rejection,
          Err(crate::error::build_error::BuildError::OutOfScope {
            ident: "local".into()
          })
        );
        b.constant("local", &b.number(2.0))?;
        Ok(())
      },
    )?;
    std::assert!(
      !crate::domain::compile_native::compile_native(module.module())
        .js()
        .contains("switch")
    );
    Ok(())
  }

  #[cfg(feature = "dom-core")]
  #[test]
  fn a_nested_arrow_keeps_reads_from_the_match_subject_and_arms() {
    // Test: an arrow capturing a local solely through the subject or an arm cannot escape that local.
    // Justification: the generated switch reads both after the callback that built it has returned.
    type Mode = crate::rust::dom::core::shadow_root_mode::ShadowRootMode;
    for capture_subject in [false, true] {
      let result = crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          let mut kept = None;
          b.if_(&b.boolean(true), |outer| {
            let local = outer.constant("local", &outer.literal(Mode::Closed))?;
            kept = Some(outer.void_arrow(|arrow| {
              let literal = arrow.literal(Mode::Open);
              let subject = if capture_subject { &*local } else { &literal };
              arrow.match_literal(subject, |arm, value| match value {
                Mode::Closed => arm.bail(),
                Mode::Open if !capture_subject => arm.run(&local),
                Mode::Open => Ok(()),
              })
            })?);
            Ok(())
          })?;
          b.run(&kept.expect("the outer block built the arrow"))
        },
      );
      std::assert_eq!(
        result,
        Err(crate::error::build_error::BuildError::OutOfScope {
          ident: "local".into()
        })
      );
    }
  }

  #[test]
  fn a_computed_record_and_its_update_are_fresh_annotated_values()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: declare a singleton and update it at a string binding with a numeric binding.
    // Justification: the old record is still a separate value and the update keeps its string index type.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let key = b.constant("key", &b.string("__proto__"))?;
        let n = b.constant("n", &b.number(3.0))?;
        let first = b.record_with("first", std::option::Option::None, &key, &n)?;
        b.record_with(
          "second",
          std::option::Option::Some(&first),
          &key,
          &b.number(4.0),
        )?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    for (text, annotation) in [
      (artifact.ts(), ": Record< string, number>"),
      (artifact.js(), ""),
    ] {
      std::assert!(text.contains(&std::format!("const first{annotation} = {{ [key]: n }};")));
      std::assert!(text.contains(&std::format!(
        "const second{annotation} = {{ ...first, [key]: 4 }};"
      )));
    }
    std::result::Result::Ok(())
  }

  #[test]
  fn a_record_update_checks_all_three_scopes_before_declaring_the_result()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: try an escaped base, key and value in turn, then reuse the refused result name.
    // Justification: each read must be visible, and a refused update must leave the name available.
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let mut escaped = None;
        b.if_(&b.boolean(true), |inner| {
          let key = inner.constant("closedKey", &inner.string("k"))?;
          let value = inner.constant("closedValue", &inner.number(1.0))?;
          let base = inner.record("closedBase", &[("x", &value)])?;
          escaped = Some((base, key, value));
          Ok(())
        })?;
        let (base, key, value) = escaped.unwrap();
        let k = b.string("k");
        let v = b.number(2.0);
        for (base, key, value, ident) in [
          (Some(&*base), &k, &v, "closedBase"),
          (None, &*key, &v, "closedKey"),
          (None, &k, &*value, "closedValue"),
        ] {
          std::assert_eq!(
            b.record_with("result", base, key, value).err(),
            Some(crate::error::build_error::BuildError::OutOfScope {
              ident: std::string::String::from(ident)
            })
          );
        }
        let handler = b.void_arrow(|_| Ok(()))?;
        b.record_with("handlers", None, &k, &handler)?;
        b.record_with("result", None, &k, &v)?;
        Ok(())
      },
    )?;
    Ok(())
  }

  /// `construct` over the generated `OfflineAudioContext`, whose constructor has a one- and a three-argument width
  /// (lib.dom.d.ts lines 26724 and 26725), so these tests need `dom-webaudio`.
  #[cfg(feature = "dom-webaudio")]
  mod construct {
    /// The class every test constructs.
    type Context = crate::rust::dom::webaudio::offline_audio_context::OfflineAudioContext;

    /// The options of its one-argument width.
    type Options =
      crate::rust::dom::webaudio::offline_audio_context_options::OfflineAudioContextOptions;

    /// The refusal of a construction, or of a declaration, while the other holds the class's name.
    fn redeclared() -> crate::error::build_error::BuildError {
      crate::error::build_error::BuildError::Redeclared {
        ident: std::string::String::from("OfflineAudioContext"),
      }
    }

    #[test]
    fn a_construction_is_new_of_its_class_with_the_widths_operands_in_order()
    -> std::result::Result<(), crate::error::build_error::BuildError> {
      // Test: `construct` of `new_3(&2, &44100, &48000)`, its type inferred, and `construct::<OfflineAudioContext>`
      // of `new_1(&options)`, each held in a `const`, print `new OfflineAudioContext(2, 44100, 48000)` and `new
      // OfflineAudioContext(({ length: 44100, sampleRate: 48000 } as OfflineAudioContextOptions))`, in both
      // projections.
      // Justification: only `new` makes the class's value (the same operands called without it throw a TypeError),
      // and the operands in another order make a context of another shape: three channels of 48000 frames at 44100.
      let module = crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          let made = b.construct(Context::new_3(
            &b.number(2.0),
            &b.number(44100.0),
            &b.number(48000.0),
          ))?;
          b.constant("context", &made)?;
          let options = Options::new(&b.number(44100.0), &b.number(48000.0)).build()?;
          let named = b.construct::<Context>(Context::new_1(&options))?;
          b.constant("again", &named)?;
          std::result::Result::Ok(())
        },
      )?;
      let artifact = crate::domain::compile_native::compile_native(module.module());
      std::assert_eq!(
        artifact.ts(),
        "(function () {\n  const context = new OfflineAudioContext(2, 44100, 48000);\n  const again = new OfflineAudioContext(({ length: 44100, sampleRate: 48000 } as OfflineAudioContextOptions));\n})();\n"
      );
      std::assert!(
        artifact
          .js()
          .contains("const context = new OfflineAudioContext(2, 44100, 48000);")
      );
      std::result::Result::Ok(())
    }

    #[test]
    fn the_constructed_value_reads_every_declaration_its_arguments_read_in_order()
    -> std::result::Result<(), crate::error::build_error::BuildError> {
      // Test: with `a`, `b` and `c` declared, the value of `new_3(&c, &a, &b)` reads `c`, `a` and `b`, in that
      // order, and the value of `new_1` of options built from `a` and `b` reads `a` and `b`.
      // Justification: the reads are the declarations the printed operands name; one the value dropped would escape
      // the scope check of every statement the value reaches.
      crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          let a = b.constant("a", &b.number(1.0))?;
          let second = b.constant("b", &b.number(2.0))?;
          let c = b.constant("c", &b.number(3.0))?;
          let reads =
            |value: &crate::rust::ex::Ex<'_, Context>| -> std::vec::Vec<std::string::String> {
              value
                .refs()
                .iter()
                .map(|read| std::string::String::from(read.name().as_str()))
                .collect()
            };
          let made = b.construct(Context::new_3(&c, &a, &second))?;
          std::assert_eq!(reads(&made), ["c", "a", "b"]);
          let options = Options::new(&a, &second).build()?;
          let made = b.construct(Context::new_1(&options))?;
          std::assert_eq!(reads(&made), ["a", "b"]);
          std::result::Result::Ok(())
        },
      )?;
      std::result::Result::Ok(())
    }

    #[test]
    fn a_construction_and_a_declaration_of_its_class_name_refuse_each_other_in_either_order() {
      // Test: `const OfflineAudioContext = 1;` then a construction is `Redeclared` naming `OfflineAudioContext`. In
      // a second script, a construction whose value is dropped unused, then `const OfflineAudioContext = 1;`, is
      // `Redeclared` too.
      // Justification: `new OfflineAudioContext(..)` reads whatever the name holds where it runs, so the script's
      // own declaration of it, before or after, would be constructed instead of the class; the class read holds the
      // name whether or not its value is used (the owner's ruling "Reserve read class names").
      let declared_first = crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          b.constant("OfflineAudioContext", &b.number(1.0))?;
          let _ = b.construct(Context::new_3(
            &b.number(2.0),
            &b.number(44100.0),
            &b.number(48000.0),
          ))?;
          std::result::Result::Ok(())
        },
      );
      std::assert_eq!(
        declared_first.err(),
        std::option::Option::Some(redeclared())
      );
      let constructed_first = crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          let _ = b.construct(Context::new_3(
            &b.number(2.0),
            &b.number(44100.0),
            &b.number(48000.0),
          ))?;
          b.constant("OfflineAudioContext", &b.number(1.0))?;
          std::result::Result::Ok(())
        },
      );
      std::assert_eq!(
        constructed_first.err(),
        std::option::Option::Some(redeclared())
      );
    }

    #[test]
    fn arguments_that_read_a_closed_scope_are_refused_and_hold_no_name()
    -> std::result::Result<(), crate::error::build_error::BuildError> {
      // Test: a `length` declared in an `if` body and kept after the body closed, passed to `new_3`, is `OutOfScope`
      // naming `length` at the construction, whose value is never used; afterwards `const OfflineAudioContext = 1;`
      // still declares.
      // Justification: the operands print `length`, which no longer exists where the construction runs; and a
      // refusal leaves the script as it was, so a builder that recovers finds no name held by a value it never made.
      crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          let mut kept = std::option::Option::None;
          b.if_(&b.boolean(true), |inner| {
            kept = std::option::Option::Some(inner.constant("length", &inner.number(44100.0))?);
            std::result::Result::Ok(())
          })?;
          let length = kept.expect("the body runs once");
          let refused = b.construct(Context::new_3(&b.number(2.0), &length, &b.number(48000.0)));
          std::assert_eq!(
            refused.err(),
            std::option::Option::Some(crate::error::build_error::BuildError::OutOfScope {
              ident: std::string::String::from("length"),
            })
          );
          b.constant("OfflineAudioContext", &b.number(1.0))?;
          std::result::Result::Ok(())
        },
      )?;
      std::result::Result::Ok(())
    }

    #[test]
    fn a_constructed_value_kept_past_its_arguments_scope_is_refused_where_it_is_used() {
      // Test: a context constructed in an `if` body from that body's `channels`, kept and declared after the body
      // closed, is `OutOfScope` naming `channels`.
      // Justification: the value prints `new OfflineAudioContext(channels, ..)`, so it carries the read of
      // `channels` to every statement it reaches, and a statement outside the body cannot read it.
      let built = crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          let mut kept = std::option::Option::None;
          b.if_(&b.boolean(true), |inner| {
            let channels = inner.constant("channels", &inner.number(2.0))?;
            kept = std::option::Option::Some(inner.construct(Context::new_3(
              &channels,
              &inner.number(44100.0),
              &inner.number(48000.0),
            ))?);
            std::result::Result::Ok(())
          })?;
          b.constant("context", &kept.expect("the body runs once"))?;
          std::result::Result::Ok(())
        },
      );
      std::assert_eq!(
        built.err(),
        std::option::Option::Some(crate::error::build_error::BuildError::OutOfScope {
          ident: std::string::String::from("channels"),
        })
      );
    }
  }

  #[test]
  fn a_null_literal_prints_null_and_is_a_bare_null()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `Block::null()` is an `Ex<TsNull>` and prints `null` in both projections: `null === 'a'`, kept as a boolean
    // constant, is `const same = null === 'a';`, annotated `boolean` in the audit projection.
    // Justification: `null` is the value a generated setter of a `T | null` property is given to remove it; a
    // literal that printed anything else (`undefined`) would set the property to another value. TypeScript accepts
    // a comparison of `null` with a string, so offering it costs no diagnostic. A bare `null` is never a constant (it
    // is not `Declarable`; `tests/ui/typed/constant_of_a_bare_null.rs`), so it is shown here as an operand.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let null: crate::rust::ex::Ex<'_, crate::rust::ts_null::TsNull> = b.null();
        let text = b.string("a");
        b.constant("same", &null.strict_eq_value(&text))?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    std::assert_eq!(
      artifact.ts(),
      "(function () {\n  const same = null === 'a';\n})();\n"
    );
    std::assert_eq!(artifact.js(), artifact.ts());
    std::assert_eq!(
      artifact.audit_ts(),
      "(function () {\n  const same: boolean = null === 'a';\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn string_number_and_date_print_lib_spelling_typed_string_and_number()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `string_of` of a number constant and of `true` prints `String(count)` and `String(true)`; `number_of` of a
    // string constant and of a joined string prints `Number(text)` and `Number('1' + text)`; `date_now` prints
    // `Date.now()`, and `string_of` of it `String(Date.now())`. Both projections are the same bytes, and the audit
    // projection types each conversion `string` or `number`.
    // Justification: each prints exactly lib's spelling, so the run-time conversion is the one JavaScript defines, and
    // its argument is never grouped (an argument is assignment-level); the audit projection is what the pinned
    // compiler checks, so a conversion typed wrongly here would be a type the program does not have.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let count = b.constant("count", &b.number(3.0))?;
        let text = b.constant("text", &b.string("42"))?;
        let shown = b.string_of(&count)?;
        b.constant("shown", &shown)?;
        let flag = b.string_of(&b.boolean(true))?;
        b.constant("flag", &flag)?;
        b.constant("parsed", &b.number_of(&text))?;
        b.constant("joined", &b.number_of(&b.string("1").concat(&text)))?;
        let now = b.date_now()?;
        b.constant("now", &now)?;
        let later = b.date_now()?;
        let stamp = b.string_of(&later)?;
        b.constant("stamp", &stamp)?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    std::assert_eq!(
      artifact.ts(),
      "(function () {\n  const count = 3;\n  const text = '42';\n  const shown = String(count);\n  const flag = String(true);\n  const parsed = Number(text);\n  const joined = Number('1' + text);\n  const now = Date.now();\n  const stamp = String(Date.now());\n})();\n"
    );
    std::assert_eq!(artifact.js(), artifact.ts());
    std::assert_eq!(
      artifact.audit_ts(),
      "(function () {\n  const count: number = 3;\n  const text: string = '42';\n  const shown: string = String(count);\n  const flag: string = String(true);\n  const parsed: number = Number(text);\n  const joined: number = Number('1' + text);\n  const now: number = Date.now();\n  const stamp: string = String(Date.now());\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn string_and_date_hold_their_names_from_their_first_read_and_number_is_always_held()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `String(1)` and `Date.now()` read inside an `if` body make a declaration of `String` or `Date` there
    // `Redeclared`, and after the body closed, in the root too; a second read of each is the same held name and prints
    // the same; `Number` is `Redeclared` in the root before any `number_of`.
    // Justification: `String(x)` and `Date.now()` read whatever `String` and `Date` name where they run, so a script
    // `const Date` the read can see, declared after it, would make the read throw in its temporal dead zone or call a
    // number. Each read holds its name in the root frame (`Scope::ambient`), which no frame's closing releases, as a
    // class read does (the owner's ruling "Read holds the name"); `Number` is a root ambient from the start.
    let refused = |name: &str| {
      std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
        ident: std::string::String::from(name),
      })
    };
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let one = b.number(1.0);
        std::assert_eq!(b.constant("Number", &one).err(), refused("Number"));
        b.if_(&b.boolean(true), |inner| {
          let text = inner.string_of(&inner.number(1.0))?;
          inner.constant("text", &text)?;
          let now = inner.date_now()?;
          inner.constant("now", &now)?;
          let two = inner.number(2.0);
          for name in ["String", "Date"] {
            std::assert_eq!(inner.constant(name, &two).err(), refused(name));
          }
          std::result::Result::Ok(())
        })?;
        for name in ["String", "Date"] {
          std::assert_eq!(b.constant(name, &one).err(), refused(name));
        }
        let again = b.string_of(&one)?;
        b.constant("again", &again)?;
        let later = b.date_now()?;
        b.constant("later", &later)?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).js(),
      "(function () {\n  if (true) {\n    const text = String(1);\n    const now = Date.now();\n  }\n  const again = String(1);\n  const later = Date.now();\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn string_and_date_are_refused_while_the_script_holds_their_names() {
    // Test: after `const String = 1;`, `string_of` is `Redeclared` naming `String`; after `const Date = 1;`,
    // `date_now` is `Redeclared` naming `Date`; in each script the refused read printed nothing.
    // Justification: there `String(x)` would call the script's number and `Date.now()` read a member of it, a
    // `TypeError` or `undefined` at run time typed as a string or a number here; the read is refused where it is built
    // (`Scope::ambient`), as a read of a held class name is.
    for name in ["String", "Date"] {
      let mut refused = std::option::Option::None;
      let module = crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          let one = b.number(1.0);
          b.constant(name, &one)?;
          refused = if name == "String" {
            b.string_of(&one).err()
          } else {
            b.date_now().err()
          };
          std::result::Result::Ok(())
        },
      )
      .expect("the program builds once the read is refused");
      std::assert_eq!(
        refused,
        std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
          ident: std::string::String::from(name),
        }),
        "{name}"
      );
      std::assert_eq!(
        crate::domain::compile_native::compile_native(module.module()).js(),
        std::format!("(function () {{\n  const {name} = 1;\n}})();\n")
      );
    }
  }

  #[test]
  fn a_conversion_keeps_the_reads_of_its_operand() {
    // Test: `String(inner)` of a number and `Number(inner)` of a string, each built in an `if` body from that body's
    // `inner`, kept and declared after the body closed, is `OutOfScope` naming `inner`.
    // Justification: the value prints its operand, so it carries the operand's reads to every statement it reaches; a
    // conversion that dropped them would let a statement outside the body print a name it cannot see.
    for string in [true, false] {
      let built = crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          let mut text = std::option::Option::None;
          let mut number = std::option::Option::None;
          b.if_(&b.boolean(true), |inner| {
            if string {
              let read = inner.constant("inner", &inner.number(1.0))?;
              text = std::option::Option::Some(inner.string_of(&read)?);
            } else {
              let read = inner.constant("inner", &inner.string("1"))?;
              number = std::option::Option::Some(inner.number_of(&read));
            }
            std::result::Result::Ok(())
          })?;
          match (text, number) {
            (std::option::Option::Some(text), _) => b.constant("kept", &text).map(|_| ()),
            (_, std::option::Option::Some(number)) => b.constant("kept", &number).map(|_| ()),
            (std::option::Option::None, std::option::Option::None) => std::result::Result::Ok(()),
          }
        },
      );
      std::assert_eq!(
        built.err(),
        std::option::Option::Some(crate::error::build_error::BuildError::OutOfScope {
          ident: std::string::String::from("inner"),
        }),
        "string {string}"
      );
    }
  }

  crate::record_keys! {
    /// The keys of the tests' keyed records, `a` and `b`.
    enum Pair {
      /// `a`.
      A = "a",
      /// `b`.
      B = "b",
    }
  }

  /// A key set written by hand, seal and all, as a program could only through `__private`, with the names `CASE`
  /// gives: 0 is `a, __proto__`, 1 is `a, b, a`, and any other `a, a-b`. `record_keys!` refuses each at `cargo check`,
  /// so only such a key set reaches `keyed_record`'s checks of its names, the backstop.
  #[derive(Clone, Copy)]
  enum Bypassed<const CASE: u8> {
    /// The first key.
    First,
    /// The second key.
    Second,
    /// The third key, in case 1.
    Third,
  }

  impl<const CASE: u8> crate::rust::record_keys::RecordKeys for Bypassed<CASE> {
    const KEYS: &'static [(&'static str, Self)] = match CASE {
      0 => &[("a", Self::First), ("__proto__", Self::Second)],
      1 => &[("a", Self::First), ("b", Self::Second), ("a", Self::Third)],
      _ => &[("a", Self::First), ("a-b", Self::Second)],
    };

    fn position(self) -> usize {
      self as usize
    }
  }

  // `Bypassed`'s seal, written by hand as only a bypass through `__private` could: what lets it reach the backstop.
  impl<const CASE: u8> crate::__private::record_keys_seal::RecordKeysSeal for Bypassed<CASE> {}

  #[test]
  fn a_bare_null_is_a_record_value_and_a_comparison_operand_where_a_nullable_is_wanted()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: in an arrow of a `string | null` parameter, a record holds the parameter and `b.null()`, a computed
    // record adds a bare `null` at a run-time key, and the parameter compared with `b.null()` prints `label === null`
    // and `label !== null`; both records are annotated `Record<string, string | null>`.
    // Justification: a bare `null` is given where a `P | null` is wanted (the owner's ruling "Convert all, re-pin
    // (Recommended)"), so a nullable record value and a null test print the literal `null`, and the parameter, not the
    // `null`, gives each record its value type.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let show = b
          .void_arrow1::<crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>, _>(
            "label",
            |b, label| {
              let labels = b.record("labels", &[("a", label), ("b", &b.null())])?;
              let key = b.constant("key", &b.string("c"))?;
              b.record_with("more", std::option::Option::Some(&labels), &key, &b.null())?;
              b.constant("gone", &label.strict_eq(&b.null()))?;
              b.constant("held", &label.strict_ne(&b.null()))?;
              std::result::Result::Ok(())
            },
          )?;
        b.constant("show", &show)?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    std::assert_eq!(
      artifact.ts(),
      "(function () {\n  const show = (label: string | null): void => {\n    const labels: Record< string, string | null> = { a: label, b: null };\n    const key = 'c';\n    const more: Record< string, string | null> = { ...labels, [key]: null };\n    const gone = label === null;\n    const held = label !== null;\n  };\n})();\n"
    );
    std::assert_eq!(
      artifact.js(),
      "(function () {\n  const show = (label) => {\n    const labels = { a: label, b: null };\n    const key = 'c';\n    const more = { ...labels, [key]: null };\n    const gone = label === null;\n    const held = label !== null;\n  };\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn the_value_arrows_of_no_parameters_and_of_three_to_five_annotate_each_parameter_in_order_and_give_their_value()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `arrow` and `arrow3` to `arrow5` print their parameters in order, each annotated from its type, and the
    // type of the value their body gives; a body that only gives a value prints an expression arrow, and one with a
    // statement prints a block that returns the value. Each call, `call0` to `call5`, prints its arguments in place,
    // and a constant of it is declared. JavaScript keeps the names and drops the annotations.
    // Justification: a function of no parameters or of three to five that returns a value is written downstream as
    // often as one of one or two (the owner's ruling "0 and 3-5 (Recommended)"); an arrow whose annotations, order or
    // result differed from its type would print a script TypeScript refuses, or one that reads the wrong argument.
    type Number = crate::rust::ts_number::TsNumber;
    type Text = crate::rust::ts_string::TsString;
    type Flag = crate::rust::ts_boolean::TsBoolean;
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let zero = b.arrow::<Number, _>(|h| std::result::Result::Ok(h.number(1.0)))?;
        let zero = b.constant("zero", &zero)?;
        let three = b.arrow3::<Number, Text, Flag, Flag, _>(["a", "b", "c"], |_, _a, _b, c| {
          std::result::Result::Ok((**c).clone())
        })?;
        let three = b.constant("three", &three)?;
        let four = b.arrow4::<Number, Text, Flag, Number, Text, _>(
          ["a", "b", "c", "d"],
          |h, _a, b, _c, _d| {
            h.constant("seen", b)?;
            std::result::Result::Ok((**b).clone())
          },
        )?;
        let four = b.constant("four", &four)?;
        let five = b.arrow5::<Number, Text, Flag, Number, Text, Number, _>(
          ["a", "b", "c", "d", "e"],
          |_, _a, _b, _c, d, _e| std::result::Result::Ok((**d).clone()),
        )?;
        let five = b.constant("five", &five)?;
        b.constant("one", &zero.call0())?;
        b.constant(
          "flag",
          &three.call3(&b.number(2.0), &b.string("s"), &b.boolean(true)),
        )?;
        b.constant(
          "text",
          &four.call4(
            &b.number(3.0),
            &b.string("t"),
            &b.boolean(false),
            &b.number(4.0),
          ),
        )?;
        b.constant(
          "count",
          &five.call5(
            &b.number(5.0),
            &b.string("u"),
            &b.boolean(true),
            &b.number(6.0),
            &b.string("v"),
          ),
        )?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    std::assert_eq!(
      artifact.ts(),
      "(function () {\n  const zero = (): number => 1;\n  const three = (a: number, b: string, c: boolean): boolean => c;\n  const four = (a: number, b: string, c: boolean, d: number): string => {\n    const seen = b;\n    return b;\n  };\n  const five = (a: number, b: string, c: boolean, d: number, e: string): number => d;\n  const one = zero();\n  const flag = three(2, 's', true);\n  const text = four(3, 't', false, 4);\n  const count = five(5, 'u', true, 6, 'v');\n})();\n"
    );
    std::assert_eq!(
      artifact.js(),
      "(function () {\n  const zero = () => 1;\n  const three = (a, b, c) => c;\n  const four = (a, b, c, d) => {\n    const seen = b;\n    return b;\n  };\n  const five = (a, b, c, d, e) => d;\n  const one = zero();\n  const flag = three(2, 's', true);\n  const text = four(3, 't', false, 4);\n  const count = five(5, 'u', true, 6, 'v');\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_value_arrow_of_no_parameters_or_of_three_to_five_that_reads_a_declaration_cannot_outlive_it()
  {
    // Test: each of `arrow`, `arrow3`, `arrow4` and `arrow5`, built inside an `if` body and giving the body's `x`,
    // kept and declared after the body closed, is refused as `OutOfScope` naming `x`.
    // Justification: as a void arrow does, a value arrow carries what it reads from outside it, so a function value
    // can never close over a name that no longer exists where it is used.
    type Number = crate::rust::ts_number::TsNumber;
    type Text = crate::rust::ts_string::TsString;
    fn escaped<T, F>(
      build: F,
    ) -> std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError>
    where
      T: crate::rust::declarable::Declarable,
      F: for<'s> FnOnce(
        &mut crate::rust::block::Block<
          's,
          '_,
          crate::rust::ts_void::TsVoid,
          crate::rust::in_page::InPage,
        >,
        &crate::rust::var::Var<'s, crate::rust::ts_string::TsString>,
      ) -> crate::rust::arrow::Arrow<'s, T>,
    {
      crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          let yes = b.boolean(true);
          let mut escaped = std::option::Option::None;
          b.if_(&yes, |h| {
            let text = h.string("x");
            let x = h.constant("x", &text)?;
            escaped = std::option::Option::Some(build(h, &x)?);
            std::result::Result::Ok(())
          })?;
          match escaped {
            std::option::Option::Some(arrow) => {
              b.constant("late", &arrow)?;
              std::result::Result::Ok(())
            }
            std::option::Option::None => std::result::Result::Ok(()),
          }
        },
      )
    }
    let out_of_scope =
      std::result::Result::Err(crate::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("x"),
      });
    let none = escaped::<crate::rust::fn0::Fn0<Text>, _>(|h, x| {
      h.arrow(|_| std::result::Result::Ok((**x).clone()))
    });
    std::assert_eq!(none, out_of_scope);
    let three = escaped::<crate::rust::fn3::Fn3<Number, Number, Number, Text>, _>(|h, x| {
      h.arrow3(["a", "b", "c"], |_, _, _, _| {
        std::result::Result::Ok((**x).clone())
      })
    });
    std::assert_eq!(three, out_of_scope);
    let four = escaped::<crate::rust::fn4::Fn4<Number, Number, Number, Number, Text>, _>(|h, x| {
      h.arrow4(["a", "b", "c", "d"], |_, _, _, _, _| {
        std::result::Result::Ok((**x).clone())
      })
    });
    std::assert_eq!(four, out_of_scope);
    let five =
      escaped::<crate::rust::fn5::Fn5<Number, Number, Number, Number, Number, Text>, _>(|h, x| {
        h.arrow5(["a", "b", "c", "d", "e"], |_, _, _, _, _, _| {
          std::result::Result::Ok((**x).clone())
        })
      });
    std::assert_eq!(five, out_of_scope);
  }
}
