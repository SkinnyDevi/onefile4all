use std::collections::HashMap;
use std::io::{self, Write};

use flate2::Compression;
use flate2::write::ZlibEncoder;
use img_parts::png::Png;
use img_parts::{Bytes, png::PngChunk as Chunk};

fn encode_single_t_ext(key: &str, value: &str) -> Option<Vec<u8>> {
    let key_bytes = key.as_bytes();
    if key_bytes.is_empty() || key_bytes.len() > 79 || key_bytes.contains(&0) {
        return None;
    }
    let mut data = Vec::with_capacity(key_bytes.len() + 1 + value.as_bytes().len());
    data.extend_from_slice(key_bytes);
    data.push(0);
    data.extend_from_slice(value.as_bytes());
    Some(data)
}

pub fn create_t_ext_chunks(text_data: &HashMap<String, String>) -> Vec<Chunk> {
    let mut chunks = Vec::new();
    for (key, value) in text_data {
        if let Some(data) = encode_single_t_ext(key, value) {
            chunks.push(Chunk::new(*b"tEXt", Bytes::from(data)));
        }
    }
    chunks
}

fn encode_single_z_txt(key: &str, value: &str) -> Option<Vec<u8>> {
    let key_bytes = key.as_bytes();
    if key_bytes.is_empty() || key_bytes.len() > 79 || key_bytes.contains(&0) {
        return None;
    }
    let mut data = Vec::with_capacity(key_bytes.len() + 2);
    data.extend_from_slice(key_bytes);
    data.push(0);
    data.push(0); // deflate

    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    if encoder.write_all(value.as_bytes()).is_err() {
        return None;
    }
    let compressed = match encoder.finish() {
        Ok(c) => c,
        Err(_) => return None,
    };

    data.extend_from_slice(&compressed);
    Some(data)
}

pub fn create_z_txt_chunks(text_data: &HashMap<String, String>) -> Vec<Chunk> {
    let mut chunks = Vec::new();
    for (key, value) in text_data {
        if let Some(data) = encode_single_z_txt(key, value) {
            chunks.push(Chunk::new(*b"zTXt", Bytes::from(data)));
        }
    }
    chunks
}

fn encode_single_i_txt(
    key: &str,
    value: &str,
    lang_tag: &str,
    trans_key: &str,
    compress: bool,
) -> Option<Vec<u8>> {
    let key_bytes = key.as_bytes();
    if key_bytes.is_empty() || key_bytes.len() > 79 || key_bytes.contains(&0) {
        return None;
    }
    let lang_tag_bytes = lang_tag.as_bytes();
    let trans_key_bytes = trans_key.as_bytes();
    let mut data = Vec::new();
    data.extend_from_slice(key_bytes);
    data.push(0);
    data.push(if compress { 1 } else { 0 });
    data.push(0); // Compression method
    data.extend_from_slice(lang_tag_bytes);
    data.push(0);
    data.extend_from_slice(trans_key_bytes);
    data.push(0);
    if compress {
        let mut encoder =
            flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        if encoder.write_all(value.as_bytes()).is_err() {
            return None;
        }
        data.extend_from_slice(&encoder.finish().ok()?);
    } else {
        data.extend_from_slice(value.as_bytes());
    }
    Some(data)
}

pub fn create_i_txt_chunks(
    text_data: &HashMap<String, String>,
    lang_tag: &str, // Default = "en"
    trans_key_map: Option<&HashMap<String, String>>,
    compress_threshold: Option<usize>,
) -> Vec<Chunk> {
    let mut chunks = Vec::new();
    for (key, value) in text_data {
        let trans_key = trans_key_map
            .and_then(|map| map.get(key).map(|s| s.as_str()))
            .unwrap_or(key);
        let compress = compress_threshold
            .map(|threshold| value.as_bytes().len() > threshold)
            .unwrap_or(false);

        if let Some(data) = encode_single_i_txt(key, value, lang_tag, trans_key, compress) {
            chunks.push(Chunk::new(*b"iTXt", Bytes::from(data)));
        }
    }
    chunks
}

#[derive(Debug)]
pub enum PngTextChunkType<'a> {
    T_EXt,
    Z_TXt,
    I_TXt {
        lang_tag: &'a str,
        trans_key_map: Option<&'a HashMap<String, String>>,
        compress_threshold: Option<usize>,
    },
}

impl PngTextChunkType<'_> {
    fn as_str(&self) -> &str {
        match self {
            PngTextChunkType::T_EXt => "tEXt",
            PngTextChunkType::Z_TXt => "zTXt",
            PngTextChunkType::I_TXt { .. } => "iTXt",
        }
    }

    fn from_str(s: &str) -> Option<Self> {
        match s {
            "tEXt" => Some(PngTextChunkType::T_EXt),
            "zTXt" => Some(PngTextChunkType::Z_TXt),
            "iTXt" => Some(PngTextChunkType::I_TXt {
                lang_tag: "en",
                trans_key_map: None,
                compress_threshold: None,
            }),
            _ => None,
        }
    }
}

pub fn add_text_chunks(
    png: &mut Png,
    text_data: &HashMap<String, String>,
    chunk_type: PngTextChunkType,
) -> io::Result<()> {
    let new_chunks = match chunk_type {
        PngTextChunkType::T_EXt => create_t_ext_chunks(text_data),
        PngTextChunkType::Z_TXt => create_z_txt_chunks(text_data),
        PngTextChunkType::I_TXt {
            lang_tag,
            trans_key_map,
            compress_threshold,
        } => create_i_txt_chunks(text_data, lang_tag, trans_key_map, compress_threshold),
    };
    png.chunks_mut().extend(new_chunks);
    Ok(())
}
