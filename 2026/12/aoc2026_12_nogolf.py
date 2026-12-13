#!/usr/bin/env python3
from heapq import heappush, heappop, heapify

INF = 8888888888888888  # a little below 2^53, and easy to read

if __name__ == "__main__":
    dists = {}
    rooms = {}
    size = 0
    for room_desc in open("input.txt").read().split("\n\n\n"):
        header, recursive, mundane = room_desc.split("\n\n")
        room = header.split('"')[1]

        # parse mundane map
        mundane = mundane.split()
        if not size:
            size = len(mundane)
            # establish port locations
            ports = [(size//2, 0), (size-1, size//2), (size//2, size-1), (0, size//2)]
        assert len(mundane) == size
        assert all(len(row) == size for row in mundane)
        maze = {(x,y) for y,r in enumerate(mundane) for x,c in enumerate(r) if c=='.'}
        assert all(p in maze for p in ports)

        # prepare mundane (level 0) distance matrix
        dist_matrix = []
        for come_from_port in range(4):
            dist_map = {}
            queue = {ports[come_from_port]}
            t = 0
            while queue:
                dist_map |= {p: t for p in queue}
                t += 1
                queue = {(x+u, y+v) for x,y in queue for u,v in ((1,0),(-1,0),(0,1),(0,-1))} & maze - {*dist_map}
            dist_matrix.append([dist_map.get(p, INF) for p in ports])
        print("room", room, "mundane:", dist_matrix)
        assert all(dist_matrix[i][j] == dist_matrix[j][i] for i in range(4) for j in range(4))
        dists[room] = [dist_matrix]

        # parse recursive map
        recursive = recursive.split()
        assert len(recursive) == size
        assert all(len(row) == size for row in recursive)
        rooms[room] = recursive

    # perform recursive expansions
    for level in range(9):
        print()
        print("LEVEL", level)
        for room in rooms:
            # perform Dijkstra searches for all ports:
            # a state is identified by where we are in (pos, port) form
            # we start *outside* the maze at the appropriate port
            dist_matrix = []
            for come_from_port, start_x, start_y in ((2,size//2,-1), (3,size,size//2), (0,size//2,size), (1,-1,size//2)):
            #for come_from_port, start_x, start_y in ((1,-1,size//2),):
                dist_map = {}
                queue = [(-1, come_from_port, start_x, start_y)]
                while queue:
                    # decode where we're at
                    at_dist, at_port, at_x, at_y = heappop(queue)
                    at_pos = (at_port, at_x, at_y)
                    if at_dist >= dist_map.get(at_pos, INF):
                        #print(f"AT {at_x},{at_y} {'TRBL'[at_port]} d={at_dist} => worse than {dist_map.get(at_pos, INF)}")
                        continue  # not the best path
                    dist_map[at_pos] = at_dist
                    # derive where we're going into
                    into_dist = at_dist + 1
                    into_port = (at_port + 2) & 3
                    into_x = at_x + [0, 1, 0, -1][at_port]
                    into_y = at_y + [-1, 0, 1, 0][at_port]
                    # already at the edge of the map?
                    if not(0 <= into_x < size) or not(0 <= into_y < size):
                        #print(f"AT {at_x},{at_y} {'TRBL'[at_port]} d={at_dist}, INTO {into_x},{into_y} {'TRBL'[into_port]} d={into_dist} => out of bounds")
                        continue
                    # explore where we can go next
                    #for next_port, next_x, next_y in ((0, into_x, into_y-1), (1, into_x+1, into_y), (2, into_x, into_y+1), (3, into_x-1, into_y)):
                    for next_port in range(4):
                        if next_port == into_port:
                            continue  # we just came from here
                        next_dist = into_dist + dists[rooms[room][into_y][into_x]][level][into_port][next_port]
                        next_pos = (next_port, into_x, into_y)
                        #print(f"AT {at_x},{at_y} {'TRBL'[at_port]} d={at_dist}, INTO {into_x},{into_y} {'TRBL'[into_port]} d={into_dist}, NEXT {'TRBL'[next_port]} d={next_dist}")
                        #if next_dist < dist_map.get(next_pos, INF):
                        heappush(queue, (next_dist, *next_pos))
                dist_matrix.append([dist_map.get((p, *ports[p]), INF) for p in range(4)])
            print("room", room, "level", level, ":", dist_matrix)
            assert all(dist_matrix[i][j] == dist_matrix[j][i] for i in range(4) for j in range(4))
            assert len(dists[room]) == level + 1
            dists[room].append(dist_matrix)
        res = dists["T"][-1][3][1]
        print("result at level", level, ":")
        print(res)
        assert res < INF
