//! `spelling_line`: the revision line of a generated file that holds a marker's `Ty` impl, now that every marker gives
//! its spelling.
//!
//! Every generated marker, dictionary and literal type gives `Ty::spelling` in place of `ts_type`, and a marker with a
//! class gives `InstanceClass::interface` in place of `class_read` (the owner's ruling "Make it total
//! (Recommended)"), so a file is altered by that change exactly when it holds a `Ty` impl. The line is derived from the
//! file's text, as `class_read_line` is.
//!
//! Revision History
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): NEW.

/// The revision line for a generated file whose `items` implement `Ty`, naming `InstanceClass` too when they
/// implement it, else nothing.
pub fn spelling_line(items: &str) -> &'static str {
  if !items.contains("impl crate::rust::ty::Ty for ") {
    ""
  } else if items.contains("impl crate::rust::instance_class::InstanceClass for ") {
    "//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling \"Make it total (Recommended)\"): its marker's `Ty` gives `spelling` in place of `ts_type`, and its `InstanceClass` gives `interface` in place of `class_read`, generated.\n"
  } else {
    "//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling \"Make it total (Recommended)\"): its marker's `Ty` gives `spelling` in place of `ts_type`, generated.\n"
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_file_with_a_ty_impl_gets_the_line_naming_its_class_when_it_has_one() {
    // Test: items with a `Ty` impl get one revision line naming `spelling`, which also names `interface` when they
    // implement `InstanceClass`; items with no `Ty` impl, even with an `InstanceClass` impl, get none.
    // Justification: a generated file the change did not alter must keep its history, and one it did alter must say
    // what changed in it.
    let ty = "impl crate::rust::ty::Ty for Url {}\n";
    let class = "impl crate::rust::instance_class::InstanceClass for Url {}\n";
    let plain = super::spelling_line(ty);
    std::assert!(
      plain.starts_with("//! - ")
        && plain.contains("gives `spelling` in place of `ts_type`, generated.\n")
        && plain.matches('\n').count() == 1,
      "{plain}"
    );
    let classed = super::spelling_line(&std::format!("{ty}{class}"));
    std::assert!(
      classed.starts_with("//! - ")
        && classed.contains(
          "and its `InstanceClass` gives `interface` in place of `class_read`, generated.\n"
        )
        && classed.matches('\n').count() == 1,
      "{classed}"
    );
    std::assert_eq!(super::spelling_line(class), "");
    std::assert_eq!(super::spelling_line(""), "");
  }
}
