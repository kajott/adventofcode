use std::collections::HashSet;
use std::fmt;

enum Operator {
    None,
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(char,char),
    Octal,
    Backspace,
}

impl Operator {
    fn run(&self, x: u32) -> u32 {
        match self {
            Operator::None         => x,
            Operator::Append(p)    => x * 10 + p,
            Operator::Multiply(p)  => x * p,
            Operator::Divide(p)    => x / p,
            Operator::Replace(a,b) => x.to_string().replace(&a.to_string(), &b.to_string()).parse::<u32>().unwrap_or(0),
            Operator::Octal        => format!("{x:o}").parse::<u32>().unwrap_or(0),
            Operator::Backspace    => x / 10,
        }
    }
}

impl fmt::Display for Operator {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Operator::None         => write!(f, "[none]"),
            Operator::Append(p)    => write!(f, "[{}]", p),
            Operator::Multiply(p)  => write!(f, "[*{}]", p),
            Operator::Divide(p)    => write!(f, "[/{}]", p),
            Operator::Replace(a,b) => write!(f, "[{}->{}]", a, b),
            Operator::Octal        => write!(f, "[oct]"),
            Operator::Backspace    => write!(f, "[bksp]"),
        }
    }
}

fn parse_op(raw_spec: &str) -> Operator {
    let spec = raw_spec.trim_matches(&['[', ']']);
    if      spec.starts_with("/") { Operator::Divide(  spec.strip_prefix("/").unwrap_or("").parse::<u32>().unwrap_or(0)) }
    else if spec.starts_with("*") { Operator::Multiply(spec.strip_prefix("*").unwrap_or("").parse::<u32>().unwrap_or(0)) }
    else if spec.contains("->")   { let c: Vec<char> = spec.chars().collect(); assert_eq!(c.len(), 4); Operator::Replace(c[0], c[3]) }
    else if spec == "bksp"        { Operator::Backspace }
    else if spec == "oct"         { Operator::Octal }
    else                          { Operator::Append(spec.parse::<u32>().unwrap_or(0)) }
}

fn main () {
    let mut ops: Vec<Operator> =
        std::fs::read_to_string("input.txt").expect("can't read input")
        .trim().split(" ")
        .map(parse_op)
        .collect();

    // part 2
    let mut set2:  HashSet<u32> = HashSet::new();
    let mut queue: Vec<u32>     = Vec::new();
    queue.push(0);
    while !queue.is_empty() {
        let item = queue.pop().unwrap();
        for op in &ops {
            let n = op.run(item);
            if (n < 10000) && set2.insert(n) {
                queue.push(n);
            }
        }
    }

    // part 1 (requires adding a "none" operator)
    ops.push(Operator::None);
    let mut set1: HashSet<u32> = HashSet::new();
    for a in &ops {
        for b in &ops {
            for c in &ops {
                set1.insert(a.run(b.run(c.run(0))));
            }
        }
    }

    println!("{}", set1.iter().sum::<u32>());
    println!("{}", set2.iter().sum::<u32>());
}
