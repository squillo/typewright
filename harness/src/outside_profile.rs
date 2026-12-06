//! `outside_profile`: a run that failed on a name its environment does not have, read as the typed refusal it is
//! (TW-10 E4).
//!
//! A world holds nothing outside its environment's profile (`install_world`), so a script that names such a name
//! fails as a browser fails it: the engine throws a `ReferenceError`, `{name} is not defined`. When the name is one
//! the capability table (`capability_members`) files under a capability the environment lacks, this turns that
//! failure into the audit's own refusal, `EnvironmentRefusal::Global`, at the stage it happened. Every other failure
//! is returned as it came: a name the profile has but the harness has not bound (`chrome` in a content script) is
//! still a raw `ScriptFailed`, never a refusal.
//!
//! The failure is matched by its text, which the engine renders as `{kind}: {message}` and then the position it was
//! thrown at, ` (…)`: `ReferenceError: document is not defined (unknown at :2:23)`. The kind is the engine's own
//! (`JsNativeErrorKind::Reference`), and the message is the one its name lookup throws. A thrown string that reads
//! the same without a position is the script's own failure, but one that copies the position too reads the same:
//! the harness runs the model's scripts, not hostile ones.
//!
//! Revision History
//! - 2026-11-20T14:44:33Z @AI(typewright-v1 TW-10 E4, the typed run-time refusal): NEW, with its tests.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `failure` as `OutsideProfile` when it is the `ReferenceError` a name outside `environment`'s profile throws;
/// otherwise `failure` unchanged.
pub fn outside_profile(
  failure: crate::harness_error::HarnessError,
  environment: typewright::domain::environment::target_environment::Environment,
) -> crate::harness_error::HarnessError {
  let crate::harness_error::HarnessError::ScriptFailed { stage, message } = &failure else {
    return failure;
  };
  let profile =
    typewright::domain::environment::environment_profile::EnvironmentProfile::of(environment);
  let refused = typewright::domain::environment::capability::Capability::ALL
    .into_iter()
    .filter(|capability| !profile.has(*capability))
    .flat_map(|capability| {
      typewright::domain::environment::capability_members::capability_members(capability)
        .iter()
        .map(move |name| (capability, *name))
    })
    .find(|(_, name)| thrown_for(name, message));
  match refused {
    std::option::Option::Some((capability, name)) => {
      crate::harness_error::HarnessError::OutsideProfile {
        stage: stage.clone(),
        refusal: typewright::domain::environment::environment_refusal::EnvironmentRefusal::Global {
          environment,
          capability,
          name: std::string::String::from(name),
        },
      }
    }
    std::option::Option::None => failure,
  }
}

/// Whether `message` is the engine's rendering of the error that reading the unbound `name` throws, followed by the
/// position it was thrown at (` (…)`).
fn thrown_for(name: &str, message: &str) -> bool {
  let thrown = std::format!(
    "{}: {name} is not defined",
    boa_engine::JsNativeErrorKind::Reference
  );
  message
    .strip_prefix(thrown.as_str())
    .is_some_and(|position| position.starts_with(" ("))
}

#[cfg(test)]
mod tests {
  /// The `ScriptFailed` at `artifact` that running `source` in a fresh context, with nothing installed, ends in.
  fn failure_of(source: &str) -> crate::harness_error::HarnessError {
    let mut context = boa_engine::Context::default();
    let error = match context.eval(boa_engine::Source::from_bytes(source)) {
      std::result::Result::Err(error) => error,
      std::result::Result::Ok(value) => std::panic!("`{source}` ran to {value:?}"),
    };
    crate::harness_error::HarnessError::ScriptFailed {
      stage: std::string::String::from("artifact"),
      message: crate::describe_error::describe_error(&error, &mut context),
    }
  }

  #[test]
  fn the_engines_own_reference_error_for_a_name_outside_the_profile_is_the_refusal() {
    // Test: the failure the engine itself throws for `document` with nothing installed is `OutsideProfile` in a
    // service worker, naming the environment, the DOM and the name, and is returned unchanged in a page.
    // Justification: the match is against the text the engine renders, position included, so the test reads that
    // text from the engine instead of spelling it; a page has the DOM, so there it is a gap, not a refusal.
    let worker = typewright::domain::environment::target_environment::Environment::ServiceWorker;
    std::assert_eq!(
      super::outside_profile(failure_of("document"), worker),
      crate::harness_error::HarnessError::OutsideProfile {
        stage: std::string::String::from("artifact"),
        refusal: typewright::domain::environment::environment_refusal::EnvironmentRefusal::Global {
          environment: worker,
          capability: typewright::domain::environment::capability::Capability::Dom,
          name: std::string::String::from("document"),
        },
      }
    );
    std::assert_eq!(
      super::outside_profile(
        failure_of("document"),
        typewright::domain::environment::target_environment::Environment::Page
      ),
      failure_of("document")
    );
  }

  #[test]
  fn a_failure_that_only_reads_like_the_engines_is_returned_as_it_came() {
    // Test: in a service worker, a thrown string that reads `ReferenceError: document is not defined` with no
    // position, the same text followed by more words, another error kind for the same name, and a refusal that is
    // not a `ScriptFailed` are each returned unchanged.
    // Justification: only the engine's own failure, as it renders it, is read as a refusal; anything else that
    // happens to mention the name is the script's own failure and stays one.
    let worker = typewright::domain::environment::target_environment::Environment::ServiceWorker;
    for failure in [
      failure_of("throw 'ReferenceError: document is not defined'"),
      failure_of("throw 'ReferenceError: document is not defined, said the script'"),
      failure_of("throw new TypeError('document is not defined')"),
      crate::harness_error::HarnessError::Malformed {
        reason: std::string::String::from(
          "ReferenceError: document is not defined (unknown at :1:1)",
        ),
      },
    ] {
      std::assert_eq!(super::outside_profile(failure.clone(), worker), failure);
    }
  }
}
