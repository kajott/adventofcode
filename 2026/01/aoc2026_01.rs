use std::io::BufRead;
use std::collections::HashMap;

fn main () {
    let f = std::fs::File::open("input.txt").unwrap();
    let r = std::io::BufReader::new(f);
    let mut hist: HashMap<i32, i32> = HashMap::new();
    for line in r.lines() {
        let n: i32 = line.unwrap().parse().unwrap();
        hist.entry(n).and_modify(|f| *f += 1).or_insert(1);
    }
    let mut data: Vec<(i32, i32)> = hist.into_iter().collect();
    data.sort_unstable_by_key(|x| x.1);
    let n = data.len();
    println!("{}", data[n-1].0 * data[n-2].0 * data[n-3].0);
    println!("{}", data[ 0 ].0 * data[ 1 ].0 * data[ 2 ].0);
}
