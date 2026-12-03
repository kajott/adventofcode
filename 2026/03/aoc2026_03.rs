use std::io::BufRead;
use std::collections::HashSet;

fn main () {
    let f = std::fs::File::open("input.txt").unwrap();
    let r = std::io::BufReader::new(f);
    let mut map: HashSet<(i16, i16)> = HashSet::new();
    let mut y: i16 = 0;
    for rawline in r.lines() {
        let line: Vec<char> = rawline.unwrap_or("".to_string()).chars().collect();
        for x in 0 .. line.len() {
            if line[x] == '#' {
                map.insert((x as i16, y));
            }
        }
        y += 1;
    }
    let mut res1 = 0;
    let mut res2 = 0;
    let mut order: Vec<(i16, i16)> = map.iter().copied().collect();
    order.sort_unstable();
    for i in 0 .. order.len() {
        let (x1, y1) = order[i];
        for j in 0 .. i {
            let (x2, y2) = order[j];
            let (dx, dy) = (y1 - y2, x2 - x1);
            let (x3, y3) = (x1 + dx, y1 + dy);
            let (x4, y4) = (x2 + dx, y2 + dy);
            if map.contains(&(x3, y3)) && map.contains(&(x4, y4)) {
                if dy == 0 { res1 += 1; }
                res2 += 1;
            }
        }
    }
    println!("{}", res1);
    println!("{}", res2 / 2);
}
