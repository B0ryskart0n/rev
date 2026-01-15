#![allow(dead_code)]

use std::env::args;
use std::fs::read_to_string;

fn main() {
    let args: Vec<String> = args().collect();
    if args.len() < 1 {
        panic!("Internal program error")
    } else if args.len() == 1 {
        todo!()
    } else {
        for filename in &args[1..] {
            if false {
                let file_content = read_filename(filename);
                print!("{}", reverse_lines(file_content))
            } else {
                let file_content = read_filename_ascii(filename);
                print!(
                    "{}",
                    String::from_utf8(reverse_lines_ascii(file_content)).unwrap()
                )
            };
        }
    }
}

fn read_filename(filename: &String) -> String {
    match read_to_string(filename) {
        Ok(contents) => contents,
        Err(err) => {
            eprintln!("{}", err);
            "".to_owned()
        }
    }
}
fn read_filename_ascii(filename: &String) -> Vec<u8> {
    match std::fs::read(filename) {
        Ok(contents) => contents,
        Err(err) => {
            eprintln!("{}", err);
            vec![]
        }
    }
}

fn reverse_lines(file_content: String) -> String {
    let mut reversed = file_content
        .split("\n")
        .map(|s_slice: &str| s_slice.chars().rev().collect::<String>())
        .map(|mut line: String| {
            line.push('\n');
            line
        })
        .collect::<String>();

    reversed.pop();
    reversed
}
fn reverse_lines_ascii(mut s: Vec<u8>) -> Vec<u8> {
    // To match common practise, make sure that file ends in newline.
    match s.last() {
        Some(byte) if *byte != b'\n' => s.push(b'\n'),
        _ => (),
    }

    let mut line_start = 0usize;

    while let Some(line_length) = s[line_start..].iter().position(|ch| *ch == b'\n') {
        let n_swaps = line_length / 2;
        for i in 0..n_swaps {
            s.swap(line_start + i, line_start + line_length - i - 1);
        }
        line_start += line_length + 1;
    }
    s
}
