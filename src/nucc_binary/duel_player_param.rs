//! duelPlayerParam.xfbin: one `<code>prm_bas` chunk per character, each a
//! 0x24c-byte little-endian record. The game copies the record whole into its
//! character table (loader at ASBR.exe 0x3f403c, lookup 0x3f476c).
//!
//! Named fields are confirmed by the game's code or by the values across every
//! stock character; `unk_XXX` fields are named by their offset and kept as-is.

use serde::{Deserialize, Serialize};

use super::{NuccBinaryParsed, NuccBinaryType};

pub const RECORD_SIZE: usize = 0x24c;

/// Bone entry (0x28 bytes): two values and a bone name such as `neck`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Bone {
    pub unk_0: i32,
    pub unk_4: i32,
    pub name: String,
}

/// Movement set (0x24 bytes): four whole numbers, then five decimals.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Movement {
    pub ints: [i32; 4],
    pub floats: [f32; 5],
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct DuelPlayerParam {
    /// 0x000. Always 1001; the loader compares it with a fixed value.
    pub version: i32,
    /// 0x004. The character's code; matches the chunk name `<code>prm_bas`.
    pub code: String,
    /// 0x00c. Whose animations the character uses.
    pub motion_code: String,
    /// 0x014. Model code per costume (16 entries); entry 0 is the default and is
    /// used when a costume's entry is empty.
    pub costume_models: Vec<String>,
    /// 0x094. Code of the Stand or horse, empty when there is none.
    pub companion_code: String,
    /// 0x09c.
    pub unk_09c: i32,
    /// 0x0a0. Four bone entries (stock: neck, spine, trall, unnamed).
    pub bones: Vec<Bone>,
    /// 0x140.
    pub unk_140: [i32; 2],
    /// 0x148. 800-1050 on stock characters (Jonathan 1000).
    pub unk_148: i32,
    /// 0x14c..0x158.
    pub unk_14c: i32,
    pub unk_150: i32,
    pub unk_154: i32,
    pub unk_158: i32,
    /// 0x15c.
    pub unk_15c: [f32; 3],
    /// 0x168.
    pub unk_168: [i32; 7],
    /// 0x184. Three movement sets.
    pub movement: Vec<Movement>,
    /// 0x1f0.
    pub unk_1f0: i32,
    /// 0x1f4. 1 = playable, 2 = not playable (Stands, horses, helpers),
    /// 10000+ = DLC character (ownership is checked).
    pub availability: i32,
    /// 0x1f8. Lowest game patch the character loads on (100 = base game).
    pub patch: i32,
    /// 0x1fc. Gimmick name, e.g. `CORPSE_GET`, or empty.
    pub gimmick: String,
    /// 0x21c. Battle style: 1 Dio, 2 Hamon, 3 Pillar Men, 4 Stand, 5 Johnny,
    /// 6 Baoh, 7 Speedwagon; -1 when not playable.
    pub style: i32,
    /// 0x220. Registration key; unique per playable character, -1 otherwise.
    /// Used by the customize menu.
    pub registration_key_a: i32,
    /// 0x224. Second registration key; same rules.
    pub registration_key_b: i32,
    /// 0x228.
    pub unk_228: i32,
    /// 0x22c.
    pub unk_22c: i32,
    /// 0x230.
    pub unk_230: [i32; 7],
}

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn i32(&mut self) -> i32 {
        let v = i32::from_le_bytes(self.data[self.at..self.at + 4].try_into().unwrap());
        self.at += 4;
        v
    }
    fn f32(&mut self) -> f32 {
        let v = f32::from_le_bytes(self.data[self.at..self.at + 4].try_into().unwrap());
        self.at += 4;
        v
    }
    fn string(&mut self, size: usize) -> String {
        let field = &self.data[self.at..self.at + size];
        self.at += size;
        let end = field.iter().position(|&b| b == 0).unwrap_or(size);
        String::from_utf8_lossy(&field[..end]).to_string()
    }
    fn i32s<const N: usize>(&mut self) -> [i32; N] {
        std::array::from_fn(|_| self.i32())
    }
    fn f32s<const N: usize>(&mut self) -> [f32; N] {
        std::array::from_fn(|_| self.f32())
    }
}

fn put_string(out: &mut Vec<u8>, text: &str, size: usize, field: &str) {
    let bytes = text.as_bytes();
    assert!(bytes.len() < size, "{} \"{}\" is longer than {} characters", field, text, size - 1);
    out.extend_from_slice(bytes);
    out.resize(out.len() + size - bytes.len(), 0);
}

