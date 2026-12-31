//! The C number forms follow the shared list and keep the boundary contract.
use std::process::Command;

#[test]
fn number_form_inventory_is_complete_and_current() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let status = Command::new("python3")
        .args(["-I", "tools/gen_capi_number_forms.py", "--check"])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(status.success());
}
