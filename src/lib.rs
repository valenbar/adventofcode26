const INPUT_DIR: &str = "./inputs";
const EXAMPLE_DIR: &str = "./examples";

#[derive(Debug)]
pub struct DayInput {
    pub example: String,
    pub input: String,
}

pub fn get_day_input(day: i8) -> Result<DayInput, Box<dyn std::error::Error>> {
    let example_file = format!("{EXAMPLE_DIR}/day{day}.txt");
    let input_file = format!("{INPUT_DIR}/day{day}.txt");

    let example = std::fs::read_to_string(example_file)?;
    let input = std::fs::read_to_string(input_file)?;

    Ok(DayInput { example, input })
}
