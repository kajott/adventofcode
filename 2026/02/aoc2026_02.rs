fn run_prog(prog: &Vec<i8>) -> i32 {
    let mut pos:  i8  = 0;
    let mut dist: i32 = 0;
    for next in prog {
        let diff = (*next - pos) as i32;
        pos = *next;
        dist += if diff <= 0 { diff + 6 } else { diff };
    }
    return dist;
}

fn main () {
    let mut prog: Vec<i8> =
        std::fs::read_to_string("input.txt").unwrap().trim()
        .chars().map(|c| "roygbv".find(c).unwrap() as i8)
        .collect();
    println!("{}", run_prog(&prog));

    prog.sort_unstable_by_key(|n| if *n > 0 { 6 - *n } else { *n });
    println!("{}", run_prog(&prog));
}
