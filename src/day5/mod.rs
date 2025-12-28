use std::fs;

#[derive(Debug, Clone, Copy)]
struct Interval {
    start: i64,
    end: i64,
}

pub fn solve_p1() {
    let lines = fs::read_to_string("./src/day5/data.txt")
        .expect("");

    let mut split = lines.split("\n\n");

    let ranges: Vec<String> = split
        .next()
        .map(|s| s.split_whitespace())
        .unwrap_or_else(|| "".split_whitespace())
        .map(str::to_string)
        .collect();

    let ingridients: Vec<String> = split
        .next()
        .map(|s| s.split_whitespace())
        .unwrap_or_else(|| "".split_whitespace())
        .map(str::to_string)
        .collect();

    let mut fresh = 0;

    for id in ingridients {
        match id.parse::<i64>() {
            Ok(num) => {
                for range_str in &ranges {
                    let split: Vec<i64> = range_str
                        .split('-')
                        .map(|r| r.parse::<i64>().unwrap())
                        .collect();

                    if num > split[0] && num < split[1] {
                        fresh += 1;
                        break;
                    }
                }
            },
            _ => {}

        }
    }

    println!("{}", fresh)
}

pub fn solve_p2() {
    let lines = fs::read_to_string("./src/day5/data.txt")
        .expect("");

    let mut split = lines.split("\n\n");

    let ranges: Vec<String> = split
        .next()
        .map(|s| s.split_whitespace())
        .unwrap_or_else(|| "".split_whitespace())
        .map(str::to_string)
        .collect();

    let mut intervals = Vec::new();
    for range in &ranges {
        let split: Vec<i64> = range
            .split('-')
            .map(|r| r.parse::<i64>().unwrap())
            .collect();


        intervals.push(Interval {
            start: split[0],
            end: split[1],
        })
    }
    intervals.sort_by_key(|i| i.start);

    let mut merged_intervals: Vec<Interval> = Vec::new();
    let mut current_merged = intervals[0];
    for next_interval in intervals.into_iter().skip(1) {
        if next_interval.start <= current_merged.end {
            current_merged.end = current_merged.end.max(next_interval.end)
        } else {
            merged_intervals.push(current_merged);
            current_merged = next_interval;
        }
    }
    merged_intervals.push(current_merged);

    let mut total = 0;
    for interval in merged_intervals {
        total += (interval.end - interval.start) + 1
    }

    println!("{}", total);
}
