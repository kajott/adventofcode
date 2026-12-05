use std::io::BufRead;

fn check(seq: &Vec<char>) -> u32 {
    let mut data: Vec<u32> = vec![0; seq.len()];
    let mut base: u32 = 0;
    for pattern_len in 1 ..= seq.len() {
        base += 1000;
        let mut pos = 0;
        let mut good: bool = true;
        for &c in seq {
            if c > '?' { 
                let code = base + (c as u32);
                let slot: &mut u32 = &mut data[pos];
                good = (*slot < base) || (*slot == code);
                if !good { break; }
                *slot = code;
            }
            pos += 1;
            if pos >= pattern_len { pos = 0; }
        }
        if good { return pattern_len as u32; }
    }
    assert!(false);
    0
}

fn main () {
    let f = std::fs::File::open("input.txt").unwrap();
    let r = std::io::BufReader::new(f);
    let mut res1: u32 = 0;
    let mut total: Vec<char> = Vec::with_capacity(22222);  // AoC inputs are typically 20k in size
    for rawline in r.lines() {
        let seq: Vec<char> = rawline.unwrap_or("".to_string()).trim().chars().collect();
        res1 += check(&seq);
        total.extend(&seq);
    }
    println!("{}", res1);
    println!("{}", check(&total));
}
