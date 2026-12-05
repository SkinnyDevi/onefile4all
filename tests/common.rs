#![allow(dead_code)]

use std::{
    fs,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

use flate2::{Compression, write::ZlibEncoder};
use img_parts::{
    Bytes, ImageEXIF,
    jpeg::Jpeg,
    png::{Png, PngChunk},
};
use jpeg_encoder::{ColorType as JpegColorType, Encoder as JpegEncoder};
use png::{ColorType as PngColorType, Encoder as PngEncoder};

use onefile4all::core::{
    converters::base_converter::{FileConverter, ReverseConverter},
    formats::{
        codec_opts::{CodecOptions, image::ImageCodecOptions},
        file_content::Content,
        image::base_format::ImageFileFormat,
        structured::base_format::StructuredFileFormat,
    },
};

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    pub fn new(prefix: &str) -> Self {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("offa_test_{}_{}_{}", prefix, pid, id));
        fs::create_dir_all(&path).expect("failed to create test temp dir");
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn child(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }

    pub fn write_bytes(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let p = self.child(name);
        fs::write(&p, bytes).expect("failed to write test fixture bytes");
        p
    }

    pub fn write_text(&self, name: &str, text: &str) -> PathBuf {
        self.write_bytes(name, text.as_bytes())
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

pub fn run_cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_onefile4all"))
        .args(args)
        .output()
        .expect("failed to execute onefile4all binary")
}

pub fn make_rgba_pixels(width: u32, height: u32) -> Vec<u8> {
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            pixels.push(((x * 37) % 256) as u8);
            pixels.push(((y * 59) % 256) as u8);
            pixels.push((((x + y) * 23) % 256) as u8);
            pixels.push(255);
        }
    }
    pixels
}

pub fn make_rgb_pixels(width: u32, height: u32) -> Vec<u8> {
    let mut pixels = Vec::with_capacity((width * height * 3) as usize);
    for y in 0..height {
        for x in 0..width {
            pixels.push(((x * 37) % 256) as u8);
            pixels.push(((y * 59) % 256) as u8);
            pixels.push((((x + y) * 23) % 256) as u8);
        }
    }
    pixels
}

pub fn make_gray_pixels(width: u32, height: u32) -> Vec<u8> {
    let mut pixels = Vec::with_capacity((width * height) as usize);
    for y in 0..height {
        for x in 0..width {
            pixels.push((((x + y) * 31) % 256) as u8);
        }
    }
    pixels
}

pub fn sample_rgb_jpeg(width: u16, height: u16) -> Vec<u8> {
    let rgb = make_rgb_pixels(width as u32, height as u32);
    let mut out = Vec::new();
    let encoder = JpegEncoder::new(&mut out, 90);
    encoder
        .encode(&rgb, width, height, JpegColorType::Rgb)
        .expect("failed to encode sample JPEG");
    out
}

pub fn sample_jpeg_with_exif(width: u16, height: u16, exif_tiff_bytes: &[u8]) -> Vec<u8> {
    let base = sample_rgb_jpeg(width, height);
    let mut jpeg = Jpeg::from_bytes(Bytes::from(base)).expect("failed to parse sample JPEG");
    jpeg.set_exif(Some(Bytes::from(exif_tiff_bytes.to_vec())));
    let mut out = Vec::new();
    jpeg.encoder()
        .write_to(&mut out)
        .expect("failed to write sample JPEG with EXIF");
    out
}

