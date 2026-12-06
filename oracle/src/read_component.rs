//! `read_component`: the oracle's reading of one printed Svelte component, as a structural digest.
//!
//! THIS IS NOT SVELTE'S PARSER, and it does not claim what Svelte would compile. It is an independent reading of
//! the subset the generator prints, built from three parts that share no code with the generator: the oracle's
//! own splitter (`split_markup`) takes out each `{...}`; html5ever, the HTML5 parsing algorithm a browser runs,
//! parses what is left as the children of a `div`; and oxc parses the instance script and each expression. The
//! digest of that reading is compared with the generator's digest of the MODEL the component was printed from
//! (`tests/corpus/component_digest.rs`), so a printer that changed the markup's tree (an encoder that let text
//! become a tag, an attribute that ran into the next, an expression that parsed as something else) is caught.
//!
//! GRAMMAR (the program digest's tokens and quoting, `digest`):
//!
//! ```text
//! COMPONENT := (component [MODULE] [SCRIPT] (markup NODE*))
//! MODULE    := (module ts PROGRAM)   a `<script module lang="ts">` read as a TypeScript module
//! SCRIPT    := (script ts PROGRAM) | (script js PROGRAM)   the script read as a module; `ts` when it is lang="ts"
//! NODE      := (element TAG (attrs ATTR*) NODE*) | (text STR) | (expr EXPR) | (if BRANCH+ [ELSE])
//!            | (component-tag NAME) | (render EXPR)
//! ATTR      := (attr NAME STR) | (attr-expr NAME EXPR)
//! BRANCH    := (branch EXPR NODE*)   the `{#if}` and each `{:else if}`, in order
//! ELSE      := (else NODE*)
//! ```
//!
//! READING. A script element that is the first node and has exactly the attributes `module` and `lang="ts"`, in
//! that order, is the module script; the newline after it is layout and must be all of the text before the next
//! node. A script element that is then the first node is the instance script: no attribute is JavaScript and
//! exactly `lang="ts"` is TypeScript; the markup's expressions are read in the script's language (JavaScript when
//! there is no script), as Svelte reads them. The printer's layout is read strictly: the newline after the script
//! element and the newline that ends the file are layout, not text, and a component without them is refused.
//! Text is html5ever's text, entities decoded, and adjacent text is one node; an expression in text splits it. An
//! attribute whose whole value is one expression written `name={...}` is `attr-expr`; any other value is `attr`.
//!
//! BLOCKS. In text, a `{...}` in exactly the printer's form is a block marker: `{#if ` and a condition, `{:else if `
//! and a condition, `{:else}`, `{/if}`. A block is read among the children of ONE element (or the top level): its
//! markers must stand in the printer's order there, `{#if}`, any `{:else if}`, at most one `{:else}`, then `{/if}`,
//! so a block whose markup the HTML parser moved across an element boundary does not read as a block. A block ends
//! the text run before it, and each branch's nodes are a run of their own. A marker that is not part of a block in
//! that order (an `{#if}` never closed, an `{:else}` or `{/if}` with no `{#if}`, an `{:else if}` after the `{:else}`)
//! reads as `(expr (unsupported svelte-tag))` where it stands, and what follows is read as if it were not there.
//!
//! TAGS. A component tag the splitter took out (`<Name />`) reads as `(component-tag NAME)`, and a `{...}` in text
//! that begins `@render ` as `(render EXPR)`, the rest read as an expression; each ends the text run before it.
//!
//! NOT CLAIMED. Svelte collapses whitespace between nodes and trims it at the start and end of an element, and
//! this reading keeps html5ever's text as it is, so the two agree only where the model's text has no whitespace
//! Svelte would change. Svelte refuses some nestings html5ever repairs (a block inside a `p`); here the repaired
//! tree is read, and it differs from the model, which is the failure that shows it. What the component does at
//! run time is not read at all.
//!
//! OUTSIDE THE SUBSET, each marked `(unsupported WHAT)` so the digest differs and the reason is in it: a script
//! element with other attributes or with child elements (`script-element`), a script element anywhere but first
//! (`raw-element`, with a `template`), an element outside the HTML namespace (`foreign-element`), an HTML comment
//! (`html-comment`), any other node (`html-node`), an attribute name that is namespaced or holds an expression
//! (`attribute-name`), an expression anywhere in a value but the whole of it (`attribute-value`), and a Svelte tag
//! or block marker outside the reading of BLOCKS and TAGS above (`{#...}`, `{@...}`, `{:...}`, `{/...}`:
//! `svelte-tag`), in an attribute always.
//!
//! Revision History
//! - 2026-11-18T14:03:00Z @AI(typewright-v1 TW-11 L12, the Svelte oracle): NEW.
//! - 2026-11-18T19:49:38Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "Module script, declare var"): a first `<script module lang="ts">` is the module script, `(module ts PROGRAM)`, followed by exactly the layout newline (`module_script_of`, `is_text`); the instance script and the markup are read after it as before.
//! - 2026-11-18T19:50:22Z @AI(typewright-v1 TW-11, Trusted Types): `ReadComponent::module`, the module script's text, for the erasure check.
//! - 2026-11-19T03:01:13Z @AI(typewright-v1 TW-11, the M1 release gate on 26d5745): the double-escape control covers the module script too (O189, written for the instance script before the module branch was added above it, survived); one test changed, no expected value changed.
//! - 2026-11-19T23:40:58Z @AI(typewright-v1, Svelte blocks for a consumer's Layout-by-route): an `{#if}` block's markers in the printer's form, among one element's children, read as `(if BRANCH+ [ELSE])` (`piece`, `tokens`, `siblings`, `sequence`, `if_block`, `branch`, `closes`); two tests; a marker outside that order reads as the Svelte-tag marker where it stands. `text_digest` is folded into `tokens`.
//! - 2026-11-20T03:16:00Z @AI(typewright-v1, Svelte component and render tags for a consumer's Layout-by-route): a component tag the splitter took out reads as `(component-tag NAME)` and `{@render call}` as `(render EXPR)` (`Token::Component`, `Token::Render`, appended last); one test.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// What the reader found in one component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadComponent {
  /// The component's digest.
  pub digest: std::string::String,
  /// The instance script's text as html5ever read it, when the component has one it could read.
  pub script: std::option::Option<std::string::String>,
  /// The module script's text as html5ever read it, when the component has one.
  pub module: std::option::Option<std::string::String>,
}

