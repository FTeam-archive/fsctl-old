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
