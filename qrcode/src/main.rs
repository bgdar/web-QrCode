mod argument;
mod qrcode;

use std::env::args;

use crate::{
    argument::{get_argument_key_value, get_arguments, get_format_img, help},
    qrcode::{generate_qrcode, save_img, to_ascii},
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
        let input = args.get("-input");
        let path_save = args.get("-path");
        let format = args.get("-format");
        let type_input = args.get("-type");

        //valdasi berdasarkna type
        match type_input.unwrap().as_str() {
            "ascii" => {
                if let Some(input) = input {
                    // gak perlu unwrap lagi cukum jalanin jika ada
                    let ascii_result = to_ascii(input.as_bytes()).unwrap();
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
