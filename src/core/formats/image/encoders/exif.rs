use anyhow::{Result, anyhow};
use lazy_static::lazy_static;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum IfdType {
    Ifd0,
    Exif,
}

struct TagInfo {
    id: u16,
    typ: u16,
    ifd: IfdType,
}

struct Entry {
    tag: u16,
    typ: u16,
    count: u32,
    data: Vec<u8>,
}

lazy_static! {
    static ref KNOWN_TAGS: HashMap<String, TagInfo> = {
        let mut m = HashMap::new();
        m.insert(
            "Make".to_string(),
            TagInfo {
                id: 0x010f,
                typ: 2,
                ifd: IfdType::Ifd0,
            },
        );
        m.insert(
            "Model".to_string(),
            TagInfo {
                id: 0x0110,
                typ: 2,
                ifd: IfdType::Ifd0,
            },
        );
        m.insert(
            "Orientation".to_string(),
            TagInfo {
                id: 0x0112,
                typ: 3,
                ifd: IfdType::Ifd0,
            },
        );
        m.insert(
            "XResolution".to_string(),
            TagInfo {
                id: 0x011a,
                typ: 5,
                ifd: IfdType::Ifd0,
            },
        );
        m.insert(
            "YResolution".to_string(),
            TagInfo {
                id: 0x011b,
                typ: 5,
                ifd: IfdType::Ifd0,
            },
        );
        m.insert(
            "ResolutionUnit".to_string(),
            TagInfo {
                id: 0x0128,
                typ: 3,
                ifd: IfdType::Ifd0,
            },
        );
        m.insert(
            "Software".to_string(),
            TagInfo {
                id: 0x0131,
                typ: 2,
                ifd: IfdType::Ifd0,
            },
        );
        m.insert(
            "DateTime".to_string(),
            TagInfo {
                id: 0x0132,
                typ: 2,
                ifd: IfdType::Ifd0,
            },
        );
        m.insert(
            "Artist".to_string(),
            TagInfo {
                id: 0x013b,
                typ: 2,
                ifd: IfdType::Ifd0,
            },
        );
        m.insert(
            "Copyright".to_string(),
            TagInfo {
                id: 0x8298,
                typ: 2,
                ifd: IfdType::Ifd0,
            },
        );

        m.insert(
            "ExposureTime".to_string(),
            TagInfo {
                id: 0x829a,
                typ: 5,
                ifd: IfdType::Exif,
            },
        );
        m.insert(
            "FNumber".to_string(),
            TagInfo {
                id: 0x829d,
                typ: 5,
                ifd: IfdType::Exif,
            },
        );
        m.insert(
            "ExposureProgram".to_string(),
            TagInfo {
                id: 0x8822,
                typ: 3,
                ifd: IfdType::Exif,
            },
        );
        m.insert(
            "ISOSpeedRatings".to_string(),
            TagInfo {
                id: 0x8827,
                typ: 3,
                ifd: IfdType::Exif,
            },
        );
        m.insert(
            "ExifVersion".to_string(),
            TagInfo {
                id: 0x9000,
                typ: 7,
                ifd: IfdType::Exif,
            },
        );
        m.insert(
            "DateTimeOriginal".to_string(),
            TagInfo {
                id: 0x9003,
                typ: 2,
                ifd: IfdType::Exif,
            },
        );
        m.insert(
            "DateTimeDigitized".to_string(),
            TagInfo {
                id: 0x9004,
                typ: 2,
                ifd: IfdType::Exif,
            },
        );
        m.insert(
            "ShutterSpeedValue".to_string(),
            TagInfo {
                id: 0x9201,
                typ: 10,
                ifd: IfdType::Exif,
            },
        );
        m.insert(
            "ApertureValue".to_string(),
            TagInfo {
                id: 0x9202,
                typ: 5,
                ifd: IfdType::Exif,
            },
        );
        m.insert(
            "BrightnessValue".to_string(),
            TagInfo {
                id: 0x9203,
                typ: 10,
                ifd: IfdType::Exif,
            },
        );
        m.insert(
            "ExposureBiasValue".to_string(),
            TagInfo {
                id: 0x9204,
                typ: 10,
                ifd: IfdType::Exif,
            },
        );
        m.insert(
            "FocalLength".to_string(),
            TagInfo {
                id: 0x920a,
                typ: 5,
                ifd: IfdType::Exif,
            },
        );
        m.insert(
            "Flash".to_string(),
            TagInfo {
                id: 0x9209,
                typ: 3,
                ifd: IfdType::Exif,
            },
        );
        m.insert(
            "PixelXDimension".to_string(),
            TagInfo {
                id: 0xa002,
                typ: 4,
                ifd: IfdType::Exif,
            },
        );
        m.insert(
            "PixelYDimension".to_string(),
            TagInfo {
                id: 0xa003,
                typ: 4,
                ifd: IfdType::Exif,
            },
        );
        m.insert(
            "LensMake".to_string(),
            TagInfo {
                id: 0xa433,
                typ: 2,
                ifd: IfdType::Exif,
            },
        );
        m.insert(
            "LensModel".to_string(),
            TagInfo {
                id: 0xa434,
                typ: 2,
                ifd: IfdType::Exif,
            },
        );
        m.insert(
            "ColorSpace".to_string(),
            TagInfo {
                id: 0xa001,
                typ: 3,
                ifd: IfdType::Exif,
            },
        );
        m.insert(
            "FlashpixVersion".to_string(),
            TagInfo {
                id: 0xa000,
                typ: 7,
                ifd: IfdType::Exif,
            },
        );
        m.insert(
            "UserComment".to_string(),
            TagInfo {
                id: 0x9286,
                typ: 7,
                ifd: IfdType::Exif,
            },
        );
        m.insert(
            "OffAConverted".to_string(),
            TagInfo {
                id: 0xF777,
                typ: 2,
                ifd: IfdType::Ifd0,
            },
        );
        m
    };
}

