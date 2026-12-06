//! The tag keys of lib.dom.d.ts: one unit struct per tag name a generated tag map declares but `script`, named
//! by `dom-gen/keys.toml` with the suffix `Tag`.
//!
//! A key is the name `createElement` and `querySelector` take (`NAME`); the element it makes is its `TagIn` impl in
//! each tag map that declares it, and the element a lookup finds is its one `TagKey` impl, in the first. `script` has
//! no key (dom-gen's `REFUSED_TAGS`), so no typed member makes or finds a script element.
//!
//! Do not edit: change dom-gen or `dom-gen/keys.toml`, then run `cargo run --locked` in `dom-gen/`.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) TagKey, on the owner's rulings "`TagIn<M>` + first-wins TagKey", "Checked ledger" and "Required-parameter shapes"): NEW, generated.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-2, on the owner's ruling "One reductive landing first"): no key for `script`, so no typed member makes or finds a script element, generated.

/// The `a` tag.
#[derive(Debug, Clone, Copy)]
pub struct ATag;

impl crate::rust::key_seal::KeySeal for ATag {}

impl crate::rust::tag_name::TagName for ATag {
  const NAME: &'static str = "a";
}

/// The `abbr` tag.
#[derive(Debug, Clone, Copy)]
pub struct AbbrTag;

impl crate::rust::key_seal::KeySeal for AbbrTag {}

impl crate::rust::tag_name::TagName for AbbrTag {
  const NAME: &'static str = "abbr";
}

/// The `address` tag.
#[derive(Debug, Clone, Copy)]
pub struct AddressTag;

impl crate::rust::key_seal::KeySeal for AddressTag {}

impl crate::rust::tag_name::TagName for AddressTag {
  const NAME: &'static str = "address";
}

/// The `animate` tag.
#[derive(Debug, Clone, Copy)]
pub struct AnimateTag;

impl crate::rust::key_seal::KeySeal for AnimateTag {}

impl crate::rust::tag_name::TagName for AnimateTag {
  const NAME: &'static str = "animate";
}

/// The `animateMotion` tag.
#[derive(Debug, Clone, Copy)]
pub struct AnimateMotionTag;

impl crate::rust::key_seal::KeySeal for AnimateMotionTag {}

impl crate::rust::tag_name::TagName for AnimateMotionTag {
  const NAME: &'static str = "animateMotion";
}

/// The `animateTransform` tag.
#[derive(Debug, Clone, Copy)]
pub struct AnimateTransformTag;

impl crate::rust::key_seal::KeySeal for AnimateTransformTag {}

impl crate::rust::tag_name::TagName for AnimateTransformTag {
  const NAME: &'static str = "animateTransform";
}

/// The `annotation` tag.
#[derive(Debug, Clone, Copy)]
pub struct AnnotationTag;

impl crate::rust::key_seal::KeySeal for AnnotationTag {}

impl crate::rust::tag_name::TagName for AnnotationTag {
  const NAME: &'static str = "annotation";
}

/// The `annotation-xml` tag.
#[derive(Debug, Clone, Copy)]
pub struct AnnotationXmlTag;

impl crate::rust::key_seal::KeySeal for AnnotationXmlTag {}

impl crate::rust::tag_name::TagName for AnnotationXmlTag {
  const NAME: &'static str = "annotation-xml";
}

/// The `area` tag.
#[derive(Debug, Clone, Copy)]
pub struct AreaTag;

impl crate::rust::key_seal::KeySeal for AreaTag {}

impl crate::rust::tag_name::TagName for AreaTag {
  const NAME: &'static str = "area";
}

/// The `article` tag.
#[derive(Debug, Clone, Copy)]
pub struct ArticleTag;

impl crate::rust::key_seal::KeySeal for ArticleTag {}

impl crate::rust::tag_name::TagName for ArticleTag {
  const NAME: &'static str = "article";
}

/// The `aside` tag.
#[derive(Debug, Clone, Copy)]
pub struct AsideTag;

impl crate::rust::key_seal::KeySeal for AsideTag {}

impl crate::rust::tag_name::TagName for AsideTag {
  const NAME: &'static str = "aside";
}

/// The `audio` tag.
#[derive(Debug, Clone, Copy)]
pub struct AudioTag;

impl crate::rust::key_seal::KeySeal for AudioTag {}

impl crate::rust::tag_name::TagName for AudioTag {
  const NAME: &'static str = "audio";
}

/// The `b` tag.
#[derive(Debug, Clone, Copy)]
pub struct BTag;

impl crate::rust::key_seal::KeySeal for BTag {}

impl crate::rust::tag_name::TagName for BTag {
  const NAME: &'static str = "b";
}

/// The `base` tag.
#[derive(Debug, Clone, Copy)]
pub struct BaseTag;

impl crate::rust::key_seal::KeySeal for BaseTag {}

impl crate::rust::tag_name::TagName for BaseTag {
  const NAME: &'static str = "base";
}

/// The `bdi` tag.
#[derive(Debug, Clone, Copy)]
pub struct BdiTag;

impl crate::rust::key_seal::KeySeal for BdiTag {}

impl crate::rust::tag_name::TagName for BdiTag {
  const NAME: &'static str = "bdi";
}

/// The `bdo` tag.
#[derive(Debug, Clone, Copy)]
pub struct BdoTag;

impl crate::rust::key_seal::KeySeal for BdoTag {}

impl crate::rust::tag_name::TagName for BdoTag {
  const NAME: &'static str = "bdo";
}

/// The `blockquote` tag.
#[derive(Debug, Clone, Copy)]
pub struct BlockQuoteTag;

impl crate::rust::key_seal::KeySeal for BlockQuoteTag {}

impl crate::rust::tag_name::TagName for BlockQuoteTag {
  const NAME: &'static str = "blockquote";
}

/// The `body` tag.
#[derive(Debug, Clone, Copy)]
pub struct BodyTag;

impl crate::rust::key_seal::KeySeal for BodyTag {}

impl crate::rust::tag_name::TagName for BodyTag {
  const NAME: &'static str = "body";
}

/// The `br` tag.
#[derive(Debug, Clone, Copy)]
pub struct BrTag;

impl crate::rust::key_seal::KeySeal for BrTag {}

impl crate::rust::tag_name::TagName for BrTag {
  const NAME: &'static str = "br";
}

/// The `button` tag.
#[derive(Debug, Clone, Copy)]
pub struct ButtonTag;

impl crate::rust::key_seal::KeySeal for ButtonTag {}

impl crate::rust::tag_name::TagName for ButtonTag {
  const NAME: &'static str = "button";
}

/// The `canvas` tag.
#[derive(Debug, Clone, Copy)]
pub struct CanvasTag;

impl crate::rust::key_seal::KeySeal for CanvasTag {}

impl crate::rust::tag_name::TagName for CanvasTag {
  const NAME: &'static str = "canvas";
}

/// The `caption` tag.
#[derive(Debug, Clone, Copy)]
pub struct CaptionTag;

