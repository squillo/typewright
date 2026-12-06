//! `tree_hash`: one hash for a set of files: their paths and their contents.
//!
//! Pure: it takes the files already read (`tree_files`, `path_files`), so it is tested without a disk. The files
//! are sorted by path first (the order a directory happened to list them in is not an input), each file's content
//! is hashed on its own, and the (path, content hash) pairs are hashed together through `encode_fields`, so a
//! change to a path, to a byte, to the number of files, or the moving of content from one file to another each
//! change the result. There is no separate count of files: every file contributes exactly two length-prefixed
//! fields, so the number of files is already fixed by the length of the field list.
//!
//! Revision History
//! - 2026-10-27T23:40:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Names the hash's layout. Changing the layout means a new tag, which discards every cached kill.
const TAG: &str = "typewright-mutate/tree/v1";

/// The hash of `files` (each `(relative path, bytes)`).
pub fn tree_hash(files: &[(std::string::String, std::vec::Vec<u8>)]) -> crate::key::Key {
  let mut sorted: std::vec::Vec<&(std::string::String, std::vec::Vec<u8>)> = files.iter().collect();
  sorted.sort_by(|left, right| left.0.cmp(&right.0));
  let digests: std::vec::Vec<std::string::String> = sorted
    .iter()
    .map(|(_, bytes)| crate::digest::sha256_hex(bytes))
    .collect();
  let fields: std::vec::Vec<&[u8]> = [TAG.as_bytes()]
    .into_iter()
    .chain(
      sorted
        .iter()
        .zip(digests.iter())
        .flat_map(|((path, _), digest)| [path.as_bytes(), digest.as_bytes()]),
    )
    .collect();
  crate::key::Key::of(&crate::encode_fields::encode_fields(&fields))
}

#[cfg(test)]
mod tests {
  fn file(path: &str, content: &str) -> (std::string::String, std::vec::Vec<u8>) {
    (path.to_string(), content.as_bytes().to_vec())
  }

  #[test]
  fn the_layout_is_pinned_against_an_independent_computation() {
    // Test: the files `a` = `x` and `b` = `yz` hash to the value computed OUTSIDE this crate: the field list
    // `tag, a, sha256(x), b, sha256(yz)` built by hand with `printf` and hashed by the system `shasum`.
    // Justification: the layout decides what every stored tree hash means (see `gate_base`).
    std::assert_eq!(
      super::tree_hash(&[file("b", "yz"), file("a", "x")]).as_str(),
      "f639fefaa2fdb5102047ad59c8252a64445903c78a42b97f825adfe6931109f4"
    );
  }

  #[test]
  fn listing_order_is_not_an_input_but_paths_content_and_count_are() {
    // Test: the same two files listed in either order give the same hash; changing one byte, one path, moving
    // content from one file to the other, adding a file, and removing one each give a different hash; no files
    // at all has a hash of its own (the empty tree is not the missing tree).
    // Justification: a stale kill is served if two different trees share a hash.
    let base = super::tree_hash(&[file("a", "x"), file("b", "yz")]);
    std::assert_eq!(base, super::tree_hash(&[file("b", "yz"), file("a", "x")]));
    std::assert_ne!(base, super::tree_hash(&[file("a", "X"), file("b", "yz")]));
    std::assert_ne!(base, super::tree_hash(&[file("a2", "x"), file("b", "yz")]));
    std::assert_ne!(base, super::tree_hash(&[file("a", "yz"), file("b", "x")]));
    std::assert_ne!(
      base,
      super::tree_hash(&[file("a", "x"), file("b", "yz"), file("c", "")])
    );
    std::assert_ne!(base, super::tree_hash(&[file("a", "x")]));
    std::assert_ne!(super::tree_hash(&[]), super::tree_hash(&[file("a", "")]));
  }

  #[test]
  fn a_path_and_its_content_cannot_trade_places_with_a_neighbour() {
    // Test: files `a` = `bc` and `d` = `e` against `ab` = `c` and `d` = `e`: different hashes.
    // Justification: paths and content hashes are separate length-prefixed fields; a join without them would let
    // the end of one path become the start of its content.
    std::assert_ne!(
      super::tree_hash(&[file("a", "bc"), file("d", "e")]),
      super::tree_hash(&[file("ab", "c"), file("d", "e")])
    );
  }
}
