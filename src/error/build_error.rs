//! Why a typed script could not be built: the typed layer's closed refusal set.
//!
//! Every way the typed builders refuse is a variant here, and each `Display` message names the
//! candidate and the fix, because a refusal a caller cannot act on is a refusal that gets unwrapped.
//! An identifier refusal is carried through unchanged (`Ident`), so the typed layer adds no second
//! spelling of it. No `Other` arm: a new refusal is a LAST-POSITION variant (the design book ch15 §172).
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW. The typed layer's refusals: an identifier
//!   refusal, a re-declared name, an out-of-scope name and an unannotatable type.
//! - 2026-11-19T00:03:26Z @AI(typewright-v1 TW-11, record read, on the owner's ruling "Annotated const"): `Print` (a print refusal,
//!   carried through unchanged: a record's `__proto__` key) and `DuplicateKey` (a record key written twice),
//!   appended LAST; the message test names the new candidate.
//! - 2026-11-19T03:11:47Z @AI(typewright-v1 TW-11, keyed record, on the owner's ruling "Typed key, no guard"): `UnknownKey` (a key asked of a keyed record that was not declared with it), appended LAST; the message test names it.
//! - 2026-11-28T21:05:19Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Support consumer-declared globals and constant script URLs.
//! - 2026-11-29T01:02:50Z @AI(typewright-v1 CRIT-1 integrity, on the owner's ruling "Optional SHA-384 (Recommended)"): `InvalidScriptIntegrity`, appended last.
//! - 2026-12-01T15:27:26Z @AI(typewright-v1 tour gap G4, on the owner's ruling "constant refuses bare null (Recommended)"): `NullConstant`, appended last; its message test, appended LAST.
//! - 2026-12-03T20:33:56Z @AI(typewright-v1 G8, on the owner's ruling "Refuse an all-null array (Recommended)"): Check the numeric guard and array construction contract.
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-05T14:59:41Z @AI(typewright-v1 18-hook-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `HookName`, appended last: a refused hook contract name.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-09T03:27:37Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): `TsRs`, appended last: a ts-rs declaration refused by the bindings rules or the agreement check, carried through unchanged.
//! - 2026-12-10T13:41:20Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): `ForwardUndefined`, `ForwardNotTopLevel`, `ForwardBody` and `ForwardRunsEarly`, appended last: the refusals of `Block::forward` and `Block::define`; their message test, appended LAST.
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): `StateMismatch`, appended last: a hand-written state record that disagrees with its own shape; the forward message test names it too.

