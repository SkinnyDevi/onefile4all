use anyhow::Result;
use image::EncodableLayout;
use img_parts::{ImageEXIF, png::Png};
use png::{
    ColorType as PngColorType, Compression, Decoder as PngDecoder, Encoder as PngEncoder,
    FilterType,
};
use std::{
    collections::HashMap,
    io::{BufWriter, Cursor},
};

use crate::{
    core::formats::{
        byte_formatter,
        codec_opts::image::ImageCodecOptions,
        file_content::{Content, ImageFormatExtras},
        file_format::FileFormat,
        image::{
            EXIFData, Metadata,
            base_format::{self, ImageFileFormat},
            decoders,
            encoders::exif::build_exif_bytes,
            reporting::{ImageFileReport, ImageFileReportPrinter, ImageReportOutput},
        },
        serial::{ImageDeserializer, ImageSerializer},
    },
    format_error,
};

pub struct PngImageFileFormat;

fn deserialize_exifdata(input: &[u8]) -> Option<EXIFData> {
    let png = Png::from_bytes(input.to_vec().into()).expect("Failed to parse PNG for EXIF");
    let exif_metadata = png.exif();
    if let Some(exif) = exif_metadata {
        let exif_data = decoders::exif::parse_exif(exif.to_vec().as_slice())
            .expect(format_error!("Failed to parse EXIF data"));
        return Some(exif_data);
    }

    None
}

fn deserialize_text_chunks(input: &[u8]) -> HashMap<String, String> {
    let png = Png::from_bytes(input.to_vec().into()).expect("Failed to parse PNG for text chunks");
    decoders::t_ext::parse_text_chunk(&png)
}

fn serialize_text_chunks(
    encoder: &mut PngEncoder<'static, BufWriter<&mut Vec<u8>>>,
    format_extras: &Option<ImageFormatExtras>,
) {
    if let Some(extras) = format_extras {
        let text_chunks = &extras.png_text_chunk;
        for (key, value) in text_chunks {
            encoder
                .add_text_chunk(key.clone(), value.clone())
                .expect("Failed to add text chunk");
        }
    }
}

fn serialize_exif(data: Option<EXIFData>) -> Result<Vec<u8>> {
    if let Some(exifdata) = data {
        return build_exif_bytes(&exifdata, true);
    }

    build_exif_bytes(&EXIFData::new(), true)
}

