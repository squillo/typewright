//! `SessionBuilder`: one run's inputs, built by chained calls. The ONLY place that writes a
//! `ScriptSession` literal, so a field added to the session changes this file and no test.
//!
//! Every script enters as a model value (a body of statements, or a `TsModule`) and is printed here by
//! `compile_native`; there is no method that takes JavaScript text. The chain itself cannot fail: a
//! read is kept as the text given and checked in `build`, which names the read it refuses.
//!
//! Revision History
//! - 2026-11-15T07:30:00Z @AI(typewright-v1 TW-12): NEW.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One run's inputs, still being described.
#[derive(Debug, Clone)]
pub struct SessionBuilder {
  /// The script under test, already printed.
  artifact: typewright::domain::vectors::script_source::ScriptSource,
  /// Scripts loaded before it, in order.
  preludes: std::vec::Vec<typewright::domain::vectors::script_source::ScriptSource>,
  /// The only modules an import may resolve to.
  stubs: std::vec::Vec<typewright::domain::vectors::stub_module::StubModule>,
  /// What runs after loading, in order.
  kickoffs: std::vec::Vec<typewright::domain::vectors::kickoff::Kickoff>,
  /// The dotted paths to read back, as given.
  reads: std::vec::Vec<std::string::String>,
  /// The host state the run starts from; `None` is an empty document at `DEFAULT_LOCATION`.
  host: std::option::Option<typewright::domain::vectors::host::host_fixture::HostFixture>,
}

/// Where the document lives when a test names no host.
pub const DEFAULT_LOCATION: &str = "https://example.test/";

impl SessionBuilder {
  /// A session whose script under test is the house classic script of `body`.
  pub fn classic(body: std::vec::Vec<typewright::domain::ts_module::stmt::Stmt>) -> SessionBuilder {
    SessionBuilder::module(&typewright::domain::ts_module::module::TsModule::iife(
      typewright::domain::artifact::script_kind::ScriptKind::Classic,
      typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
      body,
    ))
  }

  /// A session whose script under test is `module` as the generator prints it (a classic script or an ES
  /// module, whichever `module` is).
  pub fn module(module: &typewright::domain::ts_module::module::TsModule) -> SessionBuilder {
    SessionBuilder {
      artifact: printed(module),
      preludes: std::vec::Vec::new(),
      stubs: std::vec::Vec::new(),
      kickoffs: std::vec::Vec::new(),
      reads: std::vec::Vec::new(),
      host: std::option::Option::None,
    }
  }

  /// Loads `module` before the script under test (after any prelude already added). A prelude must be a
  /// classic script; the harness refuses a module here as malformed.
  pub fn prelude(
    mut self,
    module: &typewright::domain::ts_module::module::TsModule,
  ) -> SessionBuilder {
    self.preludes.push(printed(module));
    self
  }

  /// Declares `module` as what an import of exactly `specifier` resolves to.
  pub fn stub(
    mut self,
    specifier: &str,
    module: &typewright::domain::ts_module::module::TsModule,
  ) -> SessionBuilder {
    self
      .stubs
      .push(typewright::domain::vectors::stub_module::StubModule {
        specifier: std::string::String::from(specifier),
        source: printed(module),
      });
    self
  }

  /// Runs `kickoff` after loading (after any kickoff already added).
  pub fn kickoff(
    mut self,
    kickoff: typewright::domain::vectors::kickoff::Kickoff,
  ) -> SessionBuilder {
    self.kickoffs.push(kickoff);
    self
  }

  /// Reads the dotted global path `path` back when the run ends (after any read already added).
  pub fn read(mut self, path: &str) -> SessionBuilder {
    self.reads.push(std::string::String::from(path));
    self
  }

  /// Reads each of `paths` back, in order.
  pub fn reads(self, paths: &[&str]) -> SessionBuilder {
    paths.iter().fold(self, |builder, path| builder.read(path))
  }

  /// Starts the run from `host` instead of an empty document.
  pub fn host(
    mut self,
    host: typewright::domain::vectors::host::host_fixture::HostFixture,
  ) -> SessionBuilder {
    self.host = std::option::Option::Some(host);
    self
  }

