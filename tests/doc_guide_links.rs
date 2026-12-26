//! Given the README and the guide pages in the repository, when their links are followed, then each target
//! exists. This test reads documents outside the crate package, so the package leaves it out
//! (see `include` in `Cargo.toml`); `tools/gate.sh` runs it in the repository.

const BASE: &str = "https://github.com/ricemath/ricemath-orbit/blob/main/";

#[test]
fn guide_links_resolve_and_index_covers_readme_tasks() -> Result<(), Box<dyn core::error::Error>> {
    // Given README tasks, when following documentation links, then each guide and index entry exists.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize()?;
    let guide = root.join("docs/guide");
    let index = std::fs::read_to_string(guide.join("index.md"))?;
    assert!(index.contains("## Which function do I need?"));
    for question in [
        "mean anomaly",
        "state vector",
        "time of flight",
        "delta-v",
        "sun-synchronous",
    ] {
        assert!(
            index.contains(question),
            "missing question or synonym: {question}"
        );
    }
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(&guide)? {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page)?;
        for link in text.split("](").skip(1) {
            let (target, _) = link.split_once(')').ok_or("unterminated link")?;
            let target = target.split('#').next().unwrap_or_default();
            if let Some(path) = target.strip_prefix(BASE) {
                // An absolute link of the README must name a file or folder of the repository.
                assert!(root.join(path).exists(), "missing target: {target}");
                continue;
            }
            if target.is_empty() || target.starts_with("https://") {
                continue;
            }
            let resolved = page
                .parent()
                .ok_or("missing parent")?
                .join(target)
                .canonicalize()?;
            assert!(
                resolved.starts_with(&root),
                "link leaves repository: {target}"
            );
        }
    }
    Ok(())
}
