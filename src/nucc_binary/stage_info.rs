use binrw::io::{Cursor, Seek, SeekFrom};
use binrw::{binrw, BinReaderExt, BinWriterExt, NullString};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use nuccbin::util::crc32::crc32_bzip2;

use super::{NuccBinaryParsed, NuccBinaryType, HEADER_SIZE};

// ASBR StageInfo v1003. The XFBIN library handles the outer size word.
#[binrw]
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Object {
    #[serde(skip)]
    pub object_path_ptr: i64,
    #[serde(skip)]
    pub object_name_ptr: i64,
    #[serde(skip)]
    pub position_path_ptr: i64,
    #[serde(skip)]
    pub position_name_ptr: i64,

    #[br(count = 24)]
    #[serde(with = "hex::serde")]
    pub raw_20_37: Vec<u8>,

    #[brw(ignore)]
    pub object_path: String,
    #[brw(ignore)]
    pub object_name: String,
    #[brw(ignore)]
    pub position_path: String,
    #[brw(ignore)]
    pub position_name: String,
}

#[binrw]
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Entry {
    #[serde(skip)]
    pub name_ptr: i64,
    #[serde(skip)]
    #[br(assert(file_count <= 65536))]
    pub file_count: u32,
    #[br(count = 4)]
    #[serde(with = "hex::serde")]
    pub reserved_0c_0f: Vec<u8>,
    #[serde(skip)]
    pub files_ptr: i64,
    #[serde(skip)]
    #[br(assert(object_count <= 65536))]
    pub object_count: u32,
    #[br(count = 4)]
    #[serde(with = "hex::serde")]
    pub reserved_1c_1f: Vec<u8>,
    #[serde(skip)]
    pub objects_ptr: i64,
    #[br(count = 136)]
    #[serde(with = "hex::serde")]
    pub raw_28_af: Vec<u8>,

    #[brw(ignore)]
    pub name: String,
    #[brw(ignore)]
    pub files: Vec<String>,
    #[brw(ignore)]
    pub objects: Vec<Object>,
}

#[binrw]
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StageInfo {
    #[br(assert(version == 1003))]
    pub version: u32,
    #[serde(skip)]
    #[br(assert(entry_count <= 4096))]
    pub entry_count: u32,
    #[serde(skip)]
    pub entry_ptr: i64,
    #[br(count = entry_count)]
    pub stages: Vec<Entry>,
}

impl NuccBinaryParsed for StageInfo {
    fn binary_type(&self) -> NuccBinaryType {
        NuccBinaryType::StageInfo
    }

    fn extension(&self) -> String {
        String::from(".json")
    }

    fn serialize(&self) -> Vec<u8> {
        serde_json::to_string_pretty(self).unwrap().into()
    }

    fn deserialize(data: &[u8]) -> Self
    where
        Self: Sized,
    {
        serde_json::from_slice(data).unwrap()
    }
}

impl From<&[u8]> for StageInfo {
    fn from(data: &[u8]) -> Self {
        let mut reader = Cursor::new(data);
        let version = reader.read_le::<u32>().unwrap();
        assert_eq!(version, 1003, "Expected ASBR StageInfo v1003");
        let entry_count = reader.read_le::<u32>().unwrap();
        assert!(entry_count <= 4096, "Stage count exceeds limit");
        let entry_ptr = reader.read_le::<i64>().unwrap();

        fn array_start(
            reader: &mut Cursor<&[u8]>,
            ptr: i64,
            offset: u64,
            count: u32,
            stride: u64,
        ) -> u64 {
            let start = (offset as i64).checked_add(ptr).expect("Pointer overflow");
            assert!(start >= 0, "Negative StageInfo pointer");
            let start = start as u64;
            let end = start
                .checked_add(count as u64 * stride)
                .expect("Array overflow");
            assert!(
                end <= reader.get_ref().len() as u64,
                "StageInfo array outside payload"
            );
            reader.seek(SeekFrom::Start(start)).unwrap();
            start
        }

        fn read_string_from_ptr(
            reader: &mut Cursor<&[u8]>,
            ptr: i64,
            current_offset: u64,
        ) -> String {
            if ptr != 0 {
                array_start(reader, ptr, current_offset, 0, 1);
                let value = reader.read_le::<NullString>().unwrap();
                assert!(value.0.is_ascii(), "StageInfo strings must be ASCII");
                value.to_string()
            } else {
                String::from("")
            }
        }

        let start = array_start(&mut reader, entry_ptr, 8, entry_count, 0xb0);
        let mut stages = Vec::new();
        stages.reserve_exact(entry_count as usize);
        for _ in 0..entry_count {
            stages.push(reader.read_le::<Entry>().unwrap());
        }

        for (i, entry) in stages.iter_mut().enumerate() {
            let current_offset = start + i as u64 * 0xb0;
            entry.name = read_string_from_ptr(&mut reader, entry.name_ptr, current_offset);
            let files_start = array_start(
                &mut reader,
                entry.files_ptr,
                current_offset + 0x10,
                entry.file_count,
                8,
            );
            for j in 0..entry.file_count {
                let offset = files_start + j as u64 * 8;
                reader.seek(SeekFrom::Start(offset)).unwrap();
                let ptr = reader.read_le::<i64>().unwrap();
                entry
                    .files
                    .push(read_string_from_ptr(&mut reader, ptr, offset));
            }
            let objects_start = array_start(
                &mut reader,
                entry.objects_ptr,
                current_offset + 0x20,
                entry.object_count,
                0x38,
            );
            for _ in 0..entry.object_count {
                entry.objects.push(reader.read_le::<Object>().unwrap());
            }
            for (j, object) in entry.objects.iter_mut().enumerate() {
                let offset = objects_start + j as u64 * 0x38;
                object.object_path =
                    read_string_from_ptr(&mut reader, object.object_path_ptr, offset);
                object.object_name =
                    read_string_from_ptr(&mut reader, object.object_name_ptr, offset + 8);
                object.position_path =
                    read_string_from_ptr(&mut reader, object.position_path_ptr, offset + 16);
                object.position_name =
                    read_string_from_ptr(&mut reader, object.position_name_ptr, offset + 24);
            }
        }

        let stage_info = Self {
            version,
            entry_count,
            entry_ptr,
            stages,
        };
        validate(&stage_info).unwrap();
        stage_info
    }
}

