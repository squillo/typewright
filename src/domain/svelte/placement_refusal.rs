//! `placement_refusal`: where an element may not stand, by Svelte's own rule (`node_invalid_placement`).
//!
//! A nesting the HTML parser repairs (it closes an element early, or moves one elsewhere) prints markup whose
//! tree is not the model's: `<p><div></div></p>` is read as a `p`, a `div` and a second, empty `p`. Svelte's
//! compiler refuses those nestings as `node_invalid_placement`, and on the owner's ruling "Refuse both, Svelte's rules"
//! (2026-11-18) the model refuses what Svelte refuses. This file transcribes Svelte's tables and its two checks,
//! `is_tag_valid_with_parent` and `is_tag_valid_with_ancestor` (`packages/svelte/src/html-tree-validation.js`):
//!
//! - DIRECT: `li` may not hold an `li`, and `td` or `th` may not hold a `td`, `th` or `tr`.
//! - DESCENDANT, at any depth: `p` may not hold a block (`address`, `article`, `aside`, `blockquote`, `div`, `dl`,
//!   `fieldset`, `footer`, `form`, `h1`-`h6`, `header`, `hgroup`, `hr`, `main`, `menu`, `nav`, `ol`, `p`, `pre`,
//!   `section`, `table`, `ul`); `a`, `button` and `form` may not hold their own kind; a heading may not hold a
//!   heading; `option` may not hold an `option` or `optgroup`, `optgroup` an `optgroup`, `rt` or `rp` either of
//!   those; `dt` or `dd` may not hold a `dt` or `dd` unless a `dl` stands between.
//! - ONLY: `table`, `tbody`, `thead`, `tfoot`, `tr`, `colgroup`, `head`, `html` and `frameset` hold only the
//!   children their parsing mode keeps.
//! - Anywhere else, the table parts and document parts (`body`, `caption`, `col`, `colgroup`, `frame`,
//!   `frameset`, `head`, `html`, `thead`, `tbody`, `tfoot`, `td`, `th`, `tr`) may not be a child at all.
//!
//! As in Svelte, a custom element (a tag holding `-`) is never refused as a child and holds anything as a
//! parent; an element at the top of the markup has no parent and is not checked. Svelte also exempts a `template`
//! parent, which this model cannot build (`TagName` refuses it). NOT CHECKED, as Svelte does not check it: text
//! or an expression directly inside a table part, which a browser moves out of the table.
//!
//! Revision History
//! - 2026-11-18T18:03:00Z @AI(typewright-v1 TW-11, the Svelte content model, on the owner's ruling "Refuse both, Svelte's
//!   rules"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Why the element `child` may not stand where it does, or `None`. `ancestors` are the elements above it, its
/// parent first and the element being checked last: one entry asks the parent rule, more ask the descendant rule
/// of the last.
pub(crate) fn placement_refusal(
  child: &str,
  ancestors: &[&str],
) -> std::option::Option<crate::domain::svelte::svelte_error::SvelteError> {
  let (container, between) = ancestors.split_last()?;
  let refused = match between {
    [] => refused_by_parent(child, container),
    _ => refused_by_ancestor(child, between, container),
  };
  refused.then(
    || crate::domain::svelte::svelte_error::SvelteError::InvalidPlacement {
      child: std::string::String::from(child),
      container: std::string::String::from(*container),
    },
  )
}

/// Svelte's `is_tag_valid_with_parent`.
fn refused_by_parent(child: &str, parent: &str) -> bool {
  if child.contains('-') || parent.contains('-') {
    return false;
  }
  if direct(parent).contains(&child) || descendant(parent).contains(&child) {
    return true;
  }
  if let std::option::Option::Some(allowed) = only(parent) {
    return !allowed.contains(&child);
  }
  std::matches!(
    child,
    "body"
      | "caption"
      | "col"
      | "colgroup"
      | "frameset"
      | "frame"
      | "head"
      | "html"
      | "thead"
      | "tbody"
      | "tfoot"
      | "td"
      | "th"
      | "tr"
  )
}