impl crate::rust::key_seal::KeySeal for CaptionTag {}

impl crate::rust::tag_name::TagName for CaptionTag {
  const NAME: &'static str = "caption";
}

/// The `circle` tag.
#[derive(Debug, Clone, Copy)]
pub struct CircleTag;

impl crate::rust::key_seal::KeySeal for CircleTag {}

impl crate::rust::tag_name::TagName for CircleTag {
  const NAME: &'static str = "circle";
}

/// The `cite` tag.
#[derive(Debug, Clone, Copy)]
pub struct CiteTag;

impl crate::rust::key_seal::KeySeal for CiteTag {}

impl crate::rust::tag_name::TagName for CiteTag {
  const NAME: &'static str = "cite";
}

/// The `clipPath` tag.
#[derive(Debug, Clone, Copy)]
pub struct ClipPathTag;

impl crate::rust::key_seal::KeySeal for ClipPathTag {}

impl crate::rust::tag_name::TagName for ClipPathTag {
  const NAME: &'static str = "clipPath";
}

/// The `code` tag.
#[derive(Debug, Clone, Copy)]
pub struct CodeTag;

impl crate::rust::key_seal::KeySeal for CodeTag {}

impl crate::rust::tag_name::TagName for CodeTag {
  const NAME: &'static str = "code";
}

/// The `col` tag.
#[derive(Debug, Clone, Copy)]
pub struct ColTag;

impl crate::rust::key_seal::KeySeal for ColTag {}

impl crate::rust::tag_name::TagName for ColTag {
  const NAME: &'static str = "col";
}

/// The `colgroup` tag.
#[derive(Debug, Clone, Copy)]
pub struct ColGroupTag;

impl crate::rust::key_seal::KeySeal for ColGroupTag {}

impl crate::rust::tag_name::TagName for ColGroupTag {
  const NAME: &'static str = "colgroup";
}

/// The `data` tag.
#[derive(Debug, Clone, Copy)]
pub struct DataTag;

impl crate::rust::key_seal::KeySeal for DataTag {}

impl crate::rust::tag_name::TagName for DataTag {
  const NAME: &'static str = "data";
}

/// The `datalist` tag.
#[derive(Debug, Clone, Copy)]
pub struct DataListTag;

impl crate::rust::key_seal::KeySeal for DataListTag {}

impl crate::rust::tag_name::TagName for DataListTag {
  const NAME: &'static str = "datalist";
}

/// The `dd` tag.
#[derive(Debug, Clone, Copy)]
pub struct DdTag;

impl crate::rust::key_seal::KeySeal for DdTag {}

impl crate::rust::tag_name::TagName for DdTag {
  const NAME: &'static str = "dd";
}

/// The `defs` tag.
#[derive(Debug, Clone, Copy)]
pub struct DefsTag;

impl crate::rust::key_seal::KeySeal for DefsTag {}

impl crate::rust::tag_name::TagName for DefsTag {
  const NAME: &'static str = "defs";
}

/// The `del` tag.
#[derive(Debug, Clone, Copy)]
pub struct DelTag;

impl crate::rust::key_seal::KeySeal for DelTag {}

impl crate::rust::tag_name::TagName for DelTag {
  const NAME: &'static str = "del";
}

/// The `desc` tag.
#[derive(Debug, Clone, Copy)]
pub struct DescTag;

impl crate::rust::key_seal::KeySeal for DescTag {}

impl crate::rust::tag_name::TagName for DescTag {
  const NAME: &'static str = "desc";
}

/// The `details` tag.
#[derive(Debug, Clone, Copy)]
pub struct DetailsTag;

impl crate::rust::key_seal::KeySeal for DetailsTag {}

impl crate::rust::tag_name::TagName for DetailsTag {
  const NAME: &'static str = "details";
}

/// The `dfn` tag.
#[derive(Debug, Clone, Copy)]
pub struct DfnTag;

impl crate::rust::key_seal::KeySeal for DfnTag {}

impl crate::rust::tag_name::TagName for DfnTag {
  const NAME: &'static str = "dfn";
}

/// The `dialog` tag.
#[derive(Debug, Clone, Copy)]
pub struct DialogTag;

impl crate::rust::key_seal::KeySeal for DialogTag {}

impl crate::rust::tag_name::TagName for DialogTag {
  const NAME: &'static str = "dialog";
}

/// The `div` tag.
#[derive(Debug, Clone, Copy)]
pub struct DivTag;

impl crate::rust::key_seal::KeySeal for DivTag {}

impl crate::rust::tag_name::TagName for DivTag {
  const NAME: &'static str = "div";
}

/// The `dl` tag.
#[derive(Debug, Clone, Copy)]
pub struct DlTag;

impl crate::rust::key_seal::KeySeal for DlTag {}

impl crate::rust::tag_name::TagName for DlTag {
  const NAME: &'static str = "dl";
}

/// The `dt` tag.
#[derive(Debug, Clone, Copy)]
pub struct DtTag;

impl crate::rust::key_seal::KeySeal for DtTag {}

impl crate::rust::tag_name::TagName for DtTag {
  const NAME: &'static str = "dt";
}

/// The `ellipse` tag.
#[derive(Debug, Clone, Copy)]
pub struct EllipseTag;

impl crate::rust::key_seal::KeySeal for EllipseTag {}

impl crate::rust::tag_name::TagName for EllipseTag {
  const NAME: &'static str = "ellipse";
}

/// The `em` tag.
#[derive(Debug, Clone, Copy)]
pub struct EmTag;

impl crate::rust::key_seal::KeySeal for EmTag {}

impl crate::rust::tag_name::TagName for EmTag {
  const NAME: &'static str = "em";
}

/// The `embed` tag.
#[derive(Debug, Clone, Copy)]
pub struct EmbedTag;

impl crate::rust::key_seal::KeySeal for EmbedTag {}

impl crate::rust::tag_name::TagName for EmbedTag {
  const NAME: &'static str = "embed";
}

/// The `feBlend` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeBlendTag;

impl crate::rust::key_seal::KeySeal for FeBlendTag {}

impl crate::rust::tag_name::TagName for FeBlendTag {
  const NAME: &'static str = "feBlend";
}

/// The `feColorMatrix` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeColorMatrixTag;

impl crate::rust::key_seal::KeySeal for FeColorMatrixTag {}

impl crate::rust::tag_name::TagName for FeColorMatrixTag {
  const NAME: &'static str = "feColorMatrix";
}

/// The `feComponentTransfer` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeComponentTransferTag;

impl crate::rust::key_seal::KeySeal for FeComponentTransferTag {}

impl crate::rust::tag_name::TagName for FeComponentTransferTag {
  const NAME: &'static str = "feComponentTransfer";
}

/// The `feComposite` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeCompositeTag;

impl crate::rust::key_seal::KeySeal for FeCompositeTag {}

impl crate::rust::tag_name::TagName for FeCompositeTag {
  const NAME: &'static str = "feComposite";
}

/// The `feConvolveMatrix` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeConvolveMatrixTag;

