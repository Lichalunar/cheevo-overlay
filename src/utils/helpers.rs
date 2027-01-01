use std::io::{self, Write};

const EXIT_INPUT_ERROR: i32 = 100;

pub fn get_data(data_name: &str) -> String {
    loop {
        let data = get_input(data_name);

        let value = match data {
            Ok(val) => val,
            Err(error) => {
                eprintln!("Error: {}", error);
                std::process::exit(EXIT_INPUT_ERROR);
            }
        };

        if !value.is_empty() {
            return value;
        }
        println!("Invalid input: {} can't be empty!", data_name);
    }
}

pub fn get_input(data_name: &str) -> io::Result<String> {
    print!("Please enter your {}: ", data_name);
    io::stdout().flush()?;

    let mut value = String::new();
    let bytes = io::stdin().read_line(&mut value)?;

    if bytes == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "Input closed before a value was entered",
        ));
    }

    Ok(value.trim().to_string())
}
