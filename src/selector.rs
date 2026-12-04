//! CSS selector subset: tag, `.class`, `#id`, `[attr]`, attribute operators,
//! descendant (` `), child (`>`) combinators and comma-separated groups.
use crate::node::{Node, TagNode};

/// One simple selector atom.
#[derive(Debug, Clone, PartialEq)]
enum Simple {
    /// `tag`, `*` matches any element
    Tag(String),
    /// `.class`
    Class(String),
    /// `#id`
    Id(String),
    /// `[attr]`
    AttrExists(String),
    /// `[attr=value]`
    AttrEquals(String, String),
    /// `[attr^=value]`
    AttrStartsWith(String, String),
    /// `[attr$=value]`
    AttrEndsWith(String, String),
    /// `[attr*=value]`
    AttrContains(String, String),
    /// `[attr~=value]` — whitespace word match
    AttrWordIs(String, String),
}

/// How a step relates to the previous one in a chain.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Combinator {
    /// `ancestor descendant`
    Descendant,
    /// `parent > child`
    Child,
}

/// A chain of steps joined by combinators; the last step is the subject.
#[derive(Debug, Clone)]
struct Chain {
    steps: Vec<Vec<Simple>>,
    combinators: Vec<Combinator>,
}

/// A parsed selector: comma-separated chains, each matching independently.
#[derive(Debug, Clone)]
pub struct Selector {
    chains: Vec<Chain>,
}

/// Parses one selector string; each comma-separated chain matches
/// independently.
pub fn parse(selector: &str) -> Selector {
    let chains = selector
        .split(',')
        .map(|chain| parse_chain(chain.trim()))
        .filter(|chain| !chain.steps.is_empty())
        .collect();
    Selector { chains }
}

fn parse_chain(chain: &str) -> Chain {
    let mut tokens: Vec<(Option<Combinator>, String)> = Vec::new();
    let mut combinator = None;
    for raw in chain.split_whitespace() {
        if raw == ">" {
            combinator = Some(Combinator::Child);
            continue;
        }
        tokens.push((combinator, raw.to_string()));
        combinator = Some(Combinator::Descendant);
    }
    let mut steps = Vec::new();
    let mut combinators = Vec::new();
    for (combinator, token) in tokens {
        let Some(atoms) = parse_compound(&token) else {
            continue;
        };
        if let Some(combinator) = combinator
            && !steps.is_empty()
        {
            combinators.push(combinator);
        }
        steps.push(atoms);
    }
    Chain { steps, combinators }
}

/// Splits one compound token (`li.item.active[href^='/']`) into its atoms.
fn parse_compound(token: &str) -> Option<Vec<Simple>> {
    let mut atoms = Vec::new();
    let mut rest = token;
    match rest.chars().next()? {
        '*' => {
            atoms.push(Simple::Tag("*".to_string()));
            rest = &rest[1..];
        }
        first if first.is_ascii_alphabetic() => {
            let end = rest.find(['.', '#', '[']).unwrap_or(rest.len());
            atoms.push(Simple::Tag(rest[..end].to_ascii_lowercase()));
            rest = &rest[end..];
        }
        _ => {}
    }
    while !rest.is_empty() {
        if let Some(class) = rest.strip_prefix('.') {
            let end = class.find(['.', '#', '[']).unwrap_or(class.len());
            if end == 0 {
                return None;
            }
            atoms.push(Simple::Class(class[..end].to_string()));
            rest = &class[end..];
        } else if let Some(id) = rest.strip_prefix('#') {
            let end = id.find(['.', '#', '[']).unwrap_or(id.len());
            if end == 0 {
                return None;
            }
            atoms.push(Simple::Id(id[..end].to_string()));
            rest = &id[end..];
        } else if rest.starts_with('[') {
            let attr = &rest[1..];
            let end = attr.find(']')?;
            atoms.push(parse_simple(&format!("[{}]", &attr[..end]))?);
            rest = &attr[end + 1..];
        } else {
            return None;
        }
    }
    if atoms.is_empty() { None } else { Some(atoms) }
}