/// `source`, a printed `.svelte` file, read; or the first reason it cannot be.
pub fn read_component(
  source: &str,
) -> std::result::Result<ReadComponent, crate::oracle_error::OracleError> {
  let split = crate::split_markup::split_markup(source)?;
  let context = html5ever::QualName::new(
    std::option::Option::None,
    html5ever::ns!(html),
    html5ever::local_name!("div"),
  );
  let parser = html5ever::parse_fragment(
    markup5ever_rcdom::RcDom::default(),
    html5ever::ParseOpts::default(),
    context,
    std::vec::Vec::new(),
    false,
  );
  let dom = html5ever::tendril::TendrilSink::one(parser, split.markup.as_str());
  let root = dom
    .document
    .children
    .borrow()
    .first()
    .cloned()
    .ok_or_else(|| refuse("html5ever built no fragment root"))?;
  let nodes: std::vec::Vec<markup5ever_rcdom::Handle> =
    root.children.borrow().iter().cloned().collect();
  let mut read = ReadComponent {
    digest: std::string::String::from("(component"),
    script: std::option::Option::None,
    module: std::option::Option::None,
  };
  let mut language = crate::language::Language::JavaScript;
  let mut nodes = nodes.as_slice();
  if let std::option::Option::Some((first, after)) = nodes.split_first()
    && let std::option::Option::Some(text) = module_script_of(first)
  {
    if text.chars().any(|ch| split.expression(ch).is_some()) {
      return std::result::Result::Err(refuse(
        "the module script element's text holds a markup expression: html5ever ends the script elsewhere than the splitter",
      ));
    }
    let program = crate::digest::digest(
      &text,
      crate::language::Language::TypeScript,
      crate::source_kind::SourceKind::Module,
    )?;
    read.digest.push_str(" (module ts ");
    read.digest.push_str(&program);
    read.digest.push(')');
    read.module = std::option::Option::Some(text);
    nodes = match after.split_first() {
      std::option::Option::Some((newline, later)) if is_text(newline, "\n") => later,
      _ => {
        return std::result::Result::Err(refuse(
          "the module script element is not followed by the newline the printer writes",
        ));
      }
    };
  }
  let markup = match nodes.split_first() {
    std::option::Option::Some((first, after)) if is_element(first, "script") => {
      match script_of(first) {
        std::option::Option::Some((script_language, text)) => {
          if text.chars().any(|ch| split.expression(ch).is_some()) {
            return std::result::Result::Err(refuse(
              "the script element's text holds a markup expression: html5ever ends the script elsewhere than the splitter",
            ));
          }
          let program = crate::digest::digest(
            &text,
            script_language,
            crate::source_kind::SourceKind::Module,
          )?;
          read.digest.push_str(match script_language {
            crate::language::Language::TypeScript => " (script ts ",
            crate::language::Language::JavaScript => " (script js ",
          });
          read.digest.push_str(&program);
          read.digest.push(')');
          read.script = std::option::Option::Some(text);
          language = script_language;
        }
        std::option::Option::None => read
          .digest
          .push_str(" (script (unsupported script-element))"),
      }
      layout(after, true)?
    }
    _ => layout(nodes, false)?,
  };
  read.digest.push_str(" (markup");
  siblings(&tokens(&markup, &split), &split, language, &mut read.digest)?;
  read.digest.push_str("))");
  std::result::Result::Ok(read)
}

