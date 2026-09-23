use std::{fs, path::Path, process::Command};
use xfbin::{read_xfbin, nucc::NuccBinary, nucc_chunk::NuccChunkType};

fn payload(path: &Path) -> Vec<u8> {
    let file = read_xfbin(&path).unwrap();
    file.get_chunks_by_type(NuccChunkType::NuccChunkBinary)[0]
        .downcast_ref::<NuccBinary>().unwrap().data.clone()
}

#[test]
fn character_and_stage_xml_roundtrip_and_edit_from_another_directory() {
    let root = std::env::temp_dir().join(format!("nuccbin-extra-xml-{}", std::process::id()));
    let inputs = root.join("input files");
    fs::create_dir_all(&inputs).unwrap();
    for name in ["extraCharacterSelectParam", "extraStageSelectParam"] {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(format!("{}.bin.xfbin", name));
        let input = inputs.join(source.file_name().unwrap());
        fs::copy(source, &input).unwrap();
        let original = payload(&input);
        let exported = inputs.join(format!("{}.bin", name));
        let xml_path = exported.join(format!("{}.xml", name));
        let run = |path: &Path| {
            let result = Command::new(env!("CARGO_BIN_EXE_nuccbin")).arg(path).current_dir(&root).output().unwrap();
            assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
        };
        run(&input);
        let xml = fs::read(&xml_path).unwrap();
        assert!(!xml.is_empty() && !xml.contains(&0));
        assert!(std::str::from_utf8(&xml).unwrap().contains("<Extra"));
        run(&exported);
        assert_eq!(payload(&input), original, "no-edit payload roundtrip");
        let mut edited = xml.clone();
        edited.extend_from_slice("\n<!-- Español: roundtrip -->\n".as_bytes());
        fs::write(&xml_path, &edited).unwrap();
        run(&exported);
        let nuls = original.iter().rev().take_while(|&&b| b == 0).count();
        let mut expected = edited.clone(); expected.resize(expected.len() + nuls, 0);
        assert_eq!(payload(&input), expected, "edited XML and terminator");
        run(&input);
        assert_eq!(fs::read(xml_path).unwrap(), edited);
    }
    let resolved = root.canonicalize().unwrap();
    assert!(resolved.starts_with(std::env::temp_dir().canonicalize().unwrap()));
    assert_eq!(resolved.file_name(), root.file_name());
    fs::remove_dir_all(resolved).unwrap();
}
