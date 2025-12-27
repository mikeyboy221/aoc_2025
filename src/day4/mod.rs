use std::fs;

fn read_data() -> Vec<String> {
    let contents = fs::read_to_string("./src/day4/data.txt")
        .expect("");

    let lines: Vec<String> = contents.lines().map(String::from).collect();

    lines
}

struct Point {
    x: usize,
    y: usize
}

// pub fn solve_p1() {
//     let lines = read_data();
//
//     let mut grid: Vec<Vec<char>> = lines.iter()
//         .map(|line| line.chars().collect())
//         .collect();
//
//     let mut adjust: Vec<(usize, usize)> = Vec::new();
//
//     for y in 0..lines.len() {
//         for x in 0..lines[y].len() {
//             let mut count = 0;
//             if grid[y][x] == '@' {
//                 for point in vec![
//                     Point { x: x, y: y.wrapping_sub(1) },
//                     Point { x: x+1, y: y.wrapping_sub(1) },
//                     Point { x: x+1, y: y },
//                     Point { x: x+1, y: y+1 },
//                     Point { x: x, y: y+1 },
//                     Point { x: x.wrapping_sub(1), y: y+1},
//                     Point { x: x.wrapping_sub(1), y: y},
//                     Point { x: x.wrapping_sub(1), y: y.wrapping_sub(1)},
//                 ] {
//                     if !(point.y < grid.len()) {
//                         continue;
//                     }
//
//                     if !(point.x < grid[point.y].len()) {
//                         continue;
//                     }
//
//                     if grid[point.y as usize][point.x as usize] == '@' {
//                         count += 1;
//                     };
//                 }
//
//                 if count < 4 {
//                    adjust.push((y, x));
//                 }
//             }
//         }
//     }
//
//     // for (y, x) in adjust {
//     //     grid[y][x] = 'x';
//     //
//     // }
//
//     let lines: Vec<String> = grid.iter()
//         .map(|row| row.iter().collect())
//         .collect();
//
//     for line in lines {
//         println!("{}", line);
//     }
//
//     println!("{}", adjust.len());
// }


pub fn solve_p2() {
    let lines = read_data();

    let mut grid: Vec<Vec<char>> = lines.iter()
        .map(|line| line.chars().collect())
        .collect();

    let mut adjusted = 0;

    loop {
        let mut adjust: Vec<(usize, usize)> = Vec::new();

        for y in 0..lines.len() {
            for x in 0..lines[y].len() {
                let mut count = 0;
                if grid[y][x] == '@' {
                    for point in vec![
                        Point { x: x, y: y.wrapping_sub(1) },
                        Point { x: x+1, y: y.wrapping_sub(1) },
                        Point { x: x+1, y: y },
                        Point { x: x+1, y: y+1 },
                        Point { x: x, y: y+1 },
                        Point { x: x.wrapping_sub(1), y: y+1},
                        Point { x: x.wrapping_sub(1), y: y},
                        Point { x: x.wrapping_sub(1), y: y.wrapping_sub(1)},
                    ] {
                        if !(point.y < grid.len()) {
                            continue;
                        }

                        if !(point.x < grid[point.y].len()) {
                            continue;
                        }

                        if grid[point.y as usize][point.x as usize] == '@' {
                            count += 1;
                        };
                    }

                    if count < 4 {
                        adjust.push((y, x));
                    }
                }
            }
        }

        for (y, x) in &adjust {
            grid[*y][*x] = '.';
            adjusted += 1;

        }

        if adjust.len() == 0 { break };
    }

    println!("{}", adjusted)
}
