//! A Svelte component for the oracle: its structural digest, computed from the generator's MODEL, and the files the
//! oracle reads.
//!
//! The digest is the model-side half of the component check. The oracle's half (`oracle/src/read_component.rs`)
//! reads the PRINTED file with its own splitter, html5ever and oxc, which is not Svelte's parser; the two must be
//! byte-equal. The grammar is that file's, in the program digest's tokens and quoting (`digest.rs`):
//!
//! ```text
//! COMPONENT := (component [MODULE] [SCRIPT] (markup NODE*))
//! MODULE    := (module ts (program (declare var BIND)))      the Trusted Types declaration, TypeScript only
//! SCRIPT    := (script ts PROGRAM) | (script js PROGRAM)   PROGRAM := (program IMPORT* STMT*), in order
//! IMPORT    := the program digest's (import …) or (import type …); a type import in the ts reading only
//! NODE      := (element TAG (attrs ATTR*) NODE*) | (text STR) | (expr EXPR) | (if BRANCH+ [ELSE])
//!            | (component-tag NAME) | (render EXPR)
//! ATTR      := (attr NAME STR) | (attr-expr NAME EXPR)
//! BRANCH    := (branch EXPR NODE*)   the `{#if}` and each `{:else if}`, in order
//! ELSE      := (else NODE*)
//! ```
//!
//! A block ends the text run before it, and each branch's nodes are a run of their own.
//!
//! The script is `ts` in the TypeScript reading and `js` in the JavaScript one, with types only in the first; markup
//! expressions are always read without types, since the printer writes them in the JavaScript projection.
//! CANONICALISATIONS, because a browser's parse cannot tell the model's forms apart: adjacent text nodes are one
//! text and an empty one is nothing; a URL attribute is an `attr` like any text attribute; a handler is an
//! `attr-expr` named `on` and its event, holding the reference. Names are spelled here, not taken from the model's
//! own `printed_name`, so a printer that misspelled one differs.
//!
//! TRUSTED TYPES (the owner's rulings "Module script, declare var" and "One wrapper per component", 2026-11-18): a
//! component whose script or markup writes a sink has the wrapper's `const` first in its script (a script holding
//! it alone when the component has no statements), and in the TypeScript reading the module script declaring
//! `trustedTypes` before it; both are the program digest's hand-spelled forms (`digest.rs`).
//!
//! `emit` writes `<name>.ts.svelte`, `<name>.js.svelte` and `<name>.svelte-digest` into the corpus directory
//! `corpus::directory` names (the suite's `main.rs` declares this file once, beside `corpus`, whose digest walker it reads).
//!
//! Revision History
//! - 2026-11-18T14:03:00Z @AI(typewright-v1 TW-11 L12, the Svelte oracle): NEW.
//! - 2026-11-18T19:54:06Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's rulings "Module script, declare var" and "One wrapper per component"): a component that writes a sink, in its script or its markup, digests with the wrapper first in its script and, typed, the module script declaring `trustedTypes`.
//! - 2026-11-19T23:16:55Z @AI(typewright-v1, Svelte imports, on the owner's ruling "Typed imports field"): a component's imports, first in its script before the wrapper and the statements, each as the program digest spells a module's import; a type import in the TypeScript reading only. A component with an import has a script in both readings. SCRIPT's grammar gains IMPORT.
//! - 2026-11-19T23:40:58Z @AI(typewright-v1, Svelte blocks for a consumer's Layout-by-route): an `{#if}` block digests as `(if BRANCH+ [ELSE])`; NODE's grammar gains it.
//! - 2026-11-20T02:45:46Z @AI(typewright-v1, Svelte component and render tags for a consumer's Layout-by-route): a component tag digests as `(component-tag NAME)` and a render tag as `(render EXPR)`; NODE's grammar gains both.
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the digest walker is named by its one path in the one suite, `crate::corpus::digest` (it was `crate::digest` while `printer_digest` was a binary of its own that loaded `digest.rs` a second time); no digest changes.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The digest of `component` as the TypeScript projection reads (`typed`) or the JavaScript one reads (`!typed`).
pub fn digest(
  component: &typewright::domain::svelte::component::SvelteComponent,
  typed: bool,
) -> String {
  let mut markup = String::new();
  nodes(&component.markup, &mut markup);
  let mut imports = String::new();
  for import in &component.imports {
    if typed
      || std::matches!(
        import,
        typewright::domain::svelte::script_import::ScriptImport::Value { .. }
      )
    {
      imports.push(' ');
      crate::corpus::digest::item_digest(&import.module_item(), typed, &mut imports);
    }
  }
  let mut script = String::new();
  crate::corpus::digest::stmts(&component.script, typed, &mut script);
  let sinks =
    crate::corpus::digest::holds_sink(&markup) || crate::corpus::digest::holds_sink(&script);
  let mut out = String::from("(component");
  if sinks && typed {
    out.push_str(&std::format!(
      " (module ts (program (declare var {})))",
      crate::corpus::digest::trusted_types_bind()
    ));
  }
  if !component.imports.is_empty() || !component.script.is_empty() || sinks {
    out.push_str(match typed {
      true => " (script ts (program",
      false => " (script js (program",
    });
    out.push_str(&imports);
    if sinks {
      out.push(' ');
      out.push_str(&crate::corpus::digest::trusted_types_prelude(typed));
    }
    out.push_str(&script);
    out.push_str("))");
  }
  out.push_str(" (markup");
  out.push_str(&markup);
  out.push_str("))");
  out
}

