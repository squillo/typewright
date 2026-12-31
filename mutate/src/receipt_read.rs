//! `receipt_read`: the receipt file at a path as a receipt, or why it cannot be believed.
//!
//! The edge of the codec: it asks the file system and nothing else, then hands the bytes to `receipt_decode`.
//! A missing file is `Absent` (the one refusal that says how to write one). Anything else that is not a plain
//! file the process can read is `Unreadable`: a symbolic link or a directory put where the receipt belongs is
//! never followed, so a link cannot point the check at a file somebody else made. The size limit is a control on
//! an input that anything may have written (the design book ch15 §235): a file longer than the decoder's limit is
//! `Oversize` BEFORE a byte is read, and the read itself is bounded to one byte past the limit, so a file that
//! grows between the stat and the read still cannot make this allocate without limit.
//!
//! Revision History
//! - 2026-11-06T19:55:30Z @AI(typewright-v1 P14 phase 5): NEW (lane L2).
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): asks the file port what is at the path (never following a link) and reads at most one byte past the limit through it; its tests run on `MemoryFiles`.

/// `path` as text for a problem.
fn shown(path: &std::path::Path) -> std::string::String {
  path.display().to_string()
}

/// `Unreadable` for `path` with `reason`.
fn unreadable(path: &std::path::Path, reason: &str) -> crate::receipt_problem::ReceiptProblem {
  crate::receipt_problem::ReceiptProblem::Unreadable {
    path: shown(path),
    reason: reason.to_string(),
  }
}

/// Everything `reader` holds, if it is no more than the decoder's limit; it is read to one byte past the limit
/// and no further, so a reader that never ends (or a file that grew) is `Oversize`, not an allocation.
fn read_bounded(
  reader: impl std::io::Read,
  path: &std::path::Path,
) -> std::result::Result<std::vec::Vec<u8>, crate::receipt_problem::ReceiptProblem> {
  let mut bytes: std::vec::Vec<u8> = std::vec::Vec::new();
  let mut limited = std::io::Read::take(reader, crate::receipt_decode::MAX_BYTES as u64 + 1);
  std::io::Read::read_to_end(&mut limited, &mut bytes)
    .map_err(|error| unreadable(path, &error.to_string()))?;
  if bytes.len() > crate::receipt_decode::MAX_BYTES {
    return std::result::Result::Err(crate::receipt_problem::ReceiptProblem::Oversize {
      limit: crate::receipt_decode::MAX_BYTES,
      found_at_least: bytes.len(),
    });
  }
  std::result::Result::Ok(bytes)
}

/// The receipt in the file at `path`, if it is a plain file within the size limit that decodes against `gates`.
pub fn receipt_read(
  files: &dyn crate::files_port::FilesPort,
  path: &std::path::Path,
  gates: &[crate::gate::Gate],
) -> std::result::Result<crate::receipt::Receipt, crate::receipt_problem::ReceiptProblem> {
  let len = match files.kind(path) {
    std::result::Result::Ok(crate::file_kind::FileKind::File { len }) => len,
    std::result::Result::Ok(_) => {
      return std::result::Result::Err(unreadable(
        path,
        "not a regular file (a link, a directory or a device is never followed)",
      ));
    }
    std::result::Result::Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
      return std::result::Result::Err(crate::receipt_problem::ReceiptProblem::Absent {
        path: shown(path),
      });
    }
    std::result::Result::Err(error) => {
      return std::result::Result::Err(unreadable(path, &error.to_string()));
    }
  };
  if len > crate::receipt_decode::MAX_BYTES as u64 {
    return std::result::Result::Err(crate::receipt_problem::ReceiptProblem::Oversize {
      limit: crate::receipt_decode::MAX_BYTES,
      found_at_least: usize::try_from(len).unwrap_or(usize::MAX),
    });
  }
  // The port reads to one byte past the limit and no further; `read_bounded` decides what that amounts to.
  let read = files
    .read_at_most(path, crate::receipt_decode::MAX_BYTES as u64 + 1)
    .map_err(|error| unreadable(path, &error.to_string()))?;
  let bytes = read_bounded(read.as_slice(), path)?;
  crate::receipt_decode::receipt_decode(&bytes, gates)
}

#[cfg(test)]
mod tests {
  type Problem = crate::receipt_problem::ReceiptProblem;

  /// The two-gate fixture receipt as text (made outside the crate, see `receipt_encode`).
  const GOLDEN: &str = include_str!("../tests/logs/receipt_golden.txt");

  /// A reader that always fails, for the `Unreadable` arm of the bounded read.
  struct Failing;

  impl std::io::Read for Failing {
    fn read(&mut self, _buffer: &mut [u8]) -> std::io::Result<usize> {
      std::result::Result::Err(std::io::Error::other("the disk went away"))
    }
  }

  fn gates() -> [crate::gate::Gate; 2] {
    [crate::gates::GATES[0], crate::gates::GATES[16]]
  }

  /// A refusal that must be `Unreadable`: its path and its reason.
  fn unreadable(
    result: Result<crate::receipt::Receipt, Problem>,
  ) -> (std::string::String, std::string::String) {
    match result {
      Err(Problem::Unreadable { path, reason }) => (path, reason),
      other => std::panic!("expected Unreadable, got {other:?}"),
    }
  }