fn create_entry(info: &TagInfo, value: &str) -> Result<Entry> {
    let mut data = Vec::new();
    let mut count = 1u32;
    match info.typ {
        2 => {
            // ASCII
            data = value.as_bytes().to_vec();
            if !data.ends_with(&[0]) {
                data.push(0);
            }
            count = data.len() as u32;
        }
        3 => {
            // SHORT (u16)
            let v: u16 = value.parse()?;
            data = v.to_le_bytes().to_vec();
        }
        4 => {
            // LONG (u32)
            let v: u32 = value.parse()?;
            data = v.to_le_bytes().to_vec();
        }
        5 => {
            // RATIONAL (u32/u32)
            let parts: Vec<&str> = value.split('/').map(|s| s.trim()).collect();
            if parts.len() != 2 {
                return Err(anyhow!("Invalid rational format: {}", value));
            }
            let num: u32 = parts[0].parse()?;
            let den: u32 = parts[1].parse()?;
            data.extend(num.to_le_bytes());
            data.extend(den.to_le_bytes());
        }
        7 => {
            // UNDEFINED (bytes)
            data = value.as_bytes().to_vec();
            count = data.len() as u32;
        }
        8 => {
            // SSHORT (i16)
            let v: i16 = value.parse()?;
            data = v.to_le_bytes().to_vec();
        }
        9 => {
            // SLONG (i32)
            let v: i32 = value.parse()?;
            data = v.to_le_bytes().to_vec();
        }
        10 => {
            // SRATIONAL (i32/i32)
            let parts: Vec<&str> = value.split('/').map(|s| s.trim()).collect();
            if parts.len() != 2 {
                return Err(anyhow!("Invalid srational format: {}", value));
            }
            let num: i32 = parts[0].parse()?;
            let den: i32 = parts[1].parse()?;
            data.extend(num.to_le_bytes());
            data.extend(den.to_le_bytes());
        }
        _ => return Err(anyhow!("Unsupported EXIF type: {}", info.typ)),
    }
    Ok(Entry {
        tag: info.id,
        typ: info.typ,
        count,
        data,
    })
}

