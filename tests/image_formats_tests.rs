mod common;

use std::collections::HashMap;

use common::{
    assert_bidirectional_types, assert_image_roundtrip, build_sample_exif_be, build_sample_exif_le,
    make_rgba_pixels, sample_gray_png, sample_jpeg_with_exif, sample_png_with_chunks,
    sample_rgb_jpeg, sample_rgb_png, sample_rgba_png, sample_webp,
};
use img_parts::{ImageEXIF, jpeg::Jpeg, png::Png};
use onefile4all::core::{
    converters::{
        base_converter::{FileConverter, ReverseConverter},
        jpeg_to_png::JpegToPngImageFileConverter,
    },
    formats::{
        codec_opts::{
            CodecOptions,
            image::{ImageCodecOptions, png::PngImageCodecOptions},
        },
        file_content::{Content, ImageFormatExtras},
        file_format::FileFormat,
        image::{
            base_format::supports_exif,
            jpeg::JpegImageFileFormat,
            png::PngImageFileFormat,
            reporting::{ImageFileReport, ImageFileReportPrinter},
            webp::WebpImageFileFormat,
        },
        serial::{ImageDeserializer, ImageSerializer},
    },
};

#[test]
fn jpeg_format_metadata_and_exif_support() {
    let fmt = JpegImageFileFormat;
    assert_eq!(fmt.id(), "jpg");
    assert_eq!(fmt.valid_formats(), &["jpg", "jpeg"]);
    assert!(
        supports_exif(&fmt),
        "JPEG format should report supports_exif == true"
    );
}

#[test]
fn jpeg_format_roundtrip_and_dimensions() {
    let fmt = JpegImageFileFormat;
    let raw = sample_rgb_jpeg(16, 12);
    let opts = ImageCodecOptions::default();

    assert_image_roundtrip(&fmt, &raw, &opts, 16, 12);
}

#[test]
fn jpeg_format_parses_little_and_big_endian_exif() {
    let fmt = JpegImageFileFormat;
    let opts = ImageCodecOptions::default();

    let jpg_le = sample_jpeg_with_exif(10, 10, &build_sample_exif_le());
    let content_le = fmt.deserialize(&jpg_le, &opts).unwrap();
    if let Content::Image { exifdata, .. } = content_le {
        let exif = exifdata.expect("LE EXIF should be parsed");
        assert_eq!(exif.get("Make").map(String::as_str), Some("Canon"));
        assert_eq!(exif.get("Orientation").map(String::as_str), Some("1"));
        assert_eq!(exif.get("Exif.FNumber").map(String::as_str), Some("28/10"));
        assert_eq!(
            exif.get("Exif.DateTimeOriginal").map(String::as_str),
            Some("2025:01:15 10:30:00")
        );
        assert_eq!(
            exif.get("Exif.UserComment").map(String::as_str),
            Some("Test Comment")
        );
    } else {
        panic!("expected Content::Image");
    }

    let jpg_be = sample_jpeg_with_exif(10, 10, &build_sample_exif_be());
    let content_be = fmt.deserialize(&jpg_be, &opts).unwrap();
    if let Content::Image { exifdata, .. } = content_be {
        let exif = exifdata.expect("BE EXIF should be parsed");
        assert_eq!(exif.get("Make").map(String::as_str), Some("Nikon"));
        assert_eq!(exif.get("Orientation").map(String::as_str), Some("6"));
    } else {
        panic!("expected Content::Image");
    }
}