impl crate::rust::key_seal::KeySeal for FeConvolveMatrixTag {}

impl crate::rust::tag_name::TagName for FeConvolveMatrixTag {
  const NAME: &'static str = "feConvolveMatrix";
}

/// The `feDiffuseLighting` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeDiffuseLightingTag;

impl crate::rust::key_seal::KeySeal for FeDiffuseLightingTag {}

impl crate::rust::tag_name::TagName for FeDiffuseLightingTag {
  const NAME: &'static str = "feDiffuseLighting";
}

/// The `feDisplacementMap` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeDisplacementMapTag;

impl crate::rust::key_seal::KeySeal for FeDisplacementMapTag {}

impl crate::rust::tag_name::TagName for FeDisplacementMapTag {
  const NAME: &'static str = "feDisplacementMap";
}

/// The `feDistantLight` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeDistantLightTag;

impl crate::rust::key_seal::KeySeal for FeDistantLightTag {}

impl crate::rust::tag_name::TagName for FeDistantLightTag {
  const NAME: &'static str = "feDistantLight";
}

/// The `feDropShadow` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeDropShadowTag;

impl crate::rust::key_seal::KeySeal for FeDropShadowTag {}

impl crate::rust::tag_name::TagName for FeDropShadowTag {
  const NAME: &'static str = "feDropShadow";
}

/// The `feFlood` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeFloodTag;

impl crate::rust::key_seal::KeySeal for FeFloodTag {}

impl crate::rust::tag_name::TagName for FeFloodTag {
  const NAME: &'static str = "feFlood";
}

/// The `feFuncA` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeFuncATag;

impl crate::rust::key_seal::KeySeal for FeFuncATag {}

impl crate::rust::tag_name::TagName for FeFuncATag {
  const NAME: &'static str = "feFuncA";
}

/// The `feFuncB` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeFuncBTag;

impl crate::rust::key_seal::KeySeal for FeFuncBTag {}

impl crate::rust::tag_name::TagName for FeFuncBTag {
  const NAME: &'static str = "feFuncB";
}

/// The `feFuncG` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeFuncGTag;

impl crate::rust::key_seal::KeySeal for FeFuncGTag {}

impl crate::rust::tag_name::TagName for FeFuncGTag {
  const NAME: &'static str = "feFuncG";
}

/// The `feFuncR` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeFuncRTag;

impl crate::rust::key_seal::KeySeal for FeFuncRTag {}

impl crate::rust::tag_name::TagName for FeFuncRTag {
  const NAME: &'static str = "feFuncR";
}

/// The `feGaussianBlur` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeGaussianBlurTag;

impl crate::rust::key_seal::KeySeal for FeGaussianBlurTag {}

impl crate::rust::tag_name::TagName for FeGaussianBlurTag {
  const NAME: &'static str = "feGaussianBlur";
}

/// The `feImage` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeImageTag;

impl crate::rust::key_seal::KeySeal for FeImageTag {}

impl crate::rust::tag_name::TagName for FeImageTag {
  const NAME: &'static str = "feImage";
}

/// The `feMerge` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeMergeTag;

impl crate::rust::key_seal::KeySeal for FeMergeTag {}

impl crate::rust::tag_name::TagName for FeMergeTag {
  const NAME: &'static str = "feMerge";
}

/// The `feMergeNode` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeMergeNodeTag;

impl crate::rust::key_seal::KeySeal for FeMergeNodeTag {}

impl crate::rust::tag_name::TagName for FeMergeNodeTag {
  const NAME: &'static str = "feMergeNode";
}

/// The `feMorphology` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeMorphologyTag;

impl crate::rust::key_seal::KeySeal for FeMorphologyTag {}

impl crate::rust::tag_name::TagName for FeMorphologyTag {
  const NAME: &'static str = "feMorphology";
}

/// The `feOffset` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeOffsetTag;

impl crate::rust::key_seal::KeySeal for FeOffsetTag {}

impl crate::rust::tag_name::TagName for FeOffsetTag {
  const NAME: &'static str = "feOffset";
}

/// The `fePointLight` tag.
#[derive(Debug, Clone, Copy)]
pub struct FePointLightTag;

impl crate::rust::key_seal::KeySeal for FePointLightTag {}

impl crate::rust::tag_name::TagName for FePointLightTag {
  const NAME: &'static str = "fePointLight";
}

/// The `feSpecularLighting` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeSpecularLightingTag;

impl crate::rust::key_seal::KeySeal for FeSpecularLightingTag {}

impl crate::rust::tag_name::TagName for FeSpecularLightingTag {
  const NAME: &'static str = "feSpecularLighting";
}

/// The `feSpotLight` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeSpotLightTag;

impl crate::rust::key_seal::KeySeal for FeSpotLightTag {}

impl crate::rust::tag_name::TagName for FeSpotLightTag {
  const NAME: &'static str = "feSpotLight";
}

/// The `feTile` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeTileTag;

impl crate::rust::key_seal::KeySeal for FeTileTag {}

impl crate::rust::tag_name::TagName for FeTileTag {
  const NAME: &'static str = "feTile";
}

/// The `feTurbulence` tag.
#[derive(Debug, Clone, Copy)]
pub struct FeTurbulenceTag;

impl crate::rust::key_seal::KeySeal for FeTurbulenceTag {}

impl crate::rust::tag_name::TagName for FeTurbulenceTag {
  const NAME: &'static str = "feTurbulence";
}

/// The `fieldset` tag.
#[derive(Debug, Clone, Copy)]
pub struct FieldSetTag;

impl crate::rust::key_seal::KeySeal for FieldSetTag {}

impl crate::rust::tag_name::TagName for FieldSetTag {
  const NAME: &'static str = "fieldset";
}

/// The `figcaption` tag.
#[derive(Debug, Clone, Copy)]
pub struct FigCaptionTag;

impl crate::rust::key_seal::KeySeal for FigCaptionTag {}

impl crate::rust::tag_name::TagName for FigCaptionTag {
  const NAME: &'static str = "figcaption";
}

/// The `figure` tag.
#[derive(Debug, Clone, Copy)]
pub struct FigureTag;

impl crate::rust::key_seal::KeySeal for FigureTag {}

impl crate::rust::tag_name::TagName for FigureTag {
  const NAME: &'static str = "figure";
}

/// The `filter` tag.
#[derive(Debug, Clone, Copy)]
pub struct FilterTag;

impl crate::rust::key_seal::KeySeal for FilterTag {}

impl crate::rust::tag_name::TagName for FilterTag {
  const NAME: &'static str = "filter";
}

/// The `footer` tag.
#[derive(Debug, Clone, Copy)]
pub struct FooterTag;

impl crate::rust::key_seal::KeySeal for FooterTag {}

impl crate::rust::tag_name::TagName for FooterTag {
  const NAME: &'static str = "footer";
}

/// The `foreignObject` tag.
#[derive(Debug, Clone, Copy)]
pub struct ForeignObjectTag;

