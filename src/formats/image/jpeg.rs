use anyhow::Result;
use jpeg_decoder::{Decoder as JpegDecoder, PixelFormat as JpegPixelFormat};
use jpeg_encoder::{ColorType, Encoder as JpegEncoder};
use std::collections::HashMap;
use std::io::Cursor;

use crate::cli::commands::report::ReportOptions;
use crate::formats::base_format::FileFormat;
use crate::formats::file_content::Content;
use crate::formats::image::{EXIFData, Metadata};
use crate::{cli, log_debug, log_error, log_info};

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

        let cli_args = cli::commands::get_args().convert_options.as_ref();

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
        })
    }

    fn serialize(&self, data: &Content) -> Result<Vec<u8>> {
        if let Content::Image {
            bytes, metadata, ..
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

            let cli_args = cli::commands::get_args()
                .convert_options
                .as_ref()
                .expect("No arguments found to serialize JPEG!");

            let mut output = Vec::new();
            let encoder = JpegEncoder::new(&mut output, cli_args.quality);
            encoder
                .encode(&rgb_bytes, width as u16, height as u16, ColorType::Rgb)
                .map_err(|e| anyhow::anyhow!("JPEG encode error: {:?}", e))?;

            Ok(output)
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
            exifdata.as_ref()
        } else {
            None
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
        println!("- Input Size: {} bytes", input.len());
        println!("- Width: {} pixels", width);
        println!("- Height: {} pixels", height);
        println!("- Metadata Data: {:?}", metadata);
        println!("- EXIF Data: {:?}", exifdata.or(None));

        Ok(())
    }
}

fn jpeg_quality_notify(
    cli_args: &cli::commands::convert::ConvertOptions,
) -> Option<std::result::Result<Content, anyhow::Error>> {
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
    let cli_args = cli::commands::get_args();
    let convert_options = cli_args.convert_options.as_ref().or(None);
    let report_options = cli_args.report_options.as_ref().or(None);

    let mut proceed = false;
    if let Some(opts) = convert_options {
        if opts.preserve_exif {
            proceed = true;
        }
    }

    if let Some(opts) = report_options {
        if opts.exif {
            proceed = true;
        }
    }

    if !proceed {
        return None;
    }

    let mut exifdata: EXIFData = EXIFData::new();
    let exifreader = exif::Reader::new();
    match exifreader.read_raw(Vec::from(input)) {
        Ok(reader) => {
            log_debug!("EXIF reader created");
            for field in reader.fields() {
                let tag_name = field.tag.to_string();
                let value = field.display_value().to_string();
                exifdata.insert(tag_name, value);
            }
            return Some(exifdata);
        }
        Err(e) => {
            log_error!("Failed to read EXIF data: {}", e);
        }
    }

    None
}
