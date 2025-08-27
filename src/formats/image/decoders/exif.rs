use anyhow::{Result, anyhow};
use std::collections::HashMap;
use std::fmt::Write;

type EXIFData = HashMap<String, String>;

// Endian enum
#[derive(Copy, Clone)]
enum Endian {
    Little,
    Big,
}

fn read_u16(data: &[u8], offset: usize, endian: Endian) -> u16 {
    let bytes = [data[offset], data[offset + 1]];
    match endian {
        Endian::Little => u16::from_le_bytes(bytes),
        Endian::Big => u16::from_be_bytes(bytes),
    }
}

fn read_u32(data: &[u8], offset: usize, endian: Endian) -> u32 {
    let bytes = [
        data[offset],
        data[offset + 1],
        data[offset + 2],
        data[offset + 3],
    ];
    match endian {
        Endian::Little => u32::from_le_bytes(bytes),
        Endian::Big => u32::from_be_bytes(bytes),
    }
}

fn read_i32(data: &[u8], offset: usize, endian: Endian) -> i32 {
    let bytes = [
        data[offset],
        data[offset + 1],
        data[offset + 2],
        data[offset + 3],
    ];
    match endian {
        Endian::Little => i32::from_le_bytes(bytes),
        Endian::Big => i32::from_be_bytes(bytes),
    }
}

fn read_f32(data: &[u8], offset: usize, endian: Endian) -> f32 {
    let bytes = [
        data[offset],
        data[offset + 1],
        data[offset + 2],
        data[offset + 3],
    ];
    match endian {
        Endian::Little => f32::from_le_bytes(bytes),
        Endian::Big => f32::from_be_bytes(bytes),
    }
}

fn read_f64(data: &[u8], offset: usize, endian: Endian) -> f64 {
    let bytes = [
        data[offset],
        data[offset + 1],
        data[offset + 2],
        data[offset + 3],
        data[offset + 4],
        data[offset + 5],
        data[offset + 6],
        data[offset + 7],
    ];
    match endian {
        Endian::Little => f64::from_le_bytes(bytes),
        Endian::Big => f64::from_be_bytes(bytes),
    }
}

// TIFF/EXIF spec
fn type_size(ty: u16) -> usize {
    match ty {
        1 | 2 | 6 | 7 => 1, // BYTE, ASCII, SBYTE, UNDEFINED
        3 | 8 => 2,         // SHORT, SSHORT
        4 | 9 | 11 => 4,    // LONG, SLONG, FLOAT
        5 | 10 | 12 => 8,   // RATIONAL, SRATIONAL, DOUBLE
        _ => 0,             // Invalid
    }
}

fn tag_name(tag: u16) -> String {
    match tag {
        0x0100 => "ImageWidth".to_string(),
        0x0101 => "ImageLength".to_string(),
        0x010F => "Make".to_string(),
        0x0110 => "Model".to_string(),
        0x0112 => "Orientation".to_string(),
        0x011A => "XResolution".to_string(),
        0x011B => "YResolution".to_string(),
        0x0128 => "ResolutionUnit".to_string(),
        0x0132 => "DateTime".to_string(),
        0x013B => "Artist".to_string(),
        0x8298 => "Copyright".to_string(),
        0x829A => "ExposureTime".to_string(),
        0x829D => "FNumber".to_string(),
        0x8769 => "ExifOffset".to_string(), // Sub-IFD pointer
        0x8825 => "GPSInfo".to_string(),    // GPS sub-IFD
        0x9000 => "ExifVersion".to_string(),
        0x9003 => "DateTimeOriginal".to_string(),
        0x927C => "MakerNote".to_string(),
        0x9286 => "UserComment".to_string(),
        _ => format!("Tag_{:04X}", tag),
    }
}

