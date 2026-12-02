use crate::Part;

pub fn solve(part: Part, lines: Vec<String>) -> String {
    let pattern = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut program: Vec<char> = lines.first().unwrap().chars().collect();
    if let Part::B = part {
        program.sort_by_key(|color| {
            ['r', 'v', 'b', 'g', 'y', 'o']
                .iter()
                .position(|candidate| candidate == color)
                .unwrap_or(usize::MAX)
        });
    }

    let mut pointer = 0;
    let mut distance = 0;
    for color in program {
        if let Some(position) = pattern.iter().position(|&candidate| candidate == color) {
            let steps = (position + pattern.len() - pointer) % pattern.len();
            distance += if steps == 0 { pattern.len() } else { steps };
            pointer = position;
        }
    }
    distance.to_string()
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