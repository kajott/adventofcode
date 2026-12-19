use std::io::BufRead;

type Grid = Vec<Vec<char>>;
type Point = (i32, i32);

const ENABLE_DUMPS: bool = true;
const PRETTY_DUMPS: bool = true;

fn dump_grid(grid: &Grid) {
    if !ENABLE_DUMPS { return; }
    for row in grid.iter().skip(1).take(grid.len() - 2) {
        let parts: Vec<String> = row
            .iter().skip(1).take(row.len() - 2)
            .map(|c| if PRETTY_DUMPS { match c {
                '#' => "⬤",
                '.' => "\x1b[2m·\x1b[0m",
                'F' => "┌",
                '7' => "┐",
                'L' => "└",
                'J' => "┘",
                '-' => "─",
                '|' => "│",
                _   => "\x1b[31m�\x1b[0m"
            }.to_string() }
            else { c.to_string() }).collect();
        println!("{}", parts.concat());
    }
    println!("");
}

fn grid_cost(grid: &Grid) -> usize {
    let mut cost: usize = 0;
    for (y, row) in grid.iter().skip(1).enumerate() {
        for (x, c) in row.iter().skip(1).enumerate() {
            cost += (y + 1000 * x + 1) * match c {
                '|' =>  2,
                '-' =>  3,
                'F' =>  5,
                '7' =>  7,
                'L' => 11,
                'J' => 13,
                _   =>  0
            };
        }
    }
    return cost;
}

fn walk(grid: &Grid, start_pos: Point, start_dir: Point) -> Point {
    let mut pos = start_pos;
    let mut dir = start_dir;
    loop {
        pos.0 += dir.0;
        pos.1 += dir.1;
        match grid[pos.1 as usize][pos.0 as usize] {
            'L' | '7' => dir = ( dir.1,  dir.0),
            'F' | 'J' => dir = (-dir.1, -dir.0),
            '.'       => return pos,
            '#'       => assert!(false, "trace ran into obstruction"),
            _         => ()
        }
    }
}

fn complete(grid: &mut Grid, with_loop_rule: bool) -> bool {
    let mut res = false;
    let mut new: Vec<char> = Vec::with_capacity(8);
    for y in 1 .. grid.len() - 1 {
        for x in 1 .. grid[y].len() - 1 {
            // get current cell (and skip it if already resolved)
            let c = grid[y][x];
            if c != '.' { continue; }

            // get neighbor cells
            let t = grid[y-1][x];
            let r = grid[y][x+1];
            let b = grid[y+1][x];
            let l = grid[y][x-1];

            // get exclusions (i.e. where a port can *not* be)
            let t0 = match t { '#' | 'L' | 'J' | '-' => true, _ => false };
            let r0 = match r { '#' | 'F' | 'L' | '|' => true, _ => false };
            let b0 = match b { '#' | '7' | 'F' | '-' => true, _ => false };
            let l0 = match l { '#' | 'J' | '7' | '|' => true, _ => false };

            // get forced connections (i.e. where a port *must* be)
            let t1 = match t { '7' | 'F' | '|' => true, _ => false };
            let r1 = match r { 'J' | '7' | '-' => true, _ => false };
            let b1 = match b { 'L' | 'J' | '|' => true, _ => false };
            let l1 = match l { 'F' | 'L' | '-' => true, _ => false };

            // get free neighbors
            let tf = t == '.';
            let rf = r == '.';
            let bf = b == '.';
            let lf = l == '.';

            // infer what needs to go here
            if t0 && r0 { new.push('7'); }
            if r0 && b0 { new.push('J'); }
            if b0 && l0 { new.push('L'); }
            if l0 && t0 { new.push('F'); }
            if t0 && b0 { new.push('-'); }
            if l0 && r0 { new.push('|'); }
            if t1 && r1 { new.push('L'); }
            if r1 && b1 { new.push('F'); }
            if b1 && l1 { new.push('7'); }
            if l1 && t1 { new.push('J'); }
            if t1 && b1 { new.push('|'); }
            if l1 && r1 { new.push('-'); }

            // apply part 2's loop check rules
            if new.is_empty() && with_loop_rule {
                // set up candidates
                if t1 && rf { new.push('L'); }
                if t1 && bf { new.push('|'); }
                if t1 && lf { new.push('J'); }
                if r1 && bf { new.push('F'); }
                if r1 && lf { new.push('-'); }
                if r1 && tf { new.push('L'); }
                if b1 && lf { new.push('7'); }
                if b1 && tf { new.push('|'); }
                if b1 && rf { new.push('F'); }
                if l1 && tf { new.push('J'); }
                if l1 && rf { new.push('-'); }
                if l1 && bf { new.push('7'); }

                // determine which direction the incoming trace comes from
                let pos: Point = (x as i32, y as i32);
                let dir: Point = ((r1 as i32) - (l1 as i32), (b1 as i32) - (t1 as i32));

                // only keep candidates that don't force us to close a loop if we entered them
                new.retain(|cand| {
                    grid[y][x] = *cand;
                    walk(&grid, pos, dir) != walk(&grid, (pos.0 + dir.0, pos.1 + dir.1), (-dir.0, -dir.1))
                });

                // if there wasn't a unique result, ignore it
                if new.len() != 1 {
                    new.clear();
                    grid[y][x] = c;  // also restore the original cell after we've messed with it
                }
            }

            // check and enter the new cell
            if !new.is_empty() {
                new.sort();
                new.dedup();
                assert!(new.len() == 1);
                grid[y][x] = new[0];
                res = true;
                new.clear();
            }
        }
    }
    return res;
}

fn main () {
    // read the grid into a 2D array (with obstructions around all edges)
    let f = std::fs::File::open("input.txt").expect("can't open input file");
    let r = std::io::BufReader::new(f);
    let mut ncols = 0;
    let mut grid: Grid = Vec::new();
    for rawline in r.lines() {
        let mut row: Vec<char> = rawline.unwrap_or("".to_string()).chars().collect();
        row.insert(0, '#');
        row.push('#');
        if ncols == 0 { ncols = row.len() - 2; }
        assert_eq!(row.len() - 2, ncols);
        grid.push(row);
    }
    grid.insert(0, vec!['#'; ncols + 2]);
    grid.push(vec!['#'; ncols + 2]);
    //dump_grid(&grid);

    // part 1
    while complete(&mut grid, false) {}
    let result1 = grid_cost(&grid);
    //dump_grid(&grid);

    // part 2
    while complete(&mut grid, true) {}
    let result2 = grid_cost(&grid);
    dump_grid(&grid);

    // print results
    println!("{}", result1);
    println!("{}", result2);
}
