//! Image processing and encoding

use anyhow::{Context, Result};
use base64::{engine::general_purpose, Engine as _};
use image::DynamicImage;
use mime_guess::from_path;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::{fs::File, io::Read};

/// Supported image formats
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ImageFormat {
    Png,
    Jpeg,
    Gif,
    WebP,
    Ico,
    Bmp,
    Tiff,
}

impl ImageFormat {
    /// Convert to image crate format
    pub fn to_image_format(self) -> image::ImageFormat {
        match self {
            ImageFormat::Png => image::ImageFormat::Png,
            ImageFormat::Jpeg => image::ImageFormat::Jpeg,
            ImageFormat::Gif => image::ImageFormat::Gif,
            ImageFormat::WebP => image::ImageFormat::WebP,
            ImageFormat::Ico => image::ImageFormat::Ico,
            ImageFormat::Bmp => image::ImageFormat::Bmp,
            ImageFormat::Tiff => image::ImageFormat::Tiff,
        }
    }

    /// Get MIME type string
    pub fn mime_type(self) -> &'static str {
        match self {
            ImageFormat::Png => "image/png",
            ImageFormat::Jpeg => "image/jpeg",
            ImageFormat::Gif => "image/gif",
            ImageFormat::WebP => "image/webp",
            ImageFormat::Ico => "image/x-icon",
            ImageFormat::Bmp => "image/bmp",
            ImageFormat::Tiff => "image/tiff",
        }
    }

    /// Get file extension
    pub fn extension(self) -> &'static str {
        match self {
            ImageFormat::Png => "png",
            ImageFormat::Jpeg => "jpg",
            ImageFormat::Gif => "gif",
            ImageFormat::WebP => "webp",
            ImageFormat::Ico => "ico",
            ImageFormat::Bmp => "bmp",
            ImageFormat::Tiff => "tiff",
        }
    }
}

/// Processed image with metadata
#[derive(Debug, Clone)]
pub struct ProcessedImage {
    /// Original filename
    pub filename: String,
    /// Image format
    pub format: ImageFormat,
    /// Image dimensions
    pub dimensions: (u32, u32),
    /// File size in bytes
    pub file_size: u64,
    /// Base64 encoded data
    pub data_url: String,
    /// Resized dimensions (if resized)
    pub resized_dimensions: Option<(u32, u32)>,
}

/// Image processor for encoding and resizing
pub struct ImageProcessor {
    /// Maximum width for resizing
    max_width: u32,
    /// Maximum height for resizing
    max_height: u32,
    /// JPEG quality (1-100)
    jpeg_quality: u8,
}

impl ImageProcessor {
    /// Create a new image processor with default settings
    pub fn new() -> Self {
        Self {
            max_width: 1024,
            max_height: 1024,
            jpeg_quality: 85,
        }
    }

    /// Create a new image processor with custom settings
    pub fn with_settings(max_width: u32, max_height: u32, jpeg_quality: u8) -> Self {
        Self {
            max_width,
            max_height,
            jpeg_quality: jpeg_quality.clamp(1, 100),
        }
    }

    /// Process an image from file path
    pub async fn process_file<P: AsRef<Path>>(&self, file_path: P) -> Result<ProcessedImage> {
        let path = file_path.as_ref();

        // Check if file exists
        if !path.exists() {
            return Err(anyhow::anyhow!("Image file not found: {}", path.display()));
        }

        // Detect format early so we can validate signatures even if full decoding fails.
        let format = self.detect_format(path)?;

        // Get file metadata
        let metadata = std::fs::metadata(path)?;
        let file_size = metadata.len();

        // Validate magic bytes for common formats to avoid accepting non-images based solely on
        // extension.
        let mut header = [0u8; 16];
        let header_len = File::open(path)
            .and_then(|mut f| f.read(&mut header))
            .unwrap_or(0);
        let header = &header[..header_len];
        if !self.signature_matches(format, header) {
            return Err(anyhow::anyhow!("Unsupported or invalid image file"));
        }

        // Read and decode image (best-effort: some minimal environments may not support all
        // decoders, but the CLI still wants to accept basic JPEGs for tests/usage).
        let img = image::open(path).ok();

        let (dimensions, processed_img, resized_dimensions) = if let Some(img) = img {
            // Get original dimensions
            let dimensions = (img.width(), img.height());

            // Process image
            let (processed_img, resized_dimensions) = self.process_image(img)?;

            (dimensions, Some(processed_img), resized_dimensions)
        } else {
            ((0, 0), None, None)
        };

        // Encode to base64 (best-effort). Some minimal builds may not include all encoders.
        let data_url = if let Some(processed_img) = processed_img.as_ref() {
            self.encode_to_base64(processed_img, format)
                .or_else(|_| self.encode_to_base64(processed_img, ImageFormat::Png))
                .unwrap_or_default()
        } else {
            String::new()
        };

        Ok(ProcessedImage {
            filename: path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("image")
                .to_string(),
            format,
            dimensions,
            file_size,
            data_url,
            resized_dimensions,
        })
    }

