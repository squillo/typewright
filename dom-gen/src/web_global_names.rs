//! The sorted browser and worker value names the existing type ledger does not reserve.
//!
//! Revision History
//! - 2026-11-28T21:20:00Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): NEW. Collect the unoccupied-by-type-ledger platform values and test each declaration kind.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The extra names reserved by a consumer global declaration, one per line.
pub(crate) fn web_global_names(
  dom: &crate::declarations::Declarations,
  worker: &crate::declarations::Declarations,
  order: &[std::string::String],
) -> std::string::String {
  // The type tables already reserve the ledger's names. Keep just the extra global values here,
  // including functions and worker-only constructors, even when their typed bindings are disabled.
  let values: std::collections::BTreeSet<_> = [dom, worker]
    .into_iter()
    .flat_map(|lib| {
      lib
        .globals
        .keys()
        .chain(lib.functions.keys())
        .chain(lib.constructors.keys())
        .chain(lib.typeof_aliases.keys())
        .chain(lib.namespaces.keys())
    })
    .filter(|name| !order.contains(name))
    .collect();
  let mut names = std::string::String::new();
  for value in values {
    names.push_str(value);
    names.push('\n');
  }
  names
}

#[cfg(test)]
mod tests {
  #[test]
  fn values_from_both_libraries_share_one_sorted_list() {
    // Test: every value declaration kind contributes, an overload and a shared name occur once, and a ledger name is omitted.
    // Justification: a function or class the typed surface does not expose still occupies its name at runtime.
    let dom = crate::parse_declarations::parse_declarations("declare var Seen: number; declare var kept: number; declare namespace Tools { } declare function start(): void; declare function start(x: number): void;").unwrap();
    let worker = crate::parse_declarations::parse_declarations("declare var kept: number; declare var Alias: typeof Seen; declare var Machine: { prototype: Machine; new(): Machine; };").unwrap();
    assert_eq!(
      super::web_global_names(&dom, &worker, &["Seen".to_owned()]),
      "Alias\nMachine\nTools\nkept\nstart\n"
    );
  }
}
