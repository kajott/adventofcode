use std::collections::HashMap;
use std::collections::HashSet;
use std::io::BufRead;

fn main () {
    // parse the input and construct the neighbor associations
    let f = std::fs::File::open("input.txt").expect("can't open input file");
    let r = std::io::BufReader::new(f);
    let mut assoc: HashMap<i32, Vec<i32>> = HashMap::new();
    for rawline in r.lines() {
        let line: Vec<i32> =
            rawline.unwrap_or("".to_string())
            .replace("-", ",").split(",")
            .map(|n| n.parse::<i32>().unwrap_or(0))
            .collect();
        for i in 1 .. line.len() {
            assoc.entry(line[0]).or_insert_with(|| Vec::<i32>::new()).push(line[i]);
            assoc.entry(line[i]).or_insert_with(|| Vec::<i32>::new()).push(line[0]);
        }
    }

    // find the corners of the grid
    let corners: Vec<i32> =
        assoc.iter()
        .filter(|item| item.1.len() < 3)
        .map(|item| *item.0)
        .collect();
    assert_eq!(corners.len(), 4);

    // compute distance matrices from all corners
    let mut dist_maps: Vec<HashMap<i32, i32>> = Vec::new();
    for start in &corners {
        let mut dist_map: HashMap<i32, i32> = HashMap::new();
        let mut queue: HashSet<i32> = HashSet::new();
        let mut new:   HashSet<i32> = HashSet::new();
        queue.insert(*start);
        let mut dist: i32 = 0;
        while queue.len() > 0 {
            new.clear();
            for item in &queue {
                dist_map.insert(*item, dist);
                new.extend(assoc[item].iter().filter(|neighbor| !dist_map.contains_key(neighbor)));
            }
            (new, queue) = (queue, new);
            dist += 1;
        }
        dist_maps.push(dist_map);
    }

    // solve part 1: find the center, i.e. the node where all distances are equal
    for item in &assoc {
        let dists: Vec<i32> = dist_maps.iter().map(|dmap| dmap[item.0]).collect();
        let dist = dists[0];
        if dists.iter().all(|d| *d == dist) {
            println!("{}", item.0);
        }
    }

    // walk along one edge to find the corner at the end and the distance
    let mut prev_node: i32 = corners[0];
    let mut edge_node: i32 = assoc[&prev_node][0];
    let mut edge_len: i32 = 1;
    while assoc[&edge_node].len() > 2 {
        let next_node = assoc[&edge_node].iter().copied().filter(|node| *node != prev_node && assoc[node].len() < 4).next().unwrap();
        (prev_node, edge_node) = (edge_node, next_node);
        edge_len += 1;
    }

    // which corner have we reached?
    let other_corner = corners.iter().position(|n| *n == edge_node).expect("no second corner found");

    // generate preliminary coordinates for all nodes
    let mut coords: HashMap<i32, (i32, i32)> = HashMap::new();
    for item in &assoc {
        let dist1 = dist_maps[0][item.0];
        let dist2 = dist_maps[other_corner][item.0];
        let x = (edge_len + dist1 - dist2) / 2;
        let y = dist1 - x;
        coords.insert(*item.0, (x, y));
    }

    // try all 8 possible orientations
    let ref_points = vec!(1, 2, 3, 2026);
    let ref_coords = vec!((47,30), (29,59), (56,35));
    for sign_x in (-1 .. 2).step_by(2) {
        for sign_y in (-1 .. 2).step_by(2) {
            for transpose in 0 .. 2 {
                // generate transformation matrix
                let m00 = sign_x * (1 - transpose);
                let m01 = sign_x *      transpose;
                let m10 = sign_y *      transpose;
                let m11 = sign_y * (1 - transpose);
                let mut x0 = 0;
                let mut y0 = 0;

                // transform all reference points
                for i in 0 .. 4 {
                    let p = coords[&ref_points[i]];
                    let q = (x0 + m00 * p.0 + m01 * p.1,
                             y0 + m10 * p.0 + m11 * p.1);
                    // first point: compute offset
                    if i == 0 {
                        x0 = ref_coords[0].0 - q.0;
                        y0 = ref_coords[0].1 - q.1;
                    }
                    // other reference points: verify coordinates
                    else if i < 3 && q != ref_coords[i] {
                        break;
                    }
                    // final point: output coordinates
                    if i >= 3 {
                        println!("{},{}", q.0, q.1);
                    }
                }
            }
        }
    }
}
