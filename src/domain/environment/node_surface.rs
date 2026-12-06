//! `NodeSurface`: the free names and module specifiers only Node.js provides. No environment typewright prints
//! for has them (the owner's ruling "Refuse in every env (Recommended)" on the TW-10 E2 gap).
//!
//! typewright prints browser-side scripts: for a page, a worker, a service worker and an extension content script.
//! There a free `require` or `process` is a `ReferenceError` when it runs, and an import of `node:fs` does not
//! load. The environment audit refuses both before any byte is printed, unless the program declares the name
//! itself. A member of the same spelling is never judged: the pinned DOM has `GPUProgrammableStage.module` and
//! `WebAssembly.Module.exports`.
//!
//! The lists are derived, not invented. They come from Node.js v26.3.0, read by a CommonJS script:
//! - the ambient names are `Object.getOwnPropertyNames(globalThis)` minus every name the pinned TypeScript 6.0.3
//!   `lib.dom.d.ts` and `lib.webworker.d.ts` declare, the language globals and `QuotaExceededError` (a WHATWG
//!   web global the pinned lib predates), plus the five parameters of `require("module").wrapper`, the CommonJS
//!   module wrapper;
//! - the module names are `require("module").builtinModules` without its `node:` entries, since every `node:`
//!   specifier is refused by its scheme, in any letter case, as a URL scheme is read.
//!
//! Revision History
//! - 2026-11-29T00:44:33Z @AI(typewright-v1 TW-10 E2, on the owner's ruling "Refuse in every env (Recommended)"): created.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The Node.js-only surface the environment audit refuses.
pub(crate) struct NodeSurface;

impl NodeSurface {
  /// The free names Node.js defines and no browser environment does.
  const AMBIENT: &'static [&'static str] = &[
    "Buffer",
    "clearImmediate",
    "global",
    "process",
    "setImmediate",
    "exports",
    "require",
    "module",
    "__filename",
    "__dirname",
  ];

  /// Node.js's built-in modules, each as a bare specifier names it.
  const MODULES: &'static [&'static str] = &[
    "_http_agent",
    "_http_client",
    "_http_common",
    "_http_incoming",
    "_http_outgoing",
    "_http_server",
    "_tls_common",
    "_tls_wrap",
    "assert",
    "assert/strict",
    "async_hooks",
    "buffer",
    "child_process",
    "cluster",
    "console",
    "constants",
    "crypto",
    "dgram",
    "diagnostics_channel",
    "dns",
    "dns/promises",
    "domain",
    "events",
    "fs",
    "fs/promises",
    "http",
    "http2",
    "https",
    "inspector",
    "inspector/promises",
    "module",
    "net",
    "os",
    "path",
    "path/posix",
    "path/win32",
    "perf_hooks",
    "process",
    "punycode",
    "querystring",
    "readline",
    "readline/promises",
    "repl",
    "stream",
    "stream/consumers",
    "stream/promises",
    "stream/web",
    "string_decoder",
    "sys",
    "timers",
    "timers/promises",
    "tls",
    "trace_events",
    "tty",
    "url",
    "util",
    "util/types",
    "v8",
    "vm",
    "wasi",
    "worker_threads",
    "zlib",
  ];

  /// The scheme every Node.js built-in answers to.
  const SCHEME: &'static str = "node:";

  /// Whether a free `name` is one of Node.js's ambient names.
  pub(crate) fn ambient(name: &str) -> bool {
    Self::AMBIENT.contains(&name)
  }

  /// Whether an import `specifier` names a Node.js built-in module.
  pub(crate) fn module(specifier: &str) -> bool {
    specifier
      .get(..Self::SCHEME.len())
      .is_some_and(|scheme| scheme.eq_ignore_ascii_case(Self::SCHEME))
      || Self::MODULES.contains(&specifier)
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_node_global_is_ambient_and_a_near_spelling_is_not() {
    // Test: every listed name is ambient; a case change, a longer word, and the three global-object names are not.
    // Justification: the list is the whole check, so a name dropped from it or a looser match would show here.
    for name in super::NodeSurface::AMBIENT {
      std::assert!(super::NodeSurface::ambient(name), "{name}");
    }
    for name in [
      "Process",
      "requires",
      "globalThis",
      "self",
      "window",
      "Buffers",
      "__dirnam",
    ] {
      std::assert!(!super::NodeSurface::ambient(name), "{name}");
    }
  }

  #[test]
  fn no_node_global_is_a_browser_name() {
    // Test: no ambient name is a pinned web global or a name in the capability table.
    // Justification: refusing one of those would refuse a script a browser runs.
    let web = include_str!("../../rust/dom/web_globals.txt");
    for name in super::NodeSurface::AMBIENT {
      std::assert!(!web.lines().any(|line| line == *name), "{name}");
      std::assert_eq!(
        crate::domain::environment::capability_members::capability_of(name),
        std::option::Option::None,
        "{name}"
      );
    }
  }

  #[test]
  fn a_node_specifier_is_refused_by_its_scheme_or_its_built_in_name() {
    // Test: `node:` in any letter case, the first and last built-ins, and subpath built-ins are refused; a
    // relative path, a URL, a package sharing a prefix and the bare word `node` are not.
    // Justification: the scheme names every built-in, including ones like `node:sqlite` with no bare form.
    for specifier in [
      "node:fs",
      "NODE:fs",
      "Node:sqlite",
      "node:",
      "_http_agent",
      "zlib",
      "fs/promises",
      "path/posix",
      "child_process",
    ] {
      std::assert!(super::NodeSurface::module(specifier), "{specifier}");
    }
    for specifier in [
      "./fs.js",
      "https://example.test/fs.js",
      "fs-extra",
      "node",
      "nodefs",
      "fs/",
      "",
      "é",
    ] {
      std::assert!(!super::NodeSurface::module(specifier), "{specifier}");
    }
  }
}
