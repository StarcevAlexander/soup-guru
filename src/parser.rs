//! Zero-dependency HTML tokenizer and tree builder.
use crate::node::{Node, TagNode};

/// The void HTML elements: tags that never have closing forms.
const VOID_ELEMENTS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

/// The raw-text elements: their content is a single text node.
const RAW_TEXT_ELEMENTS: &[&str] = &["script", "style", "textarea", "title"];

/// Parses an HTML document into a tree whose root node holds the top-level
/// nodes. Unclosed tags close implicitly at the document end; stray end tags
/// are dropped.
pub fn parse(html: &str) -> Node {
    let mut root = TagNode::default();
    let mut stack: Vec<TagNode> = Vec::new();
    let bytes = html.as_bytes();
    let mut position = 0usize;

    while position < bytes.len() {
        if bytes[position] == b'<' {
            if html[position..].starts_with("<!--") {
                let end = html[position + 4..]
                    .find("-->")
                    .map(|found| position + 4 + found)
                    .unwrap_or(html.len());
                attach(
                    &mut stack,
                    &mut root,
                    Node::Comment(html[position + 4..end].to_string()),
                );
                position = (end + 3).min(html.len());
                continue;
            }
            if html[position..].starts_with("<!") {
                if let Some(end) = html[position..].find('>').map(|found| position + found) {
                    let declaration = html[position + 2..end].trim();
                    let doctype = declaration
                        .strip_prefix("DOCTYPE")
                        .map(str::trim)
                        .unwrap_or(declaration);
                    attach(&mut stack, &mut root, Node::Doctype(doctype.to_string()));
                    position = end + 1;
                } else {
                    position = html.len();
                }
                continue;
            }
            if html[position..].starts_with("</") {
                match html[position + 2..]
                    .find('>')
                    .map(|found| position + 2 + found)
                {
                    Some(end) => {
                        let name = html[position + 2..end].trim().to_ascii_lowercase();
                        close_tag(&mut stack, &mut root, &name);
                        position = end + 1;
                    }
                    None => position = html.len(),
                }
                continue;
            }
            if position + 1 < bytes.len() && bytes[position + 1].is_ascii_alphabetic() {
                let (tag, next) = parse_tag(html, position);
                position = next;
                let Some(mut tag) = tag else {
                    continue;
                };
                if VOID_ELEMENTS.contains(&tag.name.as_str()) {
                    tag.void = true;
                    attach(&mut stack, &mut root, Node::Tag(tag));
                    continue;
                }
                if RAW_TEXT_ELEMENTS.contains(&tag.name.as_str()) {
                    let closing = format!("</{}", tag.name);
                    let lower = html[position..].to_ascii_lowercase();
                    match lower.find(&closing) {
                        Some(found) => {
                            let raw_end = position + found;
                            let raw_text = html[position..raw_end].to_string();
                            tag.children.push(Node::Text(raw_text));
                            let after = raw_end + closing.len();
                            position = html[after..]
                                .find('>')
                                .map(|gt| after + gt + 1)
                                .unwrap_or(html.len());
                        }
                        None => {
                            let raw_text = html[position..].to_string();
                            tag.children.push(Node::Text(raw_text));
                            position = html.len();
                        }
                    }
                    attach(&mut stack, &mut root, Node::Tag(tag));
                    continue;
                }
                stack.push(tag);
                continue;
            }
        }
        let text_end = html[position..]
            .find('<')
            .map(|found| position + found)
            .unwrap_or(html.len());
        let raw = decode_entities(&html[position..text_end]);
        if !raw.is_empty() {
            attach(&mut stack, &mut root, Node::Text(raw));
        }
        position = text_end.max(position + 1);
    }

    while let Some(open) = stack.pop() {
        attach(&mut stack, &mut root, Node::Tag(open));
    }
    Node::Tag(root)
}

fn attach(stack: &mut [TagNode], root: &mut TagNode, node: Node) {
    match stack.last_mut() {
        Some(open) => open.children.push(node),
        None => root.children.push(node),
    }
}

fn close_tag(stack: &mut Vec<TagNode>, root: &mut TagNode, name: &str) {
    let Some(found) = stack.iter().rposition(|open| open.name == name) else {
        return;
    };
    while stack.len() > found {
        let open = stack.pop().expect("stack index below length");
        attach(stack, root, Node::Tag(open));
    }
}