#[test]
fn jpeg_format_preserve_metadata_controls_exif_output() {
    let fmt = JpegImageFileFormat;
    let raw = sample_jpeg_with_exif(12, 12, &build_sample_exif_le());
    let decoded = fmt
        .deserialize(&raw, &ImageCodecOptions::default())
        .unwrap();

    let keep_opts = ImageCodecOptions {
        quality: 85,
        preserve_metadata: true,
        exif: true,
        png: PngImageCodecOptions::default(),
    };
    let with_meta = fmt.serialize(&decoded, &keep_opts).unwrap();
    let parsed_with = Jpeg::from_bytes(with_meta.clone().into()).unwrap();
    assert!(
        parsed_with.exif().is_some(),
        "JPEG serialize with preserve_metadata=true should embed EXIF"
    );

    let strip_opts = ImageCodecOptions {
        quality: 85,
        preserve_metadata: false,
        exif: false,
        png: PngImageCodecOptions::default(),
    };
    let without_meta = fmt.serialize(&decoded, &strip_opts).unwrap();
    let parsed_without = Jpeg::from_bytes(without_meta.into()).unwrap();
    assert!(
        parsed_without.exif().is_none(),
        "JPEG serialize with preserve_metadata=false should strip EXIF"
    );
}

#[test]
fn jpeg_format_rejects_invalid_inputs_and_quality_without_panicking() {
    let fmt = JpegImageFileFormat;
    let default_opts = ImageCodecOptions::default();

    assert!(fmt.deserialize(b"not a jpeg", &default_opts).is_err());
    assert!(fmt.report(b"not a jpeg").is_err());
    assert!(
        fmt.serialize(&Content::Raw(vec![1, 2]), &default_opts)
            .is_err()
    );

    let missing_meta = Content::Image {
        bytes: make_rgba_pixels(4, 4),
        format: "jpg".to_string(),
        metadata: None,
        exifdata: None,
        format_extras: None,
    };
    assert!(fmt.serialize(&missing_meta, &default_opts).is_err());

    let mut valid_meta = HashMap::new();
    valid_meta.insert("width".to_string(), "4".to_string());
    valid_meta.insert("height".to_string(), "4".to_string());
    let valid_content = Content::Image {
        bytes: make_rgba_pixels(4, 4),
        format: "jpg".to_string(),
        metadata: Some(valid_meta),
        exifdata: None,
        format_extras: None,
    };

    let bad_quality_opts = ImageCodecOptions {
        quality: 101,
        ..ImageCodecOptions::default()
    };
    assert!(
        fmt.serialize(&valid_content, &bad_quality_opts).is_err(),
        "JPEG serialize should reject quality > 100"
    );
}

#[test]
fn jpeg_format_report_and_print() {
    let fmt = JpegImageFileFormat;
    let raw = sample_jpeg_with_exif(14, 10, &build_sample_exif_le());
    let report = fmt.report(&raw).expect("JPEG report should succeed");
    assert_eq!(report.format, "jpg");
    assert_eq!(report.width, 14);
    assert_eq!(report.height, 10);
    assert_eq!(report.input_bytes, raw.len());
    assert!(report.supports_exif);
    assert!(report.exifdata.is_some());
    assert!(fmt.print_report(&report).is_ok());
}

#[test]
fn png_format_metadata_and_color_types() {
    let fmt = PngImageFileFormat;
    assert_eq!(fmt.id(), "png");
    assert_eq!(fmt.valid_formats(), &["png"]);
    assert!(supports_exif(&fmt));

    let opts = ImageCodecOptions::default();

    for raw in [
        sample_rgba_png(8, 6),
        sample_rgb_png(8, 6),
        sample_gray_png(8, 6),
    ] {
        assert_image_roundtrip(&fmt, &raw, &opts, 8, 6);
    }
}

#[test]
fn png_format_parses_text_ztxt_itxt_and_exif_chunks() {
    let fmt = PngImageFileFormat;
    let exif = build_sample_exif_le();
    let raw = sample_png_with_chunks(
        8,
        8,
        &[("Author", "Alice")],
        &[("Description", "Compressed zTXt text")],
        &[
            ("Comment", "Plain iTXt", false),
            ("Notes", "Compressed iTXt", true),
        ],
        Some(&exif),
    );

    let content = fmt
        .deserialize(&raw, &ImageCodecOptions::default())
        .expect("PNG with metadata chunks should deserialize");

    if let Content::Image {
        exifdata,
        format_extras,
        ..
    } = content
    {
        let exif_map = exifdata.expect("PNG eXIf chunk should be parsed");
        assert_eq!(exif_map.get("Make").map(String::as_str), Some("Canon"));

        let extras = format_extras.expect("PNG format_extras should be present");
        assert_eq!(
            extras.png_text_chunk.get("Author").map(String::as_str),
            Some("Alice")
        );
        assert_eq!(
            extras.png_text_chunk.get("Description").map(String::as_str),
            Some("Compressed zTXt text")
        );
        assert_eq!(
            extras.png_text_chunk.get("Comment").map(String::as_str),
            Some("Plain iTXt")
        );
        assert_eq!(
            extras.png_text_chunk.get("Notes").map(String::as_str),
            Some("Compressed iTXt")
        );
    } else {
        panic!("expected Content::Image");
    }
}

