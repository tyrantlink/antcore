use anyhow::{Result, bail};

const CROCKFORD_ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

pub fn validate_convex_id(id: &str) -> Result<()> {
    if id.is_empty() {
        bail!("Convex ID cannot be empty");
    }

    let id_upper = id.to_uppercase();

    for char in id_upper.chars() {
        if !CROCKFORD_ALPHABET.contains(&(char as u8)) {
            bail!(
                "Invalid character '{char}' in Convex ID. Must use Crockford's Base32 alphabet"
            );
        }
    }

    let decoded = decode_base32_crockford(&id_upper)?;

    if decoded.len() < 19 {
        bail!(
            "Convex ID too short. Expected at least 19 bytes when decoded, \
             got {}",
            decoded.len()
        );
    }

    if decoded.is_empty() {
        bail!("Convex ID is empty after decoding");
    }

    let (_table_number, varint_len) = decode_varint(&decoded)?;

    let remaining_bytes = decoded.len() - varint_len;
    if remaining_bytes != 18 {
        bail!(
            "Invalid Convex ID structure. Expected 18 bytes after table number varint, got {remaining_bytes}"
        );
    }

    let timestamp_start = decoded.len() - 4;

    let Some(timestamp_bytes) =
        decoded.get(timestamp_start..timestamp_start + 2)
    else {
        bail!(
            "Invalid Convex ID structure. Expected 4 bytes after table number varint, got {}",
            decoded.len() - timestamp_start
        );
    };

    #[expect(
        clippy::indexing_slicing,
        reason = "timestamp_bytes is known to be in bounds"
    )]
    let _timestamp =
        u16::from_be_bytes([timestamp_bytes[0], timestamp_bytes[1]]);

    Ok(())
}

fn decode_base32_crockford(input: &str) -> Result<Vec<u8>> {
    let mut result = Vec::new();
    let mut buffer = 0_u64;
    let mut bits = 0;

    for char in input.chars() {
        let value = match char {
            '0' => 0,
            '1' => 1,
            '2' => 2,
            '3' => 3,
            '4' => 4,
            '5' => 5,
            '6' => 6,
            '7' => 7,
            '8' => 8,
            '9' => 9,
            'A' => 10,
            'B' => 11,
            'C' => 12,
            'D' => 13,
            'E' => 14,
            'F' => 15,
            'G' => 16,
            'H' => 17,
            'J' => 18,
            'K' => 19,
            'M' => 20,
            'N' => 21,
            'P' => 22,
            'Q' => 23,
            'R' => 24,
            'S' => 25,
            'T' => 26,
            'V' => 27,
            'W' => 28,
            'X' => 29,
            'Y' => 30,
            'Z' => 31,
            _ => {
                bail!("Invalid character '{char}' in base32 string");
            }
        };

        buffer = (buffer << 5) | value as u64;
        bits += 5;

        while bits >= 8 {
            bits -= 8;
            result.push((buffer >> bits) as u8);
            buffer &= (1_u64 << bits) - 1;
        }
    }

    Ok(result)
}

fn decode_varint(bytes: &[u8]) -> Result<(u64, usize)> {
    let mut result = 0_u64;
    let mut shift = 0;
    let mut pos = 0;

    for byte in bytes {
        if pos >= 10 {
            bail!("Varint too long");
        }

        result |= ((byte & 0x7f) as u64) << shift;
        pos += 1;

        if byte & 0x80 == 0 {
            return Ok((result, pos));
        }

        shift += 7;
        if shift >= 64 {
            bail!("Varint overflow");
        }
    }

    bail!("Incomplete varint");
}