impl crate::rust::key_seal::KeySeal for ForeignObjectTag {}

impl crate::rust::tag_name::TagName for ForeignObjectTag {
  const NAME: &'static str = "foreignObject";
}

/// The `form` tag.
#[derive(Debug, Clone, Copy)]
pub struct FormTag;

impl crate::rust::key_seal::KeySeal for FormTag {}

impl crate::rust::tag_name::TagName for FormTag {
  const NAME: &'static str = "form";
}

/// The `g` tag.
#[derive(Debug, Clone, Copy)]
pub struct GTag;

impl crate::rust::key_seal::KeySeal for GTag {}

impl crate::rust::tag_name::TagName for GTag {
  const NAME: &'static str = "g";
}

/// The `h1` tag.
#[derive(Debug, Clone, Copy)]
pub struct H1Tag;

impl crate::rust::key_seal::KeySeal for H1Tag {}

impl crate::rust::tag_name::TagName for H1Tag {
  const NAME: &'static str = "h1";
}

/// The `h2` tag.
#[derive(Debug, Clone, Copy)]
pub struct H2Tag;

impl crate::rust::key_seal::KeySeal for H2Tag {}

impl crate::rust::tag_name::TagName for H2Tag {
  const NAME: &'static str = "h2";
}

/// The `h3` tag.
#[derive(Debug, Clone, Copy)]
pub struct H3Tag;

impl crate::rust::key_seal::KeySeal for H3Tag {}

impl crate::rust::tag_name::TagName for H3Tag {
  const NAME: &'static str = "h3";
}

/// The `h4` tag.
#[derive(Debug, Clone, Copy)]
pub struct H4Tag;

impl crate::rust::key_seal::KeySeal for H4Tag {}

impl crate::rust::tag_name::TagName for H4Tag {
  const NAME: &'static str = "h4";
}

/// The `h5` tag.
#[derive(Debug, Clone, Copy)]
pub struct H5Tag;

impl crate::rust::key_seal::KeySeal for H5Tag {}

impl crate::rust::tag_name::TagName for H5Tag {
  const NAME: &'static str = "h5";
}

/// The `h6` tag.
#[derive(Debug, Clone, Copy)]
pub struct H6Tag;

impl crate::rust::key_seal::KeySeal for H6Tag {}

impl crate::rust::tag_name::TagName for H6Tag {
  const NAME: &'static str = "h6";
}

/// The `head` tag.
#[derive(Debug, Clone, Copy)]
pub struct HeadTag;

impl crate::rust::key_seal::KeySeal for HeadTag {}

impl crate::rust::tag_name::TagName for HeadTag {
  const NAME: &'static str = "head";
}

/// The `header` tag.
#[derive(Debug, Clone, Copy)]
pub struct HeaderTag;

impl crate::rust::key_seal::KeySeal for HeaderTag {}

impl crate::rust::tag_name::TagName for HeaderTag {
  const NAME: &'static str = "header";
}

/// The `hgroup` tag.
#[derive(Debug, Clone, Copy)]
pub struct HGroupTag;

impl crate::rust::key_seal::KeySeal for HGroupTag {}

impl crate::rust::tag_name::TagName for HGroupTag {
  const NAME: &'static str = "hgroup";
}

/// The `hr` tag.
#[derive(Debug, Clone, Copy)]
pub struct HrTag;

impl crate::rust::key_seal::KeySeal for HrTag {}

impl crate::rust::tag_name::TagName for HrTag {
  const NAME: &'static str = "hr";
}

/// The `html` tag.
#[derive(Debug, Clone, Copy)]
pub struct HtmlTag;

impl crate::rust::key_seal::KeySeal for HtmlTag {}

impl crate::rust::tag_name::TagName for HtmlTag {
  const NAME: &'static str = "html";
}

/// The `i` tag.
#[derive(Debug, Clone, Copy)]
pub struct ITag;

impl crate::rust::key_seal::KeySeal for ITag {}

impl crate::rust::tag_name::TagName for ITag {
  const NAME: &'static str = "i";
}

/// The `iframe` tag.
#[derive(Debug, Clone, Copy)]
pub struct IFrameTag;

impl crate::rust::key_seal::KeySeal for IFrameTag {}

impl crate::rust::tag_name::TagName for IFrameTag {
  const NAME: &'static str = "iframe";
}

/// The `image` tag.
#[derive(Debug, Clone, Copy)]
pub struct ImageTag;

impl crate::rust::key_seal::KeySeal for ImageTag {}

impl crate::rust::tag_name::TagName for ImageTag {
  const NAME: &'static str = "image";
}

/// The `img` tag.
#[derive(Debug, Clone, Copy)]
pub struct ImgTag;

impl crate::rust::key_seal::KeySeal for ImgTag {}

impl crate::rust::tag_name::TagName for ImgTag {
  const NAME: &'static str = "img";
}

/// The `input` tag.
#[derive(Debug, Clone, Copy)]
pub struct InputTag;

impl crate::rust::key_seal::KeySeal for InputTag {}

impl crate::rust::tag_name::TagName for InputTag {
  const NAME: &'static str = "input";
}

/// The `ins` tag.
#[derive(Debug, Clone, Copy)]
pub struct InsTag;

impl crate::rust::key_seal::KeySeal for InsTag {}

impl crate::rust::tag_name::TagName for InsTag {
  const NAME: &'static str = "ins";
}

/// The `kbd` tag.
#[derive(Debug, Clone, Copy)]
pub struct KbdTag;

impl crate::rust::key_seal::KeySeal for KbdTag {}

impl crate::rust::tag_name::TagName for KbdTag {
  const NAME: &'static str = "kbd";
}

/// The `label` tag.
#[derive(Debug, Clone, Copy)]
pub struct LabelTag;

impl crate::rust::key_seal::KeySeal for LabelTag {}

impl crate::rust::tag_name::TagName for LabelTag {
  const NAME: &'static str = "label";
}

/// The `legend` tag.
#[derive(Debug, Clone, Copy)]
pub struct LegendTag;

impl crate::rust::key_seal::KeySeal for LegendTag {}

impl crate::rust::tag_name::TagName for LegendTag {
  const NAME: &'static str = "legend";
}

/// The `li` tag.
#[derive(Debug, Clone, Copy)]
pub struct LiTag;

impl crate::rust::key_seal::KeySeal for LiTag {}

impl crate::rust::tag_name::TagName for LiTag {
  const NAME: &'static str = "li";
}

/// The `line` tag.
#[derive(Debug, Clone, Copy)]
pub struct LineTag;

impl crate::rust::key_seal::KeySeal for LineTag {}

impl crate::rust::tag_name::TagName for LineTag {
  const NAME: &'static str = "line";
}

/// The `linearGradient` tag.
#[derive(Debug, Clone, Copy)]
pub struct LinearGradientTag;

impl crate::rust::key_seal::KeySeal for LinearGradientTag {}

impl crate::rust::tag_name::TagName for LinearGradientTag {
  const NAME: &'static str = "linearGradient";
}

