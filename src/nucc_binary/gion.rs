use binrw::binrw;
use serde::{Serialize, Deserialize};

use super::{NuccBinaryParsed, NuccBinaryType};

const SFX_NAME_LEN: usize = 0x40;
const FILEPATH_LEN: usize = 0x80;
const ANM_NAME_LEN: usize = 0x40;

#[binrw]
#[derive(Serialize, Deserialize, Debug)]
pub struct Entry {

    #[br(map = |x: Vec<u8>| String::from_utf8_lossy(&x).trim_end_matches('\u{0}').to_string(), count = SFX_NAME_LEN)] // Need to trim the null bytes
    #[bw(map = |x: &String| (x.clone() + String::from('\u{0}').repeat(SFX_NAME_LEN - x.len()).as_str()).into_bytes())]
    pub sfx_name_id: String,

    #[br(map = |x: Vec<u8>| String::from_utf8_lossy(&x).trim_end_matches('\u{0}').to_string(), count = FILEPATH_LEN)]
    #[bw(map = |x: &String| (x.clone() + String::from('\u{0}').repeat(FILEPATH_LEN - x.len()).as_str()).into_bytes())]
    pub filepath: String,

    #[br(map = |x: Vec<u8>| String::from_utf8_lossy(&x).trim_end_matches('\u{0}').to_string(), count = ANM_NAME_LEN)]
    #[bw(map = |x: &String| (x.clone() + String::from('\u{0}').repeat(ANM_NAME_LEN - x.len()).as_str()).into_bytes())]
    pub anm_name: String,

    // 0x100: a name such as "Shatter02", "Swing10" or "-1".
    #[br(map = |x: Vec<u8>| String::from_utf8_lossy(&x).trim_end_matches('\u{0}').to_string(), count = UNK1_LEN)]
    #[bw(map = |x: &String| (x.clone() + String::from('\u{0}').repeat(UNK1_LEN - x.len()).as_str()).into_bytes())]
    pub unk1: String,

    pub unk2: f32,
    pub unk3: f32,

    // 0x148: three flags (0 or 1).
    #[serde(default)]
    pub unk4: [u32; 3],

    // 0x154: 0 or 1.
    #[serde(default)]
    pub unk5: u32,

    // 0x158: up to five follow-up sound effect names, "" when unused.
    #[br(count = SUB_SFX_COUNT)]
    #[bw(assert(sub_sfx_name_ids.len() == SUB_SFX_COUNT, "sub_sfx_name_ids needs exactly 5 entries"))]
    #[serde(default = "empty_sub_sfx")]
    pub sub_sfx_name_ids: Vec<SfxName>,
}

const UNK1_LEN: usize = 0x40;
const SUB_SFX_COUNT: usize = 5;

#[binrw]
#[derive(Serialize, Deserialize, Debug, Default, Clone)]
#[serde(transparent)]
pub struct SfxName {
    #[br(map = |x: Vec<u8>| String::from_utf8_lossy(&x).trim_end_matches('\u{0}').to_string(), count = SFX_NAME_LEN)]
    #[bw(map = |x: &String| (x.clone() + String::from('\u{0}').repeat(SFX_NAME_LEN - x.len()).as_str()).into_bytes())]
    pub name: String,
}

fn empty_sub_sfx() -> Vec<SfxName> {
    vec![SfxName::default(); SUB_SFX_COUNT]
}

#[binrw]
#[derive(Serialize, Deserialize, Debug)]
pub struct Gion {
    #[bw(calc = entries.len() as u32)]
    pub entry_count: u32,

    // Differs per file (0, 500, ... 30000); kept so repacking preserves it.
    #[serde(default)]
    pub version: u32,

    #[br(count = entry_count)]
    pub entries: Vec<Entry>
}

impl NuccBinaryParsed for Gion {
    fn binary_type(&self) -> NuccBinaryType {
        NuccBinaryType::Gion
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