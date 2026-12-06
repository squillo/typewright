//! `CONTENT_MODELS`: the pinned content model of every concrete element interface, each with its reason from the HTML,
//! SVG and MathML specifications, which lib.dom.d.ts does not carry (the owner's ruling "Typed content model
//! (Recommended)").
//!
//! dom-gen gives each concrete element marker (an element interface with a global class that no other class extends,
//! `element_models`) a `ContentModel` impl naming the model here. The models are the crate's five kinds:
//! - `TextContent`: children may be text (flow or phrasing content, escapable raw text, `option`, SVG text and
//!   descriptions). The only model the text door and the typed range are on.
//! - `NoContent`: a void element, `template`, or an interface one of whose tags is one.
//! - `ChildrenOnly`: children are elements only (`html`, `head`, tables, lists, `select`, `details`, SVG shapes,
//!   containers, gradients, filter primitives and animation elements).
//! - `RawText`: text that is code or raw text. `script` runs its text and `style` reads it as CSS, in HTML and SVG;
//!   the HTML parser reads the children of `iframe` and `xmp` as raw text and the serializer writes them unescaped,
//!   so text written there becomes markup when the page's HTML is serialized and parsed again (a mutation XSS). `xmp`
//!   and `listing` are `HTMLPreElement`s (lib.dom.d.ts's `HTMLElementDeprecatedTagNameMap`, as the HTML standard has
//!   it). `noembed`, `noframes`, `plaintext` and `noscript` are raw text too, but are `HTMLElement`s, which have no
//!   model.
//! - `Transparent`: the parent's content model, which no type holds (`a`, `ins`, `del`, `map`, `object`, `audio`,
//!   `video`, `canvas`, `slot`, SVG `a`).
//!
//! An interface shared by several tags takes the strictest of them: `HTMLTableColElement` is `NoContent` for `col`,
//! `HTMLPreElement` is `RawText` for `xmp`, `HTMLUnknownElement` is `NoContent` for `bgsound` and `keygen`, and
//! `MathMLElement`, every MathML tag, is `NoContent` for `mspace`, `none` and `mprescripts`.
//!
//! `dom-gen/tests/model.rs` pins every entry and checks the table against the vendored file: each entry names a
//! concrete element interface, and each concrete element interface has an entry, so a new one is reviewed here before
//! it has a model.
//!
//! Revision History
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed content model (Recommended)"): NEW; it replaces the
//!   text door's earlier refusal table, whose six entries are its `RawText` rows.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The content model of each concrete element interface, as (lib name, model, reason), sorted by name.
pub const CONTENT_MODELS: &[(&str, crate::element_model::ElementModel, &str)] = &[
  (
    "HTMLAnchorElement",
    crate::element_model::ElementModel::Transparent,
    "`a`: transparent, so what it may hold is its parent's content model",
  ),
  (
    "HTMLAreaElement",
    crate::element_model::ElementModel::NoContent,
    "`area`: a void element",
  ),
  (
    "HTMLAudioElement",
    crate::element_model::ElementModel::Transparent,
    "`audio`: its fallback content is transparent",
  ),
  (
    "HTMLBRElement",
    crate::element_model::ElementModel::NoContent,
    "`br`: a void element",
  ),
  (
    "HTMLBaseElement",
    crate::element_model::ElementModel::NoContent,
    "`base`: a void element",
  ),
  (
    "HTMLBodyElement",
    crate::element_model::ElementModel::TextContent,
    "`body`: flow content",
  ),
  (
    "HTMLButtonElement",
    crate::element_model::ElementModel::TextContent,
    "`button`: phrasing content",
  ),
  (
    "HTMLCanvasElement",
    crate::element_model::ElementModel::Transparent,
    "`canvas`: its fallback content is transparent",
  ),
  (
    "HTMLDListElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`dl`: `dt` and `dd` groups, optionally each in a `div`, and script-supporting elements",
  ),
  (
    "HTMLDataElement",
    crate::element_model::ElementModel::TextContent,
    "`data`: phrasing content",
  ),
  (
    "HTMLDataListElement",
    crate::element_model::ElementModel::TextContent,
    "`datalist`: phrasing content, or `option` elements",
  ),
  (
    "HTMLDetailsElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`details`: one `summary` element, then flow content; a write of its text would remove the summary",
  ),
  (
    "HTMLDialogElement",
    crate::element_model::ElementModel::TextContent,
    "`dialog`: flow content",
  ),
  (
    "HTMLDirectoryElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`dir`: obsolete, a list like `ul`, whose children are `li` elements",
  ),
  (
    "HTMLDivElement",
    crate::element_model::ElementModel::TextContent,
    "`div`: flow content",
  ),
  (
    "HTMLEmbedElement",
    crate::element_model::ElementModel::NoContent,
    "`embed`: a void element",
  ),
  (
    "HTMLFieldSetElement",
    crate::element_model::ElementModel::TextContent,
    "`fieldset`: an optional `legend`, then flow content",
  ),
  (
    "HTMLFontElement",
    crate::element_model::ElementModel::TextContent,
    "`font`: obsolete; the parser holds it as a formatting element around phrasing content",
  ),
  (
    "HTMLFormElement",
    crate::element_model::ElementModel::TextContent,
    "`form`: flow content",
  ),
  (
    "HTMLFrameElement",
    crate::element_model::ElementModel::NoContent,
    "`frame`: obsolete; the parser treats it as void",
  ),
  (
    "HTMLFrameSetElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`frameset`: obsolete; `frame` and `frameset` elements",
  ),
  (
    "HTMLHRElement",
    crate::element_model::ElementModel::NoContent,
    "`hr`: a void element",
  ),
  (
    "HTMLHeadElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`head`: metadata content, elements only",
  ),
  (
    "HTMLHeadingElement",
    crate::element_model::ElementModel::TextContent,
    "`h1` to `h6`: phrasing content",
  ),
  (
    "HTMLHtmlElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`html`: a `head` element, then a `body` element",
  ),
  (
    "HTMLIFrameElement",
    crate::element_model::ElementModel::RawText,
    "`iframe`: whose children the parser reads as raw text and the serializer writes unescaped, so text written there becomes markup when the page's HTML is serialized and parsed again",
  ),
  (
    "HTMLImageElement",
    crate::element_model::ElementModel::NoContent,
    "`img`: a void element",
  ),
  (
    "HTMLInputElement",
    crate::element_model::ElementModel::NoContent,
    "`input`: a void element",
  ),
  (
    "HTMLLIElement",
    crate::element_model::ElementModel::TextContent,
    "`li`: flow content",
  ),
  (
    "HTMLLabelElement",
    crate::element_model::ElementModel::TextContent,
    "`label`: phrasing content",
  ),
  (
    "HTMLLegendElement",
    crate::element_model::ElementModel::TextContent,
    "`legend`: phrasing content and headings",
  ),
  (
    "HTMLLinkElement",
    crate::element_model::ElementModel::NoContent,
    "`link`: a void element",
  ),
  (
    "HTMLMapElement",
    crate::element_model::ElementModel::Transparent,
    "`map`: transparent",
  ),
  (
    "HTMLMarqueeElement",
    crate::element_model::ElementModel::TextContent,
    "`marquee`: obsolete; its text scrolls as text",
  ),
  (
    "HTMLMenuElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`menu`: `li` and script-supporting elements",
  ),
  (
    "HTMLMetaElement",
    crate::element_model::ElementModel::NoContent,
    "`meta`: a void element",
  ),
  (
    "HTMLMeterElement",
    crate::element_model::ElementModel::TextContent,
    "`meter`: phrasing content",
  ),
  (
    "HTMLModElement",
    crate::element_model::ElementModel::Transparent,
    "`ins` and `del`: transparent",
  ),
  (
    "HTMLOListElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`ol`: `li` and script-supporting elements",
  ),
  (
    "HTMLObjectElement",
    crate::element_model::ElementModel::Transparent,
    "`object`: its fallback content is transparent",
  ),
  (
    "HTMLOptGroupElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`optgroup`: `option` and script-supporting elements",
  ),
  (
    "HTMLOptionElement",
    crate::element_model::ElementModel::TextContent,
    "`option`: text",
  ),
  (
    "HTMLOutputElement",
    crate::element_model::ElementModel::TextContent,
    "`output`: phrasing content",
  ),
  (
    "HTMLParagraphElement",
    crate::element_model::ElementModel::TextContent,
    "`p`: phrasing content",
  ),
  (
    "HTMLParamElement",
    crate::element_model::ElementModel::NoContent,
    "`param`: obsolete, a void element",
  ),
  (
    "HTMLPictureElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`picture`: `source` elements, then one `img`",
  ),
  (
    "HTMLPreElement",
    crate::element_model::ElementModel::RawText,
    "`pre`, `listing` and `xmp`; the strictest is `xmp`, whose children the parser reads as raw text and the serializer writes unescaped, so text written there becomes markup when the page's HTML is serialized and parsed again",
  ),
  (
    "HTMLProgressElement",
    crate::element_model::ElementModel::TextContent,
    "`progress`: phrasing content",
  ),
  (
    "HTMLQuoteElement",
    crate::element_model::ElementModel::TextContent,
    "`q` (phrasing content) and `blockquote` (flow content)",
  ),
  (
    "HTMLScriptElement",
    crate::element_model::ElementModel::RawText,
    "`script`: its text is the script's source, run once the element is connected",
  ),
  (
    "HTMLSelectElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`select`: `option`, `optgroup` and script-supporting elements",
  ),
  (
    "HTMLSlotElement",
    crate::element_model::ElementModel::Transparent,
    "`slot`: transparent",
  ),
  (
    "HTMLSourceElement",
    crate::element_model::ElementModel::NoContent,
    "`source`: a void element",
  ),
  (
    "HTMLSpanElement",
    crate::element_model::ElementModel::TextContent,
    "`span`: phrasing content",
  ),
  (
    "HTMLStyleElement",
    crate::element_model::ElementModel::RawText,
    "`style`: its text is CSS, which can restyle the page and read attribute values out through selectors and `url()`",
  ),
  (
    "HTMLTableCaptionElement",
    crate::element_model::ElementModel::TextContent,
    "`caption`: flow content",
  ),
  (
    "HTMLTableCellElement",
    crate::element_model::ElementModel::TextContent,
    "`td` and `th`: flow content",
  ),
  (
    "HTMLTableColElement",
    crate::element_model::ElementModel::NoContent,
    "`col` (a void element) and `colgroup` (`col` elements); the strictest is `col`",
  ),
  (
    "HTMLTableElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`table`: a caption, column groups, row groups and rows; text there moves out of the table when the page's HTML is parsed again",
  ),
  (
    "HTMLTableRowElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`tr`: `td`, `th` and script-supporting elements",
  ),
  (
    "HTMLTableSectionElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`thead`, `tbody` and `tfoot`: `tr` and script-supporting elements",
  ),
  (
    "HTMLTemplateElement",
    crate::element_model::ElementModel::NoContent,
    "`template`: its own children are nothing; what it holds is its content fragment",
  ),
  (
    "HTMLTextAreaElement",
    crate::element_model::ElementModel::TextContent,
    "`textarea`: escapable raw text, which the serializer escapes",
  ),
  (
    "HTMLTimeElement",
    crate::element_model::ElementModel::TextContent,
    "`time`: phrasing content",
  ),
  (
    "HTMLTitleElement",
    crate::element_model::ElementModel::TextContent,
    "`title`: escapable raw text, which the serializer escapes",
  ),
  (
    "HTMLTrackElement",
    crate::element_model::ElementModel::NoContent,
    "`track`: a void element",
  ),
  (
    "HTMLUListElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`ul`: `li` and script-supporting elements",
  ),
  (
    "HTMLUnknownElement",
    crate::element_model::ElementModel::NoContent,
    "every tag the specification does not define, and `bgsound` and `keygen`, which the parser treats as void; the strictest is a void element",
  ),
  (
    "HTMLVideoElement",
    crate::element_model::ElementModel::Transparent,
    "`video`: its fallback content is transparent",
  ),
  (
    "MathMLElement",
    crate::element_model::ElementModel::NoContent,
    "every MathML tag; the strictest, `mspace`, `none` and `mprescripts`, hold nothing",
  ),
  (
    "SVGAElement",
    crate::element_model::ElementModel::Transparent,
    "SVG `a`: transparent, so what it may hold is its parent's content model",
  ),
  (
    "SVGAnimateElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`animate`: descriptive elements",
  ),
  (
    "SVGAnimateMotionElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`animateMotion`: descriptive elements and one `mpath`",
  ),
  (
    "SVGAnimateTransformElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`animateTransform`: descriptive elements",
  ),
  (
    "SVGCircleElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`circle`, a shape: animation and descriptive elements",
  ),
  (
    "SVGClipPathElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`clipPath`: shapes, `text`, `use`, animation and descriptive elements",
  ),
  (
    "SVGDefsElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`defs`, a container: other SVG elements",
  ),
  (
    "SVGDescElement",
    crate::element_model::ElementModel::TextContent,
    "SVG `desc`: text, never rendered",
  ),
  (
    "SVGEllipseElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`ellipse`, a shape: animation and descriptive elements",
  ),
  (
    "SVGFEBlendElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feBlend`, a filter primitive: animation and descriptive elements",
  ),
  (
    "SVGFEColorMatrixElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feColorMatrix`, a filter primitive: animation and descriptive elements",
  ),
  (
    "SVGFEComponentTransferElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feComponentTransfer`, a filter primitive: transfer functions",
  ),
  (
    "SVGFECompositeElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feComposite`, a filter primitive: animation and descriptive elements",
  ),
  (
    "SVGFEConvolveMatrixElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feConvolveMatrix`, a filter primitive: animation and descriptive elements",
  ),
  (
    "SVGFEDiffuseLightingElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feDiffuseLighting`, a filter primitive: one light source, and descriptive elements",
  ),
  (
    "SVGFEDisplacementMapElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feDisplacementMap`, a filter primitive: animation and descriptive elements",
  ),
  (
    "SVGFEDistantLightElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feDistantLight`, a light source: animation elements",
  ),
  (
    "SVGFEDropShadowElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feDropShadow`, a filter primitive: animation and descriptive elements",
  ),
  (
    "SVGFEFloodElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feFlood`, a filter primitive: animation and descriptive elements",
  ),
  (
    "SVGFEFuncAElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feFuncA`, a transfer function: animation elements",
  ),
  (
    "SVGFEFuncBElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feFuncB`, a transfer function: animation elements",
  ),
  (
    "SVGFEFuncGElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feFuncG`, a transfer function: animation elements",
  ),
  (
    "SVGFEFuncRElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feFuncR`, a transfer function: animation elements",
  ),
  (
    "SVGFEGaussianBlurElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feGaussianBlur`, a filter primitive: animation and descriptive elements",
  ),
  (
    "SVGFEImageElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feImage`, a filter primitive: animation and descriptive elements",
  ),
  (
    "SVGFEMergeElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feMerge`, a filter primitive: `feMergeNode` elements",
  ),
  (
    "SVGFEMergeNodeElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feMergeNode`: animation elements",
  ),
  (
    "SVGFEMorphologyElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feMorphology`, a filter primitive: animation and descriptive elements",
  ),
  (
    "SVGFEOffsetElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feOffset`, a filter primitive: animation and descriptive elements",
  ),
  (
    "SVGFEPointLightElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`fePointLight`, a light source: animation elements",
  ),
  (
    "SVGFESpecularLightingElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feSpecularLighting`, a filter primitive: one light source, and descriptive elements",
  ),
  (
    "SVGFESpotLightElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feSpotLight`, a light source: animation elements",
  ),
  (
    "SVGFETileElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feTile`, a filter primitive: animation and descriptive elements",
  ),
  (
    "SVGFETurbulenceElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`feTurbulence`, a filter primitive: animation and descriptive elements",
  ),
  (
    "SVGFilterElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`filter`: filter primitives and descriptive elements",
  ),
  (
    "SVGForeignObjectElement",
    crate::element_model::ElementModel::TextContent,
    "`foreignObject`: elements of other namespaces or character data, shown as text",
  ),
  (
    "SVGGElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`g`, a container: other SVG elements",
  ),
  (
    "SVGImageElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "SVG `image`: animation and descriptive elements",
  ),
  (
    "SVGLineElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`line`, a shape: animation and descriptive elements",
  ),
  (
    "SVGLinearGradientElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`linearGradient`: `stop`, animation and descriptive elements",
  ),
  (
    "SVGMPathElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`mpath`: descriptive elements",
  ),
  (
    "SVGMarkerElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`marker`, a container: other SVG elements",
  ),
  (
    "SVGMaskElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`mask`, a container: other SVG elements",
  ),
  (
    "SVGMetadataElement",
    crate::element_model::ElementModel::TextContent,
    "SVG `metadata`: text or elements, never rendered",
  ),
  (
    "SVGPathElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`path`, a shape: animation and descriptive elements",
  ),
  (
    "SVGPatternElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`pattern`, a container: other SVG elements",
  ),
  (
    "SVGPolygonElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`polygon`, a shape: animation and descriptive elements",
  ),
  (
    "SVGPolylineElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`polyline`, a shape: animation and descriptive elements",
  ),
  (
    "SVGRadialGradientElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`radialGradient`: `stop`, animation and descriptive elements",
  ),
  (
    "SVGRectElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`rect`, a shape: animation and descriptive elements",
  ),
  (
    "SVGSVGElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`svg`, a container: other SVG elements",
  ),
  (
    "SVGScriptElement",
    crate::element_model::ElementModel::RawText,
    "SVG `script`: its text is the script's source, run once the element is connected",
  ),
  (
    "SVGSetElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`set`: descriptive elements",
  ),
  (
    "SVGStopElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`stop`: animation elements",
  ),
  (
    "SVGStyleElement",
    crate::element_model::ElementModel::RawText,
    "SVG `style`: its text is CSS, which can restyle the page and read attribute values out through selectors and `url()`",
  ),
  (
    "SVGSwitchElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`switch`, a container: other SVG elements",
  ),
  (
    "SVGSymbolElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`symbol`, a container: other SVG elements",
  ),
  (
    "SVGTSpanElement",
    crate::element_model::ElementModel::TextContent,
    "`tspan`: character data and text content elements",
  ),
  (
    "SVGTextElement",
    crate::element_model::ElementModel::TextContent,
    "SVG `text`: character data and text content elements",
  ),
  (
    "SVGTextPathElement",
    crate::element_model::ElementModel::TextContent,
    "`textPath`: character data and text content elements",
  ),
  (
    "SVGTitleElement",
    crate::element_model::ElementModel::TextContent,
    "SVG `title`: text, never rendered",
  ),
  (
    "SVGUseElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "`use`: animation and descriptive elements",
  ),
  (
    "SVGViewElement",
    crate::element_model::ElementModel::ChildrenOnly,
    "SVG `view`: descriptive elements",
  ),
];

