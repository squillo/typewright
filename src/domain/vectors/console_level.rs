//! `ConsoleLevel`: which console method a script called.
//!
//! Closed over the five console methods a script logs through; a new level is a LAST-POSITION
//! variant (the design book ch15 §172).
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(typewright-v1 W0-A): NEW. `Log`, `Info`, `Warn`, `Error`, `Debug`; `method_name`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The console method a line was written through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConsoleLevel {
  /// `console.log`.
  Log,
  /// `console.info`.
  Info,
  /// `console.warn`.
  Warn,
  /// `console.error`.
  Error,
  /// `console.debug`.
  Debug,
}

impl ConsoleLevel {
  /// The method's name on `console`, as a script spells it.
  pub const fn method_name(self) -> &'static str {
    match self {
      ConsoleLevel::Log => "log",
      ConsoleLevel::Info => "info",
      ConsoleLevel::Warn => "warn",
      ConsoleLevel::Error => "error",
      ConsoleLevel::Debug => "debug",
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_level_names_its_console_method() {
    // Test: the five method names, all distinct.
    // Justification: a host binds each method by this name; a wrong name leaves a method unbound.
    let names = [
      super::ConsoleLevel::method_name(super::ConsoleLevel::Log),
      super::ConsoleLevel::method_name(super::ConsoleLevel::Info),
      super::ConsoleLevel::method_name(super::ConsoleLevel::Warn),
      super::ConsoleLevel::method_name(super::ConsoleLevel::Error),
      super::ConsoleLevel::method_name(super::ConsoleLevel::Debug),
    ];
    std::assert_eq!(names, ["log", "info", "warn", "error", "debug"]);
  }
}
