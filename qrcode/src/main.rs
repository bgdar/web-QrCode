mod argument;
mod error;
mod qrcode;

use std::env::args;

use crate::{
    argument::{get_argument_key_value, get_arguments, get_format_img, help},
    qrcode::{generate_ascii, generate_qrcode, save_img},
};

fn main() {
    // let args = get_arguments();
    // let value = args[0].clone();
    // let path_save = args[1].clone();
    // let format = args[2].clone();

    let args = get_argument_key_value();

    // jika kosong maka tampilkan help
    if args.is_empty() {
        help();
    } else {
        let input: Option<&String> = args.get("-input");
        let path_save = args.get("-path");
        let format = args.get("-format");
        let type_input = args.get("-type");
        let file_name = args.get("-name");

        print!("{:?}", args);

        //valdasi berdasarkna type
        match type_input.unwrap().as_str() {
            "ascii" => {
                if let Some(input) = input {
                    // gak perlu unwrap lagi cukum jalanin jika ada
                    let ascii_result = generate_ascii(input.as_bytes()).unwrap();
                    println!("{}", ascii_result) // tampilkan ada jalngsung ke termnal
                }
            }
            "img" => {
                if let Some(input) = input {
                    let img = generate_qrcode(input.as_bytes()).unwrap();

                    save_img(
                        &img,
                        path_save.unwrap().as_str(),
                        Some(get_format_img(&format.unwrap())),
                        file_name.unwrap().as_str(),
                    )
                    .unwrap();
                }
            }
            _ => {
                help();
            }
        }
    }
}
