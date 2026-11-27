use anyhow::Result;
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
    cli::{clap::OffaCliArgs, commands::report::clap_report_options::ReportCommand},
    format_error,
    formats::{
        base_format::FileFormat,
        file_content::{Content, ImageFormatExtras},
        image::{EXIFData, Metadata},
    },
};

pub struct PngFileFormat;
impl FileFormat for PngFileFormat {
    fn valid_formats(&self) -> Vec<&str> {
        let formats: Vec<&str> = vec!["png"];
        formats
    }

    fn parse(&self, input: &[u8]) -> Result<Content> {
        let decoder = PngDecoder::new(Cursor::new(input));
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

        let exifdata = parse_exifdata(input);
        let parsed_text_chunks = parse_text_chunks(input);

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

    fn serialize(&self, data: &Content) -> Result<Vec<u8>> {
        if let Content::Image {
            bytes,
            metadata,
            format_extras,
            ..
        } = data
        {
            let img_metadata = metadata
                .as_ref()
                .expect("JPEG serialize did not find metadata!");
            let width = img_metadata
                .get("width")
                .ok_or(anyhow::anyhow!("Missing width"))?
                .parse::<u32>()
                .map_err(|_| anyhow::anyhow!("Invalid width"))?;
            let height = img_metadata
                .get("height")
                .ok_or(anyhow::anyhow!("Missing height"))?
                .parse::<u32>()
                .map_err(|_| anyhow::anyhow!("Invalid height"))?;

            let mut output = Vec::new();
            let mut encoder = PngEncoder::new(BufWriter::new(&mut output), width, height);
            encoder.set_color(PngColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            encoder.set_compression(Compression::Default);
            encoder.set_filter(FilterType::NoFilter);

            serialize_text_chunks(&mut encoder, format_extras);

            encoder
                .write_header()
                .map_err(|e| anyhow::anyhow!("PNG header error: {}", e))?
                .write_image_data(bytes)
                .map_err(|e| anyhow::anyhow!("PNG write error: {}", e))?;

            Ok(output)
        } else {
            anyhow::bail!("Invalid content for PNG")
        }
    }

    fn report(&self, input: &[u8], _options: &ReportCommand) -> Result<()> {
        let content = self.parse(input).expect("Failed to parse PNG for report!");
        let metadata = if let Content::Image { metadata, .. } = &content {
            metadata
                .as_ref()
                .expect("No metadata found in JPEG content!")
        } else {
            anyhow::bail!("Invalid content for JPEG report!")
        };

        let width = metadata
            .get("width")
            .ok_or(anyhow::anyhow!("Missing width"))?
            .parse::<usize>()
            .map_err(|_| anyhow::anyhow!("Invalid width"))?;
        let height = metadata
            .get("height")
            .ok_or(anyhow::anyhow!("Missing height"))?
            .parse::<usize>()
            .map_err(|_| anyhow::anyhow!("Invalid height"))?;

        let exifdata = if let Content::Image { exifdata, .. } = &content {
            if let Some(data) = exifdata {
                data.to_owned().clone()
            } else {
                HashMap::new()
            }
        } else {
            HashMap::new()
        };

        let text_chunks = if let Content::Image { format_extras, .. } = &content {
            if let Some(extras) = format_extras {
                extras.png_text_chunk.clone()
            } else {
                HashMap::new()
            }
        } else {
            HashMap::new()
        };

        println!("PNG Report:");
        println!(
            "- Input Size: {} bytes ({})",
            input.len(),
            crate::formats::byte_formatter::format_bytes(input.len() as u64)
        );
        println!("- Width: {} pixels", width);
        println!("- Height: {} pixels", height);
        println!("- Metadata: {:?}", metadata);
        println!("- EXIF Data: {:?}", exifdata);
        println!("- Text Chunks: {:?}", text_chunks);

        Ok(())
    }
}

fn allow_metadata_parsing(cli_args: OffaCliArgs) -> bool {
    let convert_options = cli_args.convert_options.as_ref().or(None);
    let report_options = cli_args.report_options.as_ref().or(None);

    let mut proceed = false;
    if let Some(opts) = convert_options {
        if opts.metadata {
            proceed = true;
        }
    }

    if let Some(opts) = report_options {
        if opts.metadata {
            proceed = true;
        }
    }

    proceed
}

fn parse_exifdata(input: &[u8], cli_args: OffaCliArgs) -> Option<EXIFData> {
    let allow_parse = allow_metadata_parsing(cli_args);
    if !allow_parse {
        return None;
    }

    let png = Png::from_bytes(input.to_vec().into()).expect("Failed to parse PNG for EXIF");
    let exif_metadata = png.exif();
    if let Some(exif) = exif_metadata {
        let exif_data = crate::formats::image::decoders::exif::parse_exif(exif.to_vec().as_slice())
            .expect(format_error!("Failed to parse EXIF data"));
        return Some(exif_data);
    }

    None
}

fn parse_text_chunks(input: &[u8], cli_args: OffaCliArgs) -> HashMap<String, String> {
    let allow_parse = allow_metadata_parsing(cli_args);
    if !allow_parse {
        return HashMap::new();
    }

    let png = Png::from_bytes(input.to_vec().into()).expect("Failed to parse PNG for text chunks");
    let parsed_text_chunks = crate::formats::image::decoders::t_ext::parse_text_chunk(&png);

    parsed_text_chunks
}

fn serialize_text_chunks(
    encoder: &mut PngEncoder<'static, BufWriter<&mut Vec<u8>>>,
    format_extras: &Option<ImageFormatExtras>,
    cli_args: OffaCliArgs,
) {
    let allow_serialize = allow_metadata_parsing(cli_args);
    if !allow_serialize {
        return;
    }

    if let Some(extras) = format_extras {
        let text_chunks = &extras.png_text_chunk;
        for (key, value) in text_chunks {
            encoder
                .add_text_chunk(key.clone(), value.clone())
                .expect("Failed to add text chunk");
        }
    }
}