fn value_to_string(ty: u16, count: u32, data: &[u8], endian: Endian) -> Result<String> {
    let mut s = String::new();
    let size_per = type_size(ty);
    if size_per == 0 {
        return Err(anyhow!("Invalid type {}", ty));
    }
    for i in 0..count as usize {
        let off = i * size_per;
        if i > 0 {
            s.push_str(", ");
        }
        match ty {
            1 => write!(&mut s, "{}", data[off] as u8)?, // BYTE
            2 => {
                // ASCII
                let str_data = &data[0..count as usize];
                let str_val = String::from_utf8_lossy(str_data)
                    .trim_end_matches('\0')
                    .to_string();
                return Ok(str_val);
            }
            3 => write!(&mut s, "{}", read_u16(data, off, endian))?, // SHORT
            4 => write!(&mut s, "{}", read_u32(data, off, endian))?, // LONG
            5 => {
                // RATIONAL
                let num = read_u32(data, off, endian);
                let den = read_u32(data, off + 4, endian);
                write!(&mut s, "{}/{}", num, den)?;
            }
            6 => write!(&mut s, "{}", data[off] as i8)?, // SBYTE
            7 => {
                // UNDEFINED: hex dump
                for byte in data {
                    if !s.is_empty() {
                        s.push(' ');
                    }
                    write!(&mut s, "0x{:02X}", byte)?;
                }
                return Ok(s);
            }
            8 => write!(&mut s, "{}", read_u16(data, off, endian) as i16)?, // SSHORT
            9 => write!(&mut s, "{}", read_i32(data, off, endian))?,        // SLONG
            10 => {
                // SRATIONAL
                let num = read_i32(data, off, endian);
                let den = read_i32(data, off + 4, endian);
                write!(&mut s, "{}/{}", num, den)?;
            }
            11 => write!(&mut s, "{}", read_f32(data, off, endian))?, // FLOAT
            12 => write!(&mut s, "{}", read_f64(data, off, endian))?, // DOUBLE
            _ => return Err(anyhow!("Unsupported type {}", ty)),
        }
    }
    Ok(s)
}

fn parse_ifd(
    input: &[u8],
    offset: usize,
    endian: Endian,
    prefix: &str,
    exifdata: &mut EXIFData,
    tiff_base: usize,
) -> Result<usize> {
    let num_entries = read_u16(input, offset, endian) as usize;
    let next_offset = offset + 2 + num_entries * 12;
    let next_ifd = read_u32(input, next_offset, endian) as usize;
    //next_offset += 4; // Skip next_ifd for now

    for i in 0..num_entries {
        let entry_off = offset + 2 + i * 12;
        let tag = read_u16(input, entry_off, endian);
        let ty = read_u16(input, entry_off + 2, endian);
        let count = read_u32(input, entry_off + 4, endian);
        let val_off = read_u32(input, entry_off + 8, endian) as usize;

        let total_size = count as usize * type_size(ty);
        let data_off = if total_size <= 4 {
            entry_off + 8
        } else {
            tiff_base + val_off
        };

        if data_off + total_size > input.len() {
            return Err(anyhow!("Invalid data offset"));
        }
        let data = &input[data_off..data_off + total_size];

        let key = format!("{}{}", prefix, tag_name(tag));
        let val = value_to_string(ty, count, data, endian)?;

        exifdata.insert(key.clone(), val);

        if tag == 0x8769 {
            parse_ifd(
                input,
                tiff_base + val_off,
                endian,
                "Exif.",
                exifdata,
                tiff_base,
            )?;
        } else if tag == 0x8825 {
            parse_ifd(
                input,
                tiff_base + val_off,
                endian,
                "GPS.",
                exifdata,
                tiff_base,
            )?;
        }
    }

    Ok(next_ifd)
}

pub fn parse_exif(exif_bytes: &[u8]) -> Result<EXIFData> {
    let tiff_base = 0;
    let endian = match &exif_bytes[tiff_base..tiff_base + 2] {
        b"II" => Endian::Little,
        b"MM" => Endian::Big,
        _ => return Err(anyhow!("Invalid byte order!")),
    };

    if read_u16(exif_bytes, tiff_base + 2, endian) != 42 {
        return Err(anyhow!("Invalid TIFF magic number!"));
    }

    let first_ifd_off = read_u32(exif_bytes, tiff_base + 4, endian) as usize;
    let mut exifdata = HashMap::new();
    let mut ifd_off = first_ifd_off;

    while ifd_off != 0 {
        ifd_off = parse_ifd(
            exif_bytes,
            tiff_base + ifd_off,
            endian,
            "",
            &mut exifdata,
            tiff_base,
        )?;
    }

    Ok(exifdata)
}
