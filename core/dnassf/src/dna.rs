use anyhow::{anyhow, Result};

// Map base char to 2-bit value: A=00, C=01, G=10, T=11
fn base_to_bits(b: u8) -> Result<u8> {
    match b.to_ascii_uppercase() {
        b'A' => Ok(0b00),
        b'C' => Ok(0b01),
        b'G' => Ok(0b10),
        b'T' => Ok(0b11),
        _ => Err(anyhow!("invalid DNA base")),
    }
}

fn bits_to_base(v: u8) -> u8 {
    match v & 0b11 {
        0 => b'A',
        1 => b'C',
        2 => b'G',
        _ => b'T',
    }
}

// Input expected as ASCII DNA bases; returns 2-bit packed bytes and dna_length
pub fn encode_2bit_and_pack(input_bases: &[u8]) -> (Vec<u8>, usize) {
    let dna_len = input_bases.len();
    let mut out = Vec::with_capacity((dna_len + 3) / 4);
    let mut i = 0;
    while i < dna_len {
        let mut byte = 0u8;
        for j in 0..4 {
            let idx = i + j;
            let bits = if idx < dna_len { base_to_bits(input_bases[idx]).unwrap_or(0) } else { 0 };
            byte |= bits << (6 - j * 2);
        }
        out.push(byte);
        i += 4;
    }
    (out, dna_len)
}

pub fn unpack_and_decode_2bit(packed: &[u8], dna_len: Option<usize>) -> Result<Vec<u8>> {
    let total = dna_len.ok_or_else(|| anyhow!("dna_len required for unpack"))?;
    let mut out = Vec::with_capacity(total);
    let mut produced = 0usize;
    for &byte in packed {
        for shift in [6u8, 4, 2, 0] {
            if produced >= total { break; }
            let bits = (byte >> shift) & 0b11;
            out.push(bits_to_base(bits));
            produced += 1;
        }
        if produced >= total { break; }
    }
    Ok(out)
}


