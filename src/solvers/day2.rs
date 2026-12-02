use std::cmp::Ordering;
use crate::Part;

fn custom_cmp(a: &str, b: &str, rank: &[Option<usize>; 128]) -> Ordering {
    let key_a = a.chars().map(|c| rank.get(c as usize).copied().flatten().unwrap_or(usize::MAX));
    let key_b = b.chars().map(|c| rank.get(c as usize).copied().flatten().unwrap_or(usize::MAX));
    key_a.cmp(key_b)
}

pub fn solve(part: Part, lines: Vec<String>) -> String {
    let pattern = ["r","o","y","g","b","v","r","o","y","g","b","v"];
    let mut pointer = 0;
    let mut distance = 0;
    let line = match part {
        Part::A => lines.get(0).unwrap(),
        Part::B => {

            let alphabet = "rvbgyo";
            let mut rank = [None; 128];
            for (i, ch) in alphabet.chars().enumerate() {
                rank[ch as usize] = Some(i);
            }

            let mut chars: Vec<char> = lines.get(0).unwrap().chars().into_iter().collect();
            chars.sort_by(|a,b| custom_cmp(&a.to_string(), &b.to_string(), &rank));
            &String::from_iter(chars)
        }
    };
    line.chars().for_each(|color| {
        let mut steps = 0;
        for i in pointer..pattern.len() {
            if steps > 0 && pattern[i] == color.to_string() {
                distance += steps;
                if i >= 6 {
                    pointer = i-6;
                } else {
                    pointer = i;
                }
                break
            } else {
                steps += 1;
            }
        }
    });

    match part {
        Part::A => distance.to_string(),
        Part::B => distance.to_string(),
    }

}

#[cfg(test)]
mod tests {
    use crate::Part;
    use crate::solvers::day2::{solve};

    #[test]
    fn solve_example_part_a_1() {
        let example_input = vec![
            "obbvb".to_string(),
        ];
        let result = solve(Part::A, example_input);
        assert_eq!(result, "16");
    }
    #[test]
    fn solve_example_part_a_2() {
        let example_input = vec![
            "roygbv".to_string(),
        ];
        let result = solve(Part::A, example_input);
        assert_eq!(result, "11");
    }
    #[test]
    fn solve_example_part_a_3() {
        let example_input = vec![
            "vbgyor".to_string(),
        ];
        let result = solve(Part::A, example_input);
        assert_eq!(result, "30");
    }
    #[test]
    fn solve_example_part_a_4() {
        let example_input = vec![
            "vvvvvv".to_string(),
        ];
        let result = solve(Part::A, example_input);
        assert_eq!(result, "35");
    }

    #[test]
    fn solve_example_part_b_1() {
        let example_input = vec![
            "rybryb".to_string(),
        ];
        let result = solve(Part::B, example_input);
        assert_eq!(result, "32");
    }
    #[test]
    fn solve_example_part_b_2() {
        let example_input = vec![
            "vrvbvg".to_string(),
        ];
        let result = solve(Part::B, example_input);
        assert_eq!(result, "33");
    }
    #[test]
    fn solve_example_part_b_3() {
        let example_input = vec![
            "groovyyoyo".to_string(),
        ];
        let result = solve(Part::B, example_input);
        assert_eq!(result, "55");
    }
    #[test]
    fn solve_example_part_b_4() {
        let example_input = vec![
            "roygbvroygbvroygbv".to_string(),
        ];
        let result = solve(Part::B, example_input);
        assert_eq!(result, "103");
    }
}