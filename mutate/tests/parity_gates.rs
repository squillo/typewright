//! PARITY of the gate table with the shipped bash tool's own table (`mutate-all.sh --list`).
//!
//! `GATES` is the Rust home of what the bash tool keeps as a string. While both exist they must not drift, so
//! this test runs the bash tool's `--list` and compares every gate: name, list, root, lane and judge flags.
//! (`--list` prints and exits before the tool's overlap check and touches no source file, so it is safe beside
//! a running gate; it is excluded from the `mutate` gate's judge anyway, with `parity_lists`, to keep that judge
//! hermetic.) It FAILS if the bash tool cannot run.
//!
//! Revision History
//! - 2026-10-26T05:20:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-10-28T09:50:00Z @AI(typewright-v1 P14 phase 4): also compares the whole `--list` text with `render_gate_list` (the Rust `list` command).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): the library calls take `DiskFiles`, the disk adapter.

extern crate hexser as _;
extern crate sha2 as _;
extern crate thiserror as _;

type Failure = std::boxed::Box<dyn std::error::Error>;

#[test]
fn the_gate_table_equals_what_mutate_all_prints() -> Result<(), Failure> {
  // Test: `bash scripts/mutate-all.sh --list` prints one line per gate in `GATES`' order, with the same name,
  // list, root, lane and judge flags (`(every oracle test)` for an empty flag list).
  // Justification: two copies of one table drift; the Rust one is about to become the only one, and until then
  // a gate that exists in one and not the other, or runs a different judge, must fail loudly.
  let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .parent()
    .map(std::path::Path::to_path_buf)
    .ok_or_else(|| Failure::from("mutate/ has no parent directory"))?;
  let output = std::process::Command::new("bash")
    .arg(root.join("scripts").join("mutate-all.sh"))
    .arg("--list")
    .current_dir(&root)
    .output()?;
  std::assert!(output.status.success(), "mutate-all.sh --list failed");
  let text = String::from_utf8(output.stdout)?;
  let printed: Vec<&str> = text.lines().skip(1).collect();
  std::assert_eq!(printed.len(), typewright_mutate::gates::GATES.len());
  for (line, gate) in printed.iter().zip(typewright_mutate::gates::GATES.iter()) {
    let mut words = line.split_whitespace();
    let name = words.next().unwrap_or("");
    let list = words.next().unwrap_or("");
    let cargo_root = words.next().unwrap_or("");
    let lane = words.next().unwrap_or("");
    let judge = words.collect::<Vec<&str>>().join(" ");
    let wanted_judge = if gate.flags.is_empty() {
      "(every oracle test)".to_string()
    } else {
      gate.flags.join(" ")
    };
    let wanted_lane = match gate.lane {
      typewright_mutate::lane::Lane::A => "A",
      typewright_mutate::lane::Lane::B => "B",
    };
    std::assert_eq!(name, gate.name);
    std::assert_eq!(list, gate.list, "{name}");
    std::assert_eq!(cargo_root, gate.root, "{name}");
    std::assert_eq!(lane, wanted_lane, "{name}");
    std::assert_eq!(judge, wanted_judge, "{name}");
  }
  Ok(())
}

#[test]
fn the_rust_list_command_prints_exactly_what_mutate_all_prints() -> Result<(), Failure> {
  // Test: `render_gate_list(&GATES)` equals the whole stdout of `bash scripts/mutate-all.sh --list`, byte for byte:
  // the header, the column widths, the lane letters and the `(every oracle test)` text.
  // Justification: `typewright-mutate list` is the Rust home of that command. The test above compares the table's
  // fields; this compares the rendering, so a changed width or header cannot pass.
  let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .parent()
    .map(std::path::Path::to_path_buf)
    .ok_or_else(|| Failure::from("mutate/ has no parent directory"))?;
  let output = std::process::Command::new("bash")
    .arg(root.join("scripts").join("mutate-all.sh"))
    .arg("--list")
    .current_dir(&root)
    .output()?;
  std::assert!(output.status.success(), "mutate-all.sh --list failed");
  std::assert_eq!(
    typewright_mutate::render_gate_list::render_gate_list(&typewright_mutate::gates::GATES),
    String::from_utf8(output.stdout)?
  );
  Ok(())
}
