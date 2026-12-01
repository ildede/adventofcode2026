use crate::Part;
use std::cmp::Reverse;
use std::collections::HashMap;

pub fn solve(part: Part, lines: Vec<String>) -> String {
    let mut counts: HashMap<i32, usize> = HashMap::new();
    for line in &lines {
        let n: i32 = line.trim().parse().expect("invalid number");
        *counts.entry(n).or_default() += 1;
    }

    let mut entries: Vec<(i32, usize)> = counts.into_iter().collect();

    match part {
        Part::A => entries.sort_by_key(|&(n, count)| (Reverse(count), n)),
        Part::B => entries.sort_by_key(|&(n, count)| (count, n)),
    }

    entries
        .iter()
        .take(3)
        .map(|&(n, _)| n as i64)
        .product::<i64>()
        .to_string()
}

#[cfg(test)]
mod tests {
    use crate::Part;
    use crate::solvers::day1::{solve};

    #[test]
    fn solve_example_part_a() {
        let example_input = vec![
            "57".to_string(),
            "57".to_string(),
            "55".to_string(),
            "57".to_string(),
            "76".to_string(),
            "78".to_string(),
            "57".to_string(),
            "45".to_string(),
            "43".to_string(),
            "78".to_string(),
            "43".to_string(),
            "76".to_string(),
            "43".to_string(),
            "78".to_string(),
            "57".to_string(),
            "45".to_string(),
            "57".to_string(),
            "76".to_string(),
            "43".to_string(),
            "43".to_string(),
            "76".to_string(),
        ];
        let result = solve(Part::A, example_input);
        assert_eq!(result, "186276");
    }

    #[test]
    fn solve_example_part_b() {
        let example_input = vec![
            "57".to_string(),
            "57".to_string(),
            "55".to_string(),
            "57".to_string(),
            "76".to_string(),
            "78".to_string(),
            "57".to_string(),
            "45".to_string(),
            "43".to_string(),
            "78".to_string(),
            "43".to_string(),
            "76".to_string(),
            "43".to_string(),
            "78".to_string(),
            "57".to_string(),
            "45".to_string(),
            "57".to_string(),
            "76".to_string(),
            "43".to_string(),
            "43".to_string(),
            "76".to_string(),
        ];
        let result = solve(Part::B, example_input);
        assert_eq!(result, "193050");
    }
}