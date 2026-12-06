//! `reserved_names`: does a program that is meant to ship name something only a test host provides?
//!
//! The harness gives the scripts it runs a capability no browser has (`publish`, which sets a named global so
//! a test can read it back). A program that ships must never use it. The generator marks a corpus pair as
//! shipped by writing the reserved names beside it; this is the independent check that refuses the pair when
//! either projection NAMES one of them:
//!
//! - as an identifier reference anywhere (`publish(...)`, `const f = publish`);
//! - as a static member (`globalThis.publish`, `window.publish`);
//! - as a computed member whose key is a string literal (`globalThis['publish']`).
//!
//! It is an OVER-approximation on purpose: a shipped program with its own local binding of that name is
//! refused too, so the answer never depends on scope analysis being right. NOT SEEN: a key built at run
//! time (`globalThis['pub' + 'lish']`); the model has no way to build one that the encoder does not print
//! as a string concatenation, and no host this ships to defines the name.
//!
//! The names are DATA, read from the corpus: the oracle restates no spelling of the generator's.
//!
//! Revision History
//! - 2026-11-16T02:00:00Z @AI(typewright-v1 A2 step E; the owner 2026-11-15 "Build it"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The first of `reserved` that `source` names, with the byte offset of the naming, or `None`.
pub fn find_reserved(
  source: &str,
  language: crate::language::Language,
  kind: crate::source_kind::SourceKind,
  reserved: &[&str],
) -> std::result::Result<
  std::option::Option<(std::string::String, u32)>,
  crate::oracle_error::OracleError,
> {
  let allocator = oxc::allocator::Allocator::default();
  let parsed = oxc::parser::Parser::new(&allocator, source, language.source_type(kind)).parse();
  if parsed.fatal_error || parsed.diagnostics.has_errors() {
    return std::result::Result::Err(crate::oracle_error::OracleError::Parse {
      language,
      diagnostics: crate::describe::describe(&parsed.diagnostics),
    });
  }
  // Node building is OFF by default in this oxc (the list is then empty and the scan would find nothing, in
  // silence), so it is asked for, and an empty list for a program with statements is an error.
  let built = oxc::semantic::SemanticBuilder::new()
    .with_build_nodes(true)
    .build(&parsed.program);
  if built.semantic.nodes().iter().next().is_none() {
    return std::result::Result::Err(crate::oracle_error::OracleError::ScanSawNothing { language });
  }
  let found = built
    .semantic
    .nodes()
    .iter()
    .filter_map(|node| match node.kind() {
      oxc::ast::AstKind::IdentifierReference(reference) => {
        std::option::Option::Some((reference.name.as_str(), reference.span.start))
      }
      oxc::ast::AstKind::StaticMemberExpression(member) => {
        std::option::Option::Some((member.property.name.as_str(), member.property.span.start))
      }
      oxc::ast::AstKind::ComputedMemberExpression(member) => match &member.expression {
        // A key holding a lone surrogate has no text and cannot spell a reserved name.
        oxc::ast::ast::Expression::StringLiteral(key) => {
          key.value.as_str().map(|name| (name, key.span.start))
        }
        _ => std::option::Option::None,
      },
      _ => std::option::Option::None,
    })
    .filter(|(name, _)| reserved.contains(name))
    .min_by_key(|(_, offset)| *offset)
    .map(|(name, offset)| (std::string::String::from(name), offset));
  std::result::Result::Ok(found)
}

#[cfg(test)]
mod tests {
  fn found(source: &str) -> std::option::Option<(std::string::String, u32)> {
    match super::find_reserved(
      source,
      crate::language::Language::JavaScript,
      crate::source_kind::SourceKind::Classic,
      &["publish"],
    ) {
      std::result::Result::Ok(found) => found,
      std::result::Result::Err(error) => std::panic!("{source}: {error}"),
    }
  }

  #[test]
  fn every_way_of_naming_a_reserved_name_is_found_with_its_offset() {
    // Test: a call, a bare read, a static member and a string-keyed computed member are each found, at the
    // byte where the name starts; the earliest wins when there are two.
    // Justification: these are the ways printed code can reach a global. A scan that saw only the call form
    // would let `globalThis.publish(...)` ship.
    for (source, offset) in [
      ("publish('a', 1);", 0),
      ("const f = publish;", 10),
      ("globalThis.publish('a', 1);", 11),
      ("window['publish']('a', 1);", 7),
      ("x(); publish(); globalThis.publish();", 5),
    ] {
      std::assert_eq!(
        found(source),
        std::option::Option::Some((std::string::String::from("publish"), offset)),
        "{source}"
      );
    }
  }

  #[test]
  fn text_that_only_looks_like_the_name_is_not_found() {
    // Test: the name inside a string, as an object key, as a longer identifier, and in a comment is not found.
    // Justification: none of those reaches the global, and refusing them would refuse honest programs.
    for source in [
      "x('publish');",
      "x({ publish: 1 });",
      "publisher(); republish();",
      "/* publish */ x();",
    ] {
      std::assert_eq!(found(source), std::option::Option::None, "{source}");
    }
  }

  #[test]
  fn a_local_binding_of_the_name_is_refused_too_and_text_that_does_not_parse_is_an_error() {
    // Test: `const publish = 1; x(publish);` is found (the over-approximation); unparsable text is `Parse`.
    // Justification: the answer must not depend on scope analysis; and an error is never read as "clean".
    std::assert!(found("const publish = 1; x(publish);").is_some());
    let broken = super::find_reserved(
      "x(",
      crate::language::Language::JavaScript,
      crate::source_kind::SourceKind::Classic,
      &["publish"],
    );
    std::assert!(
      std::matches!(
        broken,
        std::result::Result::Err(crate::oracle_error::OracleError::Parse { .. })
      ),
      "{broken:?}"
    );
  }
}
