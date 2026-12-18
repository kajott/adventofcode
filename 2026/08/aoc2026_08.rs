fn lookup(seed: &Vec<char>, index: usize) -> char {
    if index < seed.len() {
        return seed[index];
    }
    let rel_index = index - seed.len();
    let step = (((rel_index * 2) as f64 + 0.25).sqrt() + 0.5).floor() as usize;
    let offset = rel_index - step * (step - 1) / 2;
    let source = 2 * step - 2;
    lookup(seed, source - offset)
}

fn main () {
    let in_str = std::fs::read_to_string("input.txt").expect("can't open input file");
    let input: Vec<&str> = in_str.lines().map(|s| s.split(":").last().unwrap().trim()).collect();
    let seed: Vec<char> = input[0].chars().collect();
    let start  = input[1].parse::<usize>().unwrap();
    let length = input[2].parse::<usize>().unwrap();
    for part in 0 .. 2 {
        let real_start = start + part * 100000000000000;
        let result_str: String =
            (real_start - 1 .. real_start + length - 1)
            .map(|index| lookup(&seed, index))
            .collect();
        println!("{}", result_str);
    }
}
