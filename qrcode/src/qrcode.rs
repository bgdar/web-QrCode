use std::{fs, io, path, process::Output};

use image::{DynamicImage, ImageError, ImageFormat, ImageResult};

/// generate Qrcode
/// max text size is 255 characters
pub fn generate_qrcode(input: &[u8]) -> ImageResult<DynamicImage> {
    if input.len() > 255 {
        return Err(image::ImageError::Limits(
            image::error::LimitError::from_kind(image::error::LimitErrorKind::DimensionError),
        ));
    }
    let qr = qrcode::QrCode::new(input).map_err(|e| {
        // tapi membuat objek error baru. untuk  DynamicImage
        ImageError::Encoding(image::error::EncodingError::new(
            image::error::ImageFormatHint::Unknown, // hint format image
            e.to_string(),                          // isi errronya dari qrcode
        ))
    })?;

    let img = qr.render::<image::Luma<u8>>().build();
    Ok(DynamicImage::ImageLuma8(img))
}

/// param format : Some(ImageFormat::Png) | default : ImageFormat::WebP
pub fn save_img(
    img: &DynamicImage,
    path_save: &str,
    format: Option<ImageFormat>,
) -> Result<(), io::Error> {
    let some_path = path::Path::new(path_save);

    if let Some(parent) = some_path.parent() {
        fs::create_dir_all(parent)?;
    }

    img.save_with_format(path_save, format.unwrap_or(ImageFormat::WebP));
    Ok(())
}

/// conversi dari input ke ascii text
pub fn to_ascii(input: &[u8]) -> Result<String, io::Error> {
    if input.len() > 255 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "max text adalah 255 character",
        ));
    }
    // InvalidData  : adalah data tidak dapat diproses walaupun formatnya benar
    let qr = qrcode::QrCode::new(input)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?; // kembalikan errornya saja

    let ascii = qr.render::<char>().build();

    Ok(ascii)
}
