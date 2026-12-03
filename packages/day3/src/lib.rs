const INPUT: &str = include_str!("input");
const MATCH: char = '#';

pub fn run() {
    let rows = INPUT.lines().count();
    let cols = INPUT.lines().next().unwrap().chars().count();
    assert!(rows == cols);
    println!("Rows: {rows} | Cols: {cols}");

    // Generate
    let mut grid = vec![vec![char::default(); cols]; rows];
    for (line_index, line) in INPUT.lines().enumerate() {
        for (col_index, col) in line.chars().enumerate() {
            grid[line_index][col_index] = col;
        }
    }

    let squares = part1(&grid, rows);
    println!("There are {squares} squares!");
    let squares = part2(&grid, rows);
    println!("There are {squares} squares!");
}

fn part1(grid: &Vec<Vec<char>>, rows: usize) -> usize {
    fn contains_n_squares(grid: &Vec<Vec<char>>, row: usize) -> usize {
        let mut count = 0;
        let size = grid[row].len();

        for col in 0..size {
            let _upper_left = if grid[row][col] == MATCH {
                true
            } else {
                continue;
            };
            for next in 1..(size - (usize::max(row, col))) {
                let _lower_left = if grid[row + next][col] == MATCH {
                    true
                } else {
                    continue;
                };
                let _upper_right = if grid[row][col + next] == MATCH {
                    true
                } else {
                    continue;
                };
                let _lower_right = if grid[row + next][col + next] == MATCH {
                    true
                } else {
                    continue;
                };
                count += 1;
            }
        }

        count
    }

    // Check
    let mut squares = 0;
    for row in 0..rows {
        squares += contains_n_squares(&grid, row);
    }
    squares
}

fn part2(grid: &Vec<Vec<char>>, rows: usize) -> usize {
    fn contains_n_squares(grid: &Vec<Vec<char>>, row: usize) -> usize {
        let mut count = 0;
        let size = grid[row].len();

        for col in 0..size {
            let upper_left = if grid[row][col] == MATCH {
                (row as i32, col as i32)
            } else {
                continue;
            };

            // Find pattern (if any)
            for row_add in 0..(size - row) {
                for col_add in 1..(size - col) {
                    let row_next = row + row_add;
                    let col_next = col + col_add;
                    let upper_right = if grid[row_next][col_next] == MATCH {
                        (row_next as i32, col_next as i32)
                    } else {
                        continue;
                    };

                    let lower_left = (
                        row as i32 + (upper_right.1 - upper_left.1),
                        col as i32 - (upper_right.0 - upper_left.0),
                    );
                    let _lower_left_bounds_check = (
                        if 0 <= lower_left.0  { true } else { continue; },
                        if lower_left.0 < size as i32 { true } else { continue; },
                        if 0 <= lower_left.1 { true } else { continue; },
                        if lower_left.1 < size as i32 { true } else { continue; },
                    );
                    let lower_left =
                        if grid[lower_left.0 as usize][lower_left.1 as usize] == MATCH {
                            (lower_left.0, lower_left.1)
                        } else {
                            continue;
                        };

                    let lower_right = (
                        lower_left.0 + (upper_right.0 - upper_left.0),
                        lower_left.1 + (upper_right.1 - upper_left.1),
                    );
                    let _lower_right_bounds_check = (
                        if 0 <= lower_right.0  { true } else { continue; },
                        if lower_right.0 < size as i32 { true } else { continue; },
                        if 0 <= lower_right.1 { true } else { continue; },
                        if lower_right.1 < size as i32 { true } else { continue; },
                    );
                    let _lower_right =
                        if grid[lower_right.0 as usize][lower_right.1 as usize] == MATCH {
                            (lower_right.0, lower_right.1)
                        } else {
                            continue;
                        };

                    count += 1;
                }
            }
        }

        count
    }

    // Check
    let mut squares = 0;
    for row in 0..rows {
        squares += contains_n_squares(&grid, row);
    }
    squares
}