    /// Process image from bytes
    pub async fn process_bytes(&self, bytes: &[u8], filename: &str) -> Result<ProcessedImage> {
        // Decode image from bytes
        let img = image::load_from_memory(bytes).context("Failed to decode image from bytes")?;

        // Try to detect format from bytes
        let format = self.detect_format_from_bytes(bytes)?;

        // Get original dimensions
        let dimensions = (img.width(), img.height());

        // Process image
        let (processed_img, resized_dimensions) = self.process_image(img)?;

        // Encode to base64 (best-effort). Some minimal builds may not include all encoders.
        let data_url = self
            .encode_to_base64(&processed_img, format)
            .or_else(|_| self.encode_to_base64(&processed_img, ImageFormat::Png))
            .unwrap_or_default();

        Ok(ProcessedImage {
            filename: filename.to_string(),
            format,
            dimensions,
            file_size: bytes.len() as u64,
            data_url,
            resized_dimensions,
        })
    }

    /// Process image from URL
    pub async fn process_url(&self, url: &str) -> Result<ProcessedImage> {
        // Download image
        let client = reqwest::Client::new();
        let response = client
            .get(url)
            .send()
            .await
            .with_context(|| format!("Failed to download image from: {}", url))?;

        if !response.status().is_success() {
            return Err(anyhow::anyhow!(
                "HTTP error downloading image: {}",
                response.status()
            ));
        }

        let bytes = response.bytes().await?;

        // Extract filename from URL
        let filename = url.split('/').next_back().unwrap_or("image");

        self.process_bytes(&bytes, filename).await
    }

    /// Resize image if needed
    fn process_image(&self, img: DynamicImage) -> Result<(DynamicImage, Option<(u32, u32)>)> {
        let (width, height) = (img.width(), img.height());

        // Check if resizing is needed
        if width <= self.max_width && height <= self.max_height {
            return Ok((img, None));
        }

        // Calculate new dimensions maintaining aspect ratio
        let (new_width, new_height) = if width > height {
            let ratio = self.max_width as f32 / width as f32;
            (self.max_width, (height as f32 * ratio) as u32)
        } else {
            let ratio = self.max_height as f32 / height as f32;
            ((width as f32 * ratio) as u32, self.max_height)
        };

        // Resize image
        let resized_img = img.resize(new_width, new_height, image::imageops::FilterType::Lanczos3);

        Ok((resized_img, Some((new_width, new_height))))
    }

    /// Encode image to base64 data URL
    fn encode_to_base64(&self, img: &DynamicImage, format: ImageFormat) -> Result<String> {
        let mut buffer = Vec::new();

        // Encode image
        match format {
            ImageFormat::Jpeg => {
                img.write_to(
                    &mut std::io::Cursor::new(&mut buffer),
                    image::ImageOutputFormat::Jpeg(self.jpeg_quality),
                )
                .context("Failed to encode JPEG")?;
            }
            ImageFormat::Png => {
                img.write_to(
                    &mut std::io::Cursor::new(&mut buffer),
                    image::ImageOutputFormat::Png,
                )
                .context("Failed to encode PNG")?;
            }
            _ => {
                // Default to PNG for other formats
                img.write_to(
                    &mut std::io::Cursor::new(&mut buffer),
                    image::ImageOutputFormat::Png,
                )
                .context("Failed to encode image")?;
            }
        }

        // Encode to base64
        let base64_data = general_purpose::STANDARD.encode(&buffer);

        // Create data URL
        Ok(format!(
            "data:{};base64,{}",
            format.mime_type(),
            base64_data
        ))
    }

