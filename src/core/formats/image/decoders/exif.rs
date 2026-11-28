use anyhow::{Result, anyhow};
use std::collections::HashMap;
use std::fmt::Write;

use crate::log_warn;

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
        0x0001 => "InteropIndex".to_string(),
        0x0002 => "InteropVersion".to_string(),
        0x000B => "ProcessingSoftware".to_string(),
        0x00FE => "SubfileType".to_string(),
        0x00FF => "OldSubfileType".to_string(),
        0x0100 => "ImageWidth".to_string(),
        0x0101 => "ImageHeight".to_string(),
        0x0102 => "BitsPerSample".to_string(),
        0x0103 => "Compression".to_string(),
        0x0106 => "PhotometricInterpretation".to_string(),
        0x0107 => "Thresholding".to_string(),
        0x0108 => "CellWidth".to_string(),
        0x0109 => "CellLength".to_string(),
        0x010A => "FillOrder".to_string(),
        0x010D => "DocumentName".to_string(),
        0x010E => "ImageDescription".to_string(),
        0x010F => "Make".to_string(),
        0x0110 => "Model".to_string(),
        0x0111 => "StripOffsets".to_string(),
        0x0112 => "Orientation".to_string(),
        0x0115 => "SamplesPerPixel".to_string(),
        0x0116 => "RowsPerStrip".to_string(),
        0x0117 => "StripByteCounts".to_string(),
        0x0118 => "MinSampleValue".to_string(),
        0x0119 => "MaxSampleValue".to_string(),
        0x011A => "XResolution".to_string(),
        0x011B => "YResolution".to_string(),
        0x011C => "PlanarConfiguration".to_string(),
        0x011D => "PageName".to_string(),
        0x011E => "XPosition".to_string(),
        0x011F => "YPosition".to_string(),
        0x0120 => "FreeOffsets".to_string(),
        0x0121 => "FreeByteCounts".to_string(),
        0x0122 => "GrayResponseUnit".to_string(),
        0x0123 => "GrayResponseCurve".to_string(),
        0x0124 => "T4Options".to_string(),
        0x0125 => "T6Options".to_string(),
        0x0128 => "ResolutionUnit".to_string(),
        0x0129 => "PageNumber".to_string(),
        0x012C => "ColorResponseUnit".to_string(),
        0x012D => "TransferFunction".to_string(),
        0x0131 => "Software".to_string(),
        0x0132 => "ModifyDate".to_string(),
        0x013B => "Artist".to_string(),
        0x013C => "HostComputer".to_string(),
        0x013D => "Predictor".to_string(),
        0x013E => "WhitePoint".to_string(),
        0x013F => "PrimaryChromaticities".to_string(),
        0x0140 => "ColorMap".to_string(),
        0x0141 => "HalftoneHints".to_string(),
        0x0142 => "TileWidth".to_string(),
        0x0143 => "TileLength".to_string(),
        0x0144 => "TileOffsets".to_string(),
        0x0145 => "TileByteCounts".to_string(),
        0x0146 => "BadFaxLines".to_string(),
        0x0147 => "CleanFaxData".to_string(),
        0x0148 => "ConsecutiveBadFaxLines".to_string(),
        0x014A => "SubIFD".to_string(),
        0x014C => "InkSet".to_string(),
        0x014D => "InkNames".to_string(),
        0x014E => "NumberOfInks".to_string(),
        0x0150 => "DotRange".to_string(),
        0x0151 => "TargetPrinter".to_string(),
        0x0152 => "ExtraSamples".to_string(),
        0x0153 => "SampleFormat".to_string(),
        0x0154 => "SMinSampleValue".to_string(),
        0x0155 => "SMaxSampleValue".to_string(),
        0x0156 => "TransferRange".to_string(),
        0x0157 => "ClipPath".to_string(),
        0x0158 => "XClipPathUnits".to_string(),
        0x0159 => "YClipPathUnits".to_string(),
        0x015A => "Indexed".to_string(),
        0x015B => "JPEGTables".to_string(),
        0x015F => "OPIProxy".to_string(),
        0x0190 => "GlobalParametersIFD".to_string(),
        0x0191 => "ProfileType".to_string(),
        0x0192 => "FaxProfile".to_string(),
        0x0193 => "CodingMethods".to_string(),
        0x0194 => "VersionYear".to_string(),
        0x0195 => "ModeNumber".to_string(),
        0x01B1 => "Decode".to_string(),
        0x01B2 => "DefaultImageColor".to_string(),
        0x01B3 => "T82Options".to_string(),
        0x01B5 => "JPEGTables".to_string(),
        0x0200 => "JPEGProc".to_string(),
        0x0201 => "ThumbnailOffset".to_string(),
        0x0202 => "ThumbnailLength".to_string(),
        0x0203 => "JPEGRestartInterval".to_string(),
        0x0205 => "JPEGLosslessPredictors".to_string(),
        0x0206 => "JPEGPointTransforms".to_string(),
        0x0207 => "JPEGQTables".to_string(),
        0x0208 => "JPEGDCTables".to_string(),
        0x0209 => "JPEGACTables".to_string(),
        0x0211 => "YCbCrCoefficients".to_string(),
        0x0212 => "YCbCrSubSampling".to_string(),
        0x0213 => "YCbCrPositioning".to_string(),
        0x0214 => "ReferenceBlackWhite".to_string(),
        0x022F => "StripRowCounts".to_string(),
        0x02BC => "ApplicationNotes".to_string(),
        0x03E7 => "USPTOMiscellaneous".to_string(),
        0x1000 => "RelatedImageFileFormat".to_string(),
        0x1001 => "RelatedImageWidth".to_string(),
        0x1002 => "RelatedImageHeight".to_string(),
        0x4746 => "Rating".to_string(),
        0x4747 => "XP_DPI".to_string(),
        0x4748 => "XP_Keywords".to_string(),
        0x4749 => "StitchInfo".to_string(),
        0x800D => "ImageID".to_string(),
        0x80E3 => "WangTag1".to_string(),
        0x80E4 => "WangAnnotation".to_string(),
        0x80E5 => "WangTag3".to_string(),
        0x80E6 => "WangTag4".to_string(),
        0x828D => "CFARepeatPatternDim".to_string(),
        0x828E => "CFAPattern".to_string(),
        0x828F => "BatteryLevel".to_string(),
        0x8290 => "DNGVersion".to_string(),
        0x8291 => "DNGBackwardVersion".to_string(),
        0x8298 => "Copyright".to_string(),
        0x829A => "ExposureTime".to_string(),
        0x829D => "FNumber".to_string(),
        0x82A5 => "MDFileTag".to_string(),
        0x82A6 => "MDScalePixel".to_string(),
        0x82A7 => "MDColorTable".to_string(),
        0x82A8 => "MDLabName".to_string(),
        0x82A9 => "MDSampleInfo".to_string(),
        0x82AA => "MDPrepDate".to_string(),
        0x82AB => "MDPrepTime".to_string(),
        0x82AC => "MDFileUnits".to_string(),
        0x830E => "PixelScale".to_string(),
        0x8335 => "AdventScale".to_string(),
        0x8336 => "AdventRevision".to_string(),
        0x835C => "UIC1Tag".to_string(),
        0x835D => "UIC2Tag".to_string(),
        0x835E => "UIC3Tag".to_string(),
        0x835F => "UIC4Tag".to_string(),
        0x83BB => "IPTC".to_string(),
        0x847E => "IntergraphPacketData".to_string(),
        0x847F => "IntergraphFlagRegisters".to_string(),
        0x8480 => "IntergraphMatrix".to_string(),
        0x8481 => "INGRReserved".to_string(),
        0x8482 => "ModelTiePoint".to_string(),
        0x84E0 => "Site".to_string(),
        0x84E1 => "ColorSequence".to_string(),
        0x84E2 => "IT8Header".to_string(),
        0x84E3 => "RasterPadding".to_string(),
        0x84E4 => "BitsPerRunLength".to_string(),
        0x84E5 => "BitsPerExtendedRunLength".to_string(),
        0x84E6 => "ColorTable".to_string(),
        0x84E7 => "ImageColorIndicator".to_string(),
        0x84E8 => "BackgroundColorIndicator".to_string(),
        0x84E9 => "ImageColorValue".to_string(),
        0x84EA => "BackgroundColorValue".to_string(),
        0x84EB => "PixelIntensityRange".to_string(),
        0x84EC => "TransparencyIndicator".to_string(),
        0x84ED => "ColorCharacterization".to_string(),
        0x84EE => "HCUsage".to_string(),
        0x84EF => "TrapIndicator".to_string(),
        0x84F0 => "CMYKEquivalent".to_string(),
        0x8546 => "SEMInfo".to_string(),
        0x8568 => "AFCP_IPTC".to_string(),
        0x85D8 => "ModelTransform".to_string(),
        0x8602 => "PhotoshopSettings".to_string(),
        0x8649 => "JPEGQuality".to_string(),
        0x8769 => "ExifOffset".to_string(),
        0x8773 => "ICC_Profile".to_string(),
        0x877F => "TIFF_FXExtensions".to_string(),
        0x8780 => "MultiProfiles".to_string(),
        0x8781 => "SharedData".to_string(),
        0x8782 => "T88Options".to_string(),
        0x87AC => "ImageLayer".to_string(),
        0x87BE => "GeoTiffDirectory".to_string(),
        0x87BF => "GeoTiffDoubleParams".to_string(),
        0x87C0 => "GeoTiffAsciiParams".to_string(),
        0x8822 => "ExposureProgram".to_string(),
        0x8824 => "SpectralSensitivity".to_string(),
        0x8825 => "GPSInfo".to_string(),
        0x8827 => "PhotographicSensitivity".to_string(),
        0x8828 => "OECF".to_string(),
        0x8829 => "Interlace".to_string(),
        0x882A => "TimeZoneOffset".to_string(),
        0x882B => "SelfTimerMode".to_string(),
        0x8830 => "SensitivityType".to_string(),
        0x8831 => "StandardOutputSensitivity".to_string(),
        0x8832 => "RecommendedExposureIndex".to_string(),
        0x8833 => "ISOSpeed".to_string(),
        0x8834 => "ISOSpeedLatitudeyyy".to_string(),
        0x8835 => "ISOSpeedLatitudezzz".to_string(),
        0x885C => "FaxRecvParams".to_string(),
        0x885D => "FaxSubAddress".to_string(),
        0x885E => "FaxRecvTime".to_string(),
        0x888A => "FedexEDR".to_string(),
        0x9000 => "ExifVersion".to_string(),
        0x9003 => "DateTimeOriginal".to_string(),
        0x9004 => "CreateDate".to_string(),
        0x9101 => "ComponentsConfiguration".to_string(),
        0x9102 => "CompressedBitsPerPixel".to_string(),
        0x9201 => "ShutterSpeedValue".to_string(),
        0x9202 => "ApertureValue".to_string(),
        0x9203 => "BrightnessValue".to_string(),
        0x9204 => "ExposureCompensation".to_string(),
        0x9205 => "MaxApertureValue".to_string(),
        0x9206 => "SubjectDistance".to_string(),
        0x9207 => "MeteringMode".to_string(),
        0x9208 => "LightSource".to_string(),
        0x9209 => "Flash".to_string(),
        0x920A => "FocalLength".to_string(),
        0x9211 => "ImageNumber".to_string(),
        0x9212 => "SecurityClassification".to_string(),
        0x9213 => "ImageHistory".to_string(),
        0x9214 => "SubjectArea".to_string(),
        0x9215 => "ExposureIndex".to_string(),
        0x9216 => "TIFF_EPStandardID".to_string(),
        0x9217 => "SensingMethod".to_string(),
        0x923A => "CIP3Data".to_string(),
        0x923F => "StoNits".to_string(),
        0x927C => "MakerNote".to_string(),
        0x9286 => "UserComment".to_string(),
        0x9290 => "SubSecTime".to_string(),
        0x9291 => "SubSecTimeOriginal".to_string(),
        0x9292 => "SubSecTimeDigitized".to_string(),
        0x935C => "ImageSourceData".to_string(),
        0x9C9B => "XPTitle".to_string(),
        0x9C9C => "XPComment".to_string(),
        0x9C9D => "XPAuthor".to_string(),
        0x9C9E => "XPKeywords".to_string(),
        0x9C9F => "XPSubject".to_string(),
        0xA000 => "FlashpixVersion".to_string(),
        0xA001 => "ColorSpace".to_string(),
        0xA002 => "PixelXDimension".to_string(),
        0xA003 => "PixelYDimension".to_string(),
        0xA004 => "RelatedSoundFile".to_string(),
        0xA005 => "InteropOffset".to_string(),
        0xA20B => "FlashEnergy".to_string(),
        0xA20C => "SpatialFrequencyResponse".to_string(),
        0xA20E => "FocalPlaneXResolution".to_string(),
        0xA20F => "FocalPlaneYResolution".to_string(),
        0xA210 => "FocalPlaneResolutionUnit".to_string(),
        0xA214 => "SubjectLocation".to_string(),
        0xA215 => "ExposureIndex".to_string(),
        0xA217 => "SensingMethod".to_string(),
        0xA300 => "FileSource".to_string(),
        0xA301 => "SceneType".to_string(),
        0xA302 => "CFAPattern".to_string(),
        0xA401 => "CustomRendered".to_string(),
        0xA402 => "ExposureMode".to_string(),
        0xA403 => "WhiteBalance".to_string(),
        0xA404 => "DigitalZoomRatio".to_string(),
        0xA405 => "FocalLengthIn35mmFormat".to_string(),
        0xA406 => "SceneCaptureType".to_string(),
        0xA407 => "GainControl".to_string(),
        0xA408 => "Contrast".to_string(),
        0xA409 => "Saturation".to_string(),
        0xA40A => "Sharpness".to_string(),
        0xA40B => "DeviceSettingDescription".to_string(),
        0xA40C => "SubjectDistanceRange".to_string(),
        0xA420 => "ImageUniqueID".to_string(),
        0xA430 => "CameraOwnerName".to_string(),
        0xA431 => "BodySerialNumber".to_string(),
        0xA432 => "LensSpecification".to_string(),
        0xA433 => "LensMake".to_string(),
        0xA434 => "LensModel".to_string(),
        0xA435 => "LensSerialNumber".to_string(),
        0xA436 => "CompositeImage".to_string(),
        0xA437 => "SourceImageNumber".to_string(),
        0xA438 => "SourceExposureTimes".to_string(),
        0xA460 => "CompositeImageCount".to_string(),
        0xA461 => "CompositeImageExposureTimes".to_string(),
        0xA500 => "Gamma".to_string(),
        0xAFC0 => "KodakIFD".to_string(),
        0xBC01 => "OriginalRawFileName".to_string(),
        0xBC02 => "OriginalRawFileData".to_string(),
        0xBC04 => "RawFileType".to_string(),
        0xBC80 => "ActiveArea".to_string(),
        0xBC81 => "MaskedAreas".to_string(),
        0xBCE2 => "PreviewImage".to_string(),
        0xC4A5 => "PrintIM".to_string(),
        0xC612 => "DNGPrivateData".to_string(),
        0xC613 => "MakerNoteSafety".to_string(),
        0xC614 => "CalibrationIlluminant1".to_string(),
        0xC615 => "CalibrationIlluminant2".to_string(),
        0xC616 => "BestQualityScale".to_string(),
        0xC617 => "RawDataUniqueID".to_string(),
        0xC619 => "AliasLayerMetadata".to_string(),
        0xC61A => "BlackLevel".to_string(),
        0xC61B => "BlackLevelDeltaH".to_string(),
        0xC61C => "BlackLevelDeltaV".to_string(),
        0xC61D => "WhiteLevel".to_string(),
        0xC61E => "DefaultScale".to_string(),
        0xC61F => "DefaultCropOrigin".to_string(),
        0xC620 => "DefaultCropSize".to_string(),
        0xC621 => "ColorMatrix1".to_string(),
        0xC622 => "ColorMatrix2".to_string(),
        0xC623 => "CameraCalibration1".to_string(),
        0xC624 => "CameraCalibration2".to_string(),
        0xC625 => "ReductionMatrix1".to_string(),
        0xC626 => "ReductionMatrix2".to_string(),
        0xC627 => "AnalogBalance".to_string(),
        0xC628 => "AsShotNeutral".to_string(),
        0xC629 => "AsShotWhiteXY".to_string(),
        0xC62A => "BaselineExposure".to_string(),
        0xC62B => "BaselineNoise".to_string(),
        0xC62C => "BaselineSharpness".to_string(),
        0xC62D => "BayerGreenSplit".to_string(),
        0xC62E => "LinearResponseLimit".to_string(),
        0xC62F => "CameraSerialNumber".to_string(),
        0xC630 => "DNGLensInfo".to_string(),
        0xC631 => "ChromaBlurRadius".to_string(),
        0xC632 => "AntiAliasStrength".to_string(),
        0xC633 => "ShadowScale".to_string(),
        0xC634 => "DNGPrivateData".to_string(),
        0xC635 => "MakerNoteSafety".to_string(),
        0xC65A => "CalibrationIlluminant1".to_string(),
        0xC65B => "CalibrationIlluminant2".to_string(),
        0xC65C => "BestQualityScale".to_string(),
        0xC65D => "RawDataUniqueID".to_string(),
        0xC68B => "OriginalRawFileName".to_string(),
        0xC68D => "ActiveArea".to_string(),
        0xC68E => "MaskedAreas".to_string(),
        0xC68F => "AsShotICCProfile".to_string(),
        0xC690 => "AsShotPreProfileMatrix".to_string(),
        0xC691 => "CurrentICCProfile".to_string(),
        0xC692 => "CurrentPreProfileMatrix".to_string(),
        0xC6BF => "ColorimetricReference".to_string(),
        0xC6D2 => "PanasonicTitle".to_string(),
        0xC6D3 => "PanasonicTitle2".to_string(),
        0xC6F3 => "CameraCalibrationSig".to_string(),
        0xC6F4 => "ProfileCalibrationSig".to_string(),
        0xC6F5 => "ProfileIFD".to_string(),
        0xC6F6 => "AsShotProfileName".to_string(),
        0xC6F7 => "NoiseReductionApplied".to_string(),
        0xC6F8 => "ProfileName".to_string(),
        0xC6F9 => "ProfileHueSatMapDims".to_string(),
        0xC6FA => "ProfileHueSatMapData1".to_string(),
        0xC6FB => "ProfileHueSatMapData2".to_string(),
        0xC6FC => "ProfileToneCurve".to_string(),
        0xC6FD => "ProfileEmbedPolicy".to_string(),
        0xC6FE => "ProfileCopyright".to_string(),
        0xC714 => "ForwardMatrix1".to_string(),
        0xC715 => "ForwardMatrix2".to_string(),
        0xC716 => "PreviewApplicationName".to_string(),
        0xC717 => "PreviewApplicationVersion".to_string(),
        0xC718 => "PreviewSettingsName".to_string(),
        0xC719 => "PreviewSettingsDigest".to_string(),
        0xC71A => "PreviewColorSpace".to_string(),
        0xC71B => "PreviewDateTime".to_string(),
        0xC71C => "RawImageDigest".to_string(),
        0xC71D => "OriginalRawFileDigest".to_string(),
        0xC71E => "SubTileBlockSize".to_string(),
        0xC71F => "RowInterleaveFactor".to_string(),
        0xC725 => "ProfileLookTableDims".to_string(),
        0xC726 => "ProfileLookTableData".to_string(),
        0xC740 => "OpcodeList1".to_string(),
        0xC741 => "OpcodeList2".to_string(),
        0xC74E => "OpcodeList3".to_string(),
        0xC761 => "NoiseProfile".to_string(),
        0xC763 => "TimeCodes".to_string(),
        0xC764 => "FrameRate".to_string(),
        0xC772 => "TStop".to_string(),
        0xC789 => "ReelName".to_string(),
        0xC791 => "OriginalDefaultFinalSize".to_string(),
        0xC792 => "OriginalBestQualityFinalSize".to_string(),
        0xC793 => "OriginalDefaultCropSize".to_string(),
        0xC7A1 => "ProfileHueSatMapEncoding".to_string(),
        0xC7A2 => "ProfileLookTableEncoding".to_string(),
        0xC7A3 => "BaselineExposureOffset".to_string(),
        0xC7A4 => "DefaultBlackRender".to_string(),
        0xC7A5 => "NewRawImageDigest".to_string(),
        0xC7A6 => "RawToPreviewGain".to_string(),
        0xC7A7 => "DefaultUserCrop".to_string(),
        0xC7B5 => "DepthFormat".to_string(),
        0xC7B6 => "DepthNearLimit".to_string(),
        0xC7B7 => "DepthFarLimit".to_string(),
        0xC7B8 => "DepthUnits".to_string(),
        0xC7B9 => "DepthMeasureType".to_string(),
        0xC7BA => "EnhanceParams".to_string(),
        0xF777 => "OffAConverted".to_string(),
        _ => format!("Tag_0x{:04X}", tag),
    }
}

