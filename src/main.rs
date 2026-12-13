mod utils;
use utils::helpers as helpers;

fn main() {
    let username = helpers::get_data("username");
    println!("Username is {:?}", username);

    let api_key = helpers::get_data("API key");
    println!("API key is {:?}", api_key);
}