/// Svelte's `is_tag_valid_with_ancestor`: `between` are the elements from the child's parent up to, and not
/// including, `ancestor`.
fn refused_by_ancestor(child: &str, between: &[&str], ancestor: &str) -> bool {
  if child.contains('-') {
    return false;
  }
  let resets = reset_by(ancestor);
  if !resets.is_empty()
    && between
      .iter()
      .any(|tag| tag.contains('-') || resets.contains(tag))
  {
    return false;
  }
  descendant(ancestor).contains(&child)
}

/// The tags `parent` may not hold as a direct child.
fn direct(parent: &str) -> &'static [&'static str] {
  match parent {
    "li" => &["li"],
    "td" | "th" => &["td", "th", "tr"],
    _ => &[],
  }
}

/// The tags `ancestor` may not hold at any depth.
fn descendant(ancestor: &str) -> &'static [&'static str] {
  match ancestor {
    "dt" | "dd" => &["dt", "dd"],
    "p" => &[
      "address",
      "article",
      "aside",
      "blockquote",
      "div",
      "dl",
      "fieldset",
      "footer",
      "form",
      "h1",
      "h2",
      "h3",
      "h4",
      "h5",
      "h6",
      "header",
      "hgroup",
      "hr",
      "main",
      "menu",
      "nav",
      "ol",
      "p",
      "pre",
      "section",
      "table",
      "ul",
    ],
    "rt" | "rp" => &["rt", "rp"],
    "optgroup" => &["optgroup"],
    "option" => &["option", "optgroup"],
    "form" => &["form"],
    "a" => &["a"],
    "button" => &["button"],
    "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => &["h1", "h2", "h3", "h4", "h5", "h6"],
    _ => &[],
  }
}

/// The tags between which a forbidden descendant of `ancestor` is allowed again.
fn reset_by(ancestor: &str) -> &'static [&'static str] {
  match ancestor {
    "dt" | "dd" => &["dl"],
    _ => &[],
  }
}

/// The only children `parent` keeps, when its parsing mode keeps only some.
fn only(parent: &str) -> std::option::Option<&'static [&'static str]> {
  let allowed: &'static [&'static str] = match parent {
    "tr" => &["th", "td", "style", "script", "template"],
    "tbody" | "thead" | "tfoot" => &["tr", "style", "script", "template"],
    "colgroup" => &["col", "template"],
    "table" => &[
      "caption", "colgroup", "tbody", "thead", "tfoot", "style", "script", "template",
    ],
    "head" => &[
      "base", "basefont", "bgsound", "link", "meta", "title", "noscript", "noframes", "style",
      "script", "template",
    ],
    "html" => &["head", "body", "frameset"],
    "frameset" => &["frame"],
    _ => return std::option::Option::None,
  };
  std::option::Option::Some(allowed)
}

#[cfg(test)]
mod tests {
  fn refused(child: &str, ancestors: &[&str]) -> bool {
    super::placement_refusal(child, ancestors).is_some()
  }

