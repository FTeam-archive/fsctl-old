use std::env;
use std::fs;
use std::io::Result;
use std::path::Path;

fn print_error (msgtype: &str, msgtext: &str){
    println!("whatin: {}: {}", msgtype, msgtext);
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 { 
        print_error("error", "To few arguments");
        return Ok(())
    }

    for i in 1..args.len() {
        let arg = &args[i].clone();

        let file = Path::new(arg);

        if file.is_dir() {
            match fs::read_dir(file) {
                Ok(paths) => {
                    let mut counter = 0;
                    for path in paths {
                        counter += 1;

                        println!("{:?}", path.unwrap().path().file_name().unwrap());

<<<<<<< HEAD
        match content {
            Ok(string) => { print!("{string}"); return Ok(())},
            Err(_e) => {
                println!("Whatin: error: {}", _e.kind());
=======
                        if counter >= 3 { println!(); counter = 0; }
                    }
                },

                Err(_e) => {
                    print_error("error", &format!("{}", _e.kind()));
                }
            }
        } else if file.is_file() {
            let content = fs::read_to_string(file);
>>>>>>> origin/beta

            match content {
                Ok(string) => {
                    print!("{string}"); return Ok(())
                },
                Err(_e) => {
                    print_error("error", &format!("{}", _e.kind()));
                }
            }
        } else {
            if arg == "-h" || arg == "--help" {
                println!("WhatIn v0.1.2 beta\n  
                            whatin <filename|dir> -> content of a file or directory\n  
                            whatin [-h|--help] -> Show this help\n
                          fteam, 2024");
            }
        }
    }
    Ok(())
}