pub fn sample_rgba_png(width: u32, height: u32) -> Vec<u8> {
    let rgba = make_rgba_pixels(width, height);
    let mut out = Vec::new();
    {
        let mut enc = PngEncoder::new(BufWriter::new(&mut out), width, height);
        enc.set_color(PngColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(&rgba).unwrap();
    }
    out
}

pub fn sample_rgb_png(width: u32, height: u32) -> Vec<u8> {
    let rgb = make_rgb_pixels(width, height);
    let mut out = Vec::new();
    {
        let mut enc = PngEncoder::new(BufWriter::new(&mut out), width, height);
        enc.set_color(PngColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(&rgb).unwrap();
    }
    out
}

pub fn sample_gray_png(width: u32, height: u32) -> Vec<u8> {
    let gray = make_gray_pixels(width, height);
    let mut out = Vec::new();
    {
        let mut enc = PngEncoder::new(BufWriter::new(&mut out), width, height);
        enc.set_color(PngColorType::Grayscale);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(&gray).unwrap();
    }
    out
}

pub fn sample_png_with_chunks(
    width: u32,
    height: u32,
    text_chunks: &[(&str, &str)],
    ztxt_chunks: &[(&str, &str)],
    itxt_chunks: &[(&str, &str, bool)],
    exif_tiff_bytes: Option<&[u8]>,
) -> Vec<u8> {
    let base = sample_rgba_png(width, height);
    let mut png = Png::from_bytes(Bytes::from(base)).expect("failed to parse sample PNG");

    let insert_before_iend = |png: &mut Png, chunk: PngChunk| {
        let idx = png.chunks().len().saturating_sub(1);
        png.chunks_mut().insert(idx, chunk);
    };

    for (k, v) in text_chunks {
        let mut data = Vec::new();
        data.extend_from_slice(k.as_bytes());
        data.push(0);
        data.extend_from_slice(v.as_bytes());
        insert_before_iend(&mut png, PngChunk::new(*b"tEXt", Bytes::from(data)));
    }

    for (k, v) in ztxt_chunks {
        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
        enc.write_all(v.as_bytes()).unwrap();
        let compressed = enc.finish().unwrap();

        let mut data = Vec::new();
        data.extend_from_slice(k.as_bytes());
        data.push(0);
        data.push(0); // zlib method
        data.extend_from_slice(&compressed);
        insert_before_iend(&mut png, PngChunk::new(*b"zTXt", Bytes::from(data)));
    }

    for (k, v, compressed) in itxt_chunks {
        let mut data = Vec::new();
        data.extend_from_slice(k.as_bytes());
        data.push(0);
        data.push(if *compressed { 1 } else { 0 });
        data.push(0); // compression method
        data.extend_from_slice(b"en");
        data.push(0);
        data.extend_from_slice(k.as_bytes());
        data.push(0);
        if *compressed {
            let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
            enc.write_all(v.as_bytes()).unwrap();
            data.extend_from_slice(&enc.finish().unwrap());
        } else {
            data.extend_from_slice(v.as_bytes());
        }
        insert_before_iend(&mut png, PngChunk::new(*b"iTXt", Bytes::from(data)));
    }

    if let Some(exif) = exif_tiff_bytes {
        png.set_exif(Some(Bytes::from(exif.to_vec())));
    }

    let mut out = Vec::new();
    png.encoder()
        .write_to(&mut out)
        .expect("failed to write sample PNG with chunks");
    out
}

pub fn sample_webp(width: u32, height: u32) -> Vec<u8> {
    let rgba = make_rgba_pixels(width, height);
    webp::Encoder::from_rgba(&rgba, width, height)
        .encode_lossless()
        .to_vec()
}

/// Builds a valid Little-Endian TIFF/EXIF payload with IFD0 and Exif sub-IFD:
/// - IFD0: Make="Canon", Orientation=1, ExifOffset
/// - Exif: FNumber=28/10, DateTimeOriginal="2025:01:15 10:30:00", UserComment=ASCII("Test Comment")
pub fn build_sample_exif_le() -> Vec<u8> {
    let mut tiff = Vec::new();
    // TIFF Header: "II", 42, IFD0 offset = 8
    tiff.extend_from_slice(b"II");
    tiff.extend_from_slice(&42u16.to_le_bytes());
    tiff.extend_from_slice(&8u32.to_le_bytes());

    let make = b"Canon\0";
    let dt = b"2025:01:15 10:30:00\0";
    let comment = b"ASCII\0\0\0Test Comment";

    // IFD0: 3 entries => 2 + 3*12 + 4 = 42 bytes => ends at offset 8 + 42 = 50
    let ifd0_count = 3u16;
    let make_off = 50u32; // len 6 -> ends at 56
    let exif_ifd_off = 56u32;

    tiff.extend_from_slice(&ifd0_count.to_le_bytes());
    // 0x010F Make (ASCII=2, count=6)
    tiff.extend_from_slice(&0x010Fu16.to_le_bytes());
    tiff.extend_from_slice(&2u16.to_le_bytes());
    tiff.extend_from_slice(&(make.len() as u32).to_le_bytes());
    tiff.extend_from_slice(&make_off.to_le_bytes());

    // 0x0112 Orientation (SHORT=3, count=1, val=1 inline)
    tiff.extend_from_slice(&0x0112u16.to_le_bytes());
    tiff.extend_from_slice(&3u16.to_le_bytes());
    tiff.extend_from_slice(&1u32.to_le_bytes());
    tiff.extend_from_slice(&1u16.to_le_bytes());
    tiff.extend_from_slice(&0u16.to_le_bytes());

    // 0x8769 ExifOffset (LONG=4, count=1)
    tiff.extend_from_slice(&0x8769u16.to_le_bytes());
    tiff.extend_from_slice(&4u16.to_le_bytes());
    tiff.extend_from_slice(&1u32.to_le_bytes());
    tiff.extend_from_slice(&exif_ifd_off.to_le_bytes());

    // next IFD = 0
    tiff.extend_from_slice(&0u32.to_le_bytes());

    // Make data at offset 50
    tiff.extend_from_slice(make);
    assert_eq!(tiff.len(), exif_ifd_off as usize);

    // Exif Sub-IFD: 3 entries => 2 + 3*12 + 4 = 42 bytes => ends at 56 + 42 = 98
    let exif_count = 3u16;
    let fnum_off = 98u32; // 8 bytes -> 106
    let dt_off = 106u32; // 20 bytes -> 126
    let comment_off = 126u32; // 20 bytes -> 146

    tiff.extend_from_slice(&exif_count.to_le_bytes());
    // 0x829D FNumber (RATIONAL=5, count=1)
    tiff.extend_from_slice(&0x829Du16.to_le_bytes());
    tiff.extend_from_slice(&5u16.to_le_bytes());
    tiff.extend_from_slice(&1u32.to_le_bytes());
    tiff.extend_from_slice(&fnum_off.to_le_bytes());

    // 0x9003 DateTimeOriginal (ASCII=2, count=20)
    tiff.extend_from_slice(&0x9003u16.to_le_bytes());
    tiff.extend_from_slice(&2u16.to_le_bytes());
    tiff.extend_from_slice(&(dt.len() as u32).to_le_bytes());
    tiff.extend_from_slice(&dt_off.to_le_bytes());

    // 0x9286 UserComment (UNDEFINED=7, count=20)
    tiff.extend_from_slice(&0x9286u16.to_le_bytes());
    tiff.extend_from_slice(&7u16.to_le_bytes());
    tiff.extend_from_slice(&(comment.len() as u32).to_le_bytes());
    tiff.extend_from_slice(&comment_off.to_le_bytes());

    // next IFD = 0
    tiff.extend_from_slice(&0u32.to_le_bytes());

    tiff.extend_from_slice(&28u32.to_le_bytes());
    tiff.extend_from_slice(&10u32.to_le_bytes());
    tiff.extend_from_slice(dt);
    tiff.extend_from_slice(comment);

    tiff
}

/// Builds a valid Big-Endian TIFF/EXIF payload with IFD0:
/// - Make="Nikon", Orientation=6
pub fn build_sample_exif_be() -> Vec<u8> {
    let mut tiff = Vec::new();
    tiff.extend_from_slice(b"MM");
    tiff.extend_from_slice(&42u16.to_be_bytes());
    tiff.extend_from_slice(&8u32.to_be_bytes());

    let make = b"Nikon\0";
    // IFD0: 2 entries => 2 + 2*12 + 4 = 30 bytes => ends at offset 38
    tiff.extend_from_slice(&2u16.to_be_bytes());

    // 0x010F Make
    tiff.extend_from_slice(&0x010Fu16.to_be_bytes());
    tiff.extend_from_slice(&2u16.to_be_bytes());
    tiff.extend_from_slice(&(make.len() as u32).to_be_bytes());
    tiff.extend_from_slice(&38u32.to_be_bytes());

    // 0x0112 Orientation (val=6 inline in BE: [0, 6, 0, 0])
    tiff.extend_from_slice(&0x0112u16.to_be_bytes());
    tiff.extend_from_slice(&3u16.to_be_bytes());
    tiff.extend_from_slice(&1u32.to_be_bytes());
    tiff.extend_from_slice(&6u16.to_be_bytes());
    tiff.extend_from_slice(&0u16.to_be_bytes());

    tiff.extend_from_slice(&0u32.to_be_bytes());
    tiff.extend_from_slice(make);
    tiff
}

/// Generic contract test for any `StructuredFileFormat`.
pub fn assert_structured_roundtrip<F: StructuredFileFormat>(fmt: &F, raw: &[u8]) {
    let content = fmt
        .deserialize(raw)
        .expect("structured deserialize should succeed");
    let encoded = fmt
        .serialize(&content)
        .expect("structured serialize should succeed");
    let reparsed = fmt
        .deserialize(&encoded)
        .expect("re-deserializing serialized structured output should succeed");

    match (&content, &reparsed) {
        (Content::Structured(a, _), Content::Structured(b, _)) => {
            assert_eq!(
                a,
                b,
                "round-tripped structured data mismatch for {}",
                fmt.id()
            );
        }
        _ => panic!("expected Content::Structured from {}", fmt.id()),
    }
}

/// Generic contract test for any `ImageFileFormat`.
pub fn assert_image_roundtrip<F: ImageFileFormat>(
    fmt: &F,
    raw: &[u8],
    opts: &ImageCodecOptions,
    expected_width: usize,
    expected_height: usize,
) {
    let content = fmt
        .deserialize(raw, opts)
        .expect("image deserialize should succeed");
    let encoded = fmt
        .serialize(&content, opts)
        .expect("image serialize should succeed");
    let reparsed = fmt
        .deserialize(&encoded, opts)
        .expect("re-deserializing serialized image output should succeed");

    match reparsed {
        Content::Image {
            bytes, metadata, ..
        } => {
            let meta = metadata.expect("reparsed image must include metadata");
            assert_eq!(
                meta.get("width").map(String::as_str),
                Some(expected_width.to_string()).as_deref()
            );
            assert_eq!(
                meta.get("height").map(String::as_str),
                Some(expected_height.to_string()).as_deref()
            );
            assert_eq!(bytes.len(), expected_width * expected_height * 4);
        }
        _ => panic!("expected Content::Image from {}", fmt.id()),
    }
}

/// Generic contract test for any bidirectional converter.
pub fn assert_bidirectional_types<C: FileConverter + ReverseConverter>(
    converter: &C,
    forward_input: &Content,
) -> (Content, Content) {
    let opts = CodecOptions::default();
    let forward = converter
        .convert(forward_input, &opts)
        .expect("forward convert should succeed");
    let reverse = converter
        .reverse_convert(&forward, &opts)
        .expect("reverse convert should succeed");
    (forward, reverse)
}
