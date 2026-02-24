use std::{
    collections::HashMap,
    env::{self},
};

use image::ImageFormat;

pub fn get_arguments() -> Vec<String> {
    let args: Vec<String> = env::args().collect();
    args[1..].to_vec()
}

/// Dpatakan Argument dalam bentuk Key value
pub fn get_argument_key_value() -> HashMap<String, String> {
    let args: Vec<String> = env::args().collect();
    let mut map = HashMap::new();
    // iter , memisahkan args => [key,value],[key,value],...
    for arg in args[1..].iter() {
        let mut split = arg.split('=');
        let key = split.next().unwrap();
        let value = split.next().unwrap();
        map.insert(key.to_string(), value.to_string());
    }
    map
}

/// convert Vec striing argument ke bytes
pub fn convert_bytes(args: Vec<String>) -> [u8; 32] {
    let mut bytes = [0u8; 32];
    for (i, arg) in args.iter().enumerate() {
        bytes[i] = arg.parse::<u8>().expect("Error converted byter ");
    }
    bytes
}

/// return format image by str , default ImageFormat::WebP
pub fn get_format_img(arg: &str) -> ImageFormat {
    match arg.to_lowercase().as_str() {
        "png" => ImageFormat::Png,
        "jpeg" | "jpg" => ImageFormat::Jpeg,
        "png" => ImageFormat::Png,
        "tiff" => ImageFormat::Tiff,
        "tga" => ImageFormat::Tga,
        "bmp" => ImageFormat::Bmp,
        "ico" => ImageFormat::Ico,
        "hdr" => ImageFormat::Hdr,
        "dds" => ImageFormat::Dds,
        _ => ImageFormat::WebP,
    }
}

/// tampilakan bantuan
pub fn help() {
    let raw_info = r#"
    USAGE:
        qrcode -input=<input> -path=<path> -format=<format> -type=<type>
    AGUMENTS :
        -input=<input> : input text
        -path=<path> : path save file
        -format=<format> : format image
        -type=<type> : type input
    EXAMPLE :
        qrcode -input="ini link atau apalah" -path='/lokasi/save/file.extensi' -format='png' -type='img'
        qrcode -input="ini link atau apalah" -path='/lokasi/save/file.extensi' -type='ascii'
    "#;
    println!("{}", raw_info);
}