#[test]
fn png_format_serialize_respects_metadata_exif_and_ztxt_options() {
    let fmt = PngImageFileFormat;
    let mut meta = HashMap::new();
    meta.insert("width".to_string(), "8".to_string());
    meta.insert("height".to_string(), "8".to_string());

    let mut exif = HashMap::new();
    exif.insert("Make".to_string(), "Canon".to_string());

    let mut extras = ImageFormatExtras::new();
    extras
        .png_text_chunk
        .insert("Author".to_string(), "Bob".to_string());

    let content = Content::Image {
        bytes: make_rgba_pixels(8, 8),
        format: "png".to_string(),
        metadata: Some(meta),
        exifdata: Some(exif),
        format_extras: Some(extras),
    };

    // 1. Strip metadata
    let strip_opts = ImageCodecOptions {
        quality: 85,
        preserve_metadata: false,
        exif: false,
        png: PngImageCodecOptions {
            exif_to_ztxt: false,
        },
    };
    let stripped_bytes = fmt.serialize(&content, &strip_opts).unwrap();
    let stripped_png = Png::from_bytes(stripped_bytes.into()).unwrap();
    assert!(stripped_png.exif().is_none());
    assert!(
        !stripped_png
            .chunks()
            .iter()
            .any(|c| matches!(&c.kind(), b"tEXt" | b"zTXt" | b"iTXt"))
    );

    // 2. Preserve metadata + eXIf chunk
    let exif_opts = ImageCodecOptions {
        quality: 85,
        preserve_metadata: true,
        exif: true,
        png: PngImageCodecOptions {
            exif_to_ztxt: false,
        },
    };
    let exif_bytes = fmt.serialize(&content, &exif_opts).unwrap();
    let exif_png = Png::from_bytes(exif_bytes.into()).unwrap();
    assert!(
        exif_png.exif().is_some(),
        "PNG serialize with exif=true should write eXIf chunk"
    );

    // 3. Preserve metadata + exif_to_ztxt
    let ztxt_opts = ImageCodecOptions {
        quality: 85,
        preserve_metadata: true,
        exif: false,
        png: PngImageCodecOptions { exif_to_ztxt: true },
    };
    let ztxt_bytes = fmt.serialize(&content, &ztxt_opts).unwrap();
    let ztxt_png = Png::from_bytes(ztxt_bytes.into()).unwrap();
    assert!(
        ztxt_png.chunks().iter().any(|c| &c.kind() == b"zTXt"),
        "PNG serialize with exif_to_ztxt=true should write zTXt chunk"
    );
}

#[test]
fn png_format_rejects_invalid_inputs_without_panicking() {
    let fmt = PngImageFileFormat;
    let opts = ImageCodecOptions::default();

    assert!(fmt.deserialize(b"not a png", &opts).is_err());
    assert!(fmt.report(b"not a png").is_err());
    assert!(fmt.serialize(&Content::Raw(vec![1, 2]), &opts).is_err());

    let missing_meta = Content::Image {
        bytes: make_rgba_pixels(4, 4),
        format: "png".to_string(),
        metadata: None,
        exifdata: None,
        format_extras: None,
    };
    assert!(fmt.serialize(&missing_meta, &opts).is_err());
}

