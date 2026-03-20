pub struct Config {
    query: String,
    pub file_path: Vec<String>,
    case_insensitive: bool,
    line_numbers: bool,
    pub count_only: bool,
    invert_matches: bool
}

impl Config {
    fn build(args: &[String]) -> Result<Config, Box<dyn std::error::Error>> {
        let mut args = args.iter().skip(1);

        let mut ignore_case = false;
        let mut line_numbers = false;
        let mut count_only = false;
        let mut invert_matches = false;

        let mut positional = Vec::new();

        while let Some(arg) = args.next() {
            match arg.as_str() {
                "-i" => ignore_case = true,
                "-n" => line_numbers = true,
                "-c" => count_only = true,
                "-v" => invert_matches = true,
                _ => positional.push(arg),
            }
        }

        if positional.is_empty() {
            return Err("Missing query and file arguments".into());
        }

        let query = if ignore_case {
            positional[0].to_ascii_lowercase()
        } else {
            positional[0].clone()
        };

        if positional.len() < 2 {
            return Err("Missing file arguments".into());
        }

        let file_paths: Vec<String> = positional
        .iter()
        .skip(1)
        .map(|x| x.to_string())
        .collect();

        Ok(Config { 
            query: query.to_string(), 
            file_path: file_paths,
            case_insensitive: ignore_case,
            line_numbers: line_numbers,
            count_only: count_only,
            invert_matches: invert_matches,
        })
    }
}

pub fn parse_args(args: &Vec<String>) -> Result<Config, Box<dyn std::error::Error>> {
    Config::build(args)
}

pub fn search(config: &Config, contents: &[String]) -> Vec<String> {
    let query = &config.query;
    let case_insensitive = config.case_insensitive;
    let line_numbers = config.line_numbers;
    let invert_matches = config.invert_matches;


    let mut result = Vec::<String>::new();

    for (i, line) in contents.iter().enumerate() {
        let matched = if case_insensitive {
            line.to_ascii_lowercase().contains(query)
        } else {
            line.contains(query)
        };

        let matched = if invert_matches {
            !matched
        } else {
            matched
        };
        
        if matched {
            let final_string =  if line_numbers {
                format!("{}: {}", i + 1, line)
            } else {
                line.clone()
            };
            result.push(final_string);
        }
    }

    result
}