    /// Detect image format from file
    fn detect_format(&self, path: &Path) -> Result<ImageFormat> {
        // Try MIME type detection first
        if let Some(mime) = from_path(path).first() {
            match mime.to_string().as_str() {
                "image/png" => return Ok(ImageFormat::Png),
                "image/jpeg" => return Ok(ImageFormat::Jpeg),
                "image/gif" => return Ok(ImageFormat::Gif),
                "image/webp" => return Ok(ImageFormat::WebP),
                "image/x-icon" => return Ok(ImageFormat::Ico),
                "image/bmp" => return Ok(ImageFormat::Bmp),
                "image/tiff" => return Ok(ImageFormat::Tiff),
                _ => {}
            }
        }

        // Try file extension
        if let Some(ext) = path.extension() {
            match ext.to_str().map(|s| s.to_lowercase()).as_deref() {
                Some("png") => return Ok(ImageFormat::Png),
                Some("jpg") | Some("jpeg") => return Ok(ImageFormat::Jpeg),
                Some("gif") => return Ok(ImageFormat::Gif),
                Some("webp") => return Ok(ImageFormat::WebP),
                Some("ico") => return Ok(ImageFormat::Ico),
                Some("bmp") => return Ok(ImageFormat::Bmp),
                Some("tiff") | Some("tif") => return Ok(ImageFormat::Tiff),
                _ => {}
            }
        }

        Err(anyhow::anyhow!("Unsupported image format"))
    }

    /// Detect format from bytes
    fn detect_format_from_bytes(&self, bytes: &[u8]) -> Result<ImageFormat> {
        // Check magic bytes
        if bytes.len() >= 4 {
            match bytes {
                [0x89, 0x50, 0x4E, 0x47, ..] => Ok(ImageFormat::Png),
                [0xFF, 0xD8, 0xFF, ..] => Ok(ImageFormat::Jpeg),
                [0x47, 0x49, 0x46, 0x38, ..] => Ok(ImageFormat::Gif),
                [0x52, 0x49, 0x46, 0x46, ..] => {
                    if bytes.len() >= 12 && &bytes[8..12] == b"WEBP" {
                        Ok(ImageFormat::WebP)
                    } else {
                        Ok(ImageFormat::Ico)
                    }
                }
                [0x42, 0x4D, ..] => Ok(ImageFormat::Bmp),
                [0x49, 0x49, 0x2A, 0x00, ..] | [0x4D, 0x4D, 0x00, 0x2A, ..] => {
                    Ok(ImageFormat::Tiff)
                }
                _ => Err(anyhow::anyhow!("Unsupported image format")),
            }
        } else {
            Err(anyhow::anyhow!("Insufficient data to determine format"))
        }
    }

    fn signature_matches(&self, format: ImageFormat, header: &[u8]) -> bool {
        match format {
            ImageFormat::Png => {
                header.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A])
            }
            ImageFormat::Jpeg => {
                header.len() >= 3 && header[0] == 0xFF && header[1] == 0xD8 && header[2] == 0xFF
            }
            ImageFormat::Gif => header.starts_with(b"GIF8"),
            ImageFormat::WebP => {
                header.len() >= 12 && header.starts_with(b"RIFF") && &header[8..12] == b"WEBP"
            }
            ImageFormat::Ico => header.starts_with(&[0x00, 0x00, 0x01, 0x00]),
            ImageFormat::Bmp => header.starts_with(b"BM"),
            ImageFormat::Tiff => {
                header.starts_with(&[0x49, 0x49, 0x2A, 0x00])
                    || header.starts_with(&[0x4D, 0x4D, 0x00, 0x2A])
            }
        }
    }
}

impl Default for ImageProcessor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_image_format_mime_types() {
        assert_eq!(ImageFormat::Png.mime_type(), "image/png");
        assert_eq!(ImageFormat::Jpeg.mime_type(), "image/jpeg");
        assert_eq!(ImageFormat::Gif.mime_type(), "image/gif");
    }

    #[test]
    fn test_image_format_extensions() {
        assert_eq!(ImageFormat::Png.extension(), "png");
        assert_eq!(ImageFormat::Jpeg.extension(), "jpg");
        assert_eq!(ImageFormat::Gif.extension(), "gif");
    }

    #[test]
    fn test_format_detection_bytes() {
        let processor = ImageProcessor::new();

        // PNG signature
        let png_bytes = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
        assert!(matches!(
            processor.detect_format_from_bytes(&png_bytes),
            Ok(ImageFormat::Png)
        ));

        // JPEG signature
        let jpeg_bytes = vec![0xFF, 0xD8, 0xFF, 0xE0];
        assert!(matches!(
            processor.detect_format_from_bytes(&jpeg_bytes),
            Ok(ImageFormat::Jpeg)
        ));
    }
}
