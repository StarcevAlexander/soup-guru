# soup-guru

**Beautiful Soup-style HTML parsing and searching for Rust** — a zero-dependency HTML parser, a navigable document tree, declarative `find`/`find_all` filters and a CSS selector subset (`li.item.active`, `#menu`, `[data-id=3]`, `a[href^='/']`, `ul > li`, `#content .nested span`, `h1, a[href]`).

## Install

```toml
[dependencies]
soup-guru = "0.1"
```

The crate has no dependencies.

## Parse and search

```rust,ignore
use soup_guru::{Filter, Soup};

let soup = Soup::new(r#"<ul id="menu"><li class="item">one</li><li class="item active">two</li></ul>"#);

let active = soup.select_one("li.item.active").unwrap();
assert_eq!(active.get_text(), "two");

let items = soup.find_all(&Filter::class("item"), None);
assert_eq!(items.len(), 2);

let second = soup
    .find_all(&Filter::class("item").attr_eq("data-id", "2"), Some(1))
    .into_iter()
    .next()
    .unwrap();
assert_eq!(second.attr("data-id"), Some("2"));
```

## What is covered

- **Parser**: tags, attributes (quoted, bare and boolean), text, comments, doctype, void elements, raw-text elements (`script`/`style`/`textarea`/`title`), implicit closing of unclosed tags, named and numeric entities.
- **Tree**: `Node`/`TagNode` with `get_text()`, `get_text_separated()`, `children_tags()`, `descendants()`, attribute and class access.
- **Search**: `Filter` builder (`name`, `class`, `id`, `attr`, `attr_eq`, `text`) with `find`/`find_all(limit)`, and CSS selectors with descendant/child combinators and comma groups.
- **Soup wrapper**: `select`/`select_one`, `find`/`find_all`, document `get_text`.

Independent implementation inspired by Beautiful Soup's API; not affiliated with the Beautiful Soup project.