impl From<StageInfo> for Vec<u8> {
    fn from(mut stage_info: StageInfo) -> Self {
        validate(&stage_info).unwrap();
        let mut writer = Cursor::new(Vec::new());
        stage_info.entry_count = stage_info.stages.len() as u32;
        for entry in &mut stage_info.stages {
            entry.file_count = entry.files.len() as u32;
            entry.object_count = entry.objects.len() as u32;
            entry.name_ptr = 0;
            entry.files_ptr = 0;
            entry.objects_ptr = 0;
            for object in &mut entry.objects {
                object.object_path_ptr = 0;
                object.object_name_ptr = 0;
                object.position_path_ptr = 0;
                object.position_name_ptr = 0;
            }
        }
        writer.write_le(&1003u32).unwrap();
        writer.write_le(&stage_info.entry_count).unwrap();
        writer.write_le(&8i64).unwrap();
        writer.write_le(&stage_info.stages).unwrap();

        fn align_end(writer: &mut Cursor<Vec<u8>>) -> u64 {
            let pos = writer.seek(SeekFrom::End(0)).unwrap();
            writer
                .write_le(&vec![0u8; ((8 - pos % 8) % 8) as usize])
                .unwrap();
            writer.seek(SeekFrom::End(0)).unwrap()
        }

        fn write_ptr(writer: &mut Cursor<Vec<u8>>, current_offset: u64, target: u64) {
            writer.seek(SeekFrom::Start(current_offset)).unwrap();
            writer
                .write_le(&(target as i64 - current_offset as i64))
                .unwrap();
        }

        fn write_ptr_to_string(
            writer: &mut Cursor<Vec<u8>>,
            string: &String,
            current_offset: u64,
            adjustment: u64,
        ) {
            if !string.is_empty() {
                let string_pos = align_end(writer);
                writer.write_le(&NullString::from(string.clone())).unwrap();
                align_end(writer);
                write_ptr(writer, current_offset + adjustment, string_pos);
            }
        }

        for (i, entry) in stage_info.stages.iter().enumerate() {
            let current_offset = (HEADER_SIZE + i * 0xb0) as u64;
            write_ptr_to_string(&mut writer, &entry.name, current_offset, 0);
            // Arrays must be owned by each stage: the native loader relocates them in place.
            let files_start = align_end(&mut writer);
            writer.write_le(&vec![0i64; entry.files.len()]).unwrap();
            write_ptr(&mut writer, current_offset + 0x10, files_start);
            for (j, file) in entry.files.iter().enumerate() {
                write_ptr_to_string(&mut writer, file, files_start + j as u64 * 8, 0);
            }
            let objects_start = align_end(&mut writer);
            writer.write_le(&entry.objects).unwrap();
            write_ptr(&mut writer, current_offset + 0x20, objects_start);
            for (j, object) in entry.objects.iter().enumerate() {
                let offset = objects_start + j as u64 * 0x38;
                write_ptr_to_string(&mut writer, &object.object_path, offset, 0);
                write_ptr_to_string(&mut writer, &object.object_name, offset, 8);
                write_ptr_to_string(&mut writer, &object.position_path, offset, 16);
                write_ptr_to_string(&mut writer, &object.position_name, offset, 24);
            }
        }
        writer.into_inner()
    }
}