/// Writes both projections of `component` and its digests under the corpus directory, as `<name>.ts.svelte`,
/// `<name>.js.svelte` and `<name>.svelte-digest`; returns the two projections' paths.
pub fn emit(
  name: &str,
  component: &typewright::domain::svelte::component::SvelteComponent,
) -> std::io::Result<(std::path::PathBuf, std::path::PathBuf)> {
  if name.is_empty() || name.contains(['.', '/', '\\']) {
    return std::result::Result::Err(std::io::Error::new(
      std::io::ErrorKind::InvalidInput,
      "a corpus name is a plain stem: no dot, no path separator",
    ));
  }
  let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("typewright-corpus");
  std::fs::create_dir_all(&directory)?;
  let typescript = directory.join([name, ".ts.svelte"].concat());
  let javascript = directory.join([name, ".js.svelte"].concat());
  std::fs::write(
    &typescript,
    typewright::domain::svelte::print_component::print_component(
      component,
      typewright::domain::ts_module::projection::Projection::TypeScript,
    ),
  )?;
  std::fs::write(
    &javascript,
    typewright::domain::svelte::print_component::print_component(
      component,
      typewright::domain::ts_module::projection::Projection::JavaScript,
    ),
  )?;
  std::fs::write(
    directory.join([name, ".svelte-digest"].concat()),
    std::format!(
      "ts {}\njs {}\n",
      digest(component, true),
      digest(component, false)
    ),
  )?;
  std::result::Result::Ok((typescript, javascript))
}

/// ` NODE` for each of `list`, adjacent text as one.
fn nodes(list: &[typewright::domain::svelte::node::Node], out: &mut String) {
  let mut run = String::new();
  for node in list {
    match node {
      typewright::domain::svelte::node::Node::Text(text) => run.push_str(text),
      typewright::domain::svelte::node::Node::Expression(value) => {
        flush(&mut run, out);
        out.push_str(" (expr ");
        crate::corpus::digest::expr(value, false, out);
        out.push(')');
      }
      typewright::domain::svelte::node::Node::Element(element) => {
        flush(&mut run, out);
        element_digest(element, out);
      }
      typewright::domain::svelte::node::Node::If(block) => {
        flush(&mut run, out);
        out.push_str(" (if");
        for branch in std::iter::once(&block.first).chain(&block.else_ifs) {
          out.push_str(" (branch ");
          crate::corpus::digest::expr(&branch.condition, false, out);
          nodes(&branch.nodes, out);
          out.push(')');
        }
        if let Some(otherwise) = &block.otherwise {
          out.push_str(" (else");
          nodes(otherwise, out);
          out.push(')');
        }
        out.push(')');
      }
      typewright::domain::svelte::node::Node::Component(component) => {
        flush(&mut run, out);
        out.push_str(" (component-tag ");
        out.push_str(component.name().as_str());
        out.push(')');
      }
      typewright::domain::svelte::node::Node::Render(render) => {
        flush(&mut run, out);
        out.push_str(" (render ");
        crate::corpus::digest::expr(render.call(), false, out);
        out.push(')');
      }
    }
  }
  flush(&mut run, out);
}

/// ` (text STR)` for the run so far, when it is not empty; the run is emptied.
fn flush(run: &mut String, out: &mut String) {
  if run.is_empty() {
    return;
  }
  out.push_str(" (text ");
  out.push_str(&crate::corpus::digest::string(run));
  out.push(')');
  run.clear();
}

/// ` (element TAG (attrs ATTR*) NODE*)`.
fn element_digest(element: &typewright::domain::svelte::element::Element, out: &mut String) {
  out.push_str(" (element ");
  out.push_str(element.tag().as_str());
  out.push_str(" (attrs");
  for attribute in element.attributes() {
    match attribute {
      typewright::domain::svelte::attribute::Attribute::Text { name, value } => {
        text_attribute(name.as_str(), value, out);
      }
      typewright::domain::svelte::attribute::Attribute::Url { name, value } => {
        text_attribute(name.as_str(), value.as_str(), out);
      }
      typewright::domain::svelte::attribute::Attribute::Dynamic { name, value } => {
        expression_attribute(name.as_str(), value, out);
      }
      typewright::domain::svelte::attribute::Attribute::On { event, handler } => {
        expression_attribute(
          &["on", event.as_str()].concat(),
          &typewright::domain::ts_module::expr::Expr::Reference(handler.clone()),
          out,
        );
      }
    }
  }
  out.push(')');
  nodes(element.children(), out);
  out.push(')');
}

/// ` (attr NAME STR)`.
fn text_attribute(name: &str, value: &str, out: &mut String) {
  out.push_str(" (attr ");
  out.push_str(name);
  out.push(' ');
  out.push_str(&crate::corpus::digest::string(value));
  out.push(')');
}

/// ` (attr-expr NAME EXPR)`.
fn expression_attribute(
  name: &str,
  value: &typewright::domain::ts_module::expr::Expr,
  out: &mut String,
) {
  out.push_str(" (attr-expr ");
  out.push_str(name);
  out.push(' ');
  crate::corpus::digest::expr(value, false, out);
  out.push(')');
}
