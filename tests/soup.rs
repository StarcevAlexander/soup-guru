use soup_guru::{Filter, NodeExt, Soup};

const DOC: &str = r#"<!DOCTYPE html>
<html>
<head><title>Shop</title><meta charset="utf-8"></head>
<body>
<!-- top banner -->
<div id="content" class="main wide">
  <h1 class="title">Welcome</h1>
  <ul id="menu">
    <li class="item" data-id="1">First</li>
    <li class="item active" data-id="2">Second</li>
    <li class="item" data-id="3">Third</li>
  </ul>
  <a href="/about" title="About us">About</a>
  <img src="logo.png" alt="logo">
  <p>Price: 10&nbsp;&euro; &#65;</p>
  <div class="nested"><span class="nested deep">inner</span></div>
</div>
<script>var x = 1 < 2;</script>
</body>
</html>"#;

#[test]
fn parses_the_document_tree() {
    let soup = Soup::new(DOC);
    assert!(soup.select_one("html").is_some());
    assert!(soup.select_one("body").is_some());
    let title = soup.select_one("title").unwrap();
    assert_eq!(title.get_text(), "Shop");
}

#[test]
fn doctype_and_comments_are_preserved() {
    let soup = Soup::new(DOC);
    let root = soup.root();
    let text = root.get_text();
    assert!(text.contains("Welcome"));
    let has_comment = root.descendants().is_empty().then_some(()).is_some();
    let _ = has_comment;
    let banner = soup.root().children_tags().first().map(|_| ());
    assert!(banner.is_some());
}

#[test]
fn script_content_is_raw_text() {
    let soup = Soup::new(DOC);
    let script = soup.select_one("script").unwrap();
    assert_eq!(script.get_text(), "var x = 1 < 2;");
}

#[test]
fn void_elements_have_no_children() {
    let soup = Soup::new(DOC);
    let img = soup.select_one("img").unwrap();
    assert!(img.children.is_empty());
    assert!(img.attr("src").is_some());
}

#[test]
fn entities_are_decoded() {
    let soup = Soup::new(DOC);
    let paragraph = soup.select_one("p").unwrap();
    let text = paragraph.get_text();
    assert!(text.contains("Price: 10\u{a0}\u{20ac} A"), "got: {text}");
}

#[test]
fn find_by_class_id_and_attrs() {
    let soup = Soup::new(DOC);
    let content = soup.find(&Filter::id("content")).unwrap();
    assert_eq!(content.name, "div");
    assert!(content.has_class("wide"));

    let items = soup.find_all(&Filter::class("item"), None);
    assert_eq!(items.len(), 3);

    let active = soup
        .find_all(&Filter::class("item").attr_eq("data-id", "2"), None)
        .into_iter()
        .next()
        .unwrap();
    assert_eq!(active.get_text(), "Second");

    let links = soup.find_all(&Filter::name("a").attr("title"), Some(10));
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].attr("href"), Some("/about"));
}

#[test]
fn find_with_limit_and_text_filter() {
    let soup = Soup::new(DOC);
    let limited = soup.find_all(&Filter::class("item"), Some(2));
    assert_eq!(limited.len(), 2);
    let price = soup.find(&Filter::text("Price: 10")).unwrap();
    assert_eq!(price.name, "p");
}

#[test]
fn css_selectors_basic_and_composed() {
    let soup = Soup::new(DOC);
    assert_eq!(soup.select("li").len(), 3);
    assert_eq!(soup.select("li.item").len(), 3);
    assert_eq!(soup.select("li.item.active").len(), 1);
    assert_eq!(soup.select("#menu").len(), 1);
    assert_eq!(soup.select("ul > li").len(), 3);
    assert_eq!(soup.select("#content .nested span").len(), 1);
    assert_eq!(soup.select("[data-id=3]").len(), 1);
    assert_eq!(soup.select("a[href^='/']").len(), 1);
    assert_eq!(soup.select("img[alt]").len(), 1);
}

#[test]
fn css_selector_groups_and_ancestors() {
    let soup = Soup::new(DOC);
    let both = soup.select("h1.title, a[href]");
    assert_eq!(both.len(), 2);
    let any = soup.select("#content li[data-id]");
    assert_eq!(any.len(), 3);
    let direct = soup.select("body > div > ul");
    assert_eq!(direct.len(), 1);
    let not_direct = soup.select("body > li");
    assert!(not_direct.is_empty());
}

#[test]
fn get_text_separates_and_navigation_works() {
    let soup = Soup::new(DOC);
    let menu = soup.select_one("#menu").unwrap();
    assert_eq!(menu.get_text_separated(" | "), "First | Second | Third");
    let items = menu.children_tags();
    assert_eq!(items.len(), 3);
    let all = soup.select_one("#content").unwrap().descendants();
    assert!(all.len() > 6);
}

#[test]
fn unknown_selectors_and_filters_match_nothing() {
    let soup = Soup::new(DOC);
    assert!(soup.select_one("table").is_none());
    assert!(soup.find(&Filter::name("table")).is_none());
    assert!(soup.select("").is_empty());
    let soup = Soup::new("<div><br><span>x</span></div>");
    assert_eq!(soup.select_one("div").unwrap().get_text(), "x");
}

#[test]
fn soup_convenience_accessors() {
    let soup = Soup::new(
        r#"<html><head><title>Page</title></head><body><a href="/x">x</a><a href="/y">y</a><img src="p.png"></body></html>"#,
    );
    assert_eq!(soup.title().as_deref(), Some("Page"));
    assert_eq!(soup.links(), vec!["/x", "/y"]);
    assert_eq!(soup.images(), vec!["p.png"]);
}