fn write_ifd(tiff: &mut Vec<u8>, entries: &mut [Entry], exif_offset_pos: &mut Option<usize>) {
    tiff.extend((entries.len() as u16).to_le_bytes());
    let mut backpatch = Vec::new();
    for entry in entries.iter() {
        tiff.extend(entry.tag.to_le_bytes());
        tiff.extend(entry.typ.to_le_bytes());
        tiff.extend(entry.count.to_le_bytes());
        if entry.data.len() <= 4 {
            let mut val = entry.data.clone();
            val.resize(4, 0);
            let val_pos = tiff.len();
            tiff.extend(val);
            if entry.tag == 0x8769 {
                *exif_offset_pos = Some(val_pos);
            }
        } else {
            let pos = tiff.len();
            tiff.extend(0u32.to_le_bytes());
            backpatch.push((pos, entry));
        }
    }
    tiff.extend(0u32.to_le_bytes()); // next IFD = 0
    for (pos, entry) in backpatch {
        if !tiff.len().is_multiple_of(2) {
            tiff.push(0);
        }

        let data_offset = tiff.len() as u32;
        tiff.extend(entry.data.clone());
        tiff[pos..pos + 4].copy_from_slice(&data_offset.to_le_bytes());
    }
}

pub fn build_exif_bytes(
    exifdata: &HashMap<String, String>,
    add_exif_header: bool,
) -> Result<Vec<u8>> {
    let mut ifds: HashMap<IfdType, Vec<Entry>> = HashMap::new();

    for (key, value) in exifdata {
        if let Some(info) = KNOWN_TAGS.get(key) {
            let entry = create_entry(info, value)?;
            ifds.entry(info.ifd).or_insert_with(Vec::new).push(entry);
        }
    }

    let has_exif = ifds
        .get(&IfdType::Exif)
        .map_or_else(|| false, |v| !v.is_empty());
    if has_exif {
        let offset_entry = Entry {
            tag: 0x8769,
            typ: 4,
            count: 1,
            data: vec![0; 4], // placeholder
        };
        ifds.entry(IfdType::Ifd0)
            .or_insert_with(Vec::new)
            .push(offset_entry);
    }

    for entries in ifds.values_mut() {
        entries.sort_by_key(|e| e.tag);
    }

    let mut tiff = Vec::new();
    tiff.extend(b"II");
    tiff.extend(42u16.to_le_bytes());
    tiff.extend(8u32.to_le_bytes());

    let mut exif_offset_pos: Option<usize> = None;
    if let Some(ifd0_entries) = ifds.get_mut(&IfdType::Ifd0) {
        write_ifd(&mut tiff, ifd0_entries, &mut exif_offset_pos);
    } else if has_exif {
        // If no IFD0 but has sub, create empty IFD0 with offset
        let mut empty_ifd0 = vec![Entry {
            tag: 0x8769,
            typ: 4,
            count: 1,
            data: vec![0; 4],
        }];
        write_ifd(&mut tiff, &mut empty_ifd0, &mut exif_offset_pos);
    }

    if has_exif {
        let sub_start = tiff.len() as u32;
        if let Some(exif_entries) = ifds.get_mut(&IfdType::Exif) {
            let mut no_sub_pos: Option<usize> = None;
            write_ifd(&mut tiff, exif_entries, &mut no_sub_pos);
        }
        if let Some(pos) = exif_offset_pos {
            tiff[pos..pos + 4].copy_from_slice(&sub_start.to_le_bytes());
        }
    }

    let mut bytes = if add_exif_header {
        b"Exif\0\0".to_vec()
    } else {
        Vec::new()
    };
    bytes.extend(tiff);
    Ok(bytes)
}

/// Dumps all exifdata entries as a single string into the "UserComment" EXIF tag.
/// The format will be "key1=value1;key2=value2;..." (semicolon-separated).
/// Returns both the comment string and the JPEG APP1-compliant EXIF bytes.
pub fn exifdata_to_user_comment_bytes(exifdata: &HashMap<String, String>) -> Vec<u8> {
    let comment = exifdata
        .iter()
        .map(|(k, v)| format!("{}={}", k, v))
        .collect::<Vec<_>>()
        .join(";");

    let mut map = HashMap::new();
    map.insert(
        "UserComment".to_string(),
        format!("ASCII\0\0\0{}", comment.clone()),
    );

    build_exif_bytes(&map, false).unwrap_or_default()
}
