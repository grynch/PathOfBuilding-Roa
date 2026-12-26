//! Share codes: the build XML, compressed with zlib and written as URL-safe base64.

use std::io::Read;

use crate::Error;

/// A share code comes from a stranger, so stop a small code from unpacking to a huge text.
/// Real builds are well under 1 MiB.
const MAX_XML_BYTES: u64 = 64 << 20;

/// Decodes like `common.base64.decode`: both alphabets are accepted and any other character is skipped.
pub(crate) fn decode_base64(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut buffer, mut bits) = (0u32, 0);
    for byte in text.bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => continue,
        };
        buffer = buffer << 6 | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
        }
    }
    out
}

/// Turns a share code into the build XML.
pub fn decode_share_code(code: &str) -> Result<String, Error> {
    let data = decode_base64(code);
    let mut xml = Vec::new();
    // The Lua Inflate accepts zlib and gzip data
    let result = if data.starts_with(&[0x1f, 0x8b]) {
        flate2::read::GzDecoder::new(&data[..])
            .take(MAX_XML_BYTES + 1)
            .read_to_end(&mut xml)
    } else {
        flate2::read::ZlibDecoder::new(&data[..])
            .take(MAX_XML_BYTES + 1)
            .read_to_end(&mut xml)
    };
    result.map_err(|error| Error::ShareCode(error.to_string()))?;
    if xml.len() as u64 > MAX_XML_BYTES {
        return Err(Error::ShareCode("the build is too large".to_string()));
    }
    Ok(String::from_utf8_lossy(&xml).into_owned())
}