impl From<&[u8]> for DuelPlayerParam {
    fn from(data: &[u8]) -> Self {
        assert!(data.len() == RECORD_SIZE, "duelPlayerParam record is {} bytes, expected {}", data.len(), RECORD_SIZE);
        let mut r = Reader { data, at: 0 };
        Self {
            version: r.i32(),
            code: r.string(8),
            motion_code: r.string(8),
            costume_models: (0..16).map(|_| r.string(8)).collect(),
            companion_code: r.string(8),
            unk_09c: r.i32(),
            bones: (0..4).map(|_| Bone { unk_0: r.i32(), unk_4: r.i32(), name: r.string(32) }).collect(),
            unk_140: r.i32s(),
            unk_148: r.i32(),
            unk_14c: r.i32(),
            unk_150: r.i32(),
            unk_154: r.i32(),
            unk_158: r.i32(),
            unk_15c: r.f32s(),
            unk_168: r.i32s(),
            movement: (0..3).map(|_| Movement { ints: r.i32s(), floats: r.f32s() }).collect(),
            unk_1f0: r.i32(),
            availability: r.i32(),
            patch: r.i32(),
            gimmick: r.string(32),
            style: r.i32(),
            registration_key_a: r.i32(),
            registration_key_b: r.i32(),
            unk_228: r.i32(),
            unk_22c: r.i32(),
            unk_230: r.i32s(),
        }
    }
}

impl From<DuelPlayerParam> for Vec<u8> {
    fn from(p: DuelPlayerParam) -> Self {
        assert!(p.costume_models.len() == 16, "costume_models needs exactly 16 entries (use \"\" for unused)");
        assert!(p.bones.len() == 4, "bones needs exactly 4 entries");
        assert!(p.movement.len() == 3, "movement needs exactly 3 entries");
        let mut out = Vec::with_capacity(RECORD_SIZE);
        let i32s = |out: &mut Vec<u8>, values: &[i32]| values.iter().for_each(|v| out.extend_from_slice(&v.to_le_bytes()));
        let f32s = |out: &mut Vec<u8>, values: &[f32]| values.iter().for_each(|v| out.extend_from_slice(&v.to_le_bytes()));
        i32s(&mut out, &[p.version]);
        put_string(&mut out, &p.code, 8, "code");
        put_string(&mut out, &p.motion_code, 8, "motion_code");
        for model in &p.costume_models {
            put_string(&mut out, model, 8, "costume_models");
        }
        put_string(&mut out, &p.companion_code, 8, "companion_code");
        i32s(&mut out, &[p.unk_09c]);
        for bone in &p.bones {
            i32s(&mut out, &[bone.unk_0, bone.unk_4]);
            put_string(&mut out, &bone.name, 32, "bones.name");
        }
        i32s(&mut out, &p.unk_140);
        i32s(&mut out, &[p.unk_148, p.unk_14c, p.unk_150, p.unk_154, p.unk_158]);
        f32s(&mut out, &p.unk_15c);
        i32s(&mut out, &p.unk_168);
        for movement in &p.movement {
            i32s(&mut out, &movement.ints);
            f32s(&mut out, &movement.floats);
        }
        i32s(&mut out, &[p.unk_1f0, p.availability, p.patch]);
        put_string(&mut out, &p.gimmick, 32, "gimmick");
        i32s(&mut out, &[p.style, p.registration_key_a, p.registration_key_b, p.unk_228, p.unk_22c]);
        i32s(&mut out, &p.unk_230);
        assert_eq!(out.len(), RECORD_SIZE);
        out
    }
}

impl NuccBinaryParsed for DuelPlayerParam {
    fn binary_type(&self) -> NuccBinaryType {
        NuccBinaryType::DuelPlayerParam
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_roundtrips_through_json() {
        let mut raw = vec![0u8; RECORD_SIZE];
        raw[0..4].copy_from_slice(&1001i32.to_le_bytes());
        raw[4..10].copy_from_slice(b"9jnt01");
        raw[0x0c..0x12].copy_from_slice(b"1jnt01");
        raw[0xa8..0xac].copy_from_slice(b"neck");
        raw[0x194..0x198].copy_from_slice(&4.5f32.to_le_bytes());
        raw[0x1f4..0x1f8].copy_from_slice(&1i32.to_le_bytes());
        raw[0x1f8..0x1fc].copy_from_slice(&100i32.to_le_bytes());
        raw[0x1fc..0x206].copy_from_slice(b"CORPSE_GET");
        raw[0x220..0x224].copy_from_slice(&61i32.to_le_bytes());
        let parsed = DuelPlayerParam::from(&raw[..]);
        assert_eq!(parsed.code, "9jnt01");
        assert_eq!(parsed.motion_code, "1jnt01");
        assert_eq!(parsed.bones[0].name, "neck");
        assert_eq!(parsed.movement[0].floats[0], 4.5);
        assert_eq!((parsed.availability, parsed.patch, parsed.registration_key_a), (1, 100, 61));
        assert_eq!(parsed.gimmick, "CORPSE_GET");
        let json = NuccBinaryParsed::serialize(&parsed);
        let back: Vec<u8> = <DuelPlayerParam as NuccBinaryParsed>::deserialize(&json).into();
        assert_eq!(back, raw);
    }
}
