//! The hand-typed ES built-ins (the owner's ruling "Hand-typed, lib-checked (Recommended)").
//!
//! A built-in of the ES2022 library (the `--lib es2022` the strict check compiles every typed program with) that the
//! typed layer offers is typed here by hand, one to a file, as the hand DOM markers are, and each is proved against
//! TypeScript 6.0.3's ES lib, vendored byte for byte in `dom-gen/vendor/typescript-6.0.3/`: dom-gen's ES agreement
//! check (`check_es_agreement`, step 11 of the verification ladder) reads every file of this directory and compares
//! each marker's spelling, ancestry, reach, members and constructors with the lib's declarations, and fails on any
//! difference. Every place has the ES library, so each marker's reach is `Everywhere`, or, for one that holds other
//! values (`WeakSet<T>`), its element's. Nothing here is generated.
//!
//! A built-in that would let a script run text as code or call a function with arguments no type checks (`Function`,
//! `eval`, `Reflect.apply`) is not offered: the typed layer exists so a printed program does only what its types
//! say, and those take an arbitrary function or text and run it.
//!
//! Revision History
//! - 2026-12-24T21:25:19Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Hand-typed, lib-checked (Recommended)"): NEW. `error` (`Error`), and `Block::new_error`, which constructs one (on the owner's ruling "Typed throw of an Error (Recommended)").
//! - 2026-12-28T15:34:02Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's ruling "resolve + Error reject (Recommended)"): `Block::new_promise`, appended last.
//! - 2026-12-28T18:55:12Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's ruling "resolve + Error reject (Recommended)"): `promise_executor`, appended last.
//! - 2026-12-29T04:19:53Z @AI(typewright-v1 0.2.0 own arguments, on the owner's rulings "Typed, function bodies only (Recommended)" and "Void, 0-5 params (Recommended)"): `i_arguments`, appended last.
//! - 2026-12-30T15:10:22Z @AI(typewright-v1 0.2.0 Phase D step (b), WeakSet, on the owner's ruling "Sealed WeakKey trait (Recommended)"): `weak_set` and `weak_set_of`, appended last; a generic marker's reach is its element's.

// `Error`: an ES `Error`, with its `message`.
pub mod error;
// `Block::new_error`: `new Error(message)`.
mod new_error;
// `Block::new_promise`: `new Promise(executor)`.
mod new_promise;
// `PromiseExecutor<T>`: the executor `Block::new_promise` takes.
pub mod promise_executor;
// `IArguments`: what a `function`'s own `arguments` holds.
pub mod i_arguments;
// `WeakSet<T>`: an ES `WeakSet` of objects, with `add`, `has` and `delete`.
pub mod weak_set;
// `Block::weak_set_of`: `const name: WeakSet<T> = new WeakSet();`.
mod weak_set_of;
