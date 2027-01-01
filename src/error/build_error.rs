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
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): `InvalidScriptUrl`, `InvalidScriptIntegrity` and `HookName` removed: `script_url!`, `hook_contract!` and `hook_entry!`, the only implementations of their sealed traits, refuse each at `cargo check`, and the builders assert the same checks when the program is built, so nothing constructs them.
//! - 2026-12-14T07:24:47Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Yes, all of Phase C (Recommended)"): `ForwardUndefined`, `ForwardNotTopLevel`, `ForwardBody` and `ForwardRunsEarly` removed: `Block::forward` takes the body in the same call, so a closure that returns no body, a body that is no `Lambda` and a statement that runs code in the `Gap` do not compile, and a `forward` off the top level prints a block-scoped declaration, valid where it stands; nothing raises them; the forward message test keeps the state record's case alone, its expected text unchanged, as `a_state_mismatch_names_its_field_and_what_to_do`.
//! - 2026-12-14T14:02:31Z @AI(typewright-v1 0.2.0 Phase C F, on the owner's ruling "Seal, keep backstop (Recommended)"): `StateMismatch`'s documentation says that, with `StateDecl` sealed, only a seal bypassed through `__private` reaches it, as the backstop, and a program written through `state_record!` cannot; its message and every test are unchanged.
//! - 2026-12-14T15:07:07Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): `UnknownKey` is raised by `Namespace::export` alone, and only through a `Listed` mark written by hand through `__private`, the backstop of that bypass: a keyed record's key is a `record_keys!` enum and cannot be outside its set, and a read of an unlisted export fails `cargo check`. Its documentation and message say so (the message named a keyed record, which no longer raises it; it still quotes the name). `DuplicateKey`'s documentation says that for a keyed record it is now only the backstop of a bypassed key set. No test's expected value changes.
//! - 2026-12-22T02:21:30Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): `ForeignGlobal` removed: `Block::foreign_read` and every `Block::foreign_call*` require the global's places to include the block's place (`Includes<At, I>`), so a read or call in a place it was not declared for does not compile, and nothing raises it (census mechanism D).
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `Unannotatable` removed, with its message and its row in the message test: every marker is spelled (`Ty::spelling`), so no door refuses a type for having no spelling; a type the model could not spell is a LAST-POSITION `TsType` addition, not a refusal.
//! - 2026-12-22T04:03:00Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): `NullConstant` and `AllNullArray` removed, with their `Display` messages and `a_bare_null_constant_names_its_candidate`: `Block::null` gives a `TsNull`, which is not `Declarable`, so `constant` of a bare `null` and an array whose first element is one do not compile (`tests/ui/typed/constant_of_a_bare_null.rs`, `array_of_bare_nulls.rs`, `array_led_by_a_bare_null.rs`), and nothing constructs either variant. No other test's expected value changes.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's rulings "B: Ambient+Reach (Recommended)" and "Keep as backstops (Recommended)"): `ForeignAnnotation`'s documentation says it is only the backstop of a reach carrier written by hand, as every `ForeignGlobal` constructor asks `P: PlacesAdmit<T>`; no code changed.
//! - 2026-12-24T21:23:59Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Typed throw of an Error (Recommended)"): `AfterThrow`, appended LAST: something built after `Block::throw_error` in the same block, which a throw ends; its message test, appended last.
//! - 2026-12-28T04:33:06Z @AI(typewright-v1 0.2.0 overlay publish door, on the owner's ruling "Publish over hooks (Recommended)"): `PublishedEntries`, appended LAST: a `publish_global` whose writes are not its contract's listed entries, each once.
//! - 2026-12-29T00:15:39Z @AI(typewright-v1 0.2.0 value try, on the owner's rulings "Try as a body's tail (Recommended)" and "TryGiven (Recommended)"): `AfterTryGive`, appended last, refuses what is built after a value try, with its message test.
//! - 2026-12-29T04:19:53Z @AI(typewright-v1 0.2.0 own arguments, on the owner's rulings "Typed, function bodies only (Recommended)" and "Void, 0-5 params (Recommended)"): `OuterArguments`, appended last, refuses a `function` declared inside another that reads the outer one's `arguments`, with its message test.
//! - 2026-12-31T15:43:34Z @AI(typewright-v1 0.2.0 Phase D step (b), the typed optional chain, on the owner's ruling "Add it as x.chain(b, |v| ..) (Recommended)"): `NotAChain`, appended last, refuses a `chain` link that does not read its handle exactly once, at its root, through members, indexes and calls, with its message test, appended last.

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
  /// A value was refused when it was built for printing (a record key that is `__proto__`); carried through
  /// unchanged.
  #[error(transparent)]
  Print(#[from] crate::error::print_error::PrintError),
  /// A record's literal names one key twice. TypeScript refuses it (TS1117), and the later value would replace the
  /// earlier one in silence. `Block::record` and a state record's shape refuse it when the script is built. A keyed
  /// record's key set is a `record_keys!` enum, which refuses two keys of one name at `cargo check`, so for a keyed
  /// record only a key set whose seal was bypassed through `__private` reaches it: there it is that bypass's backstop.
  #[error(
    "the key {key:?} is written twice in one record: an object literal holds each key once; remove one of \
     the two entries"
  )]
  DuplicateKey {
    /// The key as given.
    key: std::string::String,
  },
  /// An export read from a module namespace that its contract does not list, so the contract's run-time check did
  /// not cover it. `Namespace::export` asks for an export its `module_contract!` lists, so a program written through
  /// the macro cannot reach it: only a `Listed` mark written by hand through `__private` does, and this is that
  /// bypass's backstop. (A keyed record no longer raises it: its keys are a `record_keys!` enum, so a key it was not
  /// declared with does not compile.)
  #[error(
    "the export {key:?} is not one its module contract lists, so the contract's run-time check did not cover it: \
     list it in the contract's `module_contract!`"
  )]
  UnknownKey {
    /// The export's name, as its `ModuleExport` gives it.
    key: std::string::String,
  },
  /// A host contract uses a type unavailable in one of its declared environments. Only a backstop: every
  /// `ForeignGlobal` constructor asks `P: PlacesAdmit<T>`, so a DOM type declared for a place with no DOM does not
  /// compile, and only a state record or a module contract whose reach carrier was written by hand through
  /// `__private` reaches the audit that raises it.
  #[error("invalid declaration for {ident:?}: {reason}")]
  ForeignAnnotation {
    /// The foreign value whose type was refused.
    ident: std::string::String,
    /// The type and the environment that refused it.
    #[source]
    reason: crate::domain::environment::environment_refusal::EnvironmentRefusal,
  },
  /// A serde trace, view or decoder cannot represent the named Rust type.
  #[error("cannot decode {rust}: {reason}")]
  Data {
    /// Rust type or wire name.
    rust: String,
    /// Source of the refusal.
    reason: String,
  },
  /// A ts-rs declaration refused by the bindings rules or by the agreement check with the serde trace; carried
  /// through unchanged. Appended last.
  #[error(transparent)]
  TsRs(#[from] crate::error::ts_rs_error::TsRsError),
  /// A state record's literal or field handle that is not what its declaration says: a `StateDecl` that gives a field
  /// its shape does not have, at another type, out of order, or leaves one out. Refused when the script is built.
  /// `StateDecl` is sealed and `state_record!`, its only implementation, never does, so a program written through the
  /// macro cannot reach it: only a seal bypassed through `__private` does, and this is that bypass's backstop.
  /// Appended last.
  #[error(
    "the state record's field {field:?} is not one its declaration has there, at that type: declare the record with \
     `state_record!`"
  )]
  StateMismatch {
    /// The field given, read or left out.
    field: std::string::String,
  },
  /// Something was built after `Block::throw_error` in the block it threw in: a statement, the `return` of a value
  /// arrow, or the step a walk body or a `when` arm ends in. A throw ends its block (the owner's ruling "Typed throw of
  /// an Error (Recommended)"), so nothing after it builds. Appended last.
  #[error(
    "something is built after `throw new Error(..)` in the block it ends: a throw ends its block, so nothing after \
     it builds; build the rest before the throw, or put the throw in an `if_`"
  )]
  AfterThrow,
  /// A `Block::publish_global` whose writes are not its contract's listed entries, each written once: one was written
  /// twice, or one was never written (the owner's ruling "Publish over hooks (Recommended)"). `listed` is the
  /// contract's `const ENTRIES`, and `written` the names written, in order. Appended last.
  #[error(
    "publish_global writes each entry its contract lists exactly once: it lists [{listed}] but [{written}] was \
     written; set each listed entry once"
  )]
  PublishedEntries {
    /// The contract's listed entry names, in order, joined by ', '.
    listed: std::string::String,
    /// The entry names written, in order, joined by ', '.
    written: std::string::String,
  },
  /// Something was built after `Block::try_give` or `AsyncBlock::try_give` in the block it ends: a statement, or the
  /// `return` of a value arrow. Both arms of that try return, so it is its block's tail (the owner's rulings "Try as a
  /// body's tail (Recommended)" and "TryGiven (Recommended)"), and nothing after it builds. Appended last.
  #[error(
    "something is built after `try_give` in the block it ends: both arms of that try return, so nothing after it \
     builds; build the rest before it, or give its value from one of its arms"
  )]
  AfterTryGive,
  /// A `function` declared inside another reads the outer function's own `arguments` (`Block::forward`): inside the inner
  /// one, `arguments` names its own, so the read would print as that.
  #[error(
    "a `function` declared inside another reads the outer function's `arguments`, but inside the inner one \
     `arguments` names its own; hold the outer `arguments` in a `const` in the outer body and read that"
  )]
  OuterArguments,
  /// A link given to `chain` (on a `Var` of a `Nullable<P>` or an `OrUndefined<P>`) that is not a chain of its handle:
  /// it reads the handle twice, or not at all, or not at its root (under an operator, as another value's argument, or
  /// alone), or it reads another declaration of the subject's name, such as a narrowed handle of it. A `?.` chain tests
  /// its value once and stands on the link that reads it, so only member reads, index reads and calls built on the
  /// handle, read once, have that form (`x?.a.b()`). Appended last.
  #[error(
    "the link given to `chain` on {ident:?} is not a chain of its handle: it must read the handle exactly once, at \
     its root, through member reads, index reads and calls (`x?.a.b()`, `x?.[i]`, `f?.(a)`); build the link from the \
     handle's own members, and read anything else outside the chain"
  )]
  NotAChain {
    /// The subject's name, as printed.
    ident: std::string::String,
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
  fn a_state_mismatch_names_its_field_and_what_to_do() {
    // Test: the state record's refusal quotes its field and names the macro that fixes it. (The four forward
    // refusals this test also held are compile errors now, or no error at all, through `Block::forward`: no message is left to test.)
    // Justification: a refusal a caller cannot act on gets unwrapped.
    let refusal = super::BuildError::StateMismatch {
      field: std::string::String::from("film"),
    };
    let message = refusal.to_string();
    std::assert!(message.contains("\"film\""), "{message}");
    std::assert!(message.contains("`state_record!`"), "{message}");
  }

  #[test]
  fn an_after_throw_refusal_names_the_throw_and_what_to_do() {
    // Test: the refusal of something built after a throw names the `throw new Error(..)` it follows, says a throw ends
    // its block, and names the two fixes: build the rest first, or put the throw in an `if_`.
    // Justification: a refusal a caller cannot act on gets unwrapped.
    let message = super::BuildError::AfterThrow.to_string();
    std::assert!(message.contains("`throw new Error(..)`"), "{message}");
    std::assert!(message.contains("a throw ends its block"), "{message}");
    std::assert!(message.contains("before the throw"), "{message}");
    std::assert!(message.contains("`if_`"), "{message}");
  }

  #[test]
  fn a_published_entries_refusal_names_both_lists_and_what_to_do() {
    // Test: the refusal of a `publish_global` whose writes are not its listed entries names `publish_global`, quotes
    // the listed names and the written names, and says to set each listed entry once.
    // Justification: a refusal a caller cannot act on gets unwrapped; both lists show which entry is missing or twice.
    let message = super::BuildError::PublishedEntries {
      listed: std::string::String::from("present, restore"),
      written: std::string::String::from("present, present"),
    }
    .to_string();
    std::assert!(message.contains("publish_global"), "{message}");
    std::assert!(message.contains("[present, restore]"), "{message}");
    std::assert!(message.contains("[present, present]"), "{message}");
    std::assert!(message.contains("set each listed entry once"), "{message}");
  }

  #[test]
  fn an_after_try_give_refusal_names_the_try_and_what_to_do() {
    // Test: the refusal of something built after a value try names `try_give`, says both of its arms return, and names
    // the two fixes: build the rest before it, or give the value from an arm.
    // Justification: a refusal a caller cannot act on gets unwrapped.
    let message = super::BuildError::AfterTryGive.to_string();
    std::assert!(message.contains("`try_give`"), "{message}");
    std::assert!(
      message.contains("both arms of that try return"),
      "{message}"
    );
    std::assert!(message.contains("before it"), "{message}");
    std::assert!(message.contains("from one of its arms"), "{message}");
  }

  #[test]
  fn an_outer_arguments_refusal_says_whose_arguments_the_read_would_name_and_what_to_do() {
    // Test: the refusal of an inner function reading an outer function's `arguments` names the outer `arguments`,
    // says that inside the inner function `arguments` names its own, and names the fix: a `const` in the outer body.
    // Justification: a refusal a caller cannot act on gets unwrapped.
    let message = super::BuildError::OuterArguments.to_string();
    std::assert!(
      message.contains("the outer function's `arguments`"),
      "{message}"
    );
    std::assert!(message.contains("`arguments` names its own"), "{message}");
    std::assert!(
      message.contains("in a `const` in the outer body"),
      "{message}"
    );
  }

  #[test]
  fn a_not_a_chain_refusal_names_its_subject_the_rule_and_what_to_do() {
    // Test: the refusal of a `chain` link that is not a chain of its handle quotes the subject's name, names `chain`,
    // says the handle is read exactly once and at its root, and names the fix: the handle's own members.
    // Justification: a refusal a caller cannot act on gets unwrapped.
    let message = super::BuildError::NotAChain {
      ident: std::string::String::from("visit"),
    }
    .to_string();
    std::assert!(message.contains("\"visit\""), "{message}");
    std::assert!(message.contains("`chain`"), "{message}");
    std::assert!(message.contains("exactly once, at its root"), "{message}");
    std::assert!(message.contains("the handle's own members"), "{message}");
  }
}
