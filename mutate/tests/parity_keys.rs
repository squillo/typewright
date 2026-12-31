//! PARITY of the tree hash's inputs with the system, and the MEASURED cost of hashing every judged root.
//!
//! Reads the four cargo roots of this repository exactly as `tree_files` does for a gate's key, hashes them, and
//! checks every file's `sha256_hex` against the system SHA-256 tool. It also times the whole read-and-hash, which
//! is the measurement plan step 3.1 asked for (the cost of keying a gate is the cost of this, once per gate
//! base): the plan's estimate was tens of milliseconds against a mutant's 12 seconds, and the number printed here
//! is what it actually is. The oracle's two corpora (the data the oracle judge is handed) are read and timed too
//! when the root crate's tests have written them.
//!
//! It FAILS, never skips, if a root cannot be read or the system tool cannot be run. Not part of the `mutate`
//! gate's judge (it reads live files outside `mutate/` and runs a program: the design book ch15 §320).
//!
//! Revision History
//! - 2026-10-28T00:40:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): the library calls take `DiskFiles`, the disk adapter.

extern crate hexser as _;
extern crate sha2 as _;
extern crate thiserror as _;

type Failure = std::boxed::Box<dyn std::error::Error>;

fn repository() -> Result<std::path::PathBuf, Failure> {
  std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .parent()
    .map(std::path::Path::to_path_buf)
    .ok_or_else(|| Failure::from("mutate/ has no parent directory"))
}

#[test]
fn every_judged_roots_files_hash_like_the_system_tool_and_the_time_is_measured()
-> Result<(), Failure> {
  // Test: for `.`, `harness`, `oracle` and `mutate`, `tree_files` finds files, `tree_hash` is the same twice, and
  // every file's `sha256_hex` equals what the system tool says for the same path.
  // Justification: the key is only as good as the bytes it covers and the hash it uses; this runs both against
  // the real tree and an independent tool, and prints what it cost.
  let repository = repository()?;
  let started = std::time::Instant::now();
  let mut files_total = 0_usize;
  let mut bytes_total = 0_usize;
  let mut hashed = Vec::new();
  for root in [".", "harness", "oracle", "mutate"] {
    let files = typewright_mutate::tree_files::tree_files(
      &typewright_mutate::disk_files::DiskFiles,
      &repository.join(root),
    )?;
    std::assert!(!files.is_empty(), "{root} has no package files");
    let once = typewright_mutate::tree_hash::tree_hash(&files);
    std::assert_eq!(
      once,
      typewright_mutate::tree_hash::tree_hash(&files),
      "{root}"
    );
    files_total += files.len();
    bytes_total += files.iter().map(|(_, bytes)| bytes.len()).sum::<usize>();
    for (path, bytes) in files {
      let relative = if root == "." {
        path
      } else {
        format!("{root}/{path}")
      };
      hashed.push((relative, typewright_mutate::digest::sha256_hex(&bytes)));
    }
  }
  let elapsed = started.elapsed();
  for chunk in hashed.chunks(200) {
    let output = std::process::Command::new("shasum")
      .args(["-a", "256"])
      .args(chunk.iter().map(|(path, _)| path))
      .current_dir(&repository)
      .output()?;
    std::assert!(
      output.status.success(),
      "shasum failed: {}",
      String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout)?;
    let system: std::collections::HashMap<&str, &str> = text
      .lines()
      .filter_map(|line| line.split_once("  "))
      .map(|(digest, path)| (path, digest))
      .collect();
    for (path, digest) in chunk {
      std::assert_eq!(system.get(path.as_str()), Some(&digest.as_str()), "{path}");
    }
  }
  let corpora = ["typewright-corpus", "typewright-html-corpus"]
    .map(|name| repository.join("target/tmp").join(name));
  let corpus_started = std::time::Instant::now();
  let corpus = corpora
    .iter()
    .filter(|path| path.is_dir())
    .map(|path| {
      typewright_mutate::path_files::path_files(&typewright_mutate::disk_files::DiskFiles, path, "")
    })
    .collect::<Result<Vec<_>, _>>()?;
  let corpus_files: usize = corpus.iter().map(Vec::len).sum();
  let corpus_bytes: usize = corpus.iter().flatten().map(|(_, bytes)| bytes.len()).sum();
  let corpus_hashes: Vec<_> = corpus
    .iter()
    .map(|files| typewright_mutate::tree_hash::tree_hash(files))
    .collect();
  println!(
    "mutate keys: {files_total} file(s), {bytes_total} byte(s) in 4 root(s) read and hashed in {} ms, every digest equal to the system tool's; corpora: {} director(ies), {corpus_files} file(s), {corpus_bytes} byte(s) in {} ms ({} hash(es))",
    elapsed.as_millis(),
    corpus.len(),
    corpus_started.elapsed().as_millis(),
    corpus_hashes.len()
  );
  Ok(())
}
