mod utils;
use utils::util as utilities;

fn main() {
    let username = utilities::get_data("username");
    println!("Username is {:?}", username);

    let api_key = utilities::get_data("API key");
    println!("API key is {:?}", api_key);
}