  /// The session, or the first read that is not a path of identifiers.
  pub fn build(
    self,
  ) -> std::result::Result<
    typewright::domain::vectors::script_session::ScriptSession,
    typewright::examples::l0::Failure,
  > {
    let reads = self
      .reads
      .iter()
      .map(|path| {
        crate::kit::global_path::global_path(path).map_err(|refusal| {
          typewright::examples::l0::Failure::from(std::format!("read {path:?}: {refusal}"))
        })
      })
      .collect::<std::result::Result<std::vec::Vec<_>, _>>()?;
    let host = match self.host {
      std::option::Option::Some(host) => host,
      std::option::Option::None => {
        typewright::domain::vectors::host::host_fixture::HostFixture::empty(
          typewright::domain::vectors::host::host_location::HostLocation::new(DEFAULT_LOCATION)?,
        )
      }
    };
    std::result::Result::Ok(typewright::domain::vectors::script_session::ScriptSession {
      preludes: self.preludes,
      artifact: self.artifact,
      stub_modules: self.stubs,
      kickoffs: self.kickoffs,
      reads,
      host,
    })
  }
}

/// `module` as the generator prints it.
fn printed(
  module: &typewright::domain::ts_module::module::TsModule,
) -> typewright::domain::vectors::script_source::ScriptSource {
  typewright::domain::vectors::script_source::ScriptSource::Generated(
    typewright::domain::compile_native::compile_native(module),
  )
}

#[cfg(test)]
mod tests {
  fn empty_module() -> typewright::domain::ts_module::module::TsModule {
    typewright::domain::ts_module::module::TsModule::module(
      typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
      std::vec![],
    )
  }

  #[test]
  fn a_bare_builder_is_a_classic_script_on_an_empty_document() {
    // Test: `classic` of no statements builds a classic artifact, no prelude, stub, kickoff or read, and a
    // host at the default location.
    // Justification: these are the defaults every short test relies on without saying.
    let session = match super::SessionBuilder::classic(std::vec![]).build() {
      std::result::Result::Ok(session) => session,
      std::result::Result::Err(refusal) => std::panic!("{refusal}"),
    };
    std::assert_eq!(
      session.artifact.kind(),
      typewright::domain::artifact::script_kind::ScriptKind::Classic
    );
    std::assert!(session.preludes.is_empty() && session.stub_modules.is_empty());
    std::assert!(session.kickoffs.is_empty() && session.reads.is_empty());
    std::assert_eq!(session.host.env.location.href(), super::DEFAULT_LOCATION);
  }

  #[test]
  fn each_addition_is_kept_in_the_order_it_was_made() {
    // Test: two stubs, two reads (one dotted, one through `reads`) and two kickoffs come out in call order,
    // and a module artifact keeps its kind.
    // Justification: order is observable (imports resolve by specifier, reads come back by index, kickoffs
    // run in sequence), so the builder must not reorder.
    let built = super::SessionBuilder::module(&empty_module())
      .stub("./a", &empty_module())
      .stub("./b", &empty_module())
      .read("first.value")
      .reads(&["second"])
      .kickoff(typewright::domain::vectors::kickoff::Kickoff::AdvanceTime { millis: 1 })
      .kickoff(typewright::domain::vectors::kickoff::Kickoff::AdvanceTime { millis: 2 })
      .build();
    let session = match built {
      std::result::Result::Ok(session) => session,
      std::result::Result::Err(refusal) => std::panic!("{refusal}"),
    };
    std::assert_eq!(
      session.artifact.kind(),
      typewright::domain::artifact::script_kind::ScriptKind::Module
    );
    let specifiers: std::vec::Vec<&str> = session
      .stub_modules
      .iter()
      .map(|stub| stub.specifier.as_str())
      .collect();
    std::assert_eq!(specifiers, ["./a", "./b"]);
    let reads: std::vec::Vec<std::string::String> =
      session.reads.iter().map(|path| path.to_string()).collect();
    std::assert_eq!(reads, ["first.value", "second"]);
    std::assert_eq!(
      session.kickoffs,
      [
        typewright::domain::vectors::kickoff::Kickoff::AdvanceTime { millis: 1 },
        typewright::domain::vectors::kickoff::Kickoff::AdvanceTime { millis: 2 },
      ]
    );
  }

  #[test]
  fn a_read_that_is_not_a_path_of_identifiers_is_refused_by_name() {
    // Test: a read holding a space fails `build`, and the message carries the read as given.
    // Justification: a builder that dropped or guessed a bad read would return fewer rows than the test
    // indexes, far from the mistake.
    let refusal = super::SessionBuilder::classic(std::vec![])
      .read("not a path")
      .build();
    match refusal {
      std::result::Result::Err(message) => {
        std::assert!(message.to_string().contains("\"not a path\""), "{message}");
      }
      std::result::Result::Ok(session) => std::panic!("built {session:?}"),
    }
  }
}
