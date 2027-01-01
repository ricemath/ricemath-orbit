//! The five vector functions have resolved uncertainty marks.
#![cfg(test)]

#[test]
fn vector_uncertainty_marks_are_resolved() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("docs/number-forms");
    if !folder.is_dir() {
        eprintln!("number-form lists are absent in the unpacked package");
        return;
    }
    for (module, name) in [
        ("vector", "add"),
        ("vector", "cross"),
        ("vector", "dot"),
        ("vector", "norm"),
        ("vector", "sub"),
    ] {
        let text = std::fs::read_to_string(folder.join(format!("{module}.tsv"))).unwrap();
        let mut lines = text.lines();
        let reason = lines
            .next()
            .unwrap()
            .split('\t')
            .position(|c| c == "reason")
            .unwrap();
        let row = lines
            .find(|line| line.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name}: missing number-form row"));
        let reason = row.split('\t').nth(reason).unwrap();
        assert!(!reason.contains("to do"), "{module}::{name}: {reason}");
    }
}
