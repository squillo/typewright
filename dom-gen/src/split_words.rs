//! `split_words`: a DOM name cut into the words the naming rule (plan §3) folds.
//!
//! A word starts at an upper-case letter that follows a lower-case letter (`innerHTML`: `inner`, `HTML`) and at the
//! last upper-case letter of a run that a lower-case letter follows (`HTMLVideo`: `HTML`, `Video`); `_` separates
//! words and is dropped. A digit run is kept with the letters around it: for a TYPE it stays on the word before it
//! (`WebGL2RenderingContext`: `Web`, `GL2`, `Rendering`, `Context`), and for a MEMBER it starts a word with the
//! letters after it (`texImage2D`: `tex`, `Image`, `2D`), which is what plan §3's `tex_image_2d` needs. An upper-case
//! letter after a digit continues that digit's word in both, unless a lower-case letter follows it (`GL2Rendering`).
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The words of `name`; `digits_start_a_word` is the member form of the rule.
pub fn split_words(name: &str, digits_start_a_word: bool) -> std::vec::Vec<std::string::String> {
  let characters: std::vec::Vec<char> = name.chars().collect();
  let mut words: std::vec::Vec<std::string::String> = std::vec::Vec::new();
  let mut word = std::string::String::new();
  for (index, character) in characters.iter().copied().enumerate() {
    if character == '_' {
      if !word.is_empty() {
        words.push(std::mem::take(&mut word));
      }
      continue;
    }
    let before = index
      .checked_sub(1)
      .and_then(|at| characters.get(at))
      .copied();
    let after = characters.get(index + 1).copied();
    let starts = before.is_some_and(|before| {
      (character.is_ascii_uppercase() && before.is_ascii_lowercase())
        || (character.is_ascii_uppercase()
          && (before.is_ascii_uppercase() || before.is_ascii_digit())
          && after.is_some_and(|after| after.is_ascii_lowercase()))
        || (digits_start_a_word && character.is_ascii_digit() && !before.is_ascii_digit())
    });
    // After a `_` (or at the start) the word is empty, so a boundary there cuts nothing.
    if starts && !word.is_empty() {
      words.push(std::mem::take(&mut word));
    }
    word.push(character);
  }
  if !word.is_empty() {
    words.push(word);
  }
  words
}

#[cfg(test)]
mod tests {
  fn words(name: &str, digits_start_a_word: bool) -> std::vec::Vec<std::string::String> {
    super::split_words(name, digits_start_a_word)
  }

  #[test]
  fn each_boundary_of_the_rule_cuts_where_the_plan_says() {
    // Test: `HTMLVideoElement` cuts after the acronym, `innerHTML` before it, `ANGLE_instanced_arrays` at each `_`,
    // `WebGL2RenderingContext` keeps `GL2` as a type and `texImage2D` starts `2D` as a member, `a2b` stays one
    // word unless digits start one, a digit run starts one word however long it is (`a12b`), a digit after `_`
    // starts no empty word (`TEXTURE_2D`), and leading, doubled and trailing `_` make no empty word.
    // Justification: every hand marker is matched to the file through this cut; a moved boundary would pair a marker
    // with no interface, or two interfaces with one Rust name.
    std::assert_eq!(
      words("HTMLVideoElement", false),
      ["HTML", "Video", "Element"]
    );
    std::assert_eq!(words("innerHTML", true), ["inner", "HTML"]);
    std::assert_eq!(
      words("ANGLE_instanced_arrays", false),
      ["ANGLE", "instanced", "arrays"]
    );
    std::assert_eq!(
      words("WebGL2RenderingContext", false),
      ["Web", "GL2", "Rendering", "Context"]
    );
    std::assert_eq!(words("texImage2D", true), ["tex", "Image", "2D"]);
    std::assert_eq!(words("a2b", false), ["a2b"]);
    std::assert_eq!(words("a2b", true), ["a", "2b"]);
    std::assert_eq!(words("a12b", true), ["a", "12b"]);
    std::assert_eq!(words("TEXTURE_2D", true), ["TEXTURE", "2D"]);
    std::assert_eq!(words("__a__b_", false), ["a", "b"]);
    std::assert_eq!(words("A", false), ["A"]);
  }
}
