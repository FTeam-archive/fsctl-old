/*
 * whatin main.c [-h]
 */

use std::env;
use std::fs;
use std::io::Result;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 { return Ok(()) }

    let file: String = args[1].clone();

    /*for i in 2..args.len() {
        let arg = args[i].clone();
    }*/

    let content = fs::read_to_string(file);

    match content {
        Ok(string) => { print!("{string}"); Ok(())},
        Err(_e) => { 
            let error = _e.to_string();
            
            eprintln!("whatin: Error: {error}");

            Ok(())
         }
    }
}