/// A node of a list of siblings; at the top level, with a text node's layout newlines already taken off.
enum Piece {
  /// A text node's text.
  Text(std::string::String),
  /// Any other node.
  Node(markup5ever_rcdom::Handle),
}

/// `node` as a piece: a text node's text, or the node.
fn piece(node: &markup5ever_rcdom::Handle) -> Piece {
  match &node.data {
    markup5ever_rcdom::NodeData::Text { contents } => {
      Piece::Text(std::string::String::from(&**contents.borrow()))
    }
    _ => Piece::Node(node.clone()),
  }
}

/// A refusal naming why.
fn refuse(reason: &str) -> crate::oracle_error::OracleError {
  crate::oracle_error::OracleError::Component {
    reason: std::string::String::from(reason),
  }
}

/// Whether `node` is the HTML element `local`.
fn is_element(node: &markup5ever_rcdom::Handle, local: &str) -> bool {
  std::matches!(
    &node.data,
    markup5ever_rcdom::NodeData::Element { name, .. }
      if name.ns == html5ever::ns!(html) && &*name.local == local
  )
}

/// Whether `node` is a text node holding exactly `text`.
fn is_text(node: &markup5ever_rcdom::Handle, text: &str) -> bool {
  std::matches!(
    &node.data,
    markup5ever_rcdom::NodeData::Text { contents } if &**contents.borrow() == text
  )
}

/// The text of a module script element in the printer's form: the attributes `module` (no value) and
/// `lang="ts"`, in that order, and only text inside.
fn module_script_of(
  script: &markup5ever_rcdom::Handle,
) -> std::option::Option<std::string::String> {
  let markup5ever_rcdom::NodeData::Element { name, attrs, .. } = &script.data else {
    return std::option::Option::None;
  };
  if name.ns != html5ever::ns!(html) || &*name.local != "script" {
    return std::option::Option::None;
  }
  let printed = std::matches!(
    attrs.borrow().as_slice(),
    [module, lang]
      if module.name.ns == html5ever::ns!()
        && &*module.name.local == "module"
        && module.value.is_empty()
        && lang.name.ns == html5ever::ns!()
        && &*lang.name.local == "lang"
        && &*lang.value == "ts"
  );
  if !printed {
    return std::option::Option::None;
  }
  let mut text = std::string::String::new();
  for child in script.children.borrow().iter() {
    match &child.data {
      markup5ever_rcdom::NodeData::Text { contents } => text.push_str(&contents.borrow()),
      _ => return std::option::Option::None,
    }
  }
  std::option::Option::Some(text)
}

/// The language and text of a script element in the printer's form: no attribute or exactly `lang="ts"`, and
/// only text inside.
fn script_of(
  script: &markup5ever_rcdom::Handle,
) -> std::option::Option<(crate::language::Language, std::string::String)> {
  let markup5ever_rcdom::NodeData::Element { attrs, .. } = &script.data else {
    return std::option::Option::None;
  };
  let language = match attrs.borrow().as_slice() {
    [] => crate::language::Language::JavaScript,
    [only]
      if only.name.ns == html5ever::ns!()
        && &*only.name.local == "lang"
        && &*only.value == "ts" =>
    {
      crate::language::Language::TypeScript
    }
    _ => return std::option::Option::None,
  };
  let mut text = std::string::String::new();
  for child in script.children.borrow().iter() {
    match &child.data {
      markup5ever_rcdom::NodeData::Text { contents } => text.push_str(&contents.borrow()),
      _ => return std::option::Option::None,
    }
  }
  std::option::Option::Some((language, text))
}

/// The markup's top-level nodes with the layout taken off: after a script element, the newline that starts the
/// first node; always, the newline that ends the last.
fn layout(
  nodes: &[markup5ever_rcdom::Handle],
  after_script: bool,
) -> std::result::Result<std::vec::Vec<Piece>, crate::oracle_error::OracleError> {
  let mut pieces: std::vec::Vec<Piece> = nodes.iter().map(piece).collect();
  if after_script {
    match pieces.first_mut() {
      std::option::Option::Some(Piece::Text(text)) if text.starts_with('\n') => {
        text.remove(0);
      }
      _ => {
        return std::result::Result::Err(refuse(
          "the script element is not followed by the newline the printer writes",
        ));
      }
    }
  }
  match pieces.last_mut() {
    std::option::Option::Some(Piece::Text(text)) if text.ends_with('\n') => {
      text.pop();
    }
    _ => {
      return std::result::Result::Err(refuse(
        "the file does not end with the newline the printer writes",
      ));
    }
  }
  std::result::Result::Ok(pieces)
}

