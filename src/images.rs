use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageReader, ImageResult, RgbImage};

/// Longest side kept for a stored image; the detail page is the largest place one is shown.
const MAX_SIDE: u32 = 1024;
const JPEG_QUALITY: u8 = 82;

pub const CONTENT_TYPE: &str = "image/jpeg";

/// Shrinks an upload to `MAX_SIDE` and re-encodes it as JPEG so a stored image stays small.
/// Transparent areas are flattened onto white because JPEG has no alpha channel.
/// EXIF orientation is applied to the pixels first, since re-encoding drops the metadata.
pub fn normalize(bytes: &[u8]) -> ImageResult<Vec<u8>> {
    let mut decoder = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()?
        .into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut decoded = DynamicImage::from_decoder(decoder)?;
    decoded.apply_orientation(orientation);
    let resized = if decoded.width().max(decoded.height()) > MAX_SIDE {
        decoded.resize(MAX_SIDE, MAX_SIDE, FilterType::Lanczos3)
    } else {
        decoded
    };

    let mut encoded = Vec::new();
    JpegEncoder::new_with_quality(Cursor::new(&mut encoded), JPEG_QUALITY).encode_image(&flatten(&resized))?;

    Ok(encoded)
}

fn flatten(image: &DynamicImage) -> RgbImage {
    let rgba = image.to_rgba8();
    let mut flat = RgbImage::new(rgba.width(), rgba.height());
    for (x, y, pixel) in rgba.enumerate_pixels() {
        let alpha = u16::from(pixel[3]);
        let blend = |channel: u8| ((u16::from(channel) * alpha + 255 * (255 - alpha)) / 255) as u8;
        flat.put_pixel(x, y, image::Rgb([blend(pixel[0]), blend(pixel[1]), blend(pixel[2])]));
    }

    flat
}

#[cfg(test)]
mod tests {
    use image::{ImageFormat, Rgba, RgbaImage};

    use super::*;

    fn png(width: u32, height: u32, pixel: Rgba<u8>) -> Vec<u8> {
        let mut bytes = Vec::new();
        RgbaImage::from_pixel(width, height, pixel)
            .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
            .expect("encode png");

        bytes
    }

    #[test]
    fn large_images_are_shrunk_to_the_longest_side() {
        let normalized = normalize(&png(3000, 1500, Rgba([200, 30, 30, 255]))).expect("normalize");
        let decoded = image::load_from_memory(&normalized).expect("decode");

        assert_eq!(image::guess_format(&normalized).expect("format"), ImageFormat::Jpeg);
        assert_eq!((decoded.width(), decoded.height()), (1024, 512));
    }

    #[test]
    fn small_images_keep_their_size() {
        let normalized = normalize(&png(40, 30, Rgba([0, 0, 0, 255]))).expect("normalize");
        let decoded = image::load_from_memory(&normalized).expect("decode");

        assert_eq!((decoded.width(), decoded.height()), (40, 30));
    }

    #[test]
    fn transparent_pixels_become_white() {
        let normalized = normalize(&png(8, 8, Rgba([0, 0, 0, 0]))).expect("normalize");
        let pixel = image::load_from_memory(&normalized).expect("decode").to_rgb8()[(4, 4)];

        assert!(pixel.0.iter().all(|channel| *channel > 245));
    }

    #[test]
    fn exif_orientation_is_applied_to_the_pixels() {
        let mut jpeg = Vec::new();
        RgbaImage::from_pixel(40, 20, Rgba([10, 120, 200, 255]))
            .write_to(&mut Cursor::new(&mut jpeg), ImageFormat::Png)
            .expect("encode png");
        let jpeg = {
            let mut out = Vec::new();
            JpegEncoder::new(&mut out)
                .encode_image(&image::load_from_memory(&jpeg).expect("decode").to_rgb8())
                .expect("encode jpeg");
            out
        };
        // Orientation 6 (rotate 90° clockwise) as a minimal big-endian TIFF block in an APP1 segment.
        let exif: &[u8] = b"Exif\0\0MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";
        let mut tagged = jpeg[..2].to_vec();
        tagged.extend_from_slice(&[0xFF, 0xE1]);
        tagged.extend_from_slice(&((exif.len() + 2) as u16).to_be_bytes());
        tagged.extend_from_slice(exif);
        tagged.extend_from_slice(&jpeg[2..]);

        let normalized = normalize(&tagged).expect("normalize");
        let decoded = image::load_from_memory(&normalized).expect("decode");

        assert_eq!((decoded.width(), decoded.height()), (20, 40));
    }

    #[test]
    fn bytes_that_are_not_an_image_are_rejected() {
        assert!(normalize(b"not an image").is_err());
    }
}
