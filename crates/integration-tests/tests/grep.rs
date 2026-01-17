use std::io::{BufReader, Cursor};
use textpipe_core::run;
use textpipe_plugins::Grep;

#[test]
fn match_line() {
    let line = b"Hello world!\n";
    let mut reader = BufReader::new(Cursor::new(line));
    let mut output: Vec<u8> = Vec::new();
    let t = Grep::new("Hello");
    run(&mut reader, &mut output, t).unwrap();
    let result = String::from_utf8(output).unwrap();
    assert_eq!(result, "Hello world!\n");
}

#[test]
fn no_match_line() {
    let line = b"Hello world!\n";
    let mut reader = BufReader::new(Cursor::new(line));
    let mut output: Vec<u8> = Vec::new();
    let t = Grep::new("Goodbye");
    run(&mut reader, &mut output, t).unwrap();
    let result = String::from_utf8(output).unwrap();
    assert_eq!(result, "");
}

#[test]
fn multiple_match_lines() {
    let input = b"Hello world!\nGoodbye world!\nHello again!\n";
    let mut reader = BufReader::new(Cursor::new(input));
    let mut output: Vec<u8> = Vec::new();
    let t = Grep::new("Hello");
    run(&mut reader, &mut output, t).unwrap();
    let result = String::from_utf8(output).unwrap();
    assert_eq!(result, "Hello world!\nHello again!\n");
}

#[test]
fn empty_input() {
    let input = b"";
    let mut reader = BufReader::new(Cursor::new(input));
    let mut output: Vec<u8> = Vec::new();
    let t = Grep::new("Hello");
    run(&mut reader, &mut output, t).unwrap();
    let result = String::from_utf8(output).unwrap();
    assert_eq!(result, "");
}