/// One unit of a list of sibling nodes, with each text taken apart at its placeholders.
enum Token<'a> {
  /// A character of text.
  Char(char),
  /// A `{...}` that is not a block marker.
  Expression(&'a crate::markup_expression::MarkupExpression),
  /// `{#if condition}`.
  If(&'a str),
  /// `{:else if condition}`.
  ElseIf(&'a str),
  /// `{:else}`.
  Else,
  /// `{/if}`.
  EndIf,
  /// Any node but text.
  Node(&'a markup5ever_rcdom::Handle),
  /// `<Name />`, the name. Appended last.
  Component(&'a str),
  /// `{@render call}`, the call. Appended last.
  Render(&'a str),
}

/// The tokens of `pieces`, in order: each text's characters and placeholders, and each other node.
fn tokens<'a>(
  pieces: &'a [Piece],
  split: &'a crate::split_markup::SplitMarkup,
) -> std::vec::Vec<Token<'a>> {
  let mut out = std::vec::Vec::new();
  for piece in pieces {
    match piece {
      Piece::Text(text) => {
        for ch in text.chars() {
          out.push(match split.expression(ch) {
            std::option::Option::None => Token::Char(ch),
            std::option::Option::Some(found) if found.component => Token::Component(&found.text),
            std::option::Option::Some(found) => {
              let text = found.text.as_str();
              match (text.strip_prefix("#if "), text.strip_prefix(":else if ")) {
                (std::option::Option::Some(condition), _) => Token::If(condition),
                (_, std::option::Option::Some(condition)) => Token::ElseIf(condition),
                _ if text == ":else" => Token::Else,
                _ if text == "/if" => Token::EndIf,
                _ if text.starts_with("@render ") => Token::Render(&text["@render ".len()..]),
                _ => Token::Expression(found),
              }
            }
          });
        }
      }
      Piece::Node(node) => out.push(Token::Node(node)),
    }
  }
  out
}

/// ` NODE` for each of `tokens`, the children of one element or the top level; a marker no block takes reads as the
/// Svelte-tag marker where it stands.
fn siblings(
  tokens: &[Token],
  split: &crate::split_markup::SplitMarkup,
  language: crate::language::Language,
  out: &mut std::string::String,
) -> std::result::Result<(), crate::oracle_error::OracleError> {
  let mut at = 0;
  loop {
    sequence(tokens, &mut at, split, language, out)?;
    if at == tokens.len() {
      return std::result::Result::Ok(());
    }
    out.push_str(" (expr (unsupported svelte-tag))");
    at += 1;
  }
}

/// ` NODE` for each token from `*at`, adjacent text as one, up to the end or to a marker that does not open a block,
/// which is left at `*at` for the caller.
fn sequence(
  tokens: &[Token],
  at: &mut usize,
  split: &crate::split_markup::SplitMarkup,
  language: crate::language::Language,
  out: &mut std::string::String,
) -> std::result::Result<(), crate::oracle_error::OracleError> {
  let mut run = std::string::String::new();
  while let std::option::Option::Some(token) = tokens.get(*at) {
    match token {
      Token::Char(ch) => run.push(*ch),
      Token::Expression(found) => {
        flush(&mut run, out);
        out.push_str(" (expr ");
        expression(found, language, out)?;
        out.push(')');
      }
      Token::Node(node) => {
        flush(&mut run, out);
        node_digest(node, split, language, out)?;
      }
      Token::If(condition) => {
        flush(&mut run, out);
        let mut block = std::string::String::new();
        let mut after = *at + 1;
        if if_block(condition, tokens, &mut after, split, language, &mut block)? {
          out.push_str(&block);
          *at = after;
          continue;
        }
        out.push_str(" (expr (unsupported svelte-tag))");
      }
      Token::ElseIf(_) | Token::Else | Token::EndIf => break,
      Token::Component(name) => {
        flush(&mut run, out);
        out.push_str(" (component-tag ");
        out.push_str(name);
        out.push(')');
      }
      Token::Render(call) => {
        flush(&mut run, out);
        out.push_str(" (render ");
        out.push_str(&crate::digest::expression_digest(call, language)?);
        out.push(')');
      }
    }
    *at += 1;
  }
  flush(&mut run, out);
  std::result::Result::Ok(())
}

/// ` (if BRANCH+ [ELSE])` for the block whose `{#if condition}` stands just before `*at`, leaving `*at` after its
/// `{/if}`; `false` when the markers after it do not close it in the printer's order.
fn if_block(
  condition: &str,
  tokens: &[Token],
  at: &mut usize,
  split: &crate::split_markup::SplitMarkup,
  language: crate::language::Language,
  out: &mut std::string::String,
) -> std::result::Result<bool, crate::oracle_error::OracleError> {
  out.push_str(" (if");
  branch(condition, tokens, at, split, language, out)?;
  loop {
    match tokens.get(*at) {
      std::option::Option::Some(Token::ElseIf(condition)) => {
        *at += 1;
        branch(condition, tokens, at, split, language, out)?;
      }
      std::option::Option::Some(Token::Else) => {
        *at += 1;
        out.push_str(" (else");
        sequence(tokens, at, split, language, out)?;
        out.push(')');
        return std::result::Result::Ok(closes(tokens, at, out));
      }
      std::option::Option::Some(Token::EndIf) => {
        return std::result::Result::Ok(closes(tokens, at, out));
      }
      _ => return std::result::Result::Ok(false),
    }
  }
}

/// ` (branch EXPR NODE*)` for `condition` and the nodes from `*at` to the next marker that does not open a block.
fn branch(
  condition: &str,
  tokens: &[Token],
  at: &mut usize,
  split: &crate::split_markup::SplitMarkup,
  language: crate::language::Language,
  out: &mut std::string::String,
) -> std::result::Result<(), crate::oracle_error::OracleError> {
  out.push_str(" (branch ");
  out.push_str(&crate::digest::expression_digest(condition, language)?);
  sequence(tokens, at, split, language, out)?;
  out.push(')');
  std::result::Result::Ok(())
}

/// Whether `{/if}` stands at `*at`; when it does, the block is closed in `out` and `*at` moves past it.
fn closes(tokens: &[Token], at: &mut usize, out: &mut std::string::String) -> bool {
  if !std::matches!(tokens.get(*at), std::option::Option::Some(Token::EndIf)) {
    return false;
  }
  *at += 1;
  out.push(')');
  true
}

/// ` (text STR)` for the run so far, when it is not empty; the run is emptied.
fn flush(run: &mut std::string::String, out: &mut std::string::String) {
  if run.is_empty() {
    return;
  }
  out.push_str(" (text ");
  out.push_str(&crate::digest::string(run));
  out.push(')');
  run.clear();
}

/// The digest of one markup expression, or the Svelte-tag marker.
fn expression(
  found: &crate::markup_expression::MarkupExpression,
  language: crate::language::Language,
  out: &mut std::string::String,
) -> std::result::Result<(), crate::oracle_error::OracleError> {
  if found.text.trim_start().starts_with(['#', '@', ':', '/']) {
    out.push_str("(unsupported svelte-tag)");
    return std::result::Result::Ok(());
  }
  out.push_str(&crate::digest::expression_digest(&found.text, language)?);
  std::result::Result::Ok(())
}

/// The digest of one node that is not text.
fn node_digest(
  node: &markup5ever_rcdom::Handle,
  split: &crate::split_markup::SplitMarkup,
  language: crate::language::Language,
  out: &mut std::string::String,
) -> std::result::Result<(), crate::oracle_error::OracleError> {
  match &node.data {
    markup5ever_rcdom::NodeData::Element {
      name,
      attrs,
      template_contents,
      ..
    } => {
      if name.ns != html5ever::ns!(html) {
        out.push_str(" (unsupported foreign-element)");
        return std::result::Result::Ok(());
      }
      if name.local == html5ever::local_name!("script") || template_contents.borrow().is_some() {
        out.push_str(" (unsupported raw-element)");
        return std::result::Result::Ok(());
      }
      out.push_str(" (element ");
      out.push_str(&name.local);
      out.push_str(" (attrs");
      for attribute in attrs.borrow().iter() {
        attribute_digest(attribute, split, language, out)?;
      }
      out.push(')');
      let children: std::vec::Vec<Piece> = node.children.borrow().iter().map(piece).collect();
      siblings(&tokens(&children, split), split, language, out)?;
      out.push(')');
      std::result::Result::Ok(())
    }
    markup5ever_rcdom::NodeData::Comment { .. } => {
      out.push_str(" (unsupported html-comment)");
      std::result::Result::Ok(())
    }
    _ => {
      out.push_str(" (unsupported html-node)");
      std::result::Result::Ok(())
    }
  }
}

/// ` (attr NAME STR)` or ` (attr-expr NAME EXPR)`, or a marker.
fn attribute_digest(
  attribute: &html5ever::Attribute,
  split: &crate::split_markup::SplitMarkup,
  language: crate::language::Language,
  out: &mut std::string::String,
) -> std::result::Result<(), crate::oracle_error::OracleError> {
  let name = &attribute.name;
  let holds_expression = |text: &str| text.chars().any(|ch| split.expression(ch).is_some());
  if name.ns != html5ever::ns!() || name.prefix.is_some() || holds_expression(&name.local) {
    out.push_str(" (unsupported attribute-name)");
    return std::result::Result::Ok(());
  }
  let value: &str = &attribute.value;
  let mut chars = value.chars();
  let whole = match (chars.next(), chars.next()) {
    (std::option::Option::Some(only), std::option::Option::None) => split.expression(only),
    _ => std::option::Option::None,
  };
  match whole {
    std::option::Option::Some(found) if found.follows_equals => {
      out.push_str(" (attr-expr ");
      out.push_str(&name.local);
      out.push(' ');
      expression(found, language, out)?;
      out.push(')');
    }
    _ if holds_expression(value) => out.push_str(" (unsupported attribute-value)"),
    _ => {
      out.push_str(" (attr ");
      out.push_str(&name.local);
      out.push(' ');
      out.push_str(&crate::digest::string(value));
      out.push(')');
    }
  }
  std::result::Result::Ok(())
}

#[cfg(test)]
mod tests {
  fn digest(source: &str) -> std::string::String {
    match super::read_component(source) {
      std::result::Result::Ok(read) => read.digest,
      std::result::Result::Err(refusal) => std::panic!("{source:?}: {refusal}"),
    }
  }

  #[test]
  fn a_component_reads_as_its_script_and_its_markup_tree() {
    // Test: the TypeScript and the JavaScript projections of one small component read as the digest written by hand
    // from the grammar above: the script (with its type in the TypeScript only), an element with a text and an
    // expression attribute, text decoded from its entities and split by an expression, a void element, and a
    // handler. The script's text is returned as html5ever read it.
    // Justification: the positive control: a reader that read nothing, or read the script as markup, could not
    // produce this.
    let markup = "<p class=\"a &amp; b\">x &lt; {count}!<br><button onclick={save} disabled={!ready}>Go</button></p>\n";
    let ts = [
      "<script lang=\"ts\">\n  const count: number = 1;\n</script>\n",
      markup,
    ]
    .concat();
    let js = ["<script>\n  const count = 1;\n</script>\n", markup].concat();
    let tree = " (markup (element p (attrs (attr class \"a & b\")) (text \"x < \") (expr (name count)) (text \"!\") (element br (attrs)) (element button (attrs (attr-expr onclick (name save)) (attr-expr disabled (unary not (name ready)))) (text \"Go\")))))";
    std::assert_eq!(
      digest(&ts),
      [
        "(component (script ts (program (const (bind count (ty number)) (num 0x3ff0000000000000))))",
        tree
      ]
      .concat()
    );
    std::assert_eq!(
      digest(&js),
      [
        "(component (script js (program (const (bind count) (num 0x3ff0000000000000))))",
        tree
      ]
      .concat()
    );
    std::assert_eq!(
      super::read_component(&js).ok().and_then(|read| read.script),
      std::option::Option::Some(std::string::String::from("\n  const count = 1;\n"))
    );
  }

  #[test]
  fn a_module_script_reads_as_its_typescript_program_before_the_instance_script() {
    // Test: `<script module lang="ts">` first reads as `(module ts PROGRAM)` (an ambient `declare var` here), then
    // the instance script and the markup as before; a module script not followed by exactly the layout newline is
    // refused; a module script in another form (no `lang`, the attributes swapped) is not read as one.
    // Justification: the printer writes the Trusted Types declaration of a component in this element (the owner's
    // ruling "Module script, declare var", 2026-11-18), so the reader must read it, strictly, and nothing else
    // as it.
    std::assert_eq!(
      digest(
        "<script module lang=\"ts\">\n  declare var a: string;\n</script>\n<script lang=\"ts\">\n  b;\n</script>\n<p></p>\n"
      ),
      "(component (module ts (program (declare var (bind a (ty string))))) (script ts (program (expr (name b)))) (markup (element p (attrs))))"
    );
    match super::read_component("<script module lang=\"ts\">\n</script><p></p>\n") {
      std::result::Result::Err(refusal) => {
        std::assert!(
          refusal
            .to_string()
            .contains("module script element is not followed"),
          "{refusal}"
        )
      }
      std::result::Result::Ok(read) => std::panic!("read as {read:?}"),
    }
    for source in [
      "<script module>\n</script>\n<p></p>\n",
      "<script lang=\"ts\" module>\n</script>\n<p></p>\n",
    ] {
      let read = digest(source);
      std::assert!(
        !read.contains("(module") && read.contains("(unsupported script-element)"),
        "{source:?}: {read}"
      );
    }
  }

  #[test]
  fn the_layout_newlines_are_read_and_nothing_else_is_taken_off() {
    // Test: an empty file is `(component (markup))`; a script with no markup has no text; a text that itself ends
    // with a newline keeps it; a file without its final newline, and a script without the newline after it, are
    // refused.
    // Justification: the printer's layout is one newline after the script and one at the end; reading more or less
    // than that would hide a printer that added or lost whitespace, which is text.
    std::assert_eq!(digest("\n"), "(component (markup))");
    std::assert_eq!(
      digest("<script>\n  a;\n</script>\n\n"),
      "(component (script js (program (expr (name a)))) (markup))"
    );
    std::assert_eq!(digest("a\n\n"), "(component (markup (text \"a\\u{a}\")))");
    for (source, reason) in [
      ("<p></p>", "does not end"),
      ("<script>\n  a;\n</script><p></p>\n", "not followed"),
    ] {
      match super::read_component(source) {
        std::result::Result::Err(refusal) => {
          std::assert!(
            refusal.to_string().contains(reason),
            "{source:?}: {refusal}"
          )
        }
        std::result::Result::Ok(read) => std::panic!("{source:?} read as {read:?}"),
      }
    }
  }

  #[test]
  fn markup_the_printer_never_writes_is_marked_by_name() {
    // Test: a quoted expression value, an expression inside a value, a spread-like `{x}` in a tag, a Svelte block,
    // an HTML comment, an svg element, a second script element, a script with another attribute or another language,
    // and a comment inside an expression are each marked; a tree html5ever repairs (`div` inside `p`) reads as the
    // repaired tree.
    // Justification: each is a way the printed text could mean something other than the model; a reader that
    // folded any of them into the grammar would let that printer bug pass.
    let cases = [
      (
        "<p a=\"{x}\"></p>\n",
        "(attr-expr",
        "(unsupported attribute-value)",
      ),
      (
        "<p a=\"b{x}\"></p>\n",
        "(attr a",
        "(unsupported attribute-value)",
      ),
      (
        "<p {x}></p>\n",
        "(attr-expr",
        "(unsupported attribute-name)",
      ),
      ("{#if a}\n", "(name a)", "(expr (unsupported svelte-tag))"),
      ("{@html a}\n", "(name a)", "(expr (unsupported svelte-tag))"),
      ("<!-- a -->\n", "(text", "(unsupported html-comment)"),
      (
        "<svg></svg>\n",
        "(element svg",
        "(unsupported foreign-element)",
      ),
      (
        "<p></p><script>a</script>\n",
        "(script",
        "(unsupported raw-element)",
      ),
      (
        "<script type=\"module\">\n</script>\n\n",
        "(program",
        "(unsupported script-element)",
      ),
      (
        "<script lang=\"js\">\n</script>\n\n",
        "(program",
        "(unsupported script-element)",
      ),
      ("{a /* b */}\n", "(expr (name a))", "comment"),
    ];
    for (source, absent, marker) in cases {
      let read = digest(source);
      std::assert!(
        read.contains(marker) && !read.contains(absent),
        "{source:?}: {read}"
      );
    }
    std::assert_eq!(
      digest("<p><div></div></p>\n"),
      "(component (markup (element p (attrs)) (element div (attrs)) (element p (attrs))))"
    );
  }

  #[test]
  fn a_block_reads_as_its_branches_in_order_among_one_elements_children() {
    // Test: text, an `{#if}` block with an `{:else if}` and an `{:else}`, then text, read as the text, the block
    // with each branch's condition and nodes (a text, an expression, a void element) and the text after; blocks
    // nested in a branch inside an element read nested; an empty branch reads as its condition alone.
    // Justification: the positive control of the block reading: the printer writes a block in exactly these
    // markers, and a reader that read them as expressions, or lost a branch, could not produce these digests.
    std::assert_eq!(
      digest("t{#if a}x{:else if b}{c}{:else}<br>{/if}u\n"),
      "(component (markup (text \"t\") (if (branch (name a) (text \"x\")) (branch (name b) (expr (name c))) (else (element br (attrs)))) (text \"u\")))"
    );
    std::assert_eq!(
      digest("<p>{#if a}{#if b}x{/if}{/if}</p>\n"),
      "(component (markup (element p (attrs) (if (branch (name a) (if (branch (name b) (text \"x\"))))))))"
    );
  }

  #[test]
  fn a_marker_outside_the_printers_order_reads_as_the_svelte_tag_marker_where_it_stands() {
    // Test: an `{#if}` never closed; a `{/if}` and an `{:else}` with no `{#if}`; an `{:else if}` after the
    // `{:else}`; a second `{:else}`; a block whose `{/if}` the HTML parser read outside the element its `{#if}` is
    // in; and a marker written with a space the printer never writes: each marker no block takes reads as
    // `(expr (unsupported svelte-tag))` where it stands, and the rest is read as if it were not there.
    // Justification: a block is read only in the printer's order and among one element's children, so a printer
    // that lost a marker, wrote them out of order, or let the parser move markup across a block's boundary differs
    // from the model in the digest, with the reason in it.
    let tag = "(expr (unsupported svelte-tag))";
    let cases = [
      ("{#if a}x\n", std::format!("{tag} (text \"x\")")),
      ("x{/if}{:else}\n", std::format!("(text \"x\") {tag} {tag}")),
      (
        "{#if a}{:else}{:else if b}{/if}\n",
        std::format!("{tag} {tag} {tag} {tag}"),
      ),
      (
        "{#if a}{:else}{:else}{/if}\n",
        std::format!("{tag} {tag} {tag} {tag}"),
      ),
      (
        "<p>{#if a}</p>{/if}\n",
        std::format!("(element p (attrs) {tag}) {tag}"),
      ),
      ("{ #if a}{/if}\n", std::format!("{tag} {tag}")),
    ];
    for (source, markup) in cases {
      std::assert_eq!(
        digest(source),
        std::format!("(component (markup {markup}))"),
        "{source:?}"
      );
    }
  }

  #[test]
  fn a_script_html5ever_ends_elsewhere_than_the_splitter_is_refused_by_name() {
    // Test: in `<script><!--<script></script>{a}</script>`, the splitter stops at the first `</script` and splits
    // `{a}`, while html5ever (in the script's double-escaped state) reads on to the second; the reading refuses it as
    // a component it cannot read, naming the disagreement, and not as a script that failed to parse. A module
    // script, `<script module lang="ts">`, is refused the same way, naming the module script.
    // Justification: the two readers must agree where the script ends, or a brace of the program would be read as
    // markup; the refusal says which, so the fix is aimed at the splitter and not at the printer's program. The
    // module script is read by its own branch, before the instance script, so it needs its own control.
    match super::read_component("<script>\n<!--<script></script>{a}</script>\n\n") {
      std::result::Result::Err(crate::oracle_error::OracleError::Component { reason }) => {
        std::assert!(reason.contains("ends the script elsewhere"), "{reason}")
      }
      other => std::panic!("{other:?}"),
    }
    match super::read_component(
      "<script module lang=\"ts\">\n<!--<script></script>{a}</script>\n\n",
    ) {
      std::result::Result::Err(crate::oracle_error::OracleError::Component { reason }) => {
        std::assert!(
          reason.contains("module script element's text")
            && reason.contains("ends the script elsewhere"),
          "{reason}"
        )
      }
      other => std::panic!("{other:?}"),
    }
  }

  #[test]
  fn a_markup_expression_is_read_in_the_script_language_and_must_be_one_expression() {
    // Test: `f<a>(b)` reads as a generic call (an unsupported expression) in a TypeScript component and as two
    // comparisons in a JavaScript one; `a)(b`, which `(a)(b)` would hide, is refused as a parse failure.
    // Justification: Svelte parses markup in the script's language, so the reader must too, or a printer that wrote
    // TypeScript-ambiguous text into a TypeScript component would pass; and a wrapping that let the text close its
    // own parenthesis would read two expressions as one.
    let ts = digest("<script lang=\"ts\">\n</script>\n{f<a>(b)}\n");
    let js = digest("<script>\n</script>\n{f<a>(b)}\n");
    std::assert!(!ts.contains("(binary gt"), "{ts}");
    std::assert!(
      js.contains("(binary gt (binary lt (name f) (name a)) (name b))"),
      "{js}"
    );
    match super::read_component("{a)(b}\n") {
      std::result::Result::Err(crate::oracle_error::OracleError::Parse { .. }) => {}
      other => std::panic!("{other:?}"),
    }
  }

  #[test]
  fn a_component_tag_and_a_render_tag_read_in_place_among_text_and_elements() {
    // Test: text, a component tag, text, a render tag with an argument, and an element holding a render tag of an
    // optional call then a component tag, read in that order, each tag ending the text run before it; `{@html x}`
    // and a render tag with no space after `@render` read as the Svelte-tag marker.
    // Justification: the positive control of the tag reading: the printer writes a child component only as
    // `<Name />` and a render tag only as `{@render call}`, and a reader that read the first as an element or the
    // second as an expression could not produce these digests; `{@html}` is never a render.
    std::assert_eq!(
      digest("a<Header />b{@render children(c)}<p>{@render d?.()}<Fill_X /></p>\n"),
      "(component (markup (text \"a\") (component-tag Header) (text \"b\") (render (call (name children) (name c))) (element p (attrs) (render (chain (optcall (name d)))) (component-tag Fill_X))))"
    );
    std::assert_eq!(
      digest("{@html x}{@render(y)}\n"),
      "(component (markup (expr (unsupported svelte-tag)) (expr (unsupported svelte-tag))))"
    );
  }
}
