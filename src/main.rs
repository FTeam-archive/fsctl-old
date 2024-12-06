/*
 * whatin main.c [-h] /home/aboba/text.txt
 * [text.txt]
 * Hello, world!
 */

use std::env;
use std::fs;
use std::io::Result;
use std::path::Path;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 { return Ok(()) }

    let file: String = args[1].clone();

    let filep = Path::new(&file);
    let isfile = filep.is_file();
    let isdir = filep.is_dir();

    println!("[Content of: {}]", filep.display());

    if isfile && !isdir {
        let content = fs::read_to_string(file);

        match content {
            Ok(string) => { print!("{string}"); return Ok(())},
            Err(_e) => {
                let error = _e.to_string();

                eprintln!("whatin: Error: {error}");

                return Ok(())
            }
        }
    } else if !isfile && isdir{
        match fs::read_dir(filep) {
            Err(why) => println!("! {:?}", why.kind()),
            Ok(paths) =>
            {
                for path in paths {
                    println!("{}/{:?}\t", filep.display(), path.unwrap().path().file_name().unwrap());
                }
            },
        }
    } else {

    }
    Ok(())
}