/// The `link` tag.
#[derive(Debug, Clone, Copy)]
pub struct LinkTag;

impl crate::rust::key_seal::KeySeal for LinkTag {}

impl crate::rust::tag_name::TagName for LinkTag {
  const NAME: &'static str = "link";
}

/// The `maction` tag.
#[derive(Debug, Clone, Copy)]
pub struct MActionTag;

impl crate::rust::key_seal::KeySeal for MActionTag {}

impl crate::rust::tag_name::TagName for MActionTag {
  const NAME: &'static str = "maction";
}

/// The `main` tag.
#[derive(Debug, Clone, Copy)]
pub struct MainTag;

impl crate::rust::key_seal::KeySeal for MainTag {}

impl crate::rust::tag_name::TagName for MainTag {
  const NAME: &'static str = "main";
}

/// The `map` tag.
#[derive(Debug, Clone, Copy)]
pub struct MapTag;

impl crate::rust::key_seal::KeySeal for MapTag {}

impl crate::rust::tag_name::TagName for MapTag {
  const NAME: &'static str = "map";
}

/// The `mark` tag.
#[derive(Debug, Clone, Copy)]
pub struct MarkTag;

impl crate::rust::key_seal::KeySeal for MarkTag {}

impl crate::rust::tag_name::TagName for MarkTag {
  const NAME: &'static str = "mark";
}

/// The `marker` tag.
#[derive(Debug, Clone, Copy)]
pub struct MarkerTag;

impl crate::rust::key_seal::KeySeal for MarkerTag {}

impl crate::rust::tag_name::TagName for MarkerTag {
  const NAME: &'static str = "marker";
}

/// The `mask` tag.
#[derive(Debug, Clone, Copy)]
pub struct MaskTag;

impl crate::rust::key_seal::KeySeal for MaskTag {}

impl crate::rust::tag_name::TagName for MaskTag {
  const NAME: &'static str = "mask";
}

/// The `math` tag.
#[derive(Debug, Clone, Copy)]
pub struct MathTag;

impl crate::rust::key_seal::KeySeal for MathTag {}

impl crate::rust::tag_name::TagName for MathTag {
  const NAME: &'static str = "math";
}

/// The `menu` tag.
#[derive(Debug, Clone, Copy)]
pub struct MenuTag;

impl crate::rust::key_seal::KeySeal for MenuTag {}

impl crate::rust::tag_name::TagName for MenuTag {
  const NAME: &'static str = "menu";
}

/// The `merror` tag.
#[derive(Debug, Clone, Copy)]
pub struct MErrorTag;

impl crate::rust::key_seal::KeySeal for MErrorTag {}

impl crate::rust::tag_name::TagName for MErrorTag {
  const NAME: &'static str = "merror";
}

/// The `meta` tag.
#[derive(Debug, Clone, Copy)]
pub struct MetaTag;

impl crate::rust::key_seal::KeySeal for MetaTag {}

impl crate::rust::tag_name::TagName for MetaTag {
  const NAME: &'static str = "meta";
}

/// The `metadata` tag.
#[derive(Debug, Clone, Copy)]
pub struct MetadataTag;

impl crate::rust::key_seal::KeySeal for MetadataTag {}

impl crate::rust::tag_name::TagName for MetadataTag {
  const NAME: &'static str = "metadata";
}

/// The `meter` tag.
#[derive(Debug, Clone, Copy)]
pub struct MeterTag;

impl crate::rust::key_seal::KeySeal for MeterTag {}

impl crate::rust::tag_name::TagName for MeterTag {
  const NAME: &'static str = "meter";
}

/// The `mfrac` tag.
#[derive(Debug, Clone, Copy)]
pub struct MFracTag;

impl crate::rust::key_seal::KeySeal for MFracTag {}

impl crate::rust::tag_name::TagName for MFracTag {
  const NAME: &'static str = "mfrac";
}

/// The `mi` tag.
#[derive(Debug, Clone, Copy)]
pub struct MiTag;

impl crate::rust::key_seal::KeySeal for MiTag {}

impl crate::rust::tag_name::TagName for MiTag {
  const NAME: &'static str = "mi";
}

/// The `mmultiscripts` tag.
#[derive(Debug, Clone, Copy)]
pub struct MMultiscriptsTag;

impl crate::rust::key_seal::KeySeal for MMultiscriptsTag {}

impl crate::rust::tag_name::TagName for MMultiscriptsTag {
  const NAME: &'static str = "mmultiscripts";
}

/// The `mn` tag.
#[derive(Debug, Clone, Copy)]
pub struct MnTag;

impl crate::rust::key_seal::KeySeal for MnTag {}

impl crate::rust::tag_name::TagName for MnTag {
  const NAME: &'static str = "mn";
}

/// The `mo` tag.
#[derive(Debug, Clone, Copy)]
pub struct MoTag;

impl crate::rust::key_seal::KeySeal for MoTag {}

impl crate::rust::tag_name::TagName for MoTag {
  const NAME: &'static str = "mo";
}

/// The `mover` tag.
#[derive(Debug, Clone, Copy)]
pub struct MOverTag;

impl crate::rust::key_seal::KeySeal for MOverTag {}

impl crate::rust::tag_name::TagName for MOverTag {
  const NAME: &'static str = "mover";
}

/// The `mpadded` tag.
#[derive(Debug, Clone, Copy)]
pub struct MPaddedTag;

impl crate::rust::key_seal::KeySeal for MPaddedTag {}

impl crate::rust::tag_name::TagName for MPaddedTag {
  const NAME: &'static str = "mpadded";
}

/// The `mpath` tag.
#[derive(Debug, Clone, Copy)]
pub struct MPathTag;

impl crate::rust::key_seal::KeySeal for MPathTag {}

impl crate::rust::tag_name::TagName for MPathTag {
  const NAME: &'static str = "mpath";
}

/// The `mphantom` tag.
#[derive(Debug, Clone, Copy)]
pub struct MPhantomTag;

impl crate::rust::key_seal::KeySeal for MPhantomTag {}

impl crate::rust::tag_name::TagName for MPhantomTag {
  const NAME: &'static str = "mphantom";
}

/// The `mprescripts` tag.
#[derive(Debug, Clone, Copy)]
pub struct MPrescriptsTag;

impl crate::rust::key_seal::KeySeal for MPrescriptsTag {}

impl crate::rust::tag_name::TagName for MPrescriptsTag {
  const NAME: &'static str = "mprescripts";
}

/// The `mroot` tag.
#[derive(Debug, Clone, Copy)]
pub struct MRootTag;

impl crate::rust::key_seal::KeySeal for MRootTag {}

impl crate::rust::tag_name::TagName for MRootTag {
  const NAME: &'static str = "mroot";
}

/// The `mrow` tag.
#[derive(Debug, Clone, Copy)]
pub struct MRowTag;

impl crate::rust::key_seal::KeySeal for MRowTag {}

impl crate::rust::tag_name::TagName for MRowTag {
  const NAME: &'static str = "mrow";
}