fn parse_tag(html: &str, start: usize) -> (Option<TagNode>, usize) {
    let bytes = html.as_bytes();
    let mut position = start + 1;
    let mut name = String::new();
    while position < bytes.len()
        && !bytes[position].is_ascii_whitespace()
        && bytes[position] != b'>'
        && bytes[position] != b'/'
    {
        name.push(bytes[position] as char);
        position += 1;
    }
    let name = name.to_ascii_lowercase();
    let mut attrs = Vec::new();
    let mut self_closing = false;

    loop {
        while position < bytes.len() && bytes[position].is_ascii_whitespace() {
            position += 1;
        }
        if position >= bytes.len() {
            break;
        }
        if bytes[position] == b'>' {
            position += 1;
            break;
        }
        if bytes[position] == b'/' {
            self_closing = true;
            position += 1;
            continue;
        }
        let attr_start = position;
        while position < bytes.len()
            && !bytes[position].is_ascii_whitespace()
            && bytes[position] != b'='
            && bytes[position] != b'>'
            && bytes[position] != b'/'
        {
            position += 1;
        }
        let key = html[attr_start..position].to_ascii_lowercase();
        if key.is_empty() {
            position += 1;
            continue;
        }
        while position < bytes.len() && bytes[position].is_ascii_whitespace() {
            position += 1;
        }
        if position < bytes.len() && bytes[position] == b'=' {
            position += 1;
            while position < bytes.len() && bytes[position].is_ascii_whitespace() {
                position += 1;
            }
            if position < bytes.len() && (bytes[position] == b'"' || bytes[position] == b'\'') {
                let quote = bytes[position];
                position += 1;
                let value_start = position;
                while position < bytes.len() && bytes[position] != quote {
                    position += 1;
                }
                let value = decode_entities(&html[value_start..position.min(html.len())]);
                attrs.push((key, Some(value)));
                position = (position + 1).min(html.len());
            } else {
                let value_start = position;
                while position < bytes.len()
                    && !bytes[position].is_ascii_whitespace()
                    && bytes[position] != b'>'
                {
                    position += 1;
                }
                attrs.push((key, Some(html[value_start..position].to_string())));
            }
        } else {
            attrs.push((key, None));
        }
    }

    let tag = TagNode {
        name,
        attrs,
        children: Vec::new(),
        void: self_closing,
    };
    (Some(tag), position)
}

fn decode_entities(raw: &str) -> String {
    if !raw.contains('&') {
        return raw.to_string();
    }
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(found) = rest.find('&') {
        out.push_str(&rest[..found]);
        rest = &rest[found..];
        let Some(semicolon) = rest.find(';') else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let entity = &rest[..=semicolon];
        let decoded = match entity {
            "&amp;" => Some('&'),
            "&lt;" => Some('<'),
            "&gt;" => Some('>'),
            "&quot;" => Some('"'),
            "&apos;" => Some('\''),
            "&nbsp;" => Some('\u{a0}'),
            _ => entity
                .strip_prefix("&#")
                .and_then(|digits| digits.strip_suffix(';'))
                .and_then(|digits| {
                    if let Some(hex) = digits
                        .strip_prefix('x')
                        .or_else(|| digits.strip_prefix('X'))
                    {
                        u32::from_str_radix(hex, 16).ok()
                    } else {
                        digits.parse::<u32>().ok()
                    }
                })
                .and_then(char::from_u32),
        };
        let decoded = decoded.or_else(|| {
            NAMED_ENTITIES
                .iter()
                .find(|(name, _)| format!("&{name};") == entity)
                .map(|(_, character)| *character)
        });
        match decoded {
            Some(character) => {
                out.push(character);
                rest = &rest[entity.len()..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

const NAMED_ENTITIES: &[(&str, char)] = &[
    ("euro", '\u{20ac}'),
    ("pound", '\u{a3}'),
    ("yen", '\u{a5}'),
    ("cent", '\u{a2}'),
    ("copy", '\u{a9}'),
    ("reg", '\u{ae}'),
    ("trade", '\u{2122}'),
    ("hellip", '\u{2026}'),
    ("mdash", '\u{2014}'),
    ("ndash", '\u{2013}'),
    ("lsquo", '\u{2018}'),
    ("rsquo", '\u{2019}'),
    ("ldquo", '\u{201c}'),
    ("rdquo", '\u{201d}'),
    ("laquo", '\u{ab}'),
    ("raquo", '\u{bb}'),
    ("bull", '\u{2022}'),
    ("middot", '\u{b7}'),
    ("deg", '\u{b0}'),
    ("plusmn", '\u{b1}'),
    ("times", '\u{d7}'),
    ("divide", '\u{f7}'),
    ("micro", '\u{b5}'),
    ("para", '\u{b6}'),
    ("sect", '\u{a7}'),
    ("dagger", '\u{2020}'),
    ("permil", '\u{2030}'),
    ("larr", '\u{2190}'),
    ("rarr", '\u{2192}'),
    ("uarr", '\u{2191}'),
    ("darr", '\u{2193}'),
    ("harr", '\u{2194}'),
    ("spades", '\u{2660}'),
    ("clubs", '\u{2663}'),
    ("hearts", '\u{2665}'),
    ("diams", '\u{2666}'),
    ("alpha", '\u{3b1}'),
    ("beta", '\u{3b2}'),
    ("gamma", '\u{3b3}'),
    ("pi", '\u{3c0}'),
    ("Omega", '\u{3a9}'),
    ("infin", '\u{221e}'),
    ("ne", '\u{2260}'),
    ("le", '\u{2264}'),
    ("ge", '\u{2265}'),
    ("sum", '\u{2211}'),
    ("prod", '\u{220f}'),
    ("radic", '\u{221a}'),
    ("asymp", '\u{2248}'),
];
