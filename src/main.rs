use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("usage: error_demo <file>");
        process::exit(1);
    }

    let path = &args[1];

    let contents = match read_file(path){
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error while reading file: {}", e);
            process::exit(1);
        }    
    };
    
    let lines = split_lines(&contents);
    let count = count_non_empty(lines);

    println!("non-empty lines: {}", count);
}

fn read_file(path: &str) -> Result<String, std::io::Error> {
    Ok(fs::read_to_string(path)?)
}

fn split_lines(input: &str) -> Vec<&str> {
    input.lines().collect()
}

fn count_non_empty(lines: Vec<&str>) -> usize {
    let mut count = 0;
    for line in lines {
        if !line.trim().is_empty() {
            count += 1;
        }
    }
    count
}
