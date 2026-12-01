use crate::Part;

pub fn solve(part: Part, lines: Vec<String>) -> String {
    match part {
        Part::A => String::from("Not implemented yet"),
        Part::B => String::from("Not implemented yet"),
    }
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
        assert_eq!(result, "Not implemented yet");
    }
}