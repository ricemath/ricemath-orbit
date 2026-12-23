//! Given the public API, check the explanations and links readers use to choose calls.

use std::collections::BTreeSet;

const PAGE: &str = include_str!("../docs/pages/functions.md");

fn sections() -> Vec<(&'static str, &'static str)> {
    PAGE.split("\n### ")
        .skip(1)
        .map(|part| {
            let (name, body) = part.split_once('\n').unwrap();
            (name, body.split("\n## ").next().unwrap())
        })
        .collect()
}

fn field<'a>(body: &'a str, label: &str) -> &'a str {
    let start = format!("**{label}:**");
    body.split_once(&start)
        .unwrap_or_else(|| panic!("missing {label}"))
        .1
        .split("\n\n")
        .next()
        .unwrap()
        .trim()
}

#[test]
fn given_function_sections_when_revised_then_contracts_remain() {
    for (name, body) in sections() {
        for label in [
            "In plain words",
            "Inputs",
            "Result",
            "It fails when",
            "Method",
        ] {
            assert!(body.contains(&format!("**{label}:**")), "{name}: {label}");
        }
    }
}

#[test]
fn given_each_function_when_read_then_details_follow_plain_words() {
    for (name, body) in sections() {
        let labels: Vec<_> = body.lines().filter(|line| line.starts_with("**")).collect();
        assert!(labels[0].starts_with("**In plain words:**"), "{name}");
        assert!(labels[1].starts_with("**More detail:**"), "{name}");
        assert!(labels[2].starts_with("**How it fits:**"), "{name}");
        let detail = field(body, "More detail");
        let sentences = detail.matches(". ").count() + usize::from(detail.ends_with('.'));
        assert!(
            (2..=6).contains(&sentences),
            "{name}: {sentences} sentences"
        );
    }
}

#[test]
fn given_each_function_when_connected_then_links_reach_other_functions() {
    let all = sections();
    let names: BTreeSet<_> = all.iter().map(|(name, _)| *name).collect();
    for (name, body) in all {
        let fits = field(body, "How it fits");
        let sentences = fits.matches(". ").count() + usize::from(fits.ends_with('.'));
        assert!(
            (1..=3).contains(&sentences),
            "{name}: {sentences} sentences"
        );
        let targets: Vec<_> = fits
            .split("](#")
            .skip(1)
            .map(|part| part.split(')').next().unwrap())
            .collect();
        assert!(targets.iter().any(|target| *target != name), "{name}");
        assert!(
            targets.iter().all(|target| names.contains(target)),
            "{name}"
        );
    }
}

#[test]
fn given_glossary_when_read_then_terms_have_explanations_and_article_links() {
    let glossary = PAGE
        .split_once("## Words to know\n")
        .unwrap()
        .1
        .split("\n## ")
        .next()
        .unwrap();
    for line in glossary.lines().filter(|line| line.starts_with("- **")) {
        assert!(line.contains("https://en.wikipedia.org/wiki/"), "{line}");
        assert!(line.contains(":** "), "{line}");
    }
    for term in [
        "Cancellation",
        "Underflow",
        "Residual",
        "Bracket",
        "TEME",
        "SDP4",
    ] {
        assert!(glossary.contains(&format!("**{term}")), "{term}");
    }
}

#[test]
fn given_public_rust_functions_when_read_then_openings_explain_use() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for entry in std::fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        let mut docs = Vec::new();
        for line in source.split("macro_rules!").next().unwrap().lines() {
            let line = line.trim();
            if let Some(text) = line.strip_prefix("///") {
                docs.push(text.trim());
            } else if line.starts_with("pub fn ")
                || (path.ends_with("float.rs") && line.starts_with("fn "))
            {
                let opening = docs
                    .iter()
                    .take_while(|line| !line.is_empty())
                    .copied()
                    .collect::<Vec<_>>()
                    .join(" ");
                assert!(
                    opening.contains("Use "),
                    "{}: {line}: {opening}",
                    path.display()
                );
                let full = docs.join("\n");
                assert!(
                    full.contains("# See also") || full.contains("# How it fits"),
                    "{}: {line}",
                    path.display()
                );
                assert!(full.contains("[`"), "{}: {line}", path.display());
                docs.clear();
            } else if !line.starts_with("#[") {
                docs.clear();
            }
        }
    }
}