/// The `ms` tag.
#[derive(Debug, Clone, Copy)]
pub struct MsTag;

impl crate::rust::key_seal::KeySeal for MsTag {}

impl crate::rust::tag_name::TagName for MsTag {
  const NAME: &'static str = "ms";
}

/// The `mspace` tag.
#[derive(Debug, Clone, Copy)]
pub struct MSpaceTag;

impl crate::rust::key_seal::KeySeal for MSpaceTag {}

impl crate::rust::tag_name::TagName for MSpaceTag {
  const NAME: &'static str = "mspace";
}

/// The `msqrt` tag.
#[derive(Debug, Clone, Copy)]
pub struct MSqrtTag;

impl crate::rust::key_seal::KeySeal for MSqrtTag {}

impl crate::rust::tag_name::TagName for MSqrtTag {
  const NAME: &'static str = "msqrt";
}

/// The `mstyle` tag.
#[derive(Debug, Clone, Copy)]
pub struct MStyleTag;

impl crate::rust::key_seal::KeySeal for MStyleTag {}

impl crate::rust::tag_name::TagName for MStyleTag {
  const NAME: &'static str = "mstyle";
}

/// The `msub` tag.
#[derive(Debug, Clone, Copy)]
pub struct MSubTag;

impl crate::rust::key_seal::KeySeal for MSubTag {}

impl crate::rust::tag_name::TagName for MSubTag {
  const NAME: &'static str = "msub";
}

/// The `msubsup` tag.
#[derive(Debug, Clone, Copy)]
pub struct MSubSupTag;

impl crate::rust::key_seal::KeySeal for MSubSupTag {}

impl crate::rust::tag_name::TagName for MSubSupTag {
  const NAME: &'static str = "msubsup";
}

/// The `msup` tag.
#[derive(Debug, Clone, Copy)]
pub struct MSupTag;

impl crate::rust::key_seal::KeySeal for MSupTag {}

impl crate::rust::tag_name::TagName for MSupTag {
  const NAME: &'static str = "msup";
}

/// The `mtable` tag.
#[derive(Debug, Clone, Copy)]
pub struct MTableTag;

impl crate::rust::key_seal::KeySeal for MTableTag {}

impl crate::rust::tag_name::TagName for MTableTag {
  const NAME: &'static str = "mtable";
}

/// The `mtd` tag.
#[derive(Debug, Clone, Copy)]
pub struct MTdTag;

impl crate::rust::key_seal::KeySeal for MTdTag {}

impl crate::rust::tag_name::TagName for MTdTag {
  const NAME: &'static str = "mtd";
}

/// The `mtext` tag.
#[derive(Debug, Clone, Copy)]
pub struct MTextTag;

impl crate::rust::key_seal::KeySeal for MTextTag {}

impl crate::rust::tag_name::TagName for MTextTag {
  const NAME: &'static str = "mtext";
}

/// The `mtr` tag.
#[derive(Debug, Clone, Copy)]
pub struct MTrTag;

impl crate::rust::key_seal::KeySeal for MTrTag {}

impl crate::rust::tag_name::TagName for MTrTag {
  const NAME: &'static str = "mtr";
}

/// The `munder` tag.
#[derive(Debug, Clone, Copy)]
pub struct MUnderTag;

impl crate::rust::key_seal::KeySeal for MUnderTag {}

impl crate::rust::tag_name::TagName for MUnderTag {
  const NAME: &'static str = "munder";
}

/// The `munderover` tag.
#[derive(Debug, Clone, Copy)]
pub struct MUnderOverTag;

impl crate::rust::key_seal::KeySeal for MUnderOverTag {}

impl crate::rust::tag_name::TagName for MUnderOverTag {
  const NAME: &'static str = "munderover";
}

/// The `nav` tag.
#[derive(Debug, Clone, Copy)]
pub struct NavTag;

impl crate::rust::key_seal::KeySeal for NavTag {}

impl crate::rust::tag_name::TagName for NavTag {
  const NAME: &'static str = "nav";
}

/// The `noscript` tag.
#[derive(Debug, Clone, Copy)]
pub struct NoScriptTag;

impl crate::rust::key_seal::KeySeal for NoScriptTag {}

impl crate::rust::tag_name::TagName for NoScriptTag {
  const NAME: &'static str = "noscript";
}

/// The `object` tag.
#[derive(Debug, Clone, Copy)]
pub struct ObjectTag;

impl crate::rust::key_seal::KeySeal for ObjectTag {}

impl crate::rust::tag_name::TagName for ObjectTag {
  const NAME: &'static str = "object";
}

/// The `ol` tag.
#[derive(Debug, Clone, Copy)]
pub struct OlTag;

impl crate::rust::key_seal::KeySeal for OlTag {}

impl crate::rust::tag_name::TagName for OlTag {
  const NAME: &'static str = "ol";
}

/// The `optgroup` tag.
#[derive(Debug, Clone, Copy)]
pub struct OptGroupTag;

impl crate::rust::key_seal::KeySeal for OptGroupTag {}

impl crate::rust::tag_name::TagName for OptGroupTag {
  const NAME: &'static str = "optgroup";
}

/// The `option` tag.
#[derive(Debug, Clone, Copy)]
pub struct OptionTag;

impl crate::rust::key_seal::KeySeal for OptionTag {}

impl crate::rust::tag_name::TagName for OptionTag {
  const NAME: &'static str = "option";
}

/// The `output` tag.
#[derive(Debug, Clone, Copy)]
pub struct OutputTag;

impl crate::rust::key_seal::KeySeal for OutputTag {}

impl crate::rust::tag_name::TagName for OutputTag {
  const NAME: &'static str = "output";
}

/// The `p` tag.
#[derive(Debug, Clone, Copy)]
pub struct PTag;

impl crate::rust::key_seal::KeySeal for PTag {}

impl crate::rust::tag_name::TagName for PTag {
  const NAME: &'static str = "p";
}

/// The `path` tag.
#[derive(Debug, Clone, Copy)]
pub struct PathTag;

impl crate::rust::key_seal::KeySeal for PathTag {}

impl crate::rust::tag_name::TagName for PathTag {
  const NAME: &'static str = "path";
}

/// The `pattern` tag.
#[derive(Debug, Clone, Copy)]
pub struct PatternTag;

impl crate::rust::key_seal::KeySeal for PatternTag {}

impl crate::rust::tag_name::TagName for PatternTag {
  const NAME: &'static str = "pattern";
}

/// The `picture` tag.
#[derive(Debug, Clone, Copy)]
pub struct PictureTag;

impl crate::rust::key_seal::KeySeal for PictureTag {}

impl crate::rust::tag_name::TagName for PictureTag {
  const NAME: &'static str = "picture";
}

/// The `polygon` tag.
#[derive(Debug, Clone, Copy)]
pub struct PolygonTag;

impl crate::rust::key_seal::KeySeal for PolygonTag {}

