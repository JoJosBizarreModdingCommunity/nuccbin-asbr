use serde_json::Value;
use std::{fs, path::Path, process::Command};

#[test]
fn stageinfo_cli_export_edit_add_repack() {
    let root = std::env::temp_dir().join(format!("nuccbin-stageinfo-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let input = root.join("StageInfo.bin.xfbin");
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/StageInfo.bin.xfbin"),
        &input,
    )
    .unwrap();
    let folder = root.join("StageInfo.bin");
    let json = folder.join("stageInfo.json");
    let run = |path: &Path| {
        Command::new(env!("CARGO_BIN_EXE_nuccbin"))
            .arg(path)
            .current_dir(&root)
            .output()
            .unwrap()
    };
    assert!(run(&input).status.success());
    let original: Value = serde_json::from_slice(&fs::read(&json).unwrap()).unwrap();
    assert_eq!(original["stages"].as_array().unwrap().len(), 19);
    assert!(run(&folder).status.success());
    assert!(run(&input).status.success());
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(&json).unwrap()).unwrap(),
        original
    );
    let mut edited = original.clone();
    let mut clone = edited["stages"][0].clone();
    clone["name"] = "STAGE_1_CUSTOM_TEST".into();
    clone["files"][0] = "data/stage/HIGH_SPEC/custom.xfbin".into();
    edited["stages"].as_array_mut().unwrap().push(clone);
    fs::write(&json, serde_json::to_vec_pretty(&edited).unwrap()).unwrap();
    assert!(run(&folder).status.success());
    assert!(run(&input).status.success());
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(&json).unwrap()).unwrap(),
        edited
    );
    // Invalid edits fail before overwriting the original container.
    let before = fs::read(&input).unwrap();
    edited["version"] = 1000.into();
    fs::write(&json, serde_json::to_vec(&edited).unwrap()).unwrap();
    assert!(!run(&folder).status.success());
    assert_eq!(fs::read(&input).unwrap(), before);
    let resolved = root.canonicalize().unwrap();
    assert!(resolved.starts_with(std::env::temp_dir().canonicalize().unwrap()));
    assert_eq!(resolved.file_name(), root.file_name());
    fs::remove_dir_all(resolved).unwrap();
}
