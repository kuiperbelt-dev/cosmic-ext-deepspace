//! What a start does with things that name the app by its earlier ID.

use std::process::Command;

#[test]
fn the_default_app_choice_gets_the_new_id() {
    let home = tempfile::tempdir().unwrap();
    let list = home.path().join(".config/mimeapps.list");
    std::fs::create_dir_all(list.parent().unwrap()).unwrap();
    std::fs::write(
        &list,
        "[Default Applications]\ninode/directory=io.github.prestonbrown.cosmic-ext-deepspace.desktop;\n",
    )
    .unwrap();
    let status = Command::new(env!("CARGO_BIN_EXE_cosmic-ext-deepspace"))
        .arg("--version")
        .env_clear()
        .env("HOME", home.path())
        .output()
        .unwrap()
        .status;
    assert!(status.success());
    assert_eq!(
        std::fs::read_to_string(&list).unwrap(),
        "[Default Applications]\ninode/directory=dev.kuiperbelt.Deepspace.desktop;\n"
    );
}
