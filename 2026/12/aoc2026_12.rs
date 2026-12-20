use std::collections::HashSet;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::collections::BinaryHeap;

type Distance   = i64;
type Point      = (i32, i32);
type PointSet   = HashSet<Point>;
type DistMatrix = [[Distance; 4]; 4];

const INF: i64 = 8888888888888888;  // a little below 2^53, and easy to read in debug dumps
const DELTA4: [Point; 4] = [(0,-1), (1,0), (0,1), (-1,0)];

const PORTINFO: [(usize, Point); 4] = [(2, (0,-1)), (3, (1,0)), (0, (0,1)), (1, (-1,0))];

#[derive(Debug)]
struct Room {
    size:  i32,
    ports: [Point; 4],
    dists: Vec<DistMatrix>,
    maze:  Vec<Vec<char>>
}
type Puzzle = HashMap<char, Room>;


fn get_dist(rooms: &mut Puzzle, room: char, level: usize, from_port: usize, to_port: usize) -> Distance {
    // read from the cache, if possible
    if level < rooms[&room].dists.len() {
        return rooms[&room].dists[level][from_port][to_port];
    }

    // perform Dijkstra searches for all ports:
    // a state is identified by where we are in (pos, port) form;
    // we start *outside* the maze at the appropriate port
    let mut matrix: DistMatrix = [[0; 4]; 4];
    let size = rooms[&room].size;
    let ports = rooms[&room].ports;
    for start_port in 0..3 {
        let mut dist_map: HashMap<(Point, usize), Distance> = HashMap::new();
        let mut queue:    BinaryHeap<(Distance, Point, usize)> = BinaryHeap::new();
        let (outer_port, start_delta) = PORTINFO[start_port];
        let start_pos = (ports[start_port].0 + start_delta.0, ports[start_port].1 + start_delta.1);
        queue.push((1, start_pos, outer_port));
        while !queue.is_empty() {
            // decode the current state and update the best path distance
            let (at_dist_n, at_pos, at_port) = queue.pop().unwrap();
            let at_dist = -at_dist_n;
            if at_dist >= INF { continue; }  // unreachable
            if match dist_map.entry((at_pos, at_port)) {
                Entry::Occupied(mut e) => if at_dist < *e.get() { e.insert(at_dist); false } else { true },
                Entry::Vacant(e)       => { e.insert(at_dist); false }
            } { continue }

            // derive where we're going into
            let into_dist = at_dist + 1;
            let (into_port, port_delta) = PORTINFO[at_port];
            let into_pos = (at_pos.0 + port_delta.0, at_pos.1 + port_delta.1);

            // already at the edge of the map?
            if (into_pos.0 < 0) || (into_pos.1 < 0) || (into_pos.0 >= size) || (into_pos.1 >= size) {
                continue;
            }
            let into_room = rooms[&room].maze[into_pos.1 as usize][into_pos.0 as usize];

            // explore where we can go next
            for next_port in 0..4 {
                if next_port == into_port { continue; } /* we came from here */
                let next_dist = into_dist + get_dist(rooms, into_room, level - 1, into_port, next_port);
                queue.push((-next_dist, into_pos, next_port));
            }
        }
        for target_port in start_port+1..4 {
            let dist = *dist_map.get(&(ports[target_port], target_port)).unwrap_or(&INF);
            matrix[start_port][target_port] = dist;
            matrix[target_port][start_port] = dist;
        }
    }

    // enter the result
    assert_eq!(rooms[&room].dists.len(), level);
    rooms.get_mut(&room).unwrap().dists.push(matrix);
    matrix[from_port][to_port]
}

fn main() {
    let mut rooms: Puzzle = Puzzle::new();

    // parse input
    let in_str = std::fs::read_to_string("input.txt").expect("can't open input file");
    for room_str in in_str.split("\n\n\n") {
        let room_parts: Vec<_> = room_str.split("\n\n").collect();
        let room = room_parts[0].split('"').skip(1).next().unwrap().chars().next().unwrap();

        // parse mundane map
        let mundane: Vec<_> = room_parts[2].lines().collect();
        let size = mundane.len() as i32;
        let ports: [Point; 4] = [(size/2,0), (size-1,size/2), (size/2,size-1), (0,size/2)];
        let mut maze: PointSet = PointSet::new();
        for (y, row) in mundane.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                if c == '.' { maze.insert((x as i32, y as i32)); }
            }
        }
        assert!(ports.iter().all(|p| maze.contains(p)));

        // run BFSes to get the mundane map's distance matrix
        let mut matrix: DistMatrix = [[0; 4]; 4];
        for start_port in 0..3 {
            let mut queue:    PointSet = PointSet::new();
            let mut next:     PointSet = PointSet::new();
            let mut dist_map: HashMap<Point, Distance> = HashMap::new();
            let mut dist:     Distance = 0;
            queue.insert(ports[start_port]);
            while !queue.is_empty() {
                next.clear();
                for point in &queue {
                    dist_map.insert(*point, dist);
                    next.extend(DELTA4.iter()
                        .map(|d| (point.0 + d.0, point.1 + d.1))
                        .filter(|p| maze.contains(p) && !dist_map.contains_key(p)));
                }
                (next, queue) = (queue, next);
                dist += 1;
            }
            for target_port in start_port+1..4 {
                dist = *dist_map.get(&ports[target_port]).unwrap_or(&INF);
                matrix[start_port][target_port] = dist;
                matrix[target_port][start_port] = dist;
            }
        }

        // parse recursive map and enter into rooms map
        rooms.insert(room, Room{
            size:  size,
            ports: ports,
            dists: vec![matrix],
            maze:  room_parts[1].lines().map(|row| row.chars().collect()).collect()
        });
    }

    // recurse!
    let result = get_dist(&mut rooms, 'T', 9, 3, 1);
    //dbg!(rooms);
    println!("{}", result);
}
