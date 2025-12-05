use anyhow::Result;
use flate2::write::{ZlibDecoder, ZlibEncoder};
use flate2::Compression;
use std::io::{Read, Write};

pub fn compress_zlib(input: &[u8]) -> Result<Vec<u8>> {
    let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
    enc.write_all(input)?;
    let out = enc.finish()?;
    Ok(out)
}

pub fn decompress_zlib(input: &[u8]) -> Result<Vec<u8>> {
    let mut dec = ZlibDecoder::new(Vec::new());
    dec.write_all(input)?;
    let mut out = dec.finish()?;
    // Some decoders require read; our approach writes-complete; ensure memory owned
    let mut owned = Vec::new();
    owned.append(&mut out);
    Ok(owned)
}


