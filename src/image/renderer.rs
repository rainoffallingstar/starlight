//! Terminal image rendering

use anyhow::{Context, Result};
use base64::Engine;
use image::imageops::resize;
use image::DynamicImage;

/// Terminal image renderer trait
pub trait ImageRenderer {
    /// Render image to terminal
    fn render(&self, image: &DynamicImage) -> Result<String>;

    /// Check if this renderer is supported in current terminal
    fn is_supported(&self) -> bool;
}

/// iTerm2 inline image renderer
pub struct ITerm2Renderer {
    width: u32,
    height: u32,
}

impl ITerm2Renderer {
    /// Create new iTerm2 renderer
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }
}

impl ImageRenderer for ITerm2Renderer {
    fn render(&self, image: &DynamicImage) -> Result<String> {
        // Resize image to fit terminal
        let resized = resize(
            image,
            self.width,
            self.height,
            image::imageops::FilterType::Lanczos3,
        );

        // Convert to RGBA PNG bytes
        let mut buffer = Vec::new();
        {
            let mut cursor = std::io::Cursor::new(&mut buffer);
            resized
                .write_to(&mut cursor, image::ImageOutputFormat::Png)
                .context("Failed to encode PNG for iTerm2")?;
        }

        // Encode to base64
        let base64 = base64::engine::general_purpose::STANDARD.encode(&buffer);

        // Create iTerm2 escape sequence
        Ok(format!(
            "\x1b]1337;File=name=1;size={};inline=1:{}\x07",
            buffer.len(),
            base64
        ))
    }

    fn is_supported(&self) -> bool {
        // Check for iTerm2
        std::env::var("TERM_PROGRAM")
            .unwrap_or_default()
            .contains("iTerm")
            || std::env::var("LC_TERMINAL")
                .unwrap_or_default()
                .contains("iTerm")
    }
}

/// ASCII art renderer
pub struct AsciiRenderer {
    width: u32,
    height: u32,
    charset: AsciiCharset,
    invert: bool,
}

/// ASCII character sets for rendering
#[derive(Debug, Clone, Copy)]
pub enum AsciiCharset {
    Standard, // .:-=+*#%@  (10 levels)
    Simple,   // .oO@       (4 levels)
    Blocks,   // ░▒▓█       (4 levels)
    Detailed, // .,'-,:;=!*#$@ (12 levels)
}

impl AsciiRenderer {
    /// Create new ASCII renderer
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            charset: AsciiCharset::Standard,
            invert: false,
        }
    }

    /// Set charset
    pub fn with_charset(mut self, charset: AsciiCharset) -> Self {
        self.charset = charset;
        self
    }

    /// Set invert colors
    pub fn invert(mut self, invert: bool) -> Self {
        self.invert = invert;
        self
    }
}

impl ImageRenderer for AsciiRenderer {
    fn render(&self, image: &DynamicImage) -> Result<String> {
        // Convert to grayscale
        let gray = image.to_luma8();

        // Resize to target dimensions
        let resized = image::imageops::resize(
            &gray,
            self.width,
            self.height,
            image::imageops::FilterType::Lanczos3,
        );

        // Get charset
        let charset = self.get_charset();

        // Convert to ASCII
        let mut output = String::new();
        for y in 0..resized.height() {
            for x in 0..resized.width() {
                let pixel = resized.get_pixel(x, y);
                let brightness = pixel[0] as f32 / 255.0;

                let char_index = if self.invert {
                    (brightness * (charset.len() - 1) as f32) as usize
                } else {
                    ((1.0 - brightness) * (charset.len() - 1) as f32) as usize
                };
                let char_index = char_index.min(charset.len() - 1);

                output.push(charset.chars().nth(char_index).unwrap_or(' '));
            }
            output.push('\n');
        }

        Ok(output)
    }

    fn is_supported(&self) -> bool {
        true // ASCII art works everywhere
    }
}

impl AsciiRenderer {
    fn get_charset(&self) -> &'static str {
        match self.charset {
            AsciiCharset::Standard => " .:-=+*#%@",
            AsciiCharset::Simple => " .oO@",
            AsciiCharset::Blocks => " ░▒▓█",
            AsciiCharset::Detailed => " .,'-,:;=!*#$@",
        }
    }
}

/// Sixel graphics renderer (for terminal emulators that support it)
pub struct SixelRenderer {
    width: u32,
    height: u32,
    colors: u8,
}

impl SixelRenderer {
    /// Create new sixel renderer
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            colors: 16, // Default to 16 colors
        }
    }

    /// Set color count (2-255)
    pub fn with_colors(mut self, colors: u8) -> Self {
        self.colors = colors.clamp(2, 255);
        self
    }
}

impl ImageRenderer for SixelRenderer {
    fn render(&self, image: &DynamicImage) -> Result<String> {
        // This is a simplified implementation
        // A full sixel implementation would be much more complex

        // Resize image
        let resized = image::imageops::resize(
            image,
            self.width,
            self.height,
            image::imageops::FilterType::Lanczos3,
        );

        // Convert to DynamicImage
        let dynamic_img = DynamicImage::ImageRgba8(resized);

        // For now, fallback to ASCII
        let ascii = AsciiRenderer::new(self.width, self.height);
        ascii.render(&dynamic_img)
    }