#[cfg(test)]
mod tests {
  #[test]
  fn the_table_is_sorted_has_one_entry_per_name_and_a_reason_for_each() {
    // Test: the names are strictly increasing (so none repeats), and every reason names a tag in backticks.
    // Justification: a repeated name would give one marker two impls, and a reason that names no tag is no reason a
    // reviewer can check against the specification.
    std::assert!(
      super::CONTENT_MODELS
        .windows(2)
        .all(|pair| pair[0].0 < pair[1].0)
    );
    std::assert!(
      super::CONTENT_MODELS
        .iter()
        .all(|(_, _, reason)| reason.contains('`'))
    );
  }

  #[test]
  fn the_raw_text_rows_are_the_two_scripts_the_two_style_sheets_and_the_two_raw_text_interfaces() {
    // Test: exactly `HTMLIFrameElement`, `HTMLPreElement`, `HTMLScriptElement`, `HTMLStyleElement`,
    // `SVGScriptElement` and `SVGStyleElement` are `RawText`, each with its reason.
    // Justification: these are the elements whose text runs, is CSS, or becomes markup on a serialize and re-parse;
    // each must keep its model and a reason that says why.
    let raw: std::vec::Vec<(&str, &str)> = super::CONTENT_MODELS
      .iter()
      .filter(|(_, model, _)| *model == crate::element_model::ElementModel::RawText)
      .map(|(name, _, reason)| (*name, *reason))
      .collect();
    std::assert_eq!(
      raw
        .iter()
        .map(|(name, _)| *name)
        .collect::<std::vec::Vec<&str>>(),
      std::vec![
        "HTMLIFrameElement",
        "HTMLPreElement",
        "HTMLScriptElement",
        "HTMLStyleElement",
        "SVGScriptElement",
        "SVGStyleElement",
      ]
    );
    std::assert!(raw[0].1.contains("the serializer writes unescaped"));
    std::assert!(raw[1].1.contains("the strictest is `xmp`"));
    std::assert!(raw[2].1.contains("the script's source"));
    std::assert!(raw[3].1.contains("its text is CSS"));
    std::assert!(raw[4].1.contains("the script's source"));
    std::assert!(raw[5].1.contains("its text is CSS"));
  }
}