  #[test]
  fn a_parent_refuses_the_children_its_parsing_repairs() {
    // Test: each DIRECT, DESCENDANT and ONLY rule refuses its case as a parent and admits a neighbour; a table part
    // or document part is refused under an ordinary parent; a custom element as either side is admitted; and an
    // element with no parent is not checked.
    // Justification: each refused pair is one Svelte's compiler refuses, because the browser would close or move
    // the element and print a tree that is not the model's; each admitted pair keeps the rule from being wider.
    for (child, parent) in [
      ("li", "li"),
      ("tr", "td"),
      ("td", "th"),
      ("div", "p"),
      ("p", "p"),
      ("table", "p"),
      ("a", "a"),
      ("button", "button"),
      ("form", "form"),
      ("h2", "h1"),
      ("h1", "h6"),
      ("option", "option"),
      ("optgroup", "option"),
      ("optgroup", "optgroup"),
      ("rp", "rt"),
      ("rt", "rp"),
      ("dd", "dt"),
      ("dt", "dd"),
      ("tr", "table"),
      ("td", "tbody"),
      ("div", "tr"),
      ("p", "thead"),
      ("span", "tfoot"),
      ("td", "colgroup"),
      ("div", "head"),
      ("div", "html"),
      ("div", "frameset"),
      ("tr", "div"),
      ("td", "div"),
      ("th", "span"),
      ("tbody", "div"),
      ("thead", "div"),
      ("tfoot", "div"),
      ("caption", "div"),
      ("col", "div"),
      ("colgroup", "div"),
      ("head", "div"),
      ("body", "div"),
      ("html", "div"),
      ("frame", "div"),
      ("frameset", "div"),
    ] {
      std::assert_eq!(
        super::placement_refusal(child, &[parent]),
        std::option::Option::Some(
          crate::domain::svelte::svelte_error::SvelteError::InvalidPlacement {
            child: std::string::String::from(child),
            container: std::string::String::from(parent),
          }
        ),
        "<{child}> in <{parent}>"
      );
    }
    for (child, parent) in [
      ("span", "li"),
      ("ul", "li"),
      ("span", "td"),
      ("span", "p"),
      ("span", "a"),
      ("span", "h1"),
      ("tbody", "table"),
      ("thead", "table"),
      ("tfoot", "table"),
      ("caption", "table"),
      ("colgroup", "table"),
      ("tr", "tbody"),
      ("tr", "thead"),
      ("tr", "tfoot"),
      ("td", "tr"),
      ("th", "tr"),
      ("col", "colgroup"),
      ("title", "head"),
      ("meta", "head"),
      ("body", "html"),
      ("head", "html"),
      ("frame", "frameset"),
      ("div", "div"),
      ("li", "ul"),
      ("dt", "dl"),
      ("div", "x-card"),
      ("x-card", "p"),
      ("my-row", "table"),
    ] {
      std::assert!(!refused(child, &[parent]), "<{child}> in <{parent}>");
    }
    std::assert!(!refused("div", &[]));
  }

  #[test]
  fn an_ancestor_refuses_a_forbidden_descendant_at_any_depth_unless_a_reset_stands_between() {
    // Test: a `div` two levels inside a `p`, an `a` inside an `a` through a `span`, a heading inside a heading and a
    // `dd` inside a `dt` through a `span` are refused, naming the ancestor; a `dl` or a custom element between the
    // `dt` and the `dd` admits it; a custom descendant is admitted; and only DESCENDANT rules reach past the parent
    // (`li` two levels inside an `li`, `tr` two levels inside a `td`, a `div` two levels inside a `tr` are admitted).
    // Justification: the browser closes the ancestor whatever stands between, except the reset Svelte names; the
    // parent-only rules are about a direct child, and a deeper one is checked against its own parent.
    for (child, ancestors) in [
      ("div", &["span", "p"][..]),
      ("ul", &["em", "span", "p"][..]),
      ("a", &["span", "a"][..]),
      ("button", &["span", "button"][..]),
      ("form", &["div", "form"][..]),
      ("h3", &["span", "h2"][..]),
      ("dd", &["span", "dt"][..]),
      ("option", &["span", "option"][..]),
    ] {
      let ancestor = ancestors[ancestors.len() - 1];
      std::assert_eq!(
        super::placement_refusal(child, ancestors),
        std::option::Option::Some(
          crate::domain::svelte::svelte_error::SvelteError::InvalidPlacement {
            child: std::string::String::from(child),
            container: std::string::String::from(ancestor),
          }
        ),
        "<{child}> under {ancestors:?}"
      );
    }
    for (child, ancestors) in [
      ("dd", &["dl", "dt"][..]),
      ("dt", &["span", "dl", "div", "dd"][..]),
      ("dd", &["x-list", "dt"][..]),
      ("x-block", &["span", "p"][..]),
      ("li", &["ul", "li"][..]),
      ("tr", &["table", "td"][..]),
      ("div", &["td", "tr"][..]),
      ("span", &["div", "p"][..]),
    ] {
      std::assert!(!refused(child, ancestors), "<{child}> under {ancestors:?}");
    }
  }
}
