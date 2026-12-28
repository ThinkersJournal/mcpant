//! `easyants-card.toml` is what the EasyAnts page shows for this crate. These tests read the card as the page does and
//! fail when the lines it excerpts from `examples/hello.rs` change, so the card never shows code the example no longer has.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .replace("\r\n", "\n")
}

/// The value of `key = ...` in the card, without the quotes (strings) or as written (arrays).
fn field(card: &str, key: &str) -> String {
    let prefix = format!("{key} = ");
    let line = card
        .lines()
        .find(|l| l.starts_with(&prefix))
        .unwrap_or_else(|| panic!("the card has no `{key}`"));
    line[prefix.len()..].trim().trim_matches('"').to_owned()
}

fn excerpt(card: &str) -> String {
    let path = field(card, "example_path");
    let range = field(card, "example_lines");
    let (first, last) = range
        .trim_matches(|c| c == '[' || c == ']')
        .split_once(',')
        .expect("example_lines is [first, last]");
    let (first, last): (usize, usize) =
        (first.trim().parse().unwrap(), last.trim().parse().unwrap());
    assert!(
        path.starts_with("examples/") || path.starts_with("tests/"),
        "{path}"
    );
    assert!(first >= 1 && first <= last, "{range}");
    assert!(
        last - first < 10,
        "the card format allows at most 10 lines: {range}"
    );
    let source = read(&path);
    let lines: Vec<&str> = source.lines().collect();
    assert!(last <= lines.len(), "{range} is past the end of {path}");
    lines[first - 1..last].join("\n")
}

#[test]
fn the_card_excerpt_is_the_example_lines_it_names() {
    let card = read("easyants-card.toml");
    assert_eq!(
        excerpt(&card),
        "#[tokio::main]\n\
         async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {\n\
         \x20   BackendServer::new(Greeter)\n\
         \x20       .with_server_info(\"greeter\", env!(\"CARGO_PKG_VERSION\"))\n\
         \x20       .serve_stdio()\n\
         \x20       .await\n\
         }"
    );
}

#[test]
fn the_card_follows_the_card_format() {
    let card = read("easyants-card.toml");
    assert_eq!(field(&card, "name"), "MCPAnt");
    assert!(field(&card, "sentence").chars().count() <= 160);
    assert_eq!(field(&card, "status"), "ready");
    assert!(field(&card, "install_url").starts_with("https://"));
    assert!(field(&card, "docs").starts_with("https://"));
    let install = field(&card, "install_snippet");
    assert!(install.starts_with("cargo add "), "{install}");
    assert!(
        !install.contains("--git") && !install.contains("--path"),
        "{install}"
    );
    assert!(!card.contains("<script"));
}

#[test]
fn the_card_install_line_names_the_crates_and_features_the_excerpt_needs() {
    let install = field(&read("easyants-card.toml"), "install_snippet");
    for needed in [
        "mcpant",
        "tokio",
        "serde_json",
        "mcpant/backend",
        "tokio/macros",
    ] {
        assert!(
            install.contains(needed),
            "{needed} is missing from: {install}"
        );
    }
}
