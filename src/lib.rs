//! Beautiful Soup-style HTML parsing and searching for Rust: a
//! zero-dependency HTML parser, a navigable document tree, declarative
//! `find`/`find_all` filters and a CSS selector subset.
//!
//! ```rust,ignore
//! use soup_guru::{Filter, Soup};
//!
//! let soup = Soup::new(r#"<ul id="menu"><li class="item">one</li><li class="item active">two</li></ul>"#);
//! let active = soup.select_one("li.item.active").unwrap();
//! assert_eq!(active.get_text(), "two");
//! let items = soup.find_all(&Filter::class("item"), None);
//! assert_eq!(items.len(), 2);
//! ```

pub mod node;
pub mod parser;
pub mod selector;
pub mod soup;

pub use node::{Attributes, Node, NodeExt, TagNode};
pub use parser::parse;
pub use selector::parse as parse_selector;
pub use soup::{Filter, Soup};