    fn is_supported(&self) -> bool {
        // Check for sixel support (not many terminals support this)
        std::env::var("TERM").unwrap_or_default().contains("sixel")
    }
}

/// Auto-selecting renderer that chooses the best available
pub struct AutoRenderer {
    width: u32,
    height: u32,
    fallback: AsciiCharset,
}

impl AutoRenderer {
    /// Create new auto renderer
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            fallback: AsciiCharset::Standard,
        }
    }

    /// Set fallback ASCII charset
    pub fn with_fallback(mut self, charset: AsciiCharset) -> Self {
        self.fallback = charset;
        self
    }
}

impl ImageRenderer for AutoRenderer {
    fn render(&self, image: &DynamicImage) -> Result<String> {
        // Try iTerm2 first (best quality)
        let iterm2 = ITerm2Renderer::new(self.width, self.height);
        if iterm2.is_supported() {
            return iterm2.render(image);
        }

        // Try Sixel next
        let sixel = SixelRenderer::new(self.width, self.height);
        if sixel.is_supported() {
            return sixel.render(image);
        }

        // Fallback to ASCII art
        let ascii = AsciiRenderer::new(self.width, self.height).with_charset(self.fallback);
        ascii.render(image)
    }

    fn is_supported(&self) -> bool {
        true // Auto renderer always has a fallback
    }
}

/// Get terminal size
pub fn get_terminal_size() -> Result<(u32, u32)> {
    // Try to get terminal size
    if let Ok((width, height)) = crossterm::terminal::size() {
        return Ok((width as u32, height as u32));
    }

    // Fallback to environment variables
    if let Ok(cols) = std::env::var("COLUMNS") {
        if let Ok(lines) = std::env::var("LINES") {
            if let Ok(width) = cols.parse::<u32>() {
                if let Ok(height) = lines.parse::<u32>() {
                    return Ok((width, height));
                }
            }
        }
    }

    // Default size
    Ok((80, 24))
}

/// Calculate optimal image size for terminal
pub fn calculate_image_size(
    terminal_width: u32,
    terminal_height: u32,
    img_width: u32,
    img_height: u32,
    aspect_ratio: f32,
) -> (u32, u32) {
    // Reserve some space for UI elements
    let available_width = terminal_width.saturating_sub(4);
    let available_height = terminal_height.saturating_sub(8);

    // Calculate max size based on terminal character dimensions
    // Approximate character aspect ratio (most terminals use 2:1 width:height)
    let char_width = aspect_ratio * 2.0;

    // Calculate size that fits
    let max_width = (available_width as f32 / char_width) as u32;
    let max_height = available_height;

    // Maintain aspect ratio
    let target_width = img_width.min(max_width);
    let target_height = img_height.min(max_height);

    // Adjust to maintain aspect ratio
    let img_aspect = img_width as f32 / img_height as f32;
    if target_width as f32 / target_height as f32 > img_aspect {
        // Height is limiting factor
        let final_width = (target_height as f32 * img_aspect) as u32;
        (final_width, target_height)
    } else {
        // Width is limiting factor
        let final_height = (target_width as f32 / img_aspect) as u32;
        (target_width, final_height)
    }
}

/// Render image with optimal settings
pub fn render_image_optimal(image: &DynamicImage) -> Result<String> {
    let (term_width, term_height) = get_terminal_size()?;
    let (img_width, img_height) = (image.width(), image.height());
    let aspect_ratio = img_width as f32 / img_height as f32;

    let (optimal_width, optimal_height) =
        calculate_image_size(term_width, term_height, img_width, img_height, aspect_ratio);

    let renderer =
        AutoRenderer::new(optimal_width, optimal_height).with_fallback(AsciiCharset::Blocks);

    renderer.render(image)
}

/// Render image from file path to terminal (convenience function)
pub fn render_image_to_terminal(image_path: &str) -> Result<()> {
    use image;

    // Load image
    let img =
        image::open(image_path).with_context(|| format!("Failed to load image: {}", image_path))?;

    // Get terminal size
    let (term_width, term_height) = get_terminal_size()?;

    // Calculate optimal size
    let (img_width, img_height) = (img.width(), img.height());
    let aspect_ratio = img_width as f32 / img_height as f32;

    let (optimal_width, optimal_height) =
        calculate_image_size(term_width, term_height, img_width, img_height, aspect_ratio);

    // Create auto renderer and render
    let renderer =
        AutoRenderer::new(optimal_width, optimal_height).with_fallback(AsciiCharset::Blocks);

    let output = renderer.render(&img)?;
    print!("{}", output);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_image_size() {
        let (width, height) = calculate_image_size(80, 24, 1000, 800, 1.0);
        assert!(width > 0);
        assert!(height > 0);
        assert!(width <= 76); // Should fit in terminal with padding
        assert!(height <= 16); // Should fit with UI space
    }

    #[test]
    fn test_ascii_renderers() {
        let ascii = AsciiRenderer::new(10, 5);
        assert!(ascii.is_supported());

        let blocks = AsciiRenderer::new(10, 5).with_charset(AsciiCharset::Blocks);
        assert!(blocks.is_supported());
    }
}
