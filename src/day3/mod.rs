use std::fs;

fn read_data() -> Vec<String> {
    let contents = fs::read_to_string("./src/day3/data.txt")
        .expect("no file");

    let lines: Vec<String> = contents.lines().map(String::from).collect();

    lines
}

fn concat_single_digits(vec: &[i64]) -> i64 {
    vec.iter().fold(0, |acc, &elem| acc * 10 + elem)
}

pub fn solve_p1() {
    let banks = read_data();
    let mut total = 0;

    for bank in banks {
        let mut batteries: Vec<i64> = Vec::new();
        bank
            .chars()
            .for_each(|v| {
                batteries.push(v.to_digit(10).unwrap() as i64)
            });

        let max_index = batteries.len();
        let mut first = 0;
        let mut first_index = 0;

        for i in 0..max_index-1 {
            if batteries[i] > first {
                first = batteries[i];
                first_index = i;
            }
        }

        let mut second = 0;
        let mut second_index = 0;
        for i in first_index+1..max_index {
            if batteries[i] > second {
                second = batteries[i];
                second_index = i;
            }
        }

        println!("{}{} | {} {}", first, second, first_index, second_index);

        let value = format!("{}{}", first, second).parse::<i64>().unwrap();

        total += value
    }

    println!("{}", total);
}

pub fn solve_p2() {
    const DIGIT_LENGTH: i64 = 12;
    let banks = read_data();
    let mut total = 0;

    for bank in banks {
        let mut batteries: Vec<i64> = Vec::new();
        bank
            .chars()
            .for_each(|v| {
                batteries.push(v.to_digit(10).unwrap() as i64)
            });

        let max_index = batteries.len() as i64;
        let mut starting_index = 0 as i64;

        let mut numbers: Vec<i64> = Vec::new();
        let mut current_digit = 0;

        while current_digit < DIGIT_LENGTH {
            current_digit += 1;

            let mut largest_value = 0 as i64;
            let new_max_index = max_index - (DIGIT_LENGTH - current_digit);

            println!("digit {}, max_index {}, new_max {}, starting_index {}", current_digit, max_index, new_max_index, starting_index);
            for i in starting_index..new_max_index {
                if largest_value < batteries[i as usize] {
                    largest_value = batteries[i as usize];
                    starting_index = i+1;
                }
            }

            numbers.push(largest_value);
        }

        let value = concat_single_digits(&numbers);       
        println!("{}", value);

        total += value; 
    }

    println!("{}", total);
}

