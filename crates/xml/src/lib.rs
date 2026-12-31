//! Compatibility facade for Ánima's historical XML tree API.
//!
//! Parsing is owned by the shared `nodalia-xml` crate. This layer preserves Ánima's public
//! element shape and mixed-content representation for its XFL and SVG document adapters.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

use std::borrow::Cow;
use std::collections::HashMap;

/// Largest document read (bytes).
pub const MAX_INPUT: usize = 256 * 1024 * 1024;
const MAX_DEPTH: usize = 256;
const MAX_ELEMENTS: usize = 4_000_000;

#[derive(Debug, Default, Clone)]
pub struct Element {
    pub name: String,
    pub attrs: HashMap<String, String>,
    pub children: Vec<Element>,
    /// The element's direct character data with references resolved.
    pub text: String,
}

impl nodalia_xfl::shape::XflElement for Element {
    type Elements<'a> = std::slice::Iter<'a, Element>;

    fn local_name(&self) -> &str {
        self.name.rsplit(':').next().unwrap_or(&self.name)
    }

    fn attr(&self, name: &str) -> Option<&str> {
        Element::attr(self, name)
    }

    fn elements(&self) -> Self::Elements<'_> {
        self.children.iter()
    }

    fn text_content(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.text)
    }
}

impl Element {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.get(name).map(String::as_str)
    }
    pub fn f32(&self, name: &str) -> Option<f32> {
        self.attr(name).and_then(|v| v.trim().parse::<f32>().ok()).filter(|v| v.is_finite())
    }
    pub fn u32(&self, name: &str) -> Option<u32> {
        self.attr(name).and_then(|v| v.trim().parse::<u32>().ok())
    }
    pub fn bool(&self, name: &str) -> Option<bool> {
        self.attr(name).map(|v| v.trim() == "true")
    }
    /// The first child named `name`.
    pub fn child(&self, name: &str) -> Option<&Element> {
        self.children.iter().find(|c| c.name == name)
    }
    /// Children of the first child named `name` (XFL wraps lists: `<layers><DOMLayer/>…`).
    pub fn list(&self, name: &str) -> &[Element] {
        self.child(name).map_or(&[], |c| c.children.as_slice())
    }
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum XmlError {
    #[error("the XML is too large")]
    TooLarge,
    #[error("the XML is nested too deeply")]
    TooDeep,
    #[error("the XML has too many elements")]
    TooMany,
    #[error("malformed XML at byte {0}: {1}")]
    Syntax(usize, &'static str),
}

/// The name of the pseudo-elements that hold character data in mixed content.
pub const TEXT_NODE: &str = "#text";

fn options() -> nodalia_xml::Options<'static> {
    // Use nodalia-xml's documented attribute budgets. Deriving attribute counts from the input
    // byte limit allowed tens of millions of repeated attributes to accumulate before the
    // facade collapsed them into its HashMap, exhausting memory on a small element.
    let default_limits = nodalia_xml::Limits::DEFAULT;
    nodalia_xml::Options {
        strict_end_tags: true,
        unknown_entity: nodalia_xml::UnknownEntity::Literal,
        doctype: nodalia_xml::Doctype::Ignore,
        limits: nodalia_xml::Limits {
            max_input: MAX_INPUT,
            max_depth: MAX_DEPTH + 1,
            max_nodes: MAX_ELEMENTS * 2 + 1,
            max_elements: MAX_ELEMENTS,
            max_attrs: default_limits.max_attrs,
            max_attrs_total: default_limits.max_attrs_total,
        },
        ..nodalia_xml::Options::default()
    }
}

/// Keeps Ánima's historical diagnostics when a shared parser entry point returns a
/// `nodalia-xml` error directly.
pub fn from_nodalia_error(error: nodalia_xml::Error) -> XmlError {
    match error {
        nodalia_xml::Error::TooLarge(_) => XmlError::TooLarge,
        nodalia_xml::Error::TooDeep(_) => XmlError::TooDeep,
        nodalia_xml::Error::TooManyNodes(_)
        | nodalia_xml::Error::TooManyElements(_)
        | nodalia_xml::Error::TooManyAttrs(_)
        | nodalia_xml::Error::TooManyAttrsTotal(_) => XmlError::TooMany,
        nodalia_xml::Error::NoRoot => XmlError::Syntax(0, "no root element"),
        nodalia_xml::Error::Syntax { at, msg } if msg.contains("does not match") => XmlError::Syntax(at, "mismatched end tag"),
        nodalia_xml::Error::Syntax { at, msg } if msg.contains("not closed") => XmlError::Syntax(at, "missing end tag"),
        nodalia_xml::Error::Syntax { at, msg } if msg.contains("without a start tag") => XmlError::Syntax(at, "unexpected end tag"),
        nodalia_xml::Error::Syntax { at, .. } => XmlError::Syntax(at, "invalid XML syntax"),
        nodalia_xml::Error::Encoding(at) => XmlError::Syntax(at, "invalid UTF-8"),
        nodalia_xml::Error::Doctype => XmlError::Syntax(0, "unexpected DOCTYPE"),
        nodalia_xml::Error::UnknownEntity { at, .. } => XmlError::Syntax(at, "unknown entity"),
    }
}

fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

fn charge_item(used: &mut usize) -> Result<(), XmlError> {
    *used = (*used).saturating_add(1);
    if *used > MAX_ELEMENTS { Err(XmlError::TooMany) } else { Ok(()) }
}

fn convert(source: &nodalia_xml::El, used: &mut usize) -> Result<Element, XmlError> {
    charge_item(used)?;
    let children = source.elements().map(|child| convert(child, used)).collect::<Result<Vec<_>, _>>()?;
    let mut text = source.text().into_owned();
    if !children.is_empty() && text.trim().is_empty() {
        text.clear();
    }
    Ok(Element { name: source.name.clone(), attrs: source.attrs.iter().cloned().collect(), children, text })
}

fn convert_owned(source: nodalia_xml::El, mixed: &[&str], local_names: bool, used: &mut usize) -> Result<Element, XmlError> {
    use nodalia_xml::Node;

    charge_item(used)?;
    let nodalia_xml::El { mut name, attrs, children } = source;
    let is_mixed = mixed.contains(&local(&name));
    // XFL strips element prefixes only. Keep the existing string allocation and
    // fold this into the conversion instead of walking the document again.
    if local_names {
        let prefix_len = name.len().saturating_sub(local(&name).len());
        name.drain(..prefix_len);
    }
    let mut element = Element { name, attrs: attrs.into_iter().collect(), ..Element::default() };
    for node in children {
        match node {
            Node::El(child) => element.children.push(convert_owned(child, mixed, local_names, used)?),
            Node::Text(text) | Node::CData(text) if is_mixed => {
                charge_item(used)?;
                element.text.push_str(&text);
                element.children.push(Element { name: TEXT_NODE.to_string(), text, ..Element::default() });
            }
            Node::Text(text) | Node::CData(text) => {
                if element.text.is_empty() {
                    element.text = text;
                } else {
                    element.text.push_str(&text);
                }
            }
            Node::Pi { .. } | Node::Comment(_) => {}
        }
    }
    if !is_mixed && !element.children.is_empty() && element.text.trim().is_empty() {
        element.text.clear();
    }
    Ok(element)
}

/// Converts the shared XML tree into Ánima's compatibility tree without reparsing bytes.
pub fn from_nodalia_xml(source: &nodalia_xml::El) -> Result<Element, XmlError> {
    let mut used = 0;
    convert(source, &mut used)
}

/// Converts and consumes the shared XML tree without retaining a second copy during conversion.
pub fn from_nodalia_xml_owned(source: nodalia_xml::El) -> Result<Element, XmlError> {
    let mut used = 0;
    convert_owned(source, &[], false, &mut used)
}

/// Converts an owned shared XML tree and drops element-name prefixes for formats whose
/// vocabulary is defined by local element names, such as XFL. Attribute names are preserved.
pub fn from_nodalia_xml_owned_local_names(source: nodalia_xml::El) -> Result<Element, XmlError> {
    let mut used = 0;
    convert_owned(source, &[], true, &mut used)
}

/// Parses a document and returns its root element.
pub fn parse(src: &[u8]) -> Result<Element, XmlError> {
    parse_mixed(src, &[])
}