  #[test]
  fn a_missing_file_is_absent_and_names_the_path() {
    // Test: a path with nothing at it, and a path below a directory that does not exist, are `Absent` carrying
    // the path as given, and not `Unreadable`.
    // Justification: `Absent` is the refusal that tells a person to write the receipt; a receipt that is not
    // there is the commonest case and must not read like damage.
    let files = crate::memory_files::MemoryFiles::new();
    let dir = std::path::Path::new("/absent");
    files.put_dir(dir);
    let path = dir.join("mutation-receipt.txt");
    std::assert_eq!(
      super::receipt_read(&files, &path, &gates()),
      Err(Problem::Absent {
        path: path.display().to_string()
      })
    );
    let deeper = dir.join("no-such-directory").join("mutation-receipt.txt");
    std::assert_eq!(
      super::receipt_read(&files, &deeper, &gates()),
      Err(Problem::Absent {
        path: deeper.display().to_string()
      })
    );
  }

  #[test]
  fn a_symbolic_link_and_a_directory_are_unreadable_and_never_followed() {
    // Test: a symbolic link to a good receipt, a dangling link and a directory at the receipt's path are each
    // `Unreadable` naming the path and saying it is not a regular file.
    // Justification: a link at the receipt's path could point the check at a file somebody else made, so it is
    // never followed (the idiom of `ledger_get`); the good file behind the link would otherwise have passed.
    let files = crate::memory_files::MemoryFiles::new();
    let dir = std::path::Path::new("/link");
    let real = dir.join("real.txt");
    files.put_file(&real, GOLDEN);
    let link = dir.join("link.txt");
    files.put_link(&link, &real);
    let dangling = dir.join("dangling.txt");
    files.put_link(&dangling, dir.join("nothing.txt"));
    let folder = dir.join("folder.txt");
    files.put_dir(&folder);
    for path in [&link, &dangling, &folder] {
      let (shown, reason) = unreadable(super::receipt_read(&files, path, &gates()));
      std::assert_eq!(shown, path.display().to_string());
      std::assert!(reason.contains("not a regular file"), "{reason}");
    }
  }

  #[test]
  fn a_file_larger_than_the_limit_is_oversize_before_it_is_read() {
    // Test: a file of MAX_BYTES + 7 bytes is `Oversize` carrying the limit and its true length (7 past the limit,
    // which a read bounded to one byte past could not have reported).
    // Justification: an over-limit input is refused loudly and unread (the design book ch15 §235); the exact length in
    // the problem shows the refusal came from the stat, not from reading.
    let files = crate::memory_files::MemoryFiles::new();
    let path = std::path::Path::new("/oversize/big.txt");
    let limit = crate::receipt_decode::MAX_BYTES;
    files.put_file(path, std::vec![b'a'; limit + 7]);
    std::assert_eq!(
      super::receipt_read(&files, path, &gates()),
      Err(Problem::Oversize {
        limit,
        found_at_least: limit + 7
      })
    );
  }

  #[test]
  fn a_file_of_exactly_the_limit_is_read_and_refused_by_the_decoder_not_the_size_check() {
    // Test: a file of exactly MAX_BYTES bytes of `a` is read in full and is `Truncated` (no final line feed), a
    // decoder refusal, and is not `Oversize`.
    // Justification: the limit is inclusive; the boundary file must reach the decoder.
    let files = crate::memory_files::MemoryFiles::new();
    let path = std::path::Path::new("/exact/exact.txt");
    files.put_file(path, std::vec![b'a'; crate::receipt_decode::MAX_BYTES]);
    std::assert_eq!(
      super::receipt_read(&files, path, &gates()),
      Err(Problem::Truncated)
    );
  }

  #[test]
  fn a_good_file_reads_back_as_the_receipt_that_was_encoded() {
    // Test: the golden text written to a file reads back as the receipt the decoder makes of those bytes, with
    // both gates (`digest`, then `mutate`).
    // Justification: the reader must add nothing and lose nothing between the file system and the decoder.
    let files = crate::memory_files::MemoryFiles::new();
    let path = std::path::Path::new("/good/mutation-receipt.txt");
    files.put_file(path, GOLDEN);
    let read = super::receipt_read(&files, path, &gates())
      .unwrap_or_else(|problem| std::panic!("the golden file was refused: {problem}"));
    std::assert_eq!(
      crate::receipt_decode::receipt_decode(GOLDEN.as_bytes(), &gates()),
      Ok(read.clone())
    );
    let names: std::vec::Vec<&str> = read.gates.iter().map(|gate| gate.name.as_str()).collect();
    std::assert_eq!(names, std::vec!["digest", "mutate"]);
  }

  #[test]
  fn a_reader_longer_than_the_limit_is_read_to_one_byte_over_and_no_further() {
    // Test: a FINITE reader of MAX_BYTES + 1000 bytes gives `Oversize` with `found_at_least` exactly
    // MAX_BYTES + 1; a reader of exactly MAX_BYTES and a short one are returned whole; a reader that fails is
    // `Unreadable` with the path and the reason.
    // Justification: the bound is what stops a file that grew after the stat from being read without limit; the
    // reader is finite on purpose, because an unbounded one would hang the test tool if the bound were lost.
    let limit = crate::receipt_decode::MAX_BYTES;
    let path = std::path::Path::new("somewhere/mutation-receipt.txt");
    let long = std::io::Read::take(std::io::repeat(b'a'), (limit + 1000) as u64);
    std::assert_eq!(
      super::read_bounded(long, path),
      Err(Problem::Oversize {
        limit,
        found_at_least: limit + 1
      })
    );
    let exact = std::io::Read::take(std::io::repeat(b'a'), limit as u64);
    std::assert_eq!(super::read_bounded(exact, path), Ok(std::vec![b'a'; limit]));
    let short = std::io::Read::take(std::io::repeat(b'a'), 10);
    std::assert_eq!(super::read_bounded(short, path), Ok(std::vec![b'a'; 10]));
    std::assert_eq!(
      super::read_bounded(Failing, path),
      Err(Problem::Unreadable {
        path: path.display().to_string(),
        reason: "the disk went away".to_string()
      })
    );
  }
}
