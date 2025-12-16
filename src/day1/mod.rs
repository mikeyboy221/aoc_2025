use std::fs;

#[derive(Debug)]
struct Rotation {
    dir: char,
    val: i32,
}

fn get_instructions() -> Option<Vec<Rotation>> {
    let contents = fs::read_to_string("./src/day1/data.txt")
        .expect("no file");

    let lines: Vec<String> = contents.lines().map(String::from).collect();
    let mut rotations = Vec::new();

    for line in lines {
        let (dir, val) = line.split_at(1);
        let direction = dir.chars().next()?;
        let value = val.parse::<i32>().ok()?;

        rotations.push(Rotation {
           dir: direction,
           val: value
        });
    }

    Some(rotations)
}

pub fn solve_p1() {
    let mut current = 50;
    let mut count = 0;
    const MAX: i32 = 100;

    match get_instructions() {
        Some(instructions) => {
            for rot in &instructions {
                match rot.dir {
                    'L' => {
                        current -=  rot.val; 
                    },
                    'R' => {
                        current += rot.val;
                    },
                    _ => {

                    }
                }

                let pointing_at = ((current % MAX) + MAX) % MAX;
                if pointing_at == 0 {
                    count += 1;
                }
            }

        },
        None => eprint!("Failed to parse instructions")
    }

    println!("point @ 0 {} times", count)
}

pub fn solve_p2() {
    let mut current = 50;
    let mut count = 0;
    const MAX: i32 = 100;

    match get_instructions() {
        Some(instructions) => {
            for rot in &instructions {
                for _ in 0..rot.val {
                    current = if rot.dir == 'R' {
                        current + 1
                    } else {
                        current - 1
                    };

                    if current == 100 {
                        current = 0
                    } else if current == -1 {
                        current = 99
                    };

                    if current == 0 {
                        count += 1
                    };
                };

            }

        },
        None => eprint!("Failed to parse instructions")
    }

    println!("point @ 0 {} times", count)
}

