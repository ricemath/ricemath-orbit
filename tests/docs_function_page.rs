//! Given the public API, check the explanations and links readers use to choose calls.

use std::collections::BTreeSet;

mod tool_present;

const PAGE: &str = include_str!("../docs/pages/functions.md");

#[test]
fn given_generated_module_when_scanned_then_public_names_use_its_declared_path() {
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", r#"
import pathlib
import runpy
import tempfile

scan = runpy.run_path('tools/check_pages.py')['public_names']
with tempfile.TemporaryDirectory() as directory:
    root = pathlib.Path(directory)
    src = root / 'src'
    (src / 'generated').mkdir(parents=True)
    (src / 'lib.rs').write_text('pub mod plain;\n#[path = "generated/forms.rs"]\npub mod forms;\npub fn root_call() {}\n')
    (src / 'plain.rs').write_text('pub fn plain_call() {}\n')
    (src / 'generated/forms.rs').write_text('pub fn plain_call_u() {}\n')
    (src / 'float.rs').write_text('pub trait Float {\n    fn to_f64(self);\n}\n')
    assert scan(root) == {'plain_call', 'plain_call_u', 'root_call', 'to_f64'}
    (src / 'generated/forms.rs').unlink()
    try:
        scan(root)
    except FileNotFoundError:
        pass
    else:
        raise AssertionError('a missing declared source must fail the check')
"#])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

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

fn article_links(text: &str) -> BTreeSet<String> {
    text.split("https://en.wikipedia.org/wiki/")
        .skip(1)
        .map(|part| {
            let mut depth = 0;
            let end = part
                .find(|character| match character {
                    '(' => {
                        depth += 1;
                        false
                    }
                    ')' if depth > 0 => {
                        depth -= 1;
                        false
                    }
                    ')' | ' ' | '\n' | '"' => true,
                    _ => false,
                })
                .unwrap_or(part.len());
            format!("https://en.wikipedia.org/wiki/{}", &part[..end])
        })
        .collect()
}

#[test]
fn given_article_titles_with_parentheses_when_extracted_then_urls_stay_complete() {
    let links = article_links("[Epoch](https://en.wikipedia.org/wiki/Epoch_(astronomy)).");
    assert_eq!(
        links,
        BTreeSet::from(["https://en.wikipedia.org/wiki/Epoch_(astronomy)".to_owned()])
    );
    let links = article_links(
        "[Orbit](https://en.wikipedia.org/wiki/Orbit#Types). [Orbit](https://en.wikipedia.org/wiki/Orbit#Types)",
    );
    assert_eq!(links.len(), 1);
    assert!(links.contains("https://en.wikipedia.org/wiki/Orbit#Types"));
}

#[test]
#[ignore = "requires HTTP access; run separately from the offline gate"]
fn given_wikipedia_links_when_fetched_then_english_articles_resolve() {
    // HEAD checks link metadata only; Wikipedia is reader help, not a formula source.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut text = PAGE.to_owned();
    for entry in std::fs::read_dir(root.join("src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "rs") {
            text.push_str(&std::fs::read_to_string(path).unwrap());
        }
    }
    let links = article_links(&text);
    assert!(!links.is_empty());
    if !tool_present::tool_present("node", "--version") {
        return;
    }
    let output = std::process::Command::new("node")
        .args([
            "--input-type=module",
            "-e",
            r"
const urls = process.argv.slice(1);
const failures = await Promise.all(urls.map(async url => {
  try {
    const response = await fetch(url, { method: 'HEAD', signal: AbortSignal.timeout(3000) });
    if (response.status !== 200 || !response.url.startsWith('https://en.wikipedia.org/wiki/')) {
      return `${url}: HTTP ${response.status} at ${response.url}`;
    }
  } catch (error) { return `${url}: ${error.message}`; }
  return null;
}));
const bad = failures.filter(Boolean);
console.log(`${urls.length} article links checked; ${bad.length} failed`);
for (const failure of bad) console.error(failure);
process.exitCode = Number(bad.length !== 0);
",
        ])
        .args(links)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
