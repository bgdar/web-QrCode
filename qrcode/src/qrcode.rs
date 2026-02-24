use std::{fs, io, path, process::Output};

use image::{DynamicImage, ImageError, ImageFormat, ImageResult};

use crate::error::ErrorQr;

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
            image::error::ImageFormatHint::Unknown, // hint format imagePATHSAVENOTFOUND
            e.to_string(),                          // isi errronya dari qrcode
        ))
    })?;

    let img = qr.render::<image::Luma<u8>>().build();
    Ok(DynamicImage::ImageLuma8(img))
}

/// conversi dari input ke ascii text
/// input : value bertipe slice u8 , max = 255 char
pub fn generate_ascii(input: &[u8]) -> Result<String, io::Error> {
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

/// param format : Some(ImageFormat::Png) | default : ImageFormat::WebP
pub fn save_img(
    img: &DynamicImage,
    path_save: &str,
    format: Option<ImageFormat>,
    name_file: &str,
) -> Result<(), io::Error> {
    let dir = path::Path::new(path_save);

    if !dir.exists() && !dir.is_dir() {
        println!("{}", ErrorQr::PathSaveNotFound(path_save.to_string()));
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Path save not found",
        ));
    }
    if name_file.is_empty() {
        println!("{}", ErrorQr::NameNotFound(name_file.to_string()));
        return Err(io::Error::new(io::ErrorKind::NotFound, "Name not found"));
    }
    let fmt = format.unwrap_or(ImageFormat::WebP);

    // gabung jadi /dir/file.format
    let full_path = format!("{}{}.{}", path_save, name_file, fmt.extensions_str()[0]);
    img.save_with_format(&full_path, fmt)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    Ok(())
}
