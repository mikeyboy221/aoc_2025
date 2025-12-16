use std::collections::HashSet;
use std::fs;
use std::cmp;

pub fn read_data() -> Vec<String> {
    let contents = fs::read_to_string("./src/day2/data.txt")
        .expect("no file");

    let parts: Vec<String> = contents
        .split(',')
        .map(|s| s.trim())
        .map(str::to_string)
        .collect();

   parts 
}

pub fn solve_p1() {
    let mut invalid_ids: Vec<i64> = Vec::new();

    for v in read_data() {
        let parts: Vec<String> = v
            .split('-')
            .map(str::to_string)
            .collect();

        match parts.len() {
            2 => {
                let min_value = parts[0].parse::<i64>().ok().unwrap();
                let max_value = parts[1].parse::<i64>().ok().unwrap();

                for i in min_value..max_value {
                    let mut target_str = i.to_string();
                    let new_length = (target_str.len() / 2) as f64;

                    target_str.truncate(cmp::max(new_length.floor() as usize, 1));

                    let val_str = format!("{}{}", target_str, target_str);
                    let val = val_str.parse::<i64>().ok().unwrap();

                    if val == i {
                        invalid_ids.push(i);
                    }
                }
            },
            _ => {
                println!("Unknown");
            }
        }
    }

    let mut sum = 0;
    invalid_ids.iter().for_each(|id| sum += id);
    println!("{}", sum)
}

pub fn solve_p2() {
    let mut unique_ids: HashSet<i64> = HashSet::new();

    for v in read_data() {
        let parts: Vec<String> = v
            .split('-')
            .map(str::to_string)
            .collect();

        match parts.len() {
            2 => {
                let min_value = parts[0].parse::<i64>().ok().unwrap();
                let max_value = parts[1].parse::<i64>().ok().unwrap();

                for i in min_value..max_value+1 {
                    let full_str = i.to_string();
                    let max_length = (full_str.len() / 2) + 1;

                    for l in 1..(max_length + 1) {
                        let mut pattern = full_str.clone();
                        pattern.truncate(l);

                        let rep = full_str.len()/pattern.len();

                        let mut new_str = pattern.repeat(rep);
                        new_str.truncate(full_str.len());

                        let new_str_val = new_str.parse::<i64>().ok().unwrap();

                        if new_str_val == i && rep != 1 && new_str.len() == full_str.len() {
                            println!("{}", new_str_val);
                            unique_ids.insert(new_str_val);
                        }
                    }
                }
            },
            _ => {
                println!("Unknown");
            }
        }
    }

    let mut sum = 0;
    unique_ids.iter().for_each(|id| sum += id);
    println!("{}", sum)
}