impl crate::rust::tag_name::TagName for PolygonTag {
  const NAME: &'static str = "polygon";
}

/// The `polyline` tag.
#[derive(Debug, Clone, Copy)]
pub struct PolylineTag;

impl crate::rust::key_seal::KeySeal for PolylineTag {}

impl crate::rust::tag_name::TagName for PolylineTag {
  const NAME: &'static str = "polyline";
}

/// The `pre` tag.
#[derive(Debug, Clone, Copy)]
pub struct PreTag;

impl crate::rust::key_seal::KeySeal for PreTag {}

impl crate::rust::tag_name::TagName for PreTag {
  const NAME: &'static str = "pre";
}

/// The `progress` tag.
#[derive(Debug, Clone, Copy)]
pub struct ProgressTag;

impl crate::rust::key_seal::KeySeal for ProgressTag {}

impl crate::rust::tag_name::TagName for ProgressTag {
  const NAME: &'static str = "progress";
}

/// The `q` tag.
#[derive(Debug, Clone, Copy)]
pub struct QTag;

impl crate::rust::key_seal::KeySeal for QTag {}

impl crate::rust::tag_name::TagName for QTag {
  const NAME: &'static str = "q";
}

/// The `radialGradient` tag.
#[derive(Debug, Clone, Copy)]
pub struct RadialGradientTag;

impl crate::rust::key_seal::KeySeal for RadialGradientTag {}

impl crate::rust::tag_name::TagName for RadialGradientTag {
  const NAME: &'static str = "radialGradient";
}

/// The `rect` tag.
#[derive(Debug, Clone, Copy)]
pub struct RectTag;

impl crate::rust::key_seal::KeySeal for RectTag {}

impl crate::rust::tag_name::TagName for RectTag {
  const NAME: &'static str = "rect";
}

/// The `rp` tag.
#[derive(Debug, Clone, Copy)]
pub struct RpTag;

impl crate::rust::key_seal::KeySeal for RpTag {}

impl crate::rust::tag_name::TagName for RpTag {
  const NAME: &'static str = "rp";
}

/// The `rt` tag.
#[derive(Debug, Clone, Copy)]
pub struct RtTag;

impl crate::rust::key_seal::KeySeal for RtTag {}

impl crate::rust::tag_name::TagName for RtTag {
  const NAME: &'static str = "rt";
}

/// The `ruby` tag.
#[derive(Debug, Clone, Copy)]
pub struct RubyTag;

impl crate::rust::key_seal::KeySeal for RubyTag {}

impl crate::rust::tag_name::TagName for RubyTag {
  const NAME: &'static str = "ruby";
}

/// The `s` tag.
#[derive(Debug, Clone, Copy)]
pub struct STag;

impl crate::rust::key_seal::KeySeal for STag {}

impl crate::rust::tag_name::TagName for STag {
  const NAME: &'static str = "s";
}

/// The `samp` tag.
#[derive(Debug, Clone, Copy)]
pub struct SampTag;

impl crate::rust::key_seal::KeySeal for SampTag {}

impl crate::rust::tag_name::TagName for SampTag {
  const NAME: &'static str = "samp";
}

/// The `search` tag.
#[derive(Debug, Clone, Copy)]
pub struct SearchTag;

impl crate::rust::key_seal::KeySeal for SearchTag {}

impl crate::rust::tag_name::TagName for SearchTag {
  const NAME: &'static str = "search";
}

/// The `section` tag.
#[derive(Debug, Clone, Copy)]
pub struct SectionTag;

impl crate::rust::key_seal::KeySeal for SectionTag {}

impl crate::rust::tag_name::TagName for SectionTag {
  const NAME: &'static str = "section";
}

/// The `select` tag.
#[derive(Debug, Clone, Copy)]
pub struct SelectTag;

impl crate::rust::key_seal::KeySeal for SelectTag {}

impl crate::rust::tag_name::TagName for SelectTag {
  const NAME: &'static str = "select";
}

/// The `semantics` tag.
#[derive(Debug, Clone, Copy)]
pub struct SemanticsTag;

impl crate::rust::key_seal::KeySeal for SemanticsTag {}

impl crate::rust::tag_name::TagName for SemanticsTag {
  const NAME: &'static str = "semantics";
}

/// The `set` tag.
#[derive(Debug, Clone, Copy)]
pub struct SetTag;

impl crate::rust::key_seal::KeySeal for SetTag {}

impl crate::rust::tag_name::TagName for SetTag {
  const NAME: &'static str = "set";
}

/// The `slot` tag.
#[derive(Debug, Clone, Copy)]
pub struct SlotTag;

impl crate::rust::key_seal::KeySeal for SlotTag {}

impl crate::rust::tag_name::TagName for SlotTag {
  const NAME: &'static str = "slot";
}

/// The `small` tag.
#[derive(Debug, Clone, Copy)]
pub struct SmallTag;

impl crate::rust::key_seal::KeySeal for SmallTag {}

impl crate::rust::tag_name::TagName for SmallTag {
  const NAME: &'static str = "small";
}

/// The `source` tag.
#[derive(Debug, Clone, Copy)]
pub struct SourceTag;

impl crate::rust::key_seal::KeySeal for SourceTag {}

impl crate::rust::tag_name::TagName for SourceTag {
  const NAME: &'static str = "source";
}

/// The `span` tag.
#[derive(Debug, Clone, Copy)]
pub struct SpanTag;

impl crate::rust::key_seal::KeySeal for SpanTag {}

impl crate::rust::tag_name::TagName for SpanTag {
  const NAME: &'static str = "span";
}

/// The `stop` tag.
#[derive(Debug, Clone, Copy)]
pub struct StopTag;

impl crate::rust::key_seal::KeySeal for StopTag {}

impl crate::rust::tag_name::TagName for StopTag {
  const NAME: &'static str = "stop";
}

/// The `strong` tag.
#[derive(Debug, Clone, Copy)]
pub struct StrongTag;

impl crate::rust::key_seal::KeySeal for StrongTag {}

impl crate::rust::tag_name::TagName for StrongTag {
  const NAME: &'static str = "strong";
}

/// The `style` tag.
#[derive(Debug, Clone, Copy)]
pub struct StyleTag;

impl crate::rust::key_seal::KeySeal for StyleTag {}

impl crate::rust::tag_name::TagName for StyleTag {
  const NAME: &'static str = "style";
}

/// The `sub` tag.
#[derive(Debug, Clone, Copy)]
pub struct SubTag;

impl crate::rust::key_seal::KeySeal for SubTag {}

impl crate::rust::tag_name::TagName for SubTag {
  const NAME: &'static str = "sub";
}

/// The `summary` tag.
#[derive(Debug, Clone, Copy)]
pub struct SummaryTag;

impl crate::rust::key_seal::KeySeal for SummaryTag {}

impl crate::rust::tag_name::TagName for SummaryTag {
  const NAME: &'static str = "summary";
}

/// The `sup` tag.
#[derive(Debug, Clone, Copy)]
pub struct SupTag;