fn parse_exif_type7(tag: u16, count: u32, data: &[u8], endian: Endian) -> Result<String> {
    let mut s = String::new();

    match tag {
        0x9000 | 0xA000 => {
            // ExifVersion (0x9000), FlashpixVersion (0xA000)
            let str_val = String::from_utf8_lossy(data).to_string();
            return Ok(str_val);
        }
        0x9286 => {
            // UserComment (0x9286)
            // 8-byte prefix ("ASCII\0\0\0", "UNICODE\0", "JIS\0\0\0\0\0")
            if count < 8 {
                return Err(anyhow!("UserComment too short"));
            }
            let code = &data[0..8];
            let comment_data = &data[8..];
            let comment_str = match code {
                b"ASCII\0\0\0" => String::from_utf8_lossy(comment_data)
                    .trim_end_matches('\0')
                    .to_string(),
                b"UNICODE\0" => {
                    // UTF-16
                    let mut utf16_units = Vec::new();
                    for i in (0..comment_data.len()).step_by(2) {
                        let unit = read_u16(comment_data, i, endian);
                        utf16_units.push(unit);
                    }
                    String::from_utf16_lossy(&utf16_units)
                        .trim_end_matches('\0')
                        .to_string()
                }
                b"JIS\0\0\0\0\0" => {
                    // Shift-JIS (JIS X0208) (hex fallback)
                    log_warn!("JIS code for UserComment reporting with HEX dump");
                    let mut hex_s = String::new();
                    for byte in data {
                        if !hex_s.is_empty() {
                            hex_s.push(' ');
                        }
                        write!(&mut hex_s, "0x{:02X}", byte)?;
                    }
                    return Ok(hex_s);
                }
                _ => {
                    let mut hex_s = String::new();
                    for byte in data {
                        if !hex_s.is_empty() {
                            hex_s.push(' ');
                        }
                        write!(&mut hex_s, "0x{:02X}", byte)?;
                    }
                    return Ok(hex_s);
                }
            };
            return Ok(comment_str);
        }
        0x9101 => {
            // ComponentsConfiguration (0x9101)
            // 4 byte prefix
            if count != 4 {
                return Err(anyhow!(
                    "Invalid count for ComponentsConfiguration: {}",
                    count
                ));
            }
            let comps: Vec<String> = data
                .iter()
                .map(|&b| match b {
                    0 => "-".to_string(),
                    1 => "Y".to_string(),
                    2 => "Cb".to_string(),
                    3 => "Cr".to_string(),
                    4 => "R".to_string(),
                    5 => "G".to_string(),
                    6 => "B".to_string(),
                    _ => format!("?{}", b),
                })
                .collect();
            return Ok(comps.join(""));
        }
        0xA300 => {
            // FileSource (0xA300)
            // 1 byte prefix
            if count != 1 {
                return Err(anyhow!("Invalid count for FileSource: {}", count));
            }
            let source = match data[0] {
                3 => "Digital Camera".to_string(),
                v => format!("Unknown ({})", v),
            };
            return Ok(source);
        }
        0x927C => {
            // MakerNote (0x927C) (Vendor specific)
            for byte in data {
                if !s.is_empty() {
                    s.push(' ');
                }
                write!(&mut s, "0x{:02X}", byte)?;
            }
            return Ok(s);
        }
        _ => {
            for byte in data {
                if !s.is_empty() {
                    s.push(' ');
                }
                write!(&mut s, "0x{:02X}", byte)?;
            }
            return Ok(s);
        }
    }
}

