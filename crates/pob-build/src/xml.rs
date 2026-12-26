//! Port of `runtime/lua/xml.lua`.
//!
//! Builds are parsed by the same loose rules as the Lua code instead of a strict XML library, because
//! saved builds contain things a strict parser rejects or changes: bare `&`, control characters from
//! pasted text, and line breaks inside attributes.

use crate::Error;

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Element {
    pub name: String,
    pub attributes: Vec<(String, String)>,
    pub children: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Node {
    Element(Element),
    Text(String),
}

impl Element {
    pub fn attr(&self, name: &str) -> Option<&str> {
        // The Lua code writes attributes into a table, so the last duplicate wins
        self.attributes
            .iter()
            .rev()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    pub fn elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|node| match node {
            Node::Element(element) => Some(element),
            Node::Text(_) => None,
        })
    }

    pub fn texts(&self) -> impl Iterator<Item = &str> {
        self.children.iter().filter_map(|node| match node {
            Node::Text(text) => Some(text.as_str()),
            Node::Element(_) => None,
        })
    }
}

/// Lua's `%s`
pub(crate) fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\x0b' | '\x0c' | '\r')
}

fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        let Some(len) = rest[start..].find(';') else {
            break;
        };
        out.push_str(&rest[..start]);
        out.push_str(match &rest[start + 1..start + len] {
            "lt" => "<",
            "gt" => ">",
            "amp" => "&",
            "apos" => "'",
            "quot" => "\"",
            _ => "",
        });
        rest = &rest[start + len + 1..];
    }
    out + rest
}

fn parse_attributes(text: &str) -> Vec<(String, String)> {
    let mut attributes = Vec::new();
    let mut rest = text;
    while let Some(equals) = rest.find('=') {
        let (before, after) = (&rest[..equals], &rest[equals + 1..]);
        rest = after;
        let key = &before[before
            .trim_end_matches(|c: char| c.is_ascii_alphanumeric())
            .len()..];
        let Some(quote) = after.chars().next().filter(|c| matches!(c, '"' | '\'')) else {
            continue;
        };
        if key.is_empty() {
            continue;
        }
        if let Some(len) = after[1..].find(quote) {
            attributes.push((key.to_string(), decode_entities(&after[1..1 + len])));
            rest = &after[len + 2..];
        }
    }
    attributes
}

fn strip_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("<!--") {
        let Some(len) = rest[start + 4..].find("-->") else {
            break;
        };
        out.push_str(&rest[..start]);
        rest = &rest[start + 4 + len + 3..];
    }
    out + rest
}

/// Returns a nameless element that holds the top level nodes.
pub(crate) fn parse(text: &str) -> Result<Element, Error> {
    let text = strip_comments(text);
    let mut rest = text.as_str();
    let mut top = Element::default();
    let mut parents: Vec<Element> = Vec::new();
    while let Some(open) = rest.find('<') {
        let content = rest[..open].trim_matches(is_space);
        let tag = &rest[open + 1..];
        if let Some(cdata) = tag.strip_prefix("![CDATA[")
            && let Some(len) = cdata.find("]]>")
        {
            push_text(&mut top, decode_entities(content));
            push_text(&mut top, cdata[..len].to_string());
            rest = &cdata[len + 3..];
            continue;
        }
        let marker = tag.chars().next().filter(|c| matches!(c, '?' | '/'));
        let body = &tag[marker.map_or(0, char::len_utf8)..];
        let name_len = body
            .find(|c: char| !c.is_ascii_alphanumeric() && c != ':')
            .unwrap_or(body.len());
        let Some(end) = body[name_len..].find('>').map(|len| name_len + len) else {
            break;
        };
        if name_len == 0 {
            break;
        }
        push_text(&mut top, decode_entities(content));
        rest = &body[end + 1..];

        let name = &body[..name_len];
        let attributes = &body[name_len..end];
        if marker == Some('?') || attributes.ends_with('?') {
            // Processing instruction
        } else if let Some(attributes) = attributes.strip_suffix('/') {
            top.children.push(Node::Element(Element {
                name: name.to_string(),
                attributes: parse_attributes(attributes),
                children: Vec::new(),
            }));
        } else if marker.is_none() {
            let element = Element {
                name: name.to_string(),
                attributes: parse_attributes(attributes),
                children: Vec::new(),
            };
            parents.push(std::mem::replace(&mut top, element));
        } else {
            let Some(parent) = parents.pop() else {
                return Err(Error::Xml(format!("nothing to close with '{name}'")));
            };
            if top.name != name {
                return Err(Error::Xml(format!(
                    "trying to close <{}> with '{name}'",
                    top.name
                )));
            }
            let closed = std::mem::replace(&mut top, parent);
            top.children.push(Node::Element(closed));
        }
    }
    if !parents.is_empty() {
        return Err(Error::Xml(format!("unclosed element '{}'", top.name)));
    }
    Ok(top)
}

fn push_text(element: &mut Element, text: String) {
    if !text.trim_matches(is_space).is_empty() {
        element.children.push(Node::Text(text));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_loose_lua_rules() {
        let root = parse(
            "<?xml version=\"1.0\"?><!-- <gone> --><A b='1' c=\"x &amp; y\nz\" b=\"2\">\n\t text &lt;1&gt; & more \n<B/><![CDATA[<raw>]]></A>",
        )
        .unwrap();
        let a = root.elements().next().unwrap();
        assert_eq!(a.attr("b"), Some("2"));
        assert_eq!(a.attr("c"), Some("x & y\nz"));
        assert_eq!(a.texts().collect::<Vec<_>>(), ["text <1> & more", "<raw>"]);
        assert_eq!(a.elements().next().unwrap().name, "B");
    }

    #[test]
    fn rejects_unbalanced_tags() {
        for text in ["<A>", "<A><B></A></B>", "</A>"] {
            assert!(parse(text).is_err(), "{text}");
        }
    }
}
