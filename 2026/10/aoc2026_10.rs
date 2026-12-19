use std::collections::HashSet;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::collections::BinaryHeap;
use std::iter::FromIterator;
use std::cmp::Ordering;

type Distance  = i64;
type Coord     = i32;
type Point     = (Coord, Coord);
type PointSet  = HashSet<Point>;
type PointList = Vec<Point>;

struct SearchState {
    score:     Distance,
    dist:      Distance,
    positions: PointList,
}

impl Ord for SearchState {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.score < other.score { return Ordering::Greater; }
        if self.score > other.score { return Ordering::Less; }
        if self.dist  < other.dist  { return Ordering::Greater; }
        if self.dist  > other.dist  { return Ordering::Less; }
        Ordering::Equal
    }
}

impl PartialOrd for SearchState {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for SearchState {
    fn eq(&self, other: &Self) -> bool {
        (self.score, self.dist) == (other.score, other.dist)
    }
}

impl Eq for SearchState { }

const DELTA4: &[Point] = &[(0,-1), (1,0), (0,1), (-1,0)];

fn main() {
    let in_str = std::fs::read_to_string("input.txt").expect("can't open input file");
    let mut result1: Distance = 1;
    let mut result2: Distance = 1;
    for region in in_str.split("\n\n") {
        // parse region
        let mut paths:   PointSet  = PointSet::new();
        let mut starts:  PointList = PointList::new();
        let mut targets: PointList = PointList::new();
        for (y, line) in region.lines().enumerate() {
            for (x, c) in line.chars().enumerate() {
                let pos: Point = (x as Coord, y as Coord);
                if c == '@' { starts.push(pos); }
                if c == 'S' { targets.push(pos); }
                if c != '#' { paths.insert(pos); }
            }
        }

        // part 1: simple BFS to generate a full distance map from the targets
        let mut target_dist_map: HashMap<Point, Distance> = HashMap::new();
        let mut queue: PointSet = PointSet::from_iter(targets.iter().copied());
        let mut next:  PointSet = PointSet::new();
        let mut dist:  Distance = 0;
        while queue.len() > 0 {
            next.clear();
            for item in &queue {
                target_dist_map.insert(*item, dist);
                next.extend(
                    DELTA4.iter()
                    .map(|d| (item.0 + d.0, item.1 + d.1))
                    .filter(|p| paths.contains(p) && !target_dist_map.contains_key(p)));
            }
            (next, queue) = (queue, next);
            dist += 1;
        }
        result1 *= starts.iter().map(|p| target_dist_map[p]).sum::<Distance>();

        // part 2: A* search
        let mut broadcast_dist_map: HashMap<PointList, Distance> = HashMap::new();
        let mut heap: BinaryHeap<SearchState> = BinaryHeap::new();
        heap.push(SearchState { score: 0, dist: 0, positions: starts.clone() });
        loop {
            let state = heap.pop().expect("search queue emptied before targets were reached");

            // targets reached? if yet, stop here
            if targets.iter().enumerate().all(|(i, p)| state.positions[i] == *p) {
                result2 *= state.dist;
                break;
            }

            // explore substates
            let new_dist = state.dist + 1;
            for d in DELTA4 {
                let new_pos: PointList =
                    state.positions.iter()
                    .map(|p| { let n = (p.0 + d.0, p.1 + d.1); if paths.contains(&n) { n } else { *p } })
                    .collect();
                if match broadcast_dist_map.entry(new_pos.clone()) {
                    Entry::Occupied(mut e) => { if *e.get() <= new_dist { false } else { e.insert(new_dist); true } }
                    Entry::Vacant(e)       => { e.insert(new_dist); true }
                } {
                    heap.push(SearchState{
                        score: new_dist + new_pos.iter().map(|p| target_dist_map[p]).max().unwrap(),
                        dist:  new_dist,
                        positions: new_pos
                    });
                }
            }
        }
    }
    println!("{}", result1);
    println!("{}", result2);
}
