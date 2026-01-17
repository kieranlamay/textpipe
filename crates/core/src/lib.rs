use std::borrow::Cow;
use std::io::{self, Write, BufRead};
/*
 * General ideas/specs:
 * Read line by line, not including trailing new-line
 * Transform can output 0 to n output lines
 * Output lines have the option to borrow input line
 * 
 */

pub fn run<W: Write, R: BufRead>(input: &mut R, out: &mut W, mut t: impl Transform) -> io::Result<()> {
    // potentially change to not own strings from bufreader later? -> efficiency
    for line_result in input.lines() {
        let line = line_result?;
        for new_line in t.transform(&line) {
            writeln!(out, "{}", new_line.as_ref())?; // is as_ref() redundant, like does writeln! already format a Cow
        }
    }
    Ok(())
}

pub trait Transform {
    fn transform<'a>(&mut self, line: &'a str) -> Vec<Cow<'a, str>>;
}

pub fn core_hello() -> &'static str {
    "hello from core"
}

// #[cfg(test)]
// mod tests {
//     use super::*;

// }