/// Why a typed builder refused to build.
#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
pub enum BuildError {
  /// A name or member name was refused by the identifier area; carried through unchanged.
  #[error(transparent)]
  Ident(#[from] crate::error::ident_error::IdentError),
  /// The name is already declared in a visible scope. A typed script never re-declares or shadows a
  /// name: renaming silently would change the printed bytes.
  #[error(
    "name {ident:?} is already declared in a visible scope: a typed script never re-declares or \
     shadows a name; choose another"
  )]
  Redeclared {
    /// The name as given.
    ident: std::string::String,
  },
  /// The name is not in scope: it was never declared in an enclosing scope, or it escaped the scope
  /// that declared it.
  #[error(
    "name {ident:?} is not in scope here: it was never declared in an enclosing scope, or it \
     escaped the scope that declared it"
  )]
  OutOfScope {
    /// The name as printed.
    ident: std::string::String,
  },
  /// A binding needs a type annotation and the type has no TypeScript spelling in the model yet.
  #[error(
    "the type of {ident:?} has no TypeScript spelling in the model yet, so it cannot be \
     annotated: add the type to `TsType` (a LAST-POSITION variant) or restructure the script"
  )]
  Unannotatable {
    /// The binding that needed the annotation.
    ident: std::string::String,
  },
  /// A value was refused when it was built for printing (a record key that is `__proto__`); carried through
  /// unchanged.
  #[error(transparent)]
  Print(#[from] crate::error::print_error::PrintError),
  /// A record's literal names one key twice. TypeScript refuses it (TS1117), and the later value would replace the
  /// earlier one in silence.
  #[error(
    "the key {key:?} is written twice in one record: an object literal holds each key once; remove one of \
     the two entries"
  )]
  DuplicateKey {
    /// The key as given.
    key: std::string::String,
  },
  /// A key asked of a keyed record that the record was not declared with. A keyed record is written and read at its
  /// own keys only, which is why its writes need no run-time check.
  #[error(
    "the key {key:?} is not one of this keyed record's keys: declare the record with it, or use a map for a key \
     from outside"
  )]
  UnknownKey {
    /// The key as given.
    key: std::string::String,
  },
  /// A foreign read is unavailable in the block's place.
  #[error("the foreign global {ident:?} is unavailable in a {environment}")]
  ForeignGlobal {
    /// The name the block asked to read.
    ident: std::string::String,
    /// Where the block executes.
    environment: crate::domain::environment::target_environment::Environment,
  },
  /// A source constant failed the absolute HTTPS URL check.
  #[error("a script needs an absolute HTTPS URL with a DNS host and an explicit path")]
  InvalidScriptUrl,
  /// A host contract uses a type unavailable in one of its declared environments.
  #[error("invalid declaration for {ident:?}: {reason}")]
  ForeignAnnotation {
    /// The foreign value whose type was refused.
    ident: std::string::String,
    /// The type and the environment that refused it.
    #[source]
    reason: crate::domain::environment::environment_refusal::EnvironmentRefusal,
  },
  /// A script's integrity constant failed the digest check (`ScriptUrl::INTEGRITY`). Appended last.
  #[error("a script's integrity digest needs `sha384-` and the base64 of exactly 48 bytes")]
  InvalidScriptIntegrity,
  /// A constant was given a bare `null`. TypeScript types such a constant `null` alone, so a guard that narrowed it
  /// would leave the rest of its block typed `never`. Appended last.
  #[error(
    "the constant {ident:?} would hold a bare `null`, which TypeScript types as `null` alone; pass `null` where a \
     `T | null` is wanted instead"
  )]
  NullConstant {
    /// The name the block asked to declare.
    ident: std::string::String,
  },
  /// TypeScript would infer `null[]` for an array made only of bare nulls.
  #[error("an array needs at least one element other than bare null")]
  AllNullArray,
  /// A serde trace, view or decoder cannot represent the named Rust type.
  #[error("cannot decode {rust}: {reason}")]
  Data {
    /// Rust type or wire name.
    rust: String,
    /// Source of the refusal.
    reason: String,
  },
  /// A hook contract's global or entry name that is not a plain identifier, or is `__proto__`, `constructor` or
  /// `prototype`, which would reach an object's prototype rather than a property of its own.
  #[error(
    "the hook name {name:?} is refused: use a plain identifier other than __proto__, constructor or prototype"
  )]
  HookName {
    /// The name as given.
    name: std::string::String,
  },
  /// A ts-rs declaration refused by the bindings rules or by the agreement check with the serde trace; carried
  /// through unchanged. Appended last.
  #[error(transparent)]
  TsRs(#[from] crate::error::ts_rs_error::TsRsError),
  /// A function declared with `Block::forward` and never given its body with `Block::define`: a call of it would be a
  /// `ReferenceError`. Appended last.
  #[error(
    "the function {ident:?} is declared forward and never defined: give it its body with `Block::define` before the \
     script ends"
  )]
  ForwardUndefined {
    /// The forward function's name.
    ident: std::string::String,
  },
  /// `Block::forward` or `Block::define` inside a function or an `if`: a forward function is a declaration of the
  /// script's own function body. Appended last.
  #[error(
    "the function {ident:?} can be declared forward and defined only at the script's top level, not inside a \
     function or an `if`"
  )]
  ForwardNotTopLevel {
    /// The forward function's name.
    ident: std::string::String,
  },
  /// The body given to `Block::define` is not an arrow the block built (a name that holds one included). Appended
  /// last.
  #[error(
    "the body given for {ident:?} is not an arrow: pass the arrow `void_arrow`, `arrow1` or another arrow builder \
     returned, not a name that holds one"
  )]
  ForwardBody {
    /// The forward function's name.
    ident: std::string::String,
  },
  /// A top-level statement between a forward function's `Block::forward` and its `Block::define` that could run code,
  /// and so call the function before its body's reads are declared. Appended last.
  #[error(
    "a top-level statement between the forward declaration of {ident:?} and its definition could call it before its \
     body is ready: declare only arrows there (`const f = (...) => ...`) and run code after `Block::define`"
  )]
  ForwardRunsEarly {
    /// The forward function's name.
    ident: std::string::String,
  },
  /// A state record's literal or field handle that is not what its declaration says: a `StateDecl` written by hand
  /// that gives a field its shape does not have, at another type, out of order, or leaves one out. `state_record!`
  /// never does. Appended last.
  #[error(
    "the state record's field {field:?} is not one its declaration has there, at that type: declare the record with \
     `state_record!`"
  )]
  StateMismatch {
    /// The field given, read or left out.
    field: std::string::String,
  },
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_identifier_refusal_is_carried_through_unchanged() {
    // Test: `?` converts an `IdentError` into `BuildError::Ident` holding the same value.
    // Justification: the typed layer must not respell the identifier area's refusals.
    let refusal = crate::error::ident_error::IdentError::Empty;
    let built: super::BuildError = refusal.clone().into();
    std::assert_eq!(built, super::BuildError::Ident(refusal));
  }

  #[test]
  fn a_print_refusal_is_carried_through_unchanged() {
    // Test: `?` converts a `PrintError` into `BuildError::Print` holding the same value, and the message is the
    // print refusal's own.
    // Justification: a record's `__proto__` key is refused by the one key rule (`check_property_key`); the typed
    // layer must not respell it.
    let refusal = crate::error::print_error::PrintError::ProtoKey { entry: 1 };
    let built: super::BuildError = refusal.clone().into();
    std::assert_eq!(built.to_string(), refusal.to_string());
    std::assert_eq!(built, super::BuildError::Print(refusal));
  }

  #[test]
  fn every_message_names_its_candidate() {
    // Test: the messages that carry a name quote it.
    // Justification: a refusal a caller cannot act on gets unwrapped.
    for refusal in [
      super::BuildError::Redeclared {
        ident: std::string::String::from("film"),
      },
      super::BuildError::OutOfScope {
        ident: std::string::String::from("film"),
      },
      super::BuildError::Unannotatable {
        ident: std::string::String::from("film"),
      },
      super::BuildError::DuplicateKey {
        key: std::string::String::from("film"),
      },
      super::BuildError::UnknownKey {
        key: std::string::String::from("film"),
      },
    ] {
      std::assert!(refusal.to_string().contains("\"film\""), "{refusal}");
    }
  }

  #[test]
  fn a_bare_null_constant_names_its_candidate() {
    // Test: the refusal of a bare `null` constant quotes the name and says what to do instead.
    // Justification: the caller has to move the `null` to where a `T | null` is wanted, so the message must say so.
    let refusal = super::BuildError::NullConstant {
      ident: std::string::String::from("film"),
    };
    let message = refusal.to_string();
    std::assert!(message.contains("\"film\""), "{message}");
    std::assert!(message.contains("`T | null`"), "{message}");
  }
  #[test]
  fn every_forward_refusal_names_its_function_and_what_to_do() {
    // Test: each refusal of a forward function quotes its name and names the call that fixes it.
    // Justification: a refusal a caller cannot act on gets unwrapped.
    for (refusal, fix) in [
      (
        super::BuildError::ForwardUndefined {
          ident: std::string::String::from("film"),
        },
        "`Block::define`",
      ),
      (
        super::BuildError::ForwardNotTopLevel {
          ident: std::string::String::from("film"),
        },
        "top level",
      ),
      (
        super::BuildError::ForwardBody {
          ident: std::string::String::from("film"),
        },
        "`arrow1`",
      ),
      (
        super::BuildError::ForwardRunsEarly {
          ident: std::string::String::from("film"),
        },
        "after `Block::define`",
      ),
      (
        super::BuildError::StateMismatch {
          field: std::string::String::from("film"),
        },
        "`state_record!`",
      ),
    ] {
      let message = refusal.to_string();
      std::assert!(message.contains("\"film\""), "{message}");
      std::assert!(message.contains(fix), "{message}");
    }
  }
}
