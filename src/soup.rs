//! The `Soup` document wrapper with BeautifulSoup-style search.
use crate::node::{Node, NodeExt, TagNode};
use crate::selector;

/// Declarative filter for [`Soup::find`] and [`Soup::find_all`]: every
/// set field must match.
#[derive(Debug, Clone, Default)]
pub struct Filter {
    /// Tag name match (`*` matches any element).
    pub name: Option<String>,
    /// One class must be present.
    pub class: Option<String>,
    /// `id` attribute match.
    pub id: Option<String>,
    /// Substring of the element's text.
    pub text: Option<String>,
    /// Attribute constraints: name present or name equal value.
    pub attrs: Vec<(String, Option<String>)>,
}

impl Filter {
    /// Filter by tag name.
    pub fn name(name: &str) -> Self {
        Self {
            name: Some(name.to_string()),
            ..Self::default()
        }
    }

    /// Filter by class membership.
    pub fn class(class: &str) -> Self {
        Self {
            class: Some(class.to_string()),
            ..Self::default()
        }
    }

    /// Filter by `id` attribute.
    pub fn id(id: &str) -> Self {
        Self {
            id: Some(id.to_string()),
            ..Self::default()
        }
    }

    /// Filter by text substring.
    pub fn text(text: &str) -> Self {
        Self {
            text: Some(text.to_string()),
            ..Self::default()
        }
    }

    /// Adds an attribute-presence constraint.
    pub fn attr(mut self, name: &str) -> Self {
        self.attrs.push((name.to_string(), None));
        self
    }

    /// Adds an attribute-equality constraint.
    pub fn attr_eq(mut self, name: &str, value: &str) -> Self {
        self.attrs.push((name.to_string(), Some(value.to_string())));
        self
    }

    fn matches(&self, tag: &TagNode) -> bool {
        if let Some(name) = &self.name
            && name != "*"
            && &tag.name != name
        {
            return false;
        }
        if let Some(class) = &self.class
            && !tag.has_class(class)
        {
            return false;
        }
        if let Some(id) = &self.id
            && tag.id() != Some(id.as_str())
        {
            return false;
        }
        for (name, expected) in &self.attrs {
            match expected {
                Some(value) => {
                    if tag.attr(name) != Some(value.as_str()) {
                        return false;
                    }
                }
                None => {
                    if !tag.has_attr(name) {
                        return false;
                    }
                }
            }
        }
        if let Some(text) = &self.text {
            let direct: String = tag
                .children
                .iter()
                .filter_map(|child| match child {
                    Node::Text(part) => Some(part.as_str()),
                    _ => None,
                })
                .collect();
            if !direct.contains(text.as_str()) {
                return false;
            }
        }
        true
    }
}

/// A parsed document: the root node plus BeautifulSoup-style searches.
pub struct Soup {
    root: Node,
}

impl Soup {
    /// Parses `html` into a document.
    pub fn new(html: &str) -> Self {
        Self {
            root: crate::parser::parse(html),
        }
    }

    /// The document root node.
    pub fn root(&self) -> &Node {
        &self.root
    }

    /// Every element matching `filter`, document order, optionally capped at
    /// `limit`.
    pub fn find_all(&self, filter: &Filter, limit: Option<usize>) -> Vec<&TagNode> {
        let mut found = self.root.descendants();
        found.retain(|tag| filter.matches(tag));
        if let Some(limit) = limit {
            found.truncate(limit);
        }
        found
    }

    /// The first element matching `filter`.
    pub fn find(&self, filter: &Filter) -> Option<&TagNode> {
        self.find_all(filter, Some(1)).into_iter().next()
    }

    /// Every element matching the CSS `selector`.
    pub fn select(&self, selector: &str) -> Vec<&TagNode> {
        selector::parse(selector).select(self.root())
    }

    /// The first element matching the CSS `selector`.
    pub fn select_one(&self, selector: &str) -> Option<&TagNode> {
        self.select(selector).into_iter().next()
    }

    /// The whole document text.
    pub fn get_text(&self) -> String {
        self.root.get_text()
    }
}

impl NodeExt for Soup {
    fn as_tag(&self) -> Option<&TagNode> {
        self.root.as_tag()
    }

    fn get_text(&self) -> String {
        self.root.get_text()
    }

    fn get_text_separated(&self, separator: &str) -> String {
        self.root.get_text_separated(separator)
    }

    fn children_tags(&self) -> Vec<&TagNode> {
        self.root.children_tags()
    }

    fn descendants(&self) -> Vec<&TagNode> {
        self.root.descendants()
    }
}

impl Soup {
    /// The text of the first `<title>` element, when present.
    pub fn title(&self) -> Option<String> {
        self.select_one("title").map(|tag| tag.get_text())
    }

    /// Every `href` of `<a>` elements, in document order.
    pub fn links(&self) -> Vec<String> {
        self.select("a[href]")
            .iter()
            .filter_map(|tag| tag.attr("href").map(str::to_string))
            .collect()
    }

    /// Every `src` of `img` elements, in document order.
    pub fn images(&self) -> Vec<String> {
        self.select("img[src]")
            .iter()
            .filter_map(|tag| tag.attr("src").map(str::to_string))
            .collect()
    }
}
