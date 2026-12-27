// Roundtrip and new-character test for duelPlayerParam.xfbin.
// Needs a game file (not shipped): set DUEL_PLAYER_PARAM to its path.
use std::{collections::BTreeMap, fs, path::Path, process::Command};
use xfbin::{nucc::NuccBinary, nucc_chunk::NuccChunkType, read_xfbin};

fn records(path: &Path) -> BTreeMap<String, Vec<u8>> {
    read_xfbin(&path)
        .unwrap()
        .get_chunks_by_type(NuccChunkType::NuccChunkBinary)
        .iter()
        .map(|c| c.downcast_ref::<NuccBinary>().unwrap())
        .map(|b| (b.struct_info.chunk_name.clone(), b.data.clone()))
        .collect()
}

#[test]
fn duel_player_param_roundtrips_and_adds_characters() {
    let Ok(source) = std::env::var("DUEL_PLAYER_PARAM") else {
        eprintln!("DUEL_PLAYER_PARAM not set; skipped");
        return;
    };
    let root = std::env::temp_dir().join(format!("nuccbin-duel-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let input = root.join("duelPlayerParam.xfbin");
    fs::copy(&source, &input).unwrap();
    let original = records(&input);
    let folder = root.join("duelPlayerParam");
    let run = |path: &Path| {
        let result = Command::new(env!("CARGO_BIN_EXE_nuccbin")).arg(path).current_dir(&root).output().unwrap();
        assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    };

    run(&input);
    let json_count = fs::read_dir(&folder).unwrap().filter(|e| e.as_ref().unwrap().path().extension().unwrap() == "json").count();
    assert_eq!(json_count, original.len(), "one JSON file per character");
    run(&folder);
    assert_eq!(records(&input), original, "unchanged records after repack");

    let donor = fs::read_to_string(folder.join("1jnt01prm_bas.json")).unwrap();
    let new = donor.replacen("\"code\": \"1jnt01\"", "\"code\": \"9jnt01\"", 1);
    fs::write(folder.join("9jnt01prm_bas.json"), new).unwrap();
    run(&folder);
    run(&folder); // a second repack must not add it twice
    let after = records(&input);
    assert_eq!(after.len(), original.len() + 1);
    let added = &after["9jnt01prm_bas"];
    assert_eq!(added.len(), 0x24c);
    assert_eq!(&added[4..10], b"9jnt01");
    let mut expected = original["1jnt01prm_bas"].clone();
    expected[4..10].copy_from_slice(b"9jnt01");
    assert_eq!(added, &expected, "new character is the donor with the new code");
    for (name, data) in &original {
        assert_eq!(&after[name], data, "{} unchanged", name);
    }
}
