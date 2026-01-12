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

    if let Ok(contents) = read_file(path){
        let lines = split_lines(&contents);
        let count = count_non_empty(lines);
    
        println!("non-empty lines: {}", count);

    };

}

fn read_file(path: &str) -> Result<String, std::io::Error> {
    match fs::read_to_string(path) {
        Ok(correct) => Ok(correct),
        Err(e) => {
            eprintln!("Error encountered : {e}");
            Err(e)
        }
    }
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
