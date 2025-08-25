use anyhow::Result;
use png::{
    ColorType as PngColorType, Compression, Decoder as PngDecoder, Encoder as PngEncoder,
    FilterType,
};
use std::{
    collections::HashMap,
    io::{BufWriter, Cursor},
};

use crate::{
    cli::{self, commands::report::ReportOptions},
    formats::{
        base_format::FileFormat,
        file_content::Content,
        image::{EXIFData, Metadata},
    },
    log_debug, log_error, log_info,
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

        let exifdata = __parse_exifdata(input);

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
            encoder
                .write_header()
                .map_err(|e| anyhow::anyhow!("PNG header error: {}", e))?
                .write_image_data(bytes)
                .map_err(|e| anyhow::anyhow!("PNG write error: {}", e))?;

            let cli_args = cli::commands::get_args()
                .convert_options
                .as_ref()
                .expect("No arguments found to serialize PNG!");

            Ok(output)
        } else {
            anyhow::bail!("Invalid content for PNG")
        }
    }

    fn report(&self, input: &[u8], _options: ReportOptions) -> Result<()> {
        let content = self.parse(input).expect("Failed to parse PNG for report!");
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

        println!("PNG Report:");
        println!("- Input Size: {} bytes", input.len());
        println!("- Width: {} pixels", width);
        println!("- Height: {} pixels", height);
        println!("- Metadata: {:?}", metadata);
        println!("- EXIF Data: {:?}", exifdata);

        Ok(())
    }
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
    log_info!("Parsing EXIF data from PNG input");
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
