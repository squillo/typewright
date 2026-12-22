//! Why a ts-rs declaration was not imported (`rust::serde_trace::then_decode_shared`): the closed refusal set of the
//! ts-rs integration.
//!
//! ts-rs owns the shared TypeScript declarations; typewright imports them instead of declaring them again, and
//! only after its agreement check (`domain::data_model::ts_rs_agreement`) has compared each one with the type's serde
//! trace, which stays the source of truth for the wire (the owner's ruling "Trace its serde impl"). A bindings path
//! that is not a plain module specifier is `Bindings`; a declaration outside the closed grammar the check reads is
//! `Unreadable`; a place where ts-rs and serde differ is `Disagrees`; a type one side declares and the other does
//! not is `Missing` or `Unshared`. A shared decode in a script that cannot import is no refusal: the bindings are an
//! argument of the call, and such a script aliases each shared type with a local import type (the owner's ruling
//! "Everywhere, bytes kept (Recommended)").
//!
//! The enum is not behind the `ts-rs` feature: it names no ts-rs type, so it is the same enum with and without the
//! feature (plan D12, no feature-gated variant).
//!
//! Revision History
//! - 2026-12-09T03:27:05Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): NEW.
//! - 2026-12-22T03:42:34Z @AI(typewright-v1 0.2.0 Phase C TsRs, on the owner's ruling "Everywhere, bytes kept (Recommended)"): `NoBindings` removed, with its row of the message test: a shared decode takes its bindings at the call, so every script has them, and one that cannot import aliases each shared type locally (`type N = import('…').N;`); nothing is left to refuse.

/// Why a ts-rs declaration was refused.
#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
pub enum TsRsError {
  /// The bindings path, or the specifier built from it and a ts-rs output path, is not a plain module specifier.
  #[error("the ts-rs bindings specifier {path:?} is refused: {reason}")]
  Bindings {
    /// The path or specifier as given.
    path: std::string::String,
    /// The rule it breaks.
    reason: &'static str,
  },
  /// ts-rs wrote a declaration outside the closed grammar the agreement check reads (a generic type, a tuple, an
  /// intersection, a comment).
  #[error(
    "ts-rs's declaration {text:?} is outside the closed grammar typewright reads (at byte {at}): it is refused, \
     never guessed"
  )]
  Unreadable {
    /// The declaration as ts-rs wrote it.
    text: std::string::String,
    /// The byte offset where reading stopped.
    at: usize,
  },
  /// ts-rs's declaration of `rust` differs from its serde trace at `at`.
  #[error(
    "ts-rs's declaration of {rust} disagrees with its serde impl at {at}: ts-rs writes `{ts_rs}`, the serde trace \
     needs `{serde}`; no program imports a ts-rs type that lies about the wire"
  )]
  Disagrees {
    /// The type's name.
    rust: std::string::String,
    /// Where they differ, as a path from the type's name.
    at: std::string::String,
    /// What ts-rs writes there.
    ts_rs: std::string::String,
    /// What the serde trace needs there, in ts-rs's spelling.
    serde: std::string::String,
  },
  /// The serde trace declares `rust`, and ts-rs declares no type of that name among the bindings the root reaches
  /// (a `#[ts(rename)]`, `#[ts(inline)]` or `#[ts(type)]` serde does not see).
  #[error(
    "the serde trace declares {rust}, and ts-rs declares no type of that name among the bindings it reaches"
  )]
  Missing {
    /// The serde name.
    rust: std::string::String,
  },
  /// ts-rs declares `ts_rs` among the bindings the root reaches, and the serde trace declares no type of that name.
  #[error("ts-rs declares {ts_rs}, and the serde trace declares no type of that name")]
  Unshared {
    /// The name ts-rs gives it.
    ts_rs: std::string::String,
  },
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_refusal_names_what_was_refused() {
    // Test: every message names its candidate: the path, the text, the type and place, or the missing name.
    // Justification: the reader fixes the Rust type or the path, so the message must say which and where.
    let cases = [
      (
        super::TsRsError::Bindings {
          path: std::string::String::from("../up"),
          reason: "no `..` segment",
        },
        "\"../up\"",
      ),
      (
        super::TsRsError::Unreadable {
          text: std::string::String::from("type A<T> = T;"),
          at: 6,
        },
        "byte 6",
      ),
      (
        super::TsRsError::Disagrees {
          rust: std::string::String::from("Page"),
          at: std::string::String::from("Page.total"),
          ts_rs: std::string::String::from("bigint"),
          serde: std::string::String::from("number"),
        },
        "at Page.total: ts-rs writes `bigint`, the serde trace needs `number`",
      ),
      (
        super::TsRsError::Missing {
          rust: std::string::String::from("Item"),
        },
        "declares Item,",
      ),
      (
        super::TsRsError::Unshared {
          ts_rs: std::string::String::from("Other"),
        },
        "declares Other,",
      ),
    ];
    for (refusal, named) in cases {
      std::assert!(refusal.to_string().contains(named), "{refusal}");
    }
  }
}
