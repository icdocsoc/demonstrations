//! "Reference" Brainfuck interpreter with simple optimisations.

use std::io::{self, Read, Write};

/// Models a Brainfuck instruction.
#[derive(Debug)]
pub enum Op {
    /// Add `.0` to the current cell. Represent subtraction using wrapping.
    Add(u8),
    /// Move the pointer by `.0` cells. Negative values move left.
    Move(isize),
    /// Output the current cell.
    Output,
    /// Input into the current cell.
    Input,
    /// `[ ... ]`: run the body while the current cell is nonzero.
    Loop(Vec<Op>),
    /// Clear the current cell. Optimisation from `[-]`.
    Clear,
}

/// Turns source into a tree of instruction.
pub fn parse(src: &str) -> Result<Vec<Op>, &'static str> {
    // One list per open loop. The bottom one is the program itself.
    let mut stack: Vec<Vec<Op>> = vec![Vec::new()];
    for c in src.bytes() {
        let op = match c {
            b'+' => Op::Add(1),
            b'-' => Op::Add(255),
            b'>' => Op::Move(1),
            b'<' => Op::Move(-1),
            b'.' => Op::Output,
            b',' => Op::Input,
            b'[' => {
                stack.push(Vec::new());
                continue;
            }
            b']' => {
                if stack.len() == 1 {
                    return Err("unmatched ]");
                }
                let body = stack.pop().unwrap();
                if let [Op::Add(255)] = body[..] {
                    Op::Clear
                } else {
                    Op::Loop(body)
                }
            }
            _ => continue,
        };
        let ops = stack.last_mut().unwrap();
        match (ops.last_mut(), op) {
            (Some(Op::Add(a)), Op::Add(b)) => *a = a.wrapping_add(b),
            (Some(Op::Move(a)), Op::Move(b)) => *a += b,
            (_, op) => ops.push(op),
        }
    }
    let program = stack.pop().unwrap();
    if stack.is_empty() {
        Ok(program)
    } else {
        Err("unmatched [")
    }
}

/// Runs instructions on the tape from pointer `p`, reading stdin and writing stdout.
/// Loops recurse into their body, sharing the same tape and pointer.
pub fn run(ops: &[Op], tape: &mut [u8], p: &mut usize) {
    for op in ops {
        match op {
            Op::Add(n) => tape[*p] = tape[*p].wrapping_add(*n),
            Op::Move(n) => *p = p.wrapping_add_signed(*n),
            Op::Output => {
                print!("{}", tape[*p] as char);
                io::stdout().flush().unwrap();
            }
            Op::Input => {
                let mut byte = [0];
                // End of input reads as 0, the usual Brainfuck convention.
                tape[*p] = match io::stdin().read_exact(&mut byte) {
                    Ok(()) => byte[0],
                    Err(_) => 0,
                };
            }
            Op::Loop(body) => {
                while tape[*p] != 0 {
                    run(body, tape, p);
                }
            }
            Op::Clear => tape[*p] = 0,
        }
    }
}
