use std::collections::HashMap;
use std::io::Read;
use std::str;

use img_parts::png::Png;

pub fn parse_t_ext_chunk(data: Vec<u8>) -> HashMap<String, String> {
    let mut result = HashMap::new();
    let mut start = 0;

    while start < data.len() {
        // null separator (end of keyword)
        if let Some(null_pos) = data[start..].iter().position(|&b| b == 0) {
            let keyword_end = start + null_pos;
            let keyword = &data[start..keyword_end];
            let text_start = keyword_end + 1;

            let next_entry = data[text_start..]
                .iter()
                .position(|&b| b == 0)
                .map(|p| text_start + p)
                .unwrap_or(data.len());

            let text = &data[text_start..next_entry];

            if let (Ok(k), Ok(v)) = (str::from_utf8(keyword), str::from_utf8(text)) {
                result.insert(k.to_string(), v.to_string());
            }

            start = next_entry;
            if start < data.len() && data[start] == 0 {
                start += 1;
            }
        } else {
            break;
        }
    }

    result
}

pub fn parse_z_txt_chunk(data: Vec<u8>) -> HashMap<String, String> {
    let mut result = HashMap::new();

    // null separator
    if let Some(null_pos) = data.iter().position(|&b| b == 0) {
        let keyword = &data[..null_pos];

        // compression method (should be 0 for zlib)
        if data.len() > null_pos + 2 && data[null_pos + 1] == 0 {
            let compressed_text = &data[null_pos + 2..];

            // zlib crate needed for decompression
            let mut decoder = compressed_text;
            let mut decompressed = Vec::new();
            if decoder.read_to_end(&mut decompressed).is_ok() {
                if let (Ok(k), Ok(v)) = (str::from_utf8(keyword), str::from_utf8(&decompressed)) {
                    result.insert(k.to_string(), v.to_string());
                }
            }
        }
    }
    result
}

pub fn parse_i_txt_chunk(data: Vec<u8>) -> HashMap<String, String> {
    let mut result = HashMap::new();

    // null separator
    if let Some(null_pos) = data.iter().position(|&b| b == 0) {
        let keyword = &data[..null_pos];
        let mut idx = null_pos + 1;

        // Check if enough bytes for compression flag and method
        if data.len() <= idx + 1 {
            return result;
        }

        let compression_flag = data[idx];
        idx += 1;
        let _compression_method = data[idx];
        idx += 1;

        // null separator for language
        if let Some(lang_end) = data[idx..].iter().position(|&b| b == 0) {
            let _lang_tag = &data[idx..idx + lang_end];
            idx += lang_end + 1;

            // null separator for translated keyword
            if let Some(trans_end) = data[idx..].iter().position(|&b| b == 0) {
                let _trans_keyword = &data[idx..idx + trans_end];
                idx += trans_end + 1;

                let text_bytes = &data[idx..];

                if compression_flag == 0 {
                    if let (Ok(k), Ok(v)) = (
                        std::str::from_utf8(keyword),
                        std::str::from_utf8(text_bytes),
                    ) {
                        result.insert(k.to_string(), v.to_string());
                    }
                } else {
                    if let Ok(k) = std::str::from_utf8(keyword) {
                        result.insert(k.to_string(), "[compressed text not supported]".to_string());
                    }
                }
            }
        }
    }

    result
}

pub fn parse_text_chunk(png_file: &Png) -> HashMap<String, String> {
    let mut result = HashMap::new();

    let text_chunks = png_file.chunks();

    for chunk in text_chunks {
        let chunk_type = String::from_utf8(chunk.kind().to_vec()).unwrap_or_default();
        let chunk_contents = chunk.contents().to_vec();

        match chunk_type.as_str() {
            "tEXt" => {
                let parsed = parse_t_ext_chunk(chunk_contents);
                result.extend(parsed);
            }
            "zTXt" => {
                let parsed = parse_z_txt_chunk(chunk_contents);
                result.extend(parsed);
            }
            "iTXt" => {
                let parsed = parse_i_txt_chunk(chunk_contents);
                result.extend(parsed);
            }
            _ => {}
        }
    }

    result
}
