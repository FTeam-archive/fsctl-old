use std::env;
use std::fs;
use std::path;
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        read_dir(Path::new("."), vec![]);
    }

    for i in 1..args.len() {
        let arg: &str = &args[i].clone();

        match arg {

            arg if Path::new(arg).is_file() => read_file(Path::new(arg), args.clone()),
            arg if Path::new(arg).is_dir() => read_dir(Path::new(arg), args.clone()),
            
            "-h" | "--help" => println!("WhatIn v0.2.1 beta-rc-5\n\twhatin [-p|--pwd]\t\t-> show current work directory,\n\twhatin <filename> \t\t-> list file,\n\twhatin <directory> [-f|--full] \t-> list directory (-f - show full path),\n\twhatin [-h|--help] \t\t-> Show this help\nБезпирамидье edition\nfteam, 2024"),
            "-p" | "--pwd" => println!("{}", path::absolute(Path::new(".")).unwrap().display() ),
            _ => {}
        }
    }
}

 fn read_dir(path: &Path, _args: Vec<String>) {
    println!("[?{:?}]", path::absolute(path).unwrap());

    let paths = fs::read_dir(path).expect("Failed to read dir!");

    for pathx in paths {
        if _args.contains(&"-f".to_string()) || _args.contains(&"--full".to_string()) {
            println!("{}/{}",
                path::absolute(&path.to_str().expect("Error")).expect("I/O error").display(),
                pathx.expect("I/O error").file_name().to_str().unwrap());
         } else {
            println!("{}", pathx.expect("I/O error").file_name().to_str().unwrap());
         }
    }
 }

 fn read_file(path: &Path, _args: Vec<String>) {
    println!("[?{:?}]", path::absolute(path).unwrap());

    println!("{}", fs::read_to_string(path).expect("Failed to read file!"));
 }