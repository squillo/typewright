//! `PromiseExecutor<T>`: the executor `Block::new_promise` takes, a function of a `resolve` that takes a `T` and a
//! `reject` that takes an `Error`, returning nothing.
//!
//! It is the type a `void_arrow2` of `Fn1<T, TsVoid>` and `Fn1<Error, TsVoid>` builds, named once so a signature
//! that takes one stays readable (clippy's `type_complexity`). The ES agreement check reads each name of it as the
//! type it stands for (`expand_hand_alias`), so it is checked against lib's executor as if spelled out.
//!
//! Revision History
//! - 2026-12-28T18:55:12Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's ruling "resolve + Error reject (Recommended)"): NEW.

/// `(resolve: (a: T) => void, reject: (a: Error) => void) => void`.
pub type PromiseExecutor<T> = crate::rust::fn2::Fn2<
  crate::rust::fn1::Fn1<T, crate::rust::ts_void::TsVoid>,
  crate::rust::fn1::Fn1<crate::rust::es::error::Error, crate::rust::ts_void::TsVoid>,
  crate::rust::ts_void::TsVoid,
>;
