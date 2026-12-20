use std::collections::VecDeque;
use std::io::BufRead;

#[derive(Debug)]
enum Operation {
    AddTo(i64),
    SubtractFrom(i64)
}

#[derive(Debug)]
enum Condition {
    Unconditional,
    IfGreaterThan(i64),
    IfLessThan(i64)
}

#[derive(Debug)]
struct Instruction {
    op:   Operation,
    cond: Condition
}

impl Operation {
    fn apply(&self, acc: i64) -> i64 {
        match *self {
            Operation::AddTo(x)        => acc + x,
            Operation::SubtractFrom(x) => x - acc
        }
    }
}

impl Condition {
    fn check(&self, acc: i64) -> bool {
        match *self {
            Condition::Unconditional    => true,
            Condition::IfGreaterThan(x) => acc > x,
            Condition::IfLessThan(x)    => acc < x
        }
    }
}

impl Instruction {
    fn run(&self, acc: i64) -> i64 {
        if self.cond.check(acc) { self.op.apply(acc) } else { acc }
    }

    fn from_string(raw_line: &str) -> Instruction {
        let line: Vec<&str> = raw_line.split_whitespace().collect();
        Instruction {
            op:   if      line[3] == "+" { Operation::AddTo(line[4].parse().unwrap()) }
                  else                   { Operation::SubtractFrom(line[2].parse().unwrap()) },
            cond: if      line.len() < 9 { Condition::Unconditional }
                  else if line[7] == ">" { Condition::IfGreaterThan(line[8].parse().unwrap()) }
                  else                   { Condition::IfLessThan(line[8].parse().unwrap()) }
        }
    }
}

type Range = (i64, i64);
type RangeList = VecDeque<Range>;

fn range_filter_lt(ranges: &mut RangeList, x: i64) {
    while !ranges.is_empty() && ranges.back().unwrap().0 > x {
        ranges.pop_back();
    }
    if !ranges.is_empty() {
        let mut item = ranges.pop_back().unwrap();
        item.1 = x.min(item.1);
        if item.1 > item.0 { ranges.push_back(item); }
    }
}

fn range_filter_ge(ranges: &mut RangeList, x: i64) {
    while !ranges.is_empty() && ranges.front().unwrap().1 <= x {
        ranges.pop_front();
    }
    if !ranges.is_empty() {
        let mut item = ranges.pop_front().unwrap();
        item.0 = x.max(item.0);
        if item.1 > item.0 { ranges.push_front(item); }
    }
}

fn main () {
    // parse the input
    let f = std::fs::File::open("input.txt").expect("can't open input file");
    let r = std::io::BufReader::new(f);
    let program: Vec<Instruction>  = r.lines().map(|l| Instruction::from_string(&l.unwrap())).collect();

    // run part 1
    let mut acc = 2026;
    for instr in &program {
        acc = instr.run(acc);
    }
    println!("{}", acc);

    // run part 2
    let mut ranges: RangeList = vec![(2026, 2027)].into();
    for instr in program.iter().rev() {
        let mut new_ranges: RangeList = match instr.op {
            Operation::AddTo(x)        => ranges.iter()      .map(|(a,b)| (a-x,   b-x)  ).collect(),
            Operation::SubtractFrom(x) => ranges.iter().rev().map(|(a,b)| (x-b+1, x-a+1)).collect()
        };
        if match instr.cond {
            Condition::Unconditional => {
                (ranges, new_ranges) = (new_ranges, ranges);
                false
            },
            Condition::IfGreaterThan(x) => {
                range_filter_lt(&mut ranges,     x+1);
                range_filter_ge(&mut new_ranges, x+1);
                true
            },
            Condition::IfLessThan(x) => {
                range_filter_ge(&mut ranges,     x);
                range_filter_lt(&mut new_ranges, x);
                true
            },
        } {
            // join ranges and new_ranges
            new_ranges.extend(ranges.drain(..));

            // hack to sort a deque (source: https://stackoverflow.com/a/74874137)
            new_ranges.rotate_right(new_ranges.as_slices().1.len());
            assert!(new_ranges.as_slices().1.is_empty());
            new_ranges.as_mut_slices().0.sort();

            // fix up the queue
            let mut current = *new_ranges.front().unwrap_or(&(0_i64, 0_i64));
            for range in new_ranges.drain(..) {
                if range.0 > current.1 {
                    if current.1 > current.0 { ranges.push_back(current); }
                    current = range;
                }
                current.1 = current.1.max(range.1);
            }
            if current.1 > current.0 { ranges.push_back(current); }
        }
    }
    println!("{}", ranges.into_iter().map(|(a,b)| b-a).sum::<i64>());
}
