/// CRC-32/BZIP2: polynomial 0x04C11DB7, no reflection, initial and final XOR
/// 0xFFFFFFFF. ASBR uses this variant for StageInfo name hashes.
pub fn crc32_bzip2(data: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for &byte in data {
        crc ^= (byte as u32) << 24;
        for _ in 0..8 {
            crc = (crc << 1) ^ if crc & 0x80000000 != 0 { 0x04c11db7 } else { 0 };
        }
    }
    crc ^ u32::MAX
}