#[test]
fn png_format_report_and_print() {
    let fmt = PngImageFileFormat;
    let raw = sample_png_with_chunks(10, 6, &[("Author", "Carol")], &[], &[], None);
    let report = fmt.report(&raw).expect("PNG report should succeed");
    assert_eq!(report.format, "png");
    assert_eq!(report.width, 10);
    assert_eq!(report.height, 6);
    assert_eq!(report.input_bytes, raw.len());
    assert!(report.supports_exif);
    assert_eq!(
        report
            .extras
            .as_ref()
            .and_then(|e| e.png_text_chunk.get("Author"))
            .map(String::as_str),
        Some("Carol")
    );
    assert!(fmt.print_report(&report).is_ok());
}

#[test]
fn webp_format_deserialize_serialize_and_report() {
    let fmt = WebpImageFileFormat;
    assert_eq!(fmt.id(), "webp");
    assert_eq!(fmt.valid_formats(), &["webp"]);

    let raw = sample_webp(12, 8);
    let opts = ImageCodecOptions::default();

    assert_image_roundtrip(&fmt, &raw, &opts, 12, 8);
    assert!(fmt.deserialize(b"not a webp", &opts).is_err());

    let report = fmt.report(&raw).expect("WebP report should succeed");
    assert_eq!(report.format, "webp");
    assert_eq!(report.width, 12);
    assert_eq!(report.height, 8);
    assert_eq!(report.input_bytes, raw.len());
    assert!(fmt.print_report(&report).is_ok());
}

#[test]
fn jpeg_to_png_converter_bidirectional_pipeline() {
    let converter = JpegToPngImageFileConverter;
    assert_eq!(converter.source_id(), "jpg");
    assert_eq!(converter.target_id(), "png");

    let jpg_fmt = JpegImageFileFormat;
    let png_fmt = PngImageFileFormat;
    let opts = ImageCodecOptions {
        quality: 90,
        preserve_metadata: true,
        exif: false,
        png: PngImageCodecOptions::default(),
    };

    let raw_jpg = sample_jpeg_with_exif(12, 10, &build_sample_exif_le());
    let jpg_content = jpg_fmt.deserialize(&raw_jpg, &opts).unwrap();

    let (png_content, back_to_jpg_content) = assert_bidirectional_types(&converter, &jpg_content);

    let png_bytes = png_fmt.serialize(&png_content, &opts).unwrap();
    let reparsed_png = png_fmt.deserialize(&png_bytes, &opts).unwrap();
    match reparsed_png {
        Content::Image {
            bytes, metadata, ..
        } => {
            let meta = metadata.unwrap();
            assert_eq!(meta.get("width").map(String::as_str), Some("12"));
            assert_eq!(meta.get("height").map(String::as_str), Some("10"));
            assert_eq!(bytes.len(), 12 * 10 * 4);
        }
        _ => panic!("expected Content::Image"),
    }

    let jpg_bytes = jpg_fmt.serialize(&back_to_jpg_content, &opts).unwrap();
    let reparsed_jpg = jpg_fmt.deserialize(&jpg_bytes, &opts).unwrap();
    match reparsed_jpg {
        Content::Image {
            bytes,
            metadata,
            exifdata,
            ..
        } => {
            let meta = metadata.unwrap();
            assert_eq!(meta.get("width").map(String::as_str), Some("12"));
            assert_eq!(meta.get("height").map(String::as_str), Some("10"));
            assert_eq!(bytes.len(), 12 * 10 * 4);
            assert!(
                exifdata.is_some(),
                "reverse conversion PNG -> JPEG with preserve_metadata=true should keep metadata as EXIF"
            );
        }
        _ => panic!("expected Content::Image"),
    }
}

#[test]
fn jpeg_to_png_converter_rejects_non_image_content() {
    let opts = CodecOptions::default();
    let converter = JpegToPngImageFileConverter;
    assert!(converter.convert(&Content::Raw(vec![1, 2]), &opts).is_err());
    assert!(
        converter
            .reverse_convert(&Content::Raw(vec![1, 2]), &opts)
            .is_err()
    );
}