/// Parses a document whose `mixed` elements keep character stretches among their children.
pub fn parse_mixed(src: &[u8], mixed: &[&str]) -> Result<Element, XmlError> {
    let root = options().parse(src).map_err(from_nodalia_error)?;
    let mut used = 0;
    convert_owned(root, mixed, false, &mut used)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_unknown_entities_ignored_doctypes_and_first_root() {
        let root = parse(b"<!DOCTYPE a [<!ENTITY ignored 'x'>]><a value='&unknown;'>&bad;&amp c</a><other/>").unwrap();
        assert_eq!(root.attr("value"), Some("&unknown;"));
        assert_eq!(root.text, "&bad;&amp c");
    }

    /// A numeric character reference is digits only (XML 1.0 §4.1): a sign makes it text.
    #[test]
    fn numeric_references_with_a_sign_stay_text() {
        let root = parse(b"<a>a&#+65;b&#x+41;c&#-65;d&#65;&#x41;e</a>").unwrap();
        assert_eq!(root.text, "a&#+65;b&#x+41;c&#-65;dAAe");
    }

    #[test]
    fn mixed_text_stays_ordered_and_plain_indentation_stays_dropped() {
        let root = parse_mixed(b"<svg><text>Hello <tspan>big</tspan> world&amp;<!-- c --> more</text><g>\n  <path/>\n</g></svg>", &["text", "tspan"])
            .unwrap();
        let text = &root.children[0];
        let parts: Vec<(&str, &str)> = text.children.iter().map(|child| (child.name.as_str(), child.text.as_str())).collect();
        assert_eq!(parts, [(TEXT_NODE, "Hello "), ("tspan", "big"), (TEXT_NODE, " world& more")]);
        assert_eq!(root.children[1].text, "");
    }

    #[test]
    fn xfl_compatibility_conversion_uses_element_local_names_and_preserves_attributes() {
        let root = nodalia_xml::Options::default()
            .parse(b"<x:DOMDocument xmlns:x='urn:xfl' x:version='1'><x:timelines><x:DOMTimeline/></x:timelines></x:DOMDocument>")
            .unwrap();
        let root = from_nodalia_xml_owned_local_names(root).unwrap();
        assert_eq!(root.name, "DOMDocument");
        assert_eq!(root.attr("x:version"), Some("1"));
        assert_eq!(root.list("timelines")[0].name, "DOMTimeline");
    }

    #[test]
    fn owned_xfl_keeps_the_name_attribute_and_plain_text_buffers() {
        let root = options().parse("<é:label x:id='abc'>文字</é:label>".as_bytes()).unwrap();
        let name_ptr = root.name.as_ptr();
        let id_ptr = root.attr("x:id").unwrap().as_ptr();
        let text_ptr = match root.children.first() {
            Some(nodalia_xml::Node::Text(value)) => value.as_ptr(),
            other => panic!("expected text, got {other:?}"),
        };
        let result = from_nodalia_xml_owned_local_names(root).unwrap();
        assert_eq!(result.name, "label");
        assert_eq!(result.name.as_ptr(), name_ptr);
        assert_eq!(result.attr("x:id").unwrap().as_ptr(), id_ptr);
        assert_eq!(result.text, "文字");
        assert_eq!(result.text.as_ptr(), text_ptr);
    }

    #[test]
    fn borrowed_and_owned_adapters_agree_on_text_whitespace_and_duplicates() {
        let source = b"<r k='a' k='b'>x<a/>y<![CDATA[z]]><g> <b/> </g></r>";
        let shared = options().parse(source).unwrap();
        for root in [from_nodalia_xml(&shared).unwrap(), parse(source).unwrap()] {
            assert_eq!(root.attr("k"), Some("b"));
            assert_eq!(root.text, "xyz");
            assert_eq!(root.children.len(), 2);
            assert_eq!(root.child("g").unwrap().text, "");
        }
    }

    #[test]
    fn malformed_nesting_and_old_resource_limits_remain_errors() {
        for malformed in [b"<a><b></a>".as_slice(), b"<a><b/>".as_slice()] {
            assert!(parse(malformed).is_err());
        }
        let deep = format!("{}{}", "<a>".repeat(MAX_DEPTH + 2), "</a>".repeat(MAX_DEPTH + 2));
        assert!(matches!(parse(deep.as_bytes()), Err(XmlError::TooDeep)));
    }

    #[test]
    fn repeated_attributes_cannot_bypass_the_shared_reader_budget() {
        let mut input = String::from("<root");
        for _ in 0..=nodalia_xml::Limits::DEFAULT.max_attrs {
            input.push_str(" x=''");
        }
        input.push_str("/>");
        assert!(matches!(parse(input.as_bytes()), Err(XmlError::TooMany)));
    }

    #[test]
    fn unmatched_end_tag_keeps_its_diagnostic() {
        assert!(matches!(parse(b"</orphan>"), Err(XmlError::Syntax(0, "unexpected end tag"))));
    }

    #[test]
    fn duplicate_attributes_keep_the_historical_last_value() {
        let root = parse(b"<root x='first' x='last'/>").unwrap();
        assert_eq!(root.attr("x"), Some("last"));
    }
}