fn value_to_string(ty: u16, count: u32, data: &[u8], endian: Endian, tag: u16) -> Result<String> {
    let mut s = String::new();
    let size_per = type_size(ty);
    if size_per == 0 {
        return Err(anyhow!("Invalid type {}", ty));
    }

    if ty == 7 {
        return parse_exif_type7(tag, count, data, endian);
    }

    for i in 0..count as usize {
        let off = i * size_per;
        if i > 0 {
            s.push_str(", ");
        }
        match ty {
            1 => write!(&mut s, "{}", data[off] as u8)?,
            2 => {
                let str_data = &data[0..count as usize];
                let str_val = String::from_utf8_lossy(str_data)
                    .trim_end_matches('\0')
                    .to_string();
                return Ok(str_val);
            }
            3 => write!(&mut s, "{}", read_u16(data, off, endian))?,
            4 => write!(&mut s, "{}", read_u32(data, off, endian))?,
            5 => {
                let num = read_u32(data, off, endian);
                let den = read_u32(data, off + 4, endian);
                write!(&mut s, "{}/{}", num, den)?;
            }
            6 => write!(&mut s, "{}", data[off] as i8)?,
            8 => write!(&mut s, "{}", read_u16(data, off, endian) as i16)?,
            9 => write!(&mut s, "{}", read_i32(data, off, endian))?,
            10 => {
                let num = read_i32(data, off, endian);
                let den = read_i32(data, off + 4, endian);
                write!(&mut s, "{}/{}", num, den)?;
            }
            11 => write!(&mut s, "{}", read_f32(data, off, endian))?,
            12 => write!(&mut s, "{}", read_f64(data, off, endian))?,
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
        let val = value_to_string(ty, count, data, endian, tag)?;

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
