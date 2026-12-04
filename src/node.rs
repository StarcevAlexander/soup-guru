//! The document tree: `Soup` root, `Tag` elements and text nodes.

/// One node in the parsed document tree.
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    /// An element with a name and attributes.
    Tag(TagNode),
    /// A text run between tags.
    Text(String),
    /// An HTML comment, `<!-- ... -->`.
    Comment(String),
    /// The `<!DOCTYPE ...>` declaration.
    Doctype(String),
}

/// Attributes of one element; values are `None` for bare attributes.
pub type Attributes = Vec<(String, Option<String>)>;

/// An element node.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TagNode {
    /// Lowercased tag name (`div`, `a`, `br`).
    pub name: String,
    /// Attributes in declaration order.
    pub attrs: Attributes,
    /// Child nodes, in document order.
    pub children: Vec<Node>,
    /// Whether the element came from a void tag (`br`, `img`, ...).
    pub void: bool,
}

impl TagNode {
    /// The value of the `id` attribute, when present.
    pub fn id(&self) -> Option<&str> {
        self.attr("id")
    }

    /// The value of the `href` attribute, when present.
    pub fn href(&self) -> Option<&str> {
        self.attr("href")
    }

    /// The class list, split on whitespace, in order.
    pub fn classes(&self) -> Vec<&str> {
        self.attr("class")
            .map(|value| value.split_whitespace().collect())
            .unwrap_or_default()
    }

    /// The value of one attribute, when present.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .and_then(|(_, value)| value.as_deref())
    }

    /// Whether the element carries one attribute by name.
    pub fn has_attr(&self, name: &str) -> bool {
        self.attrs
            .iter()
            .any(|(key, _)| key.eq_ignore_ascii_case(name))
    }

    /// Whether the element carries one of the given classes.
    pub fn has_class(&self, class: &str) -> bool {
        self.classes().contains(&class)
    }

    /// The concatenated text of the element and all descendants.
    pub fn get_text(&self) -> String {
        self.get_text_separated("")
    }

    /// The concatenated text joined with `separator`.
    pub fn get_text_separated(&self, separator: &str) -> String {
        let mut out = String::new();
        let mut first = true;
        fn walk(node: &Node, out: &mut String, separator: &str, first: &mut bool) {
            match node {
                Node::Text(text) => {
                    if text.trim().is_empty() {
                        return;
                    }
                    if !*first {
                        out.push_str(separator);
                    }
                    *first = false;
                    out.push_str(text);
                }
                Node::Tag(tag) => {
                    for child in &tag.children {
                        walk(child, out, separator, first);
                    }
                }
                Node::Comment(_) | Node::Doctype(_) => {}
            }
        }
        for child in &self.children {
            walk(child, &mut out, separator, &mut first);
        }
        out
    }

    /// Immediate child elements.
    pub fn children_tags(&self) -> Vec<&TagNode> {
        self.children.iter().filter_map(Node::as_tag).collect()
    }

    /// All descendant elements, depth-first, excluding the element itself.
    pub fn descendants(&self) -> Vec<&TagNode> {
        let mut out = Vec::new();
        for child in &self.children {
            if let Node::Tag(child_tag) = child {
                out.push(child_tag);
            }
            collect_descendants(child, &mut out);
        }
        out
    }
}

fn collect_descendants<'a>(node: &'a Node, out: &mut Vec<&'a TagNode>) {
    if let Node::Tag(tag) = node {
        for child in &tag.children {
            if let Node::Tag(child_tag) = child {
                out.push(child_tag);
            }
            collect_descendants(child, out);
        }
    }
}

/// Navigation helpers over a node tree rooted at a `Soup`.
pub trait NodeExt {
    /// The node as an element, when it is one.
    fn as_tag(&self) -> Option<&TagNode>;
    /// The concatenated text of the node and all descendants.
    fn get_text(&self) -> String;
    /// The concatenated text joined with `separator`.
    fn get_text_separated(&self, separator: &str) -> String;
    /// Immediate child elements.
    fn children_tags(&self) -> Vec<&TagNode>;
    /// All descendant elements, depth-first, excluding the node itself.
    fn descendants(&self) -> Vec<&TagNode>;
}

impl NodeExt for Node {
    fn as_tag(&self) -> Option<&TagNode> {
        match self {
            Node::Tag(tag) => Some(tag),
            _ => None,
        }
    }

    fn get_text(&self) -> String {
        self.get_text_separated("")
    }

    fn get_text_separated(&self, separator: &str) -> String {
        let mut out = String::new();
        collect_text(self, &mut out, separator);
        out
    }

    fn children_tags(&self) -> Vec<&TagNode> {
        match self {
            Node::Tag(tag) => tag.children.iter().filter_map(Node::as_tag).collect(),
            _ => Vec::new(),
        }
    }

    fn descendants(&self) -> Vec<&TagNode> {
        let mut out = Vec::new();
        collect_descendants(self, &mut out);
        out
    }
}

fn collect_text(node: &Node, out: &mut String, separator: &str) {
    match node {
        Node::Text(text) => {
            if !out.is_empty() && !text.is_empty() {
                out.push_str(separator);
            }
            out.push_str(text);
        }
        Node::Tag(tag) => {
            for child in &tag.children {
                collect_text(child, out, separator);
            }
        }
        Node::Comment(_) | Node::Doctype(_) => {}
    }
}