impl crate::rust::key_seal::KeySeal for SupTag {}

impl crate::rust::tag_name::TagName for SupTag {
  const NAME: &'static str = "sup";
}

/// The `svg` tag.
#[derive(Debug, Clone, Copy)]
pub struct SvgTag;

impl crate::rust::key_seal::KeySeal for SvgTag {}

impl crate::rust::tag_name::TagName for SvgTag {
  const NAME: &'static str = "svg";
}

/// The `switch` tag.
#[derive(Debug, Clone, Copy)]
pub struct SwitchTag;

impl crate::rust::key_seal::KeySeal for SwitchTag {}

impl crate::rust::tag_name::TagName for SwitchTag {
  const NAME: &'static str = "switch";
}

/// The `symbol` tag.
#[derive(Debug, Clone, Copy)]
pub struct SymbolTag;

impl crate::rust::key_seal::KeySeal for SymbolTag {}

impl crate::rust::tag_name::TagName for SymbolTag {
  const NAME: &'static str = "symbol";
}

/// The `table` tag.
#[derive(Debug, Clone, Copy)]
pub struct TableTag;

impl crate::rust::key_seal::KeySeal for TableTag {}

impl crate::rust::tag_name::TagName for TableTag {
  const NAME: &'static str = "table";
}

/// The `tbody` tag.
#[derive(Debug, Clone, Copy)]
pub struct TBodyTag;

impl crate::rust::key_seal::KeySeal for TBodyTag {}

impl crate::rust::tag_name::TagName for TBodyTag {
  const NAME: &'static str = "tbody";
}

/// The `td` tag.
#[derive(Debug, Clone, Copy)]
pub struct TdTag;

impl crate::rust::key_seal::KeySeal for TdTag {}

impl crate::rust::tag_name::TagName for TdTag {
  const NAME: &'static str = "td";
}

/// The `template` tag.
#[derive(Debug, Clone, Copy)]
pub struct TemplateTag;

impl crate::rust::key_seal::KeySeal for TemplateTag {}

impl crate::rust::tag_name::TagName for TemplateTag {
  const NAME: &'static str = "template";
}

/// The `text` tag.
#[derive(Debug, Clone, Copy)]
pub struct TextTag;

impl crate::rust::key_seal::KeySeal for TextTag {}

impl crate::rust::tag_name::TagName for TextTag {
  const NAME: &'static str = "text";
}

/// The `textPath` tag.
#[derive(Debug, Clone, Copy)]
pub struct TextPathTag;

impl crate::rust::key_seal::KeySeal for TextPathTag {}

impl crate::rust::tag_name::TagName for TextPathTag {
  const NAME: &'static str = "textPath";
}

/// The `textarea` tag.
#[derive(Debug, Clone, Copy)]
pub struct TextAreaTag;

impl crate::rust::key_seal::KeySeal for TextAreaTag {}

impl crate::rust::tag_name::TagName for TextAreaTag {
  const NAME: &'static str = "textarea";
}

/// The `tfoot` tag.
#[derive(Debug, Clone, Copy)]
pub struct TFootTag;

impl crate::rust::key_seal::KeySeal for TFootTag {}

impl crate::rust::tag_name::TagName for TFootTag {
  const NAME: &'static str = "tfoot";
}

/// The `th` tag.
#[derive(Debug, Clone, Copy)]
pub struct ThTag;

impl crate::rust::key_seal::KeySeal for ThTag {}

impl crate::rust::tag_name::TagName for ThTag {
  const NAME: &'static str = "th";
}

/// The `thead` tag.
#[derive(Debug, Clone, Copy)]
pub struct THeadTag;

impl crate::rust::key_seal::KeySeal for THeadTag {}

impl crate::rust::tag_name::TagName for THeadTag {
  const NAME: &'static str = "thead";
}

/// The `time` tag.
#[derive(Debug, Clone, Copy)]
pub struct TimeTag;

impl crate::rust::key_seal::KeySeal for TimeTag {}

impl crate::rust::tag_name::TagName for TimeTag {
  const NAME: &'static str = "time";
}

/// The `title` tag.
#[derive(Debug, Clone, Copy)]
pub struct TitleTag;

impl crate::rust::key_seal::KeySeal for TitleTag {}

impl crate::rust::tag_name::TagName for TitleTag {
  const NAME: &'static str = "title";
}

/// The `tr` tag.
#[derive(Debug, Clone, Copy)]
pub struct TrTag;

impl crate::rust::key_seal::KeySeal for TrTag {}

impl crate::rust::tag_name::TagName for TrTag {
  const NAME: &'static str = "tr";
}

/// The `track` tag.
#[derive(Debug, Clone, Copy)]
pub struct TrackTag;

impl crate::rust::key_seal::KeySeal for TrackTag {}

impl crate::rust::tag_name::TagName for TrackTag {
  const NAME: &'static str = "track";
}

/// The `tspan` tag.
#[derive(Debug, Clone, Copy)]
pub struct TSpanTag;

impl crate::rust::key_seal::KeySeal for TSpanTag {}

impl crate::rust::tag_name::TagName for TSpanTag {
  const NAME: &'static str = "tspan";
}

/// The `u` tag.
#[derive(Debug, Clone, Copy)]
pub struct UTag;

impl crate::rust::key_seal::KeySeal for UTag {}

impl crate::rust::tag_name::TagName for UTag {
  const NAME: &'static str = "u";
}

/// The `ul` tag.
#[derive(Debug, Clone, Copy)]
pub struct UlTag;

impl crate::rust::key_seal::KeySeal for UlTag {}

impl crate::rust::tag_name::TagName for UlTag {
  const NAME: &'static str = "ul";
}

/// The `use` tag.
#[derive(Debug, Clone, Copy)]
pub struct UseTag;

impl crate::rust::key_seal::KeySeal for UseTag {}

impl crate::rust::tag_name::TagName for UseTag {
  const NAME: &'static str = "use";
}

/// The `var` tag.
#[derive(Debug, Clone, Copy)]
pub struct VarTag;

impl crate::rust::key_seal::KeySeal for VarTag {}

impl crate::rust::tag_name::TagName for VarTag {
  const NAME: &'static str = "var";
}

/// The `video` tag.
#[derive(Debug, Clone, Copy)]
pub struct VideoTag;

impl crate::rust::key_seal::KeySeal for VideoTag {}

impl crate::rust::tag_name::TagName for VideoTag {
  const NAME: &'static str = "video";
}

/// The `view` tag.
#[derive(Debug, Clone, Copy)]
pub struct ViewTag;

impl crate::rust::key_seal::KeySeal for ViewTag {}

impl crate::rust::tag_name::TagName for ViewTag {
  const NAME: &'static str = "view";
}

/// The `wbr` tag.
#[derive(Debug, Clone, Copy)]
pub struct WbrTag;

impl crate::rust::key_seal::KeySeal for WbrTag {}

impl crate::rust::tag_name::TagName for WbrTag {
  const NAME: &'static str = "wbr";
}
