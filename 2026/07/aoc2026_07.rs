use std::collections::HashMap;
use std::io::BufRead;

type VarMap = HashMap<String, i32>;
type PreMatrixRow = HashMap<i32, i32>;

fn get_var(var_map: &mut VarMap, name: &str) -> i32 {
    let l = var_map.len() as i32;
    *var_map.entry(name.to_string()).or_insert(l + 2)
}

fn add_pre_row_coord(pre_row: &mut PreMatrixRow, coord: &str) {
    let parts: Vec<i32> = coord.split(",").map(|n| n.parse::<i32>().unwrap()).collect();
    assert_eq!(parts.len(), 2);
    pre_row.insert(0, parts[0]);
    pre_row.insert(1, parts[1]);
}

fn main () {
    // establish a variable map and a preliminary matrix
    let mut var_map: VarMap = VarMap::new();
    let mut pre_matrix: Vec<PreMatrixRow> = Vec::new();
    // ensure that our target values are in the first two columns, for easier retrieval
    get_var(&mut var_map, "SHOVEL");
    get_var(&mut var_map, "X");

    // parse the input and construct the preliminary matrix
    let f = std::fs::File::open("input.txt").expect("can't open input file");
    let r = std::io::BufReader::new(f);
    for rawline in r.lines() {
        let temp_line = rawline.unwrap_or("".to_string());
        let line: Vec<&str> = temp_line.split_whitespace().collect();
        let mut pre_row: PreMatrixRow = PreMatrixRow::new();
        if line[2] == "at" {
            pre_row.insert(get_var(&mut var_map, line[0]), 1);
            add_pre_row_coord(&mut pre_row, line[3]);
        }
        if line[3] == "from" {
            pre_row.insert(get_var(&mut var_map, line[0]), 1);
            pre_row.insert(get_var(&mut var_map, line[4]), -1);
            add_pre_row_coord(&mut pre_row, line[2]);
        }
        if line[2] == "between" {
            pre_row.insert(get_var(&mut var_map, line[0]), 2);
            pre_row.insert(get_var(&mut var_map, line[3]), -1);
            pre_row.insert(get_var(&mut var_map, line[5]), -1);
        }
        pre_matrix.push(pre_row);
    }

    // create the final matrix
    let ncols = var_map.len() + 2;
    let nrows = pre_matrix.len();
    let mut mat: Vec<Vec<f64>> =
        pre_matrix.into_iter()
        .map(|pre_row| (0 .. ncols).map(|i| pre_row.get(&(i as i32)).copied().unwrap_or(0) as f64).collect())
        .collect();
    assert_eq!(mat.len(), nrows);

    // turn the matrix into a diagonal matrix
    let mut row = 0;
    let mut col = 2;
    while row < nrows && col < ncols {
        // find pivot row
        let pivot = (row .. nrows).max_by(|a, b| mat[*a][col].abs().partial_cmp(&mat[*b][col].abs()).unwrap()).unwrap();
        let pval = mat[pivot][col];
        if pval.abs() > 0.0 {
            // swap rows and normalize
            for i in 0 .. ncols {
                (mat[pivot][i], mat[row][i]) = (mat[row][i], mat[pivot][i] / pval);
            }
            // make all other rows zero at this column
            for k in 0 .. nrows {
                let norm = mat[k][col];
                if norm.abs() > 0.0 && k != row {
                    for i in 0 .. ncols {
                        mat[k][i] -= mat[row][i] * norm;
                    }
                }
            }
            row += 1;
        }
        // else: no pivot found
        col += 1;
    }
    println!("{},{}", mat[0][0], mat[0][1]);
    println!("{},{}", mat[1][0], mat[1][1]);
}