fn parse_simple(token: &str) -> Option<Simple> {
    if token.is_empty() {
        return None;
    }
    if token == "*" {
        return Some(Simple::Tag("*".to_string()));
    }
    if token.starts_with('[') && token.ends_with(']') {
        let inner = &token[1..token.len() - 1];
        for (marker, kind) in [
            ("*=", SelectorAttrKind::Contains),
            ("^=", SelectorAttrKind::StartsWith),
            ("$=", SelectorAttrKind::EndsWith),
            ("~=", SelectorAttrKind::WordIs),
        ] {
            if let Some(found) = inner.find(marker) {
                let name = inner[..found].trim().to_string();
                let value = strip_quotes(inner[found + marker.len()..].trim());
                return Some(match kind {
                    SelectorAttrKind::Contains => Simple::AttrContains(name, value),
                    SelectorAttrKind::StartsWith => Simple::AttrStartsWith(name, value),
                    SelectorAttrKind::EndsWith => Simple::AttrEndsWith(name, value),
                    SelectorAttrKind::WordIs => Simple::AttrWordIs(name, value),
                });
            }
        }
        if let Some(found) = inner.find('=') {
            let name = inner[..found].trim().to_string();
            let value = strip_quotes(inner[found + 1..].trim());
            return Some(Simple::AttrEquals(name, value));
        }
        return Some(Simple::AttrExists(inner.trim().to_string()));
    }
    if let Some(class) = token.strip_prefix('.') {
        if !class.is_empty() {
            return Some(Simple::Class(class.to_string()));
        }
        return None;
    }
    if let Some(id) = token.strip_prefix('#') {
        if !id.is_empty() {
            return Some(Simple::Id(id.to_string()));
        }
        return None;
    }
    if token
        .chars()
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
    {
        return Some(Simple::Tag(token.to_ascii_lowercase()));
    }
    None
}

fn strip_quotes(value: &str) -> String {
    value
        .trim_start_matches(['"', '\''])
        .trim_end_matches(['"', '\''])
        .to_string()
}

#[derive(Clone, Copy)]
enum SelectorAttrKind {
    Contains,
    StartsWith,
    EndsWith,
    WordIs,
}

impl Selector {
    /// All elements matching any chain, in document order, without
    /// duplicates.
    pub fn select<'a>(&self, root: &'a Node) -> Vec<&'a TagNode> {
        let mut out: Vec<&'a TagNode> = Vec::new();
        let mut ancestors: Vec<&'a TagNode> = Vec::new();
        walk(root, &mut ancestors, self, &mut out);
        out
    }
}

fn walk<'a>(
    node: &'a Node,
    ancestors: &mut Vec<&'a TagNode>,
    selector: &Selector,
    out: &mut Vec<&'a TagNode>,
) {
    let Node::Tag(tag) = node else {
        return;
    };
    for chain in &selector.chains {
        if chain_matches(tag, ancestors, chain) && !out.iter().any(|seen| std::ptr::eq(*seen, tag))
        {
            out.push(tag);
            break;
        }
    }
    ancestors.insert(0, tag);
    for child in &tag.children {
        walk(child, ancestors, selector, out);
    }
    ancestors.remove(0);
}

fn chain_matches(tag: &TagNode, ancestors: &[&TagNode], chain: &Chain) -> bool {
    let last = chain.steps.len() - 1;
    if !matches_step(tag, &chain.steps[last]) {
        return false;
    }
    if last == 0 {
        return true;
    }
    prefix_matches(ancestors, 0, &chain.steps, &chain.combinators, last - 1)
}

/// Scans the nearest-first ancestor list for an element matching
/// `steps[element]`, then continues down the chain.
fn prefix_matches(
    ancestors: &[&TagNode],
    start: usize,
    steps: &[Vec<Simple>],
    combinators: &[Combinator],
    element: usize,
) -> bool {
    for idx in start..ancestors.len() {
        if !matches_step(ancestors[idx], &steps[element]) {
            continue;
        }
        let combinator = combinators[element];
        if combinator == Combinator::Child && idx != start {
            continue;
        }
        if element == 0 {
            return true;
        }
        if prefix_matches(ancestors, idx + 1, steps, combinators, element - 1) {
            return true;
        }
    }
    false
}

fn matches_step(tag: &TagNode, atoms: &[Simple]) -> bool {
    atoms.iter().all(|atom| matches_simple(tag, atom))
}

fn matches_simple(tag: &TagNode, simple: &Simple) -> bool {
    match simple {
        Simple::Tag(expected) => expected == "*" || &tag.name == expected,
        Simple::Class(class) => tag.has_class(class),
        Simple::Id(id) => tag.id() == Some(id.as_str()),
        Simple::AttrExists(name) => tag.has_attr(name),
        Simple::AttrEquals(name, value) => tag.attr(name) == Some(value.as_str()),
        Simple::AttrStartsWith(name, value) => tag
            .attr(name)
            .is_some_and(|found| found.starts_with(value.as_str())),
        Simple::AttrEndsWith(name, value) => tag
            .attr(name)
            .is_some_and(|found| found.ends_with(value.as_str())),
        Simple::AttrContains(name, value) => tag
            .attr(name)
            .is_some_and(|found| found.contains(value.as_str())),
        Simple::AttrWordIs(name, value) => tag
            .attr(name)
            .is_some_and(|found| found.split_whitespace().any(|word| word == value)),
    }
}