fn validate(stage_info: &StageInfo) -> Result<(), String> {
    if stage_info.version != 1003 || stage_info.stages.len() > 4096 {
        return Err("Expected StageInfo v1003 with at most 4096 stages".into());
    }
    let mut ids = HashSet::new();
    for stage in &stage_info.stages {
        if !stage.name.starts_with("STAGE_")
            || stage.name.len() <= 6
            || !stage
                .name
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
        {
            return Err(format!("Invalid StageInfo name: {}", stage.name));
        }
        if !ids.insert(crc32_bzip2(stage.name.as_bytes())) {
            return Err(format!("Duplicate stage name/hash: {}", stage.name));
        }
        if stage.files.len() > 65536
            || stage.objects.len() > 65536
            || stage.reserved_0c_0f.len() != 4
            || stage.reserved_1c_1f.len() != 4
            || stage.raw_28_af.len() != 0x88
        {
            return Err(format!(
                "Invalid array or raw field length in {}",
                stage.name
            ));
        }
        for s in stage.files.iter().chain(stage.objects.iter().flat_map(|o| {
            [
                &o.object_path,
                &o.object_name,
                &o.position_path,
                &o.position_name,
            ]
        })) {
            if !s.is_ascii() || s.contains('\0') {
                return Err("StageInfo strings must be ASCII without NULs".into());
            }
        }
        if stage.objects.iter().any(|o| o.raw_20_37.len() != 24) {
            return Err("Object raw_20_37 must contain 24 bytes".into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn read(data: &[u8]) -> std::result::Result<StageInfo, Box<dyn std::any::Any + Send>> {
        std::panic::catch_unwind(|| StageInfo::from(data))
    }
    fn write(info: &StageInfo) -> std::result::Result<Vec<u8>, Box<dyn std::any::Any + Send>> {
        std::panic::catch_unwind(|| Vec::from(info.clone()))
    }
    fn json(info: &StageInfo) -> serde_json::Value {
        serde_json::to_value(info).unwrap()
    }
    fn put_word(data: &mut [u8], at: usize, word: u32) {
        let mut writer = Cursor::new(data);
        writer.set_position(at as u64);
        writer.write_le(&word).unwrap();
    }
    fn relative(data: &[u8], at: usize) -> std::result::Result<usize, String> {
        let mut reader = Cursor::new(data);
        reader.set_position(at as u64);
        Ok((at as i64 + reader.read_le::<i64>().unwrap()) as usize)
    }
    fn stock() -> Vec<u8> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/StageInfo.bin.xfbin");
        let file = xfbin::read_xfbin(&path).unwrap();
        file.get_chunks_by_type(xfbin::nucc_chunk::NuccChunkType::NuccChunkBinary)[0]
            .downcast_ref::<xfbin::nucc::NuccBinary>()
            .unwrap()
            .data
            .clone()
    }
    #[test]
    fn stock_roundtrip_and_independent_clone() {
        let mut info = read(&stock()).unwrap();
        assert_eq!(info.stages.len(), 19);
        assert_eq!(json(&read(&write(&info).unwrap()).unwrap()), json(&info));
        assert_eq!(crc32_bzip2(b"STAGE_1_JOESTAR_MANSION"), 0xca0770f7);
        let mut clone = info.stages[0].clone();
        clone.name = "STAGE_1_TEST_CLONE".into();
        // Nonzero unknown data must survive, too.
        clone.reserved_0c_0f = vec![1, 2, 3, 4];
        clone.reserved_1c_1f = vec![5, 6, 7, 8];
        info.stages.push(clone);
        let output = write(&info).unwrap();
        assert_eq!(json(&read(&output).unwrap()), json(&info));
        for delta in [0x10, 0x20] {
            assert_ne!(
                relative(&output, 16 + delta).unwrap(),
                relative(&output, 16 + 19 * 0xb0 + delta).unwrap()
            );
        }
    }
    #[test]
    fn rejects_malformed_data_and_invalid_edits() {
        let source = stock();
        for length in [0, 4, 15, 100] {
            assert!(read(&source[..length]).is_err());
        }
        let mut bad = source.clone();
        put_word(&mut bad, 0, 1000);
        assert!(read(&bad).is_err());
        bad = source.clone();
        put_word(&mut bad, 4, u32::MAX);
        assert!(read(&bad).is_err());
        for offset in [i64::MIN, i64::MAX] {
            bad = source.clone();
            bad[8..16].copy_from_slice(&offset.to_le_bytes());
            assert!(read(&bad).is_err());
        }
        let mut info = read(&source).unwrap();
        info.stages.push(info.stages[0].clone());
        assert!(write(&info).is_err());
        info.stages.pop();
        info.stages[0].raw_28_af.pop();
        assert!(write(&info).is_err());
    }
}
