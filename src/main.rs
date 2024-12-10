/*
 * whatin main.c [-h] /home/aboba/text.txt
 * [text.txt]
 * Hello, world!
 */

 use std::env;
 use std::fs;
 use std::io::Result;
use std::path;
use std::path::Path;
 
 fn print_error (_msgtype: &str, _msgtext: &str){
     
 }
 
 fn main() -> Result<()> {
     let args: Vec<String> = env::args().collect();
 
     if args.len() < 2 { 
         print_error("error", "Too few arguments");
         return Ok(())
     }
 
     for i in 1..args.len() {
         let arg = &args[i].clone();
 
         let file = Path::new(arg);
 
         if file.is_dir() {
            println!("[Content of: {:?}(dir)]", path::absolute(file)?);
             match fs::read_dir(file) {
                 Ok(paths) => {
                     for path in paths {
                        match path {
                            Ok(pathx) => {
                                if args.contains(&"-f".to_string()) || args.contains(&"--full".to_string()) {
                                println!("{}/{}",
                                    path::absolute(file)?.display(),
                                    pathx.file_name().to_str().unwrap());
                                } else {
                                    println!("{}",
                                    pathx.file_name().to_str().unwrap());
                                }
                            },
                            Err(_e) => {}
                        }
                     }
                 },
 
                 Err(_e) => {
                     print_error("error", &format!("{}", _e.kind()));
                 }
             }
         } else if file.is_file() {
            println!("[Content of: {:?}(file)]", path::absolute(file)?);
             let content = fs::read_to_string(file);
 
             match content {
                 Ok(string) => {
                     println!("{string}"); return Ok(())
                 },
                 Err(_e) => {
                     print_error("error", &format!("{}", _e.kind())); return Ok(())
                 }
             }
         } else {
             if arg == "-h" || arg == "--help" {
                 println!("WhatIn v0.2.0\n\twhatin <filename> \t\t-> list file,\n\twhatin <directory> [-f|--full] \t-> list directory (-f - show full path)\n\twhatin [-h|--help] \t\t-> Show this help\nfteam, 2024");
             }
         }
     }
     Ok(())
 }
 