impl ImageSerializer for PngImageFileFormat {
    fn serialize(&self, data: &Content, opts: &ImageCodecOptions) -> Result<Vec<u8>> {
        if let Content::Image {
            bytes,
            metadata,
            format_extras,
            exifdata,
            ..
        } = data
        {
            let preserve_metadata = opts.preserve_metadata;

            let img_metadata = metadata
                .as_ref()
                .expect("JPEG serialize did not find metadata!");
            let width = img_metadata
                .get("width")
                .ok_or(anyhow::anyhow!("Missing width"))?
                .parse::<u32>()
                .expect("Invalid width");
            let height = img_metadata
                .get("height")
                .ok_or(anyhow::anyhow!("Missing height"))?
                .parse::<u32>()
                .expect("Invalid height");

            let mut output = Vec::new();
            let mut encoder = PngEncoder::new(BufWriter::new(&mut output), width, height);
            encoder.set_color(PngColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            encoder.set_compression(Compression::Default);
            encoder.set_filter(FilterType::NoFilter);

            if preserve_metadata {
                serialize_text_chunks(&mut encoder, format_extras);
            }

            let mut writer = encoder
                .write_header()
                .map_err(|e| anyhow::anyhow!("PNG header error: {}", e))?;

            if preserve_metadata && opts.exif {
                let exif_bytes = serialize_exif(exifdata.to_owned())
                    .expect("Could not convert eXIf bytes for PNG");
                writer.write_chunk(png::chunk::eXIf, exif_bytes.as_bytes())?;
            }

            writer
                .write_image_data(bytes)
                .map_err(|e| anyhow::anyhow!("PNG write error: {}", e))?;

            writer
                .finish()
                .map_err(|e| anyhow::anyhow!("PNG finish error: {}", e))?;

            Ok(output)
        } else {
            anyhow::bail!("Invalid content for PNG")
        }
    }
}

impl ImageDeserializer for PngImageFileFormat {
    fn deserialize(&self, raw: &[u8], _opts: &ImageCodecOptions) -> Result<Content> {
        let decoder = PngDecoder::new(Cursor::new(raw));
        let mut reader = decoder
            .read_info()
            .map_err(|e| anyhow::anyhow!("PNG decode error: {}", e))?;
        let mut pixels = vec![0; reader.output_buffer_size()];
        reader
            .next_frame(&mut pixels)
            .map_err(|e| anyhow::anyhow!("PNG frame error: {}", e))?;
        let info = reader.info();

        let mut rgba_pixels = pixels.clone();
        match info.color_type {
            PngColorType::Rgb => {
                rgba_pixels =
                    Vec::with_capacity((info.width as usize) * (info.height as usize) * 4);
                for chunk in pixels.chunks(3) {
                    rgba_pixels.extend_from_slice(chunk);
                    rgba_pixels.push(255);
                }
            }
            PngColorType::Grayscale => {
                rgba_pixels =
                    Vec::with_capacity((info.width as usize) * (info.height as usize) * 4);
                for &gray in &pixels {
                    rgba_pixels.push(gray);
                    rgba_pixels.push(gray);
                    rgba_pixels.push(gray);
                    rgba_pixels.push(255);
                }
            }
            PngColorType::Rgba => {}
            _ => anyhow::bail!("Unsupported PNG color type"),
        }

        let mut metadata: Metadata = HashMap::new();
        metadata.insert("width".to_string(), info.width.to_string());
        metadata.insert("height".to_string(), info.height.to_string());

        let exifdata = deserialize_exifdata(raw);
        let parsed_text_chunks = deserialize_text_chunks(raw);

        Ok(Content::Image {
            bytes: rgba_pixels,
            format: String::from(self.id()),
            metadata: Some(metadata),
            exifdata,
            format_extras: Some(ImageFormatExtras {
                color_profile: None,
                icc_profile: None,
                png_text_chunk: parsed_text_chunks,
            }),
        })
    }
}

impl ImageFileReport for PngImageFileFormat {
    fn report(&self, input: &[u8]) -> Result<ImageReportOutput> {
        let content = self
            .deserialize(input, &ImageCodecOptions::default())
            .expect("Failed to parse PNG for report!");
        let (metadata, exifdata, extras_opts) = match content.clone() {
            Content::Image {
                metadata,
                exifdata,
                format_extras,
                ..
            } => (metadata, exifdata, format_extras),
            _ => (None, None, None),
        };

        let size_data = metadata.clone().unwrap_or(Metadata::new());
        let width = size_data
            .get("width")
            .ok_or(anyhow::anyhow!("Missing width"))?
            .parse::<usize>()
            .expect("Invalid width");
        let height = size_data
            .get("height")
            .ok_or(anyhow::anyhow!("Missing height"))?
            .parse::<usize>()
            .expect("Invalid width");

        Ok(ImageReportOutput {
            content,
            format: self.id().to_owned(),
            input_bytes: input.len(),
            width,
            height,
            supports_exif: base_format::supports_exif(self),
            metadata,
            exifdata,
            extras: extras_opts,
        })
    }
}

impl ImageFileReportPrinter for PngImageFileFormat {
    fn print_report(&self, report: &ImageReportOutput) -> Result<()> {
        let text_chunk = if let Some(extras) = report.extras.clone() {
            extras.png_text_chunk
        } else {
            HashMap::new()
        };

        println!("PNG Report:");
        println!(
            "- Input Size: {} bytes ({})",
            report.input_bytes,
            byte_formatter::format_bytes(report.input_bytes)
        );
        println!("- Width: {} pixels", report.width);
        println!("- Height: {} pixels", report.height);
        println!("- Metadata: {:?}", report.metadata);
        println!("- EXIF Data: {:?}", report.exifdata);
        println!("- Text Chunks: {:?}", text_chunk);

        Ok(())
    }
}

impl FileFormat for PngImageFileFormat {
    fn valid_formats(&self) -> &'static [&'static str] {
        &["png"]
    }
}

impl ImageFileFormat for PngImageFileFormat {}
