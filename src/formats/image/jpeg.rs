use anyhow::Result;
use img_parts::jpeg::Jpeg;
use img_parts::{Bytes, ImageEXIF};
use jpeg_decoder::{Decoder as JpegDecoder, PixelFormat as JpegPixelFormat};
use jpeg_encoder::{ColorType, Encoder as JpegEncoder};
use std::collections::HashMap;
use std::io::{BufWriter, Cursor};

use crate::cli::commands::convert::clap_convert_options::ConvertOptions;
use crate::cli::commands::report::clap_report_options::ReportOptions;
use crate::formats::base_format::FileFormat;
use crate::formats::file_content::Content;
use crate::formats::image::encoders::exif::exifdata_to_user_comment_bytes;
use crate::formats::image::{EXIFData, Metadata};
use crate::{cli, format_error, log_info};

pub struct JpegFileFormat;
impl FileFormat for JpegFileFormat {
    fn valid_formats(&self) -> Vec<&str> {
        let formats: Vec<&str> = vec!["jpg", "jpeg"];
        formats
    }

    fn parse(&self, input: &[u8]) -> Result<Content> {
        let mut decoder = JpegDecoder::new(Cursor::new(input));
        let pixels = decoder
            .decode()
            .map_err(|e| anyhow::anyhow!("JPEG decode error! ({})", e))?;
        let info = decoder
            .info()
            .ok_or(anyhow::anyhow!("Missing JPEG info!"))?;

        let mut rgba_pixels =
            Vec::with_capacity((info.width as usize) * (info.height as usize) * 4);
        match info.pixel_format {
            JpegPixelFormat::RGB24 => {
                for chunk in pixels.chunks(3) {
                    rgba_pixels.extend_from_slice(chunk);
                    rgba_pixels.push(255);
                }
            }
            JpegPixelFormat::L8 => {
                for &gray in &pixels {
                    rgba_pixels.push(gray); // R
                    rgba_pixels.push(gray); // G
                    rgba_pixels.push(gray); // B
                    rgba_pixels.push(255); // A
                }
            }
            _ => anyhow::bail!("Unsupported JPEG pixel format"),
        }

        let mut metadata: Metadata = HashMap::new();
        metadata.insert("width".to_string(), info.width.to_string());
        metadata.insert("height".to_string(), info.height.to_string());

        let exifdata = __parse_exifdata(input);

        let cli_args = cli::parser::get_args().convert_options.as_ref();

        if let Some(ref args) = cli_args {
            if let Some(value) = jpeg_quality_notify(args) {
                return value;
            }
        }

        Ok(Content::Image {
            bytes: rgba_pixels,
            format: String::from(self.id()),
            metadata: Some(metadata),
            exifdata,
            format_extras: None,
        })
    }

    fn serialize(&self, data: &Content) -> Result<Vec<u8>> {
        if let Content::Image {
            bytes,
            metadata,
            exifdata,
            ..
        } = data
        {
            let img_metadata = metadata
                .as_ref()
                .expect("JPEG serialize did not find metadata!");
            let width = img_metadata
                .get("width")
                .ok_or(anyhow::anyhow!("Missing width"))?
                .parse::<usize>()
                .map_err(|_| anyhow::anyhow!("Invalid width"))?;
            let height = img_metadata
                .get("height")
                .ok_or(anyhow::anyhow!("Missing height"))?
                .parse::<usize>()
                .map_err(|_| anyhow::anyhow!("Invalid height"))?;

            let mut rgb_bytes = Vec::with_capacity(width * height * 3);
            for chunk in bytes.chunks(4) {
                rgb_bytes.extend_from_slice(&chunk[0..3]);
            }

            let cli_args = cli::parser::get_args()
                .convert_options
                .as_ref()
                .expect("No arguments found to serialize JPEG!");

            let mut image_bytes = Vec::new();
            let encoder = JpegEncoder::new(&mut image_bytes, cli_args.quality);
            encoder
                .encode(&rgb_bytes, width as u16, height as u16, ColorType::Rgb)
                .map_err(|e| anyhow::anyhow!("JPEG encode error: {:?}", e))?;

            let exif_bytes = __serialize_exifdata(exifdata);

            if let Some(exif_data) = exif_bytes {
                let mut img = Jpeg::from_bytes(Bytes::from(image_bytes)).map_err(|e| {
                    anyhow::anyhow!("Failed to parse JPEG for EXIF insertion: {}", e)
                })?;

                let mut output = Vec::new();
                {
                    let mut buff = BufWriter::new(&mut output);
                    img.set_exif(Some(Bytes::from(exif_data)));
                    img.encoder().write_to(&mut buff).map_err(|e| {
                        anyhow::anyhow!("Failed to serialize JPEG with EXIF: {}", e)
                    })?;
                }

                return Ok(output);
            }

            Ok(image_bytes)
        } else {
            anyhow::bail!("Invalid content for JPEG")
        }
    }

    fn report(&self, input: &[u8], _options: ReportOptions) -> Result<()> {
        let content = self.parse(input).expect("Failed to parse JPEG for report!");
        let metadata = if let Content::Image { metadata, .. } = &content {
            metadata
                .as_ref()
                .expect("No metadata found in JPEG content!")
        } else {
            anyhow::bail!("Invalid content for JPEG report!")
        };

        let exifdata = if let Content::Image { exifdata, .. } = &content {
            if let Some(data) = exifdata {
                data.to_owned().clone()
            } else {
                HashMap::new()
            }
        } else {
            HashMap::new()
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

        println!("JPEG Report:");
        println!(
            "- Input Size: {} bytes ({})",
            input.len(),
            crate::formats::byte_formatter::format_bytes(input.len() as u64)
        );
        println!("- Width: {} pixels", width);
        println!("- Height: {} pixels", height);
        println!("- Metadata: {:?}", metadata);
        println!("- EXIF Data: {:?}", exifdata);

        Ok(())
    }
}

fn __allow_metadata_parsing() -> bool {
    let cli_args = cli::parser::get_args();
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

fn jpeg_quality_notify(cli_args: &ConvertOptions) -> Option<Result<Content>> {
    if cli_args.quality > 100 {
        return Some(Err(anyhow::anyhow!(
            "JPEG quality must be between 0 and 100, got {}!",
            cli_args.quality
        )));
    } else if cli_args.quality < 1 {
        return Some(Err(anyhow::anyhow!(
            "JPEG quality must be between 0 and 100, got {}!",
            cli_args.quality
        )));
    } else if cli_args.quality != 85 {
        log_info!("Using JPEG with quality {}", cli_args.quality);
    }
    None
}

fn __parse_exifdata(input: &[u8]) -> Option<EXIFData> {
    let allow_parse = __allow_metadata_parsing();
    if !allow_parse {
        return None;
    }

    let jpeg = Jpeg::from_bytes(input.to_vec().into()).expect("Failed to parse JPEG for EXIF");
    let exif_metadata = jpeg.exif();
    if let Some(exif) = exif_metadata {
        let exif_data = crate::formats::image::decoders::exif::parse_exif(exif.to_vec().as_slice())
            .expect(format_error!("Failed to parse EXIF data"));
        return Some(exif_data);
    }

    None
}

fn __serialize_exifdata(exif: &Option<EXIFData>) -> Option<Vec<u8>> {
    let allow_serialize = __allow_metadata_parsing();
    if !allow_serialize {
        return None;
    }

    if let Some(exif) = exif {
        if !exif.is_empty() {
            return Some(exifdata_to_user_comment_bytes(exif));
        }
    }

    None
}
