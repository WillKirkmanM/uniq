use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};

fn main() -> io::Result<()> {
    // Collect command line arguments
    let args: Vec<String> = env::args().collect();
    
    // Determine the input source: a file if provided, otherwise standard input (stdin)
    let mut reader: Box<dyn BufRead> = if args.len() > 1 && args[1] != "-" {
        Box::new(BufReader::new(File::open(&args[1])?))
    } else {
        Box::new(BufReader::new(io::stdin()))
    };

    // Lock stdout for much faster repeated write operations
    let mut stdout = io::stdout().lock();
    
    let mut prev_line = String::new();
    let mut curr_line = String::new();
    let mut is_first = true;

    // Read line by line to minimize memory usage on large files
    while reader.read_line(&mut curr_line)? > 0 {
        // If it's the first line or different from the previous line, print it
        if is_first || curr_line != prev_line {
            stdout.write_all(curr_line.as_bytes())?;
            
            // Efficiently update prev_line without reallocating a new String
            prev_line.clone_from(&curr_line);
            is_first = false;
        }
        
        // Clear the current line buffer for the next iteration
        curr_line.clear();
    }

    Ok(())
}