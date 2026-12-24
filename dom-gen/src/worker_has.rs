//! `worker_has`: whether lib.webworker.d.ts declares a lib.dom name too.
//!
//! A class (a name lib.dom.d.ts declares a constructor object of) is in the worker when the worker file declares the
//! same constructor object, since that is what an `instanceof` reads; every other name when the worker file declares
//! an interface or a type alias of it. The lib tables' `in_worker` (`build_lib_tables`), a generated marker's reach
//! (`dom_reach`) and a hand marker's reach fact (`check_reach`) all answer it here, so the three cannot disagree.
//!
//! Revision History
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): NEW, the rule `build_lib_tables` held inline.

/// Whether `worker` (lib.webworker's model) declares the lib.dom name `name` of `dom`: its constructor object for a
/// class, an interface or a type alias of it for any other name.
pub fn worker_has(
  dom: &crate::declarations::Declarations,
  worker: &crate::declarations::Declarations,
  name: &str,
) -> bool {
  if dom.constructors.contains_key(name) {
    worker.constructors.contains_key(name)
  } else {
    worker.interfaces.contains_key(name) || worker.type_aliases.contains_key(name)
  }
}

#[cfg(test)]
mod tests {
  fn parsed(source: &str) -> crate::declarations::Declarations {
    match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(declarations) => declarations,
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  #[test]
  fn a_class_is_in_the_worker_by_its_constructor_object_and_a_type_by_its_name() {
    // Test: with `Event` and `Video` classes and the types `Init` and `Kind` in lib.dom, and a worker declaring
    // `Event`'s constructor object, an interface `Video` with no constructor object, an interface `Init` and
    // `type Kind`: `Event`, `Init` and `Kind` are in the worker; `Video`, whose class the worker lacks, is not; and a
    // name the worker does not declare at all is not.
    // Justification: a class's reach is whether a worker has the global an `instanceof` reads, a type's whether a
    // worker can name it; the wrong rule would admit a page-only class into a worker or refuse a worker's type.
    let dom = parsed(
      "interface Event {}\ndeclare var Event: { prototype: Event; };\ninterface Video {}\ndeclare var Video: { prototype: Video; };\ninterface Init {}\ntype Kind = \"a\" | \"b\";\ninterface Gone {}\n",
    );
    let worker = parsed(
      "interface Event {}\ndeclare var Event: { prototype: Event; };\ninterface Video {}\ninterface Init {}\ntype Kind = \"a\";\n",
    );
    let has = |name: &str| super::worker_has(&dom, &worker, name);
    std::assert_eq!(
      (
        has("Event"),
        has("Video"),
        has("Init"),
        has("Kind"),
        has("Gone")
      ),
      (true, false, true, true, false)
    );
  }
}
