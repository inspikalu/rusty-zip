//! This is a compression software inspired by `LZSS` with some variants.

// We’re making a tool that:
// 1. Takes a file (or folder)
// 2. Encodes it using our own compression algorithm
// 3. Produces a .myarc (or whatever) compressed file
// 4. Can decode it back to the exact original

mod errors;

use errors::RzipError;
use std::{
    env,
    fs::File,
    io::{BufReader, BufWriter, Read, Write},
};

// A struct to hold the parsed command-line arguments in a clean way.
struct Config {
    command: String,
    input_path: String,
    output_path: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    let config = parse_args(&args)?;

    println!("Command: {}", config.command);
    println!("Input file: {}", config.input_path);
    println!("Output file: {}", config.output_path);

    match config.command.as_str() {
        "encode" => {
            println!("Starting encoding process...");
            lz77_encode(&config.input_path, &config.output_path)?;
        }
        "decode" => {
            println!("Starting decoding process...");
        }
        _ => unreachable!(),
    }

    Ok(())
}

fn parse_args(args: &[String]) -> Result<Config, RzipError> {
    if args.len() < 4 {
        eprintln!("Error: Not enough arguments.");
        eprintln!(
            "Usage: {} <command> <input_file> <output_file>",
            args.get(0).unwrap_or(&"rzip".to_string())
        );
        return Err(RzipError::InsufficientArgs);
    }

    let command = args[1].clone();
    let input_path = args[2].clone();
    let output_path = args[3].clone();

    if command != "encode" && command != "decode" {
        return Err(RzipError::InvalidCommand(command));
    }

    Ok(Config {
        command,
        input_path,
        output_path,
    })
}

/// Compresses a file using a simplified LZ77-style algorithm.
fn lz77_encode(input_path: &str, output_path: &str) -> Result<(), RzipError> {
    let input_file = File::open(input_path)?;
    let mut reader = BufReader::new(input_file);
    let output_file = File::create(output_path)?;
    let mut writer = BufWriter::new(output_file);

    let mut file_buffer: Vec<u8> = Vec::new();
    const WINDOW_SIZE: usize = 4096;

    let mut cursor: usize = 0;
    reader.read_to_end(&mut file_buffer)?;

    while cursor < file_buffer.len() {
        let window_start = cursor.saturating_sub(WINDOW_SIZE);
        let window = &file_buffer[window_start..cursor];

        let lookahead = &file_buffer[cursor..];
        match find_longest_match(window, lookahead) {
            Some((distance, length)) => {
                let next_char_index = cursor + length;
                let next_char = if next_char_index < file_buffer.len() {
                    file_buffer[next_char_index]
                } else {
                    0 // Use a null byte if there's no next character (end of file).
                };

                // Output the token: (distance, length, next_char)
                // We'll use a simple byte format for this.
                // Note: distance and length are cast to fit into the output format.
                writer.write_all(&u16::to_be_bytes(distance as u16))?;
                writer.write_all(&[length as u8])?;
                writer.write_all(&[next_char])?;

                // Move the cursor forward by the length of the match + 1 (for the next_char).
                cursor += length + 1;
            }
            None => {
                // No match found, output a literal.
                // Token format: (0, 0, literal_char)
                let literal_char = file_buffer[cursor];
                writer.write_all(&u16::to_be_bytes(0))?; // 0 distance
                writer.write_all(&[0])?; // 0 length
                writer.write_all(&[literal_char])?;

                // Move the cursor forward by 1.
                cursor += 1;
            }
        }
    }
    // Ensure all buffered data is written to the file.
    writer.flush()?;
    println!("Encoding complete.");
    Ok(())
}

pub fn find_longest_match(window: &[u8], lookahead: &[u8]) -> Option<(usize, usize)> {
    if lookahead.is_empty() {
        return None;
    }

    let mut best_match: Option<(usize, usize)> = None;

    for i in (0..window.len()).rev() {
        let current_match_len = window[i..]
            .iter()
            .zip(lookahead.iter())
            .take_while(|(w, l)| w == l)
            .count();

        //TODO: set threshold as constant

        if current_match_len >= 3 {
            let distance = window.len() - i;
            if best_match.is_none() || current_match_len > best_match.unwrap().1 {
                best_match = Some((distance, current_match_len));
            }
        };
    }

    // To improve compression, we might want to only return very long matches.
    // If the best match is long, return it. Otherwise, prefer a literal.
    if let Some((_, length)) = best_match {
        if length > 5 {
            // Only take matches longer than 5 bytes
            return best_match;
        }
    }

    None